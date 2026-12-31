//! User-started streaming audio player. No network/device is opened until Play.
//! HTTP transport, ICY demultiplexing, MP3 decoding and output run off the UI
//! thread. One replaceable request, bounded PCM queue and generation cancellation.
use std::{
    collections::VecDeque, io::{self, Read, Seek, SeekFrom},
    sync::{Arc, Mutex, Condvar, atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering}},
    thread, time::{Duration,Instant},
};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use symphonia::core::{
    audio::SampleBuffer, codecs::DecoderOptions, errors::Error as DecodeError,
    formats::FormatOptions, io::{MediaSource, MediaSourceStream, MediaSourceStreamOptions},
    meta::MetadataOptions, probe::Hint,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadioPhase { Stopped, Buffering, Playing, Paused, Error }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadioSource { Primary, Fallback }
#[derive(Clone, Debug)]
pub struct RadioStatus {
    pub phase: RadioPhase,
    pub title: Option<String>,
    pub error: Option<String>,
    pub volume: f32,
    pub source: Option<RadioSource>,
}
#[derive(Clone)]
struct Request { generation: u64, url: String, fallback: Option<String> }
struct Shared {
    generation: AtomicU64,
    volume_bits: AtomicU32,
    state: Mutex<RadioStatus>,
    desired: Mutex<Option<Request>>,
    wake: Condvar,
    shutdown: AtomicBool,
}
impl Shared {
    fn active(&self, generation: u64) -> bool {
        !self.shutdown.load(Ordering::Acquire) && self.generation.load(Ordering::Acquire) == generation
    }
    fn update(&self, generation: u64, f: impl FnOnce(&mut RadioStatus)) {
        if !self.active(generation) { return; }
        if let Ok(mut state) = self.state.lock() {
            if self.active(generation) { f(&mut state); }
        }
    }
    fn update_audio_phase(&self, generation: u64, attempt:&Attempt, phase: RadioPhase) {
        if !self.active(generation) { return; }
        // The realtime audio callback never waits for UI or metadata work.
        if let Ok(mut state) = self.state.try_lock() {
            if attempt.active(self,generation) && matches!(state.phase,RadioPhase::Buffering|RadioPhase::Playing) {
                state.phase = phase;
            }
        }
    }
    fn volume(&self) -> f32 { f32::from_bits(self.volume_bits.load(Ordering::Relaxed)) }
}
const STARTUP_LIMIT:Duration=Duration::from_secs(12);
const DEFAULT_VOLUME:f32=0.01;
const MAX_WORKERS:usize=4;
struct Attempt { cancelled:AtomicBool, rendered:AtomicBool, opening_output:AtomicBool, queued_pcm:AtomicBool, output_failed:AtomicBool }
impl Attempt {
    fn new()->Self{Self{cancelled:AtomicBool::new(false),rendered:AtomicBool::new(false),opening_output:AtomicBool::new(false),queued_pcm:AtomicBool::new(false),output_failed:AtomicBool::new(false)}}
    fn active(&self,shared:&Shared,generation:u64)->bool{!self.cancelled.load(Ordering::Acquire)&&shared.active(generation)}
    fn cancel(&self){self.cancelled.store(true,Ordering::Release);}
    fn update(&self,shared:&Shared,generation:u64,f:impl FnOnce(&mut RadioStatus)) {
        shared.update(generation,|state|if self.active(shared,generation){f(state)});
    }
}
pub struct RadioPlayer { shared: Arc<Shared>, worker_started: bool }
impl Default for RadioPlayer { fn default() -> Self { Self::new() } }
impl RadioPlayer {
    pub fn new() -> Self {Self::with_startup_limit(STARTUP_LIMIT)}
    fn with_startup_limit(limit:Duration)->Self {
        let shared = Arc::new(Shared {
            generation: AtomicU64::new(0), volume_bits: AtomicU32::new(DEFAULT_VOLUME.to_bits()),
            state: Mutex::new(RadioStatus { phase: RadioPhase::Stopped, title: None, error: None, volume: DEFAULT_VOLUME, source: None }),
            desired: Mutex::new(None), wake: Condvar::new(), shutdown: AtomicBool::new(false),
        });
        let worker = shared.clone();
        let worker_started = thread::Builder::new().name("whiteboard-radio".into())
            .spawn(move || dispatch(worker,limit)).is_ok();
        Self { shared, worker_started }
    }
    pub fn play(&self, primary: &str, fallback: Option<&str>) -> Result<(), String> {
        validate_url(primary)?;
        if let Some(fallback)=fallback { validate_url(fallback)?; }
        if !self.worker_started { return Err("Не удалось запустить фоновый аудиоплеер".into()); }
        let mut state = self.shared.state.lock().map_err(|_| "Плеер недоступен".to_string())?;
        let mut desired = self.shared.desired.lock().map_err(|_| "Плеер недоступен".to_string())?;
        let generation = self.shared.generation.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
        *state = RadioStatus { phase: RadioPhase::Buffering, title: None, error: None, volume: self.shared.volume(), source: Some(RadioSource::Primary) };
        *desired = Some(Request { generation, url: primary.to_owned(), fallback: fallback.filter(|v| *v != primary).map(str::to_owned) });
        self.shared.wake.notify_one();
        Ok(())
    }
    /// Pause a live station by cancelling this generation, not retaining an
    /// ever-growing time-shifted buffer. Explicit Play reconnects live.
    pub fn pause(&self) {
        if let (Ok(mut state), Ok(mut desired)) = (self.shared.state.lock(), self.shared.desired.lock()) {
            self.shared.generation.fetch_add(1, Ordering::AcqRel);
            *desired = None;
            if matches!(state.phase, RadioPhase::Playing | RadioPhase::Buffering) {
                state.phase = RadioPhase::Paused;
                state.error = None;
            }
            self.shared.wake.notify_one();
        }
    }
    pub fn stop(&self) {
        if let (Ok(mut state), Ok(mut desired)) = (self.shared.state.lock(), self.shared.desired.lock()) {
            self.shared.generation.fetch_add(1, Ordering::AcqRel);
            *desired = None;
            state.phase = RadioPhase::Stopped;
            state.title = None;
            state.error = None;
            state.source = None;
            self.shared.wake.notify_one();
        }
    }
    pub fn set_volume(&self, volume: f32) {
        if volume.is_finite() { self.shared.volume_bits.store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed); }
    }
    pub fn status(&self) -> RadioStatus {
        let mut status = self.shared.state.lock().map(|s| s.clone()).unwrap_or_else(|_| RadioStatus {
            phase: RadioPhase::Error, title: None, error: Some("Плеер недоступен".into()), volume: 0.0, source: None,
        });
        status.volume = self.shared.volume();
        status
    }
}
impl Drop for RadioPlayer {
    fn drop(&mut self) {
        self.stop();
        self.shared.shutdown.store(true, Ordering::Release);
        self.shared.wake.notify_one();
    }
}
fn validate_url(url: &str) -> Result<(), String> {
    let authority = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))
        .and_then(|s| s.split(['/', '?', '#']).next());
    if url.len() > 2048 || url.chars().any(|c| c.is_control() || c.is_whitespace())
        || authority.is_none_or(|a| a.is_empty() || a.contains('@')) {
        return Err("Укажите прямую ссылку HTTP или HTTPS на радиопоток".into());
    }
    Ok(())
}
fn run_attempt(req:&Request,shared:&Arc<Shared>,workers:&mut Vec<thread::JoinHandle<()>>,limit:Duration)->Result<(),String>{
    // A wedged OS resolver/device may not return promptly. Never let it block
    // the supervisor, and never grow the number of retired workers unboundedly.
    workers.retain(|w|!w.is_finished());
    if workers.len()>=MAX_WORKERS{return Err("Аудиоустройство или сетевые операции ещё завершаются".into())}
    if !shared.active(req.generation){return Ok(())}
    let attempt=Arc::new(Attempt::new());let worker_attempt=attempt.clone();let worker_shared=shared.clone();let request=req.clone();
    let(tx,rx)=std::sync::mpsc::sync_channel(1);
    let deadline=Instant::now()+limit;
    let worker=thread::Builder::new().name("whiteboard-radio-stream".into()).spawn(move||{
        let result=play_stream(&request,worker_shared,worker_attempt);let _=tx.send(result);
    }).map_err(|_|"Не удалось открыть аудиоустройство: фоновый поток недоступен".to_string())?;
    workers.push(worker);
    let result=loop{
        if !shared.active(req.generation){break Ok(())}
        if attempt.output_failed.load(Ordering::Acquire){break Err("Потеряно устройство вывода звука".into())}
        if !attempt.rendered.load(Ordering::Acquire)&&Instant::now()>=deadline{
            break Err(if attempt.opening_output.load(Ordering::Acquire)||attempt.queued_pcm.load(Ordering::Acquire){"Истекло время запуска аудиоустройства".into()}else{"Радиопоток не запустился за отведённое время".into()});
        }
        match rx.recv_timeout(Duration::from_millis(20)){
            Ok(r)=>break r,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)=>{},
            Err(_)=>break Err("Не удалось открыть радиопоток".into()),
        }
    };
    attempt.cancel();result
}
fn dispatch(shared: Arc<Shared>,limit:Duration) {
    let mut workers=Vec::new();
    loop {
        let req = {
            let mut desired = match shared.desired.lock() { Ok(v) => v, Err(_) => return };
            while desired.is_none() && !shared.shutdown.load(Ordering::Acquire) {
                desired = match shared.wake.wait(desired) { Ok(v) => v, Err(_) => return };
            }
            if shared.shutdown.load(Ordering::Acquire) { return; }
            desired.take()
        };
        if let Some(req) = req {
            if !shared.active(req.generation) { continue; }
            let mut result = run_attempt(&req, &shared,&mut workers,limit);
            if result.as_ref().err().is_some_and(|e| is_source_failure(e)) && shared.active(req.generation) {
                if let Some(url) = req.fallback {
                    shared.update(req.generation, |state| {
                        state.phase = RadioPhase::Buffering;
                        state.title = None;
                        state.error = None;
                        state.source = Some(RadioSource::Fallback);
                    });
                    if !shared.active(req.generation) { continue; }
                    // Exactly one user-authorized reserve URL per Play. Never loop.
                    result = run_attempt(&Request { generation: req.generation, url, fallback: None }, &shared,&mut workers,limit);
                }
            }
            // A current worker which exits (error or unexpected clean exit) must
            // always return to idle; cancelled generations are ignored.
            let _=result;
            {
                shared.update(req.generation, |state| {
                    state.phase = RadioPhase::Stopped;
                    state.title = None;
                    state.error = None;
                    state.source = None;
                });
            }
        }
    }
}
fn is_source_failure(message: &str) -> bool {
    !(message.contains("аудиоустройств") || message.contains("аудиовыход") || message.contains("устройства вывода") || message.contains("Устройство вывода"))
}
fn cancelled() -> io::Error { io::Error::new(io::ErrorKind::Other, "radio stopped") }

/// ICY length byte and blocks are removed before decoder sees bytes.
/// Each block has exactly length*16 bytes (max 4080). Title text is bounded.
struct IcyReader<R> {
    inner: R, interval: Option<usize>, remaining: usize,
    shared: Arc<Shared>, generation: u64, attempt: Option<Arc<Attempt>>,
}
impl<R: Read> IcyReader<R> {
    fn new(inner: R, interval: Option<usize>, shared: Arc<Shared>, generation: u64) -> Self {
        Self { inner, interval, remaining: interval.unwrap_or(0), shared, generation,attempt:None }
    }
    fn with_attempt(mut self,attempt:Arc<Attempt>)->Self{self.attempt=Some(attempt);self}
    fn active(&self)->bool{self.shared.active(self.generation)&&self.attempt.as_ref().is_none_or(|a|a.active(&self.shared,self.generation))}
    fn exact(&mut self, mut dst: &mut [u8]) -> io::Result<()> {
        while !dst.is_empty() {
            if !self.active() { return Err(cancelled()); }
            let n = self.inner.read(dst)?;
            if n == 0 { return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "truncated ICY metadata")); }
            dst = &mut dst[n..];
        }
        Ok(())
    }
    fn metadata(&mut self) -> io::Result<()> {
        let mut len = [0u8; 1];
        self.exact(&mut len)?;
        if len[0] > 0 {
            let n = len[0] as usize * 16;
            let mut block = [0u8; 4080];
            self.exact(&mut block[..n])?;
            if let Some(title) = stream_title(&block[..n]) {
                let publish=|state:&mut RadioStatus|state.title=if title.is_empty(){None}else{Some(title)};
                if let Some(attempt)=&self.attempt{attempt.update(&self.shared,self.generation,publish)}else{self.shared.update(self.generation,publish)}
            }
        }
        self.remaining = self.interval.unwrap_or(0);
        Ok(())
    }
}
impl<R: Read> Read for IcyReader<R> {
    fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
        if dst.is_empty() { return Ok(0); }
        if !self.active() { return Err(cancelled()); }
        if self.interval.is_some() {
            if self.remaining == 0 { self.metadata()?; }
            let cap = dst.len().min(self.remaining);
            let n = self.inner.read(&mut dst[..cap])?;
            self.remaining -= n;
            Ok(n)
        } else { self.inner.read(dst) }
    }
}
impl<R: Read> Seek for IcyReader<R> {
    fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "live stream cannot seek"))
    }
}
impl<R: Read + Send + Sync> MediaSource for IcyReader<R> {
    fn is_seekable(&self) -> bool { false }
    fn byte_len(&self) -> Option<u64> { None }
}
fn stream_title(block: &[u8]) -> Option<String> {
    let block = block.split(|b| *b == 0).next().unwrap_or(&[]);
    let text = match std::str::from_utf8(block) {
        Ok(s) => s.to_owned(),
        Err(_) => block.iter().map(|b| char::from(*b)).collect(),
    };
    let at = text.find("StreamTitle=")? + "StreamTitle=".len();
    let value = text[at..].trim_start();
    let raw = if let Some(rest) = value.strip_prefix('\'') {
        rest.split_once("';").map(|(v, _)| v).or_else(|| rest.strip_suffix('\''))?
    } else if let Some(rest) = value.strip_prefix('"') {
        rest.split_once("\";").map(|(v, _)| v).or_else(|| rest.strip_suffix('"'))?
    } else { value.split(';').next().unwrap_or("") };
    // Drop invisible bidi/format controls, newlines and control codes. Never
    // interpret metadata as markup or command. Keep up to 256 characters.
    let clean: String = raw.chars()
        .filter(|c| !c.is_control() && !matches!(*c, '\u{061c}'|'\u{200b}'..='\u{200f}'|'\u{202a}'..='\u{202e}'|'\u{2060}'..='\u{206f}'|'\u{feff}'))
        .take(256).collect();
    Some(clean.split_whitespace().collect::<Vec<_>>().join(" "))
}
fn play_stream(req: &Request, shared: Arc<Shared>,attempt:Arc<Attempt>) -> Result<(), String> {
    if !attempt.active(&shared,req.generation){return Ok(())}
    // HTTPS is verified through the normal rustls root store. No insecure
    // certificate switch. Read/connect timeouts bound a stopped/stalled stream.
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(4))
        .timeout_read(Duration::from_secs(3))
        .timeout_write(Duration::from_secs(3))
        .redirects(0).build();
    let response = agent.get(&req.url)
        .set("Icy-MetaData", "1")
        .set("Accept", "audio/mpeg, audio/aac, audio/aacp, audio/*, */*")
        .set("Accept-Encoding", "identity")
        .call().map_err(|e| format!("Не удалось открыть радиопоток: {e}"))?;
    if !attempt.active(&shared,req.generation) { return Ok(()); }
    if response.status()!=200 { return Err(format!("Радиопоток вернул HTTP {}",response.status())); }
    let aac = response.header("content-type").is_some_and(|v|v.to_ascii_lowercase().contains("aac"));
    let interval = match response.header("icy-metaint") {
        Some(s) => Some(s.trim().parse::<usize>().ok().filter(|n| *n > 0 && *n <= 16 * 1024 * 1024)
            .ok_or_else(|| "Некорректные метаданные радиопотока".to_string())?),
        None => None,
    };
    let source = IcyReader::new(response.into_reader(), interval, shared.clone(), req.generation).with_attempt(attempt.clone());
    let mss = MediaSourceStream::new(Box::new(source), MediaSourceStreamOptions::default());
    let mut hint = Hint::new(); hint.with_extension(if aac {"aac"}else{"mp3"});
    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| format!("Не удалось распознать аудиопоток: {e}"))?;
    let mut format = probed.format;
    let track = format.default_track().ok_or("Аудиодорожка не найдена")?;
    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("Не удалось открыть аудиодекодер: {e}"))?;
    if !attempt.active(&shared,req.generation) { return Ok(()); }
    attempt.opening_output.store(true,Ordering::Release);
    let output = AudioOutput::start(shared.clone(), req.generation,attempt.clone())?;
    attempt.opening_output.store(false,Ordering::Release);
    let mut resampler = Resampler::new(output.rate, output.channels);
    let mut skipped = 0usize;
    while attempt.active(&shared,req.generation) {
        if output.failed.load(Ordering::Acquire) { return Err("Устройство вывода звука отключено или недоступно".into()); }
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(e) => return if attempt.active(&shared,req.generation) {
                Err(format!("Радиопоток прерван: {e}"))
            } else { Ok(()) },
        };
        if packet.track_id() != track_id { continue; }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => { skipped = 0; d },
            Err(DecodeError::DecodeError(_)) if skipped < 20 => { skipped += 1; continue; },
            Err(e) => return Err(format!("Ошибка декодирования аудио: {e}")),
        };
        let spec = *decoded.spec();
        let channels = spec.channels.count();
        if !(8000..=192000).contains(&spec.rate) || channels == 0 || channels > 8 || decoded.capacity() > 16384 {
            return Err("Неподдерживаемый формат радиопотока".into());
        }
        let mut sample = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        sample.copy_interleaved_ref(decoded);
        let converted = resampler.convert(sample.samples(), spec.rate, channels);
        if !output.push(&converted, &shared, req.generation,&attempt) {
            if output.failed.load(Ordering::Acquire){return Err("Устройство вывода звука отключено или недоступно".into())}
            break;
        }
    }
    Ok(())
}
struct AudioOutput {
    _stream: Stream, rate: u32, channels: usize, queue: Arc<Mutex<VecDeque<f32>>>,
    capacity: usize, failed: Arc<AtomicBool>,
}
impl AudioOutput {
    fn start(shared: Arc<Shared>, generation: u64, attempt:Arc<Attempt>) -> Result<Self, String> {
        if !attempt.active(&shared,generation){return Err("Аудиоустройство отменено".into())}
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or("Нет устройства вывода звука")?;
        let supported = device.default_output_config().map_err(|e| format!("Не удалось выбрать аудиоустройство: {e}"))?;
        let config = supported.config();
        let channels = config.channels as usize;
        let rate = config.sample_rate.0;
        if channels == 0 || channels > 16 || !(8000..=384000).contains(&rate) { return Err("Неподдерживаемая конфигурация аудиоустройства".into()); }
        let capacity = (rate as usize / 2).max(1024) * channels;
        let queue = Arc::new(Mutex::new(VecDeque::with_capacity(capacity)));
        let failed = Arc::new(AtomicBool::new(false));
        let stream = match supported.sample_format() {
            SampleFormat::F32 => build_output::<f32>(&device, &config, queue.clone(), failed.clone(), shared, generation,attempt.clone()),
            SampleFormat::I16 => build_output::<i16>(&device, &config, queue.clone(), failed.clone(), shared, generation,attempt.clone()),
            SampleFormat::U16 => build_output::<u16>(&device, &config, queue.clone(), failed.clone(), shared, generation,attempt.clone()),
            SampleFormat::I32 => build_output::<i32>(&device, &config, queue.clone(), failed.clone(), shared, generation,attempt.clone()),
            SampleFormat::U32 => build_output::<u32>(&device, &config, queue.clone(), failed.clone(), shared, generation,attempt.clone()),
            SampleFormat::F64 => build_output::<f64>(&device, &config, queue.clone(), failed.clone(), shared, generation,attempt.clone()),
            _ => return Err("Формат аудиоустройства не поддерживается".into()),
        }.map_err(|e| format!("Не удалось открыть аудиовыход: {e}"))?;
        if attempt.cancelled.load(Ordering::Acquire){return Err("Аудиоустройство отменено".into())}
        stream.play().map_err(|e| format!("Не удалось запустить аудиовыход: {e}"))?;
        Ok(Self { _stream: stream, rate, channels, queue, capacity, failed })
    }
    fn push(&self, samples: &[f32], shared: &Shared, generation: u64,attempt:&Attempt) -> bool {
        let mut at = 0;
        while at < samples.len() {
            if !attempt.active(shared,generation) || self.failed.load(Ordering::Acquire) { return false; }
            let n = if let Ok(mut queue) = self.queue.lock() {
                let n = (self.capacity - queue.len()).min(samples.len() - at);
                queue.extend(samples[at..at+n].iter().copied());
                if queue.len()>=self.rate as usize/8*self.channels{attempt.queued_pcm.store(true,Ordering::Release);}n
            } else { return false; };
            at += n;
            if n == 0 { thread::sleep(Duration::from_millis(8)); }
        }
        true
    }
}
/// Smooth each target gain transition over a short time constant. Update
/// once per interleaved audio frame (same gain across all channels), avoiding
/// abrupt amplitude discontinuities without allocating or locking.
struct GainSmoother{current:f64,coefficient:f64}
impl GainSmoother{
 fn new(gain:f32,sample_rate:u32)->Self{Self{current:gain as f64,coefficient:1.-(-1./(sample_rate.max(1) as f64*0.012)).exp()}}
 fn next(&mut self,target:f32)->f32{
   let target=target as f64;self.current+=(target-self.current)*self.coefficient;
   if (self.current-target).abs()<0.00001{self.current=target;}
   self.current as f32
 }
}
fn build_output<T: SizedSample + FromSample<f32>>(
    device: &Device, config: &StreamConfig, queue: Arc<Mutex<VecDeque<f32>>>,
    failed: Arc<AtomicBool>, shared: Arc<Shared>, generation: u64,attempt:Arc<Attempt>,
) -> Result<Stream, cpal::BuildStreamError> {
    let preroll = (config.sample_rate.0 as usize / 8) * config.channels as usize;
    let mut primed = false;
    let callback_shared = shared.clone();let callback_attempt=attempt.clone();
    let channels=config.channels.max(1) as usize;
    let mut gain=GainSmoother::new(shared.volume(),config.sample_rate.0);
    device.build_output_stream(config, move |out: &mut [T], _| {
        let silence = T::from_sample(0.0);
        if !callback_attempt.active(&callback_shared,generation) { out.fill(silence); return; }
        let volume = callback_shared.volume();
        if let Ok(mut q) = queue.try_lock() {
            if !primed && q.len() >= preroll { primed = true; }
            if primed && !out.is_empty() && q.len() >= out.len() {
                for frame in out.chunks_mut(channels) { let smoothed=gain.next(volume);for dst in frame { *dst = T::from_sample((q.pop_front().unwrap_or(0.0) * smoothed).clamp(-1.0, 1.0)); }}
                callback_attempt.rendered.store(true,Ordering::Release);
                callback_shared.update_audio_phase(generation,&callback_attempt, RadioPhase::Playing);
            } else {
                out.fill(silence);
                primed = false;
                callback_shared.update_audio_phase(generation,&callback_attempt, RadioPhase::Buffering);
            }
        } else { out.fill(silence); }
    }, move |_| {
        failed.store(true, Ordering::Release);
        attempt.output_failed.store(true,Ordering::Release);
    }, None)
}
/// Streaming linear resampler with continuity across MP3 frames. Source mono
/// duplicates to stereo; stereo preserved; additional output channels silent.
struct Resampler {
    target_rate: u32, target_channels: usize, input_rate: u32,
    prev: Option<[f32; 2]>, next: f64,
}
impl Resampler {
    fn new(target_rate: u32, target_channels: usize) -> Self {
        Self { target_rate, target_channels, input_rate: 0, prev: None, next: 0.0 }
    }
    fn convert(&mut self, samples: &[f32], rate: u32, channels: usize) -> Vec<f32> {
        if rate != self.input_rate { self.input_rate = rate; self.prev = None; self.next = 0.0; }
        let step = rate as f64 / self.target_rate as f64;
        let max_frames = (samples.len() / channels + 1).saturating_mul(self.target_rate as usize / rate as usize + 2);
        let mut out = Vec::<f32>::with_capacity(max_frames.saturating_mul(self.target_channels));
        let emit = |out: &mut Vec<f32>, stereo: [f32; 2]| {
            if self.target_channels == 1 { out.push(((stereo[0] + stereo[1]) * 0.5).clamp(-1.0, 1.0)); }
            else {
                out.extend(stereo.into_iter().map(|x| if x.is_finite() { x.clamp(-1.0, 1.0) } else { 0.0 }));
                out.extend(std::iter::repeat(0.0).take(self.target_channels - 2));
            }
        };
        for frame in samples.chunks_exact(channels) {
            let current = [if frame[0].is_finite() { frame[0] } else { 0.0 },
                           if channels > 1 && frame[1].is_finite() { frame[1] } else if channels > 1 { 0.0 } else { frame[0] }];
            let Some(prev) = self.prev else { self.prev = Some(current); emit(&mut out, current); self.next = step; continue; };
            while self.next <= 1.0 {
                let t = self.next as f32;
                emit(&mut out, [prev[0] + (current[0]-prev[0])*t, prev[1] + (current[1]-prev[1])*t]);
                self.next += step;
            }
            self.next -= 1.0;
            self.prev = Some(current);
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn title_utf8_latin1_and_control_sanitization() {
        assert_eq!(stream_title("StreamTitle='Исполнитель — Название';StreamUrl='x';".as_bytes()).as_deref(), Some("Исполнитель — Название"));
        assert_eq!(stream_title(b"StreamTitle='Caf\xe9';\0\0").as_deref(), Some("Café"));
        assert_eq!(stream_title("StreamTitle='A\u{202e}B\n C';".as_bytes()).as_deref(), Some("AB C"));
        assert_eq!(stream_title(b"StreamUrl='x';"), None);
    }
    #[test]
    fn icy_reader_strips_metadata_even_when_reads_span_blocks() {
        let player = RadioPlayer::new(); let shared = player.shared.clone();
        let mut bytes = Vec::new(); bytes.extend(b"abcd");
        let meta = b"StreamTitle='Tone';";
        let n = meta.len().div_ceil(16); bytes.push(n as u8); bytes.extend(meta);
        bytes.extend(std::iter::repeat(0u8).take(n*16-meta.len()));
        bytes.extend(b"efgh"); bytes.push(0); bytes.extend(b"ijkl");
        // Final partial ICY interval ends at EOF (no metadata to read).
        let mut reader = IcyReader::new(io::Cursor::new(bytes), Some(4), shared, 0);
        let mut output = [0u8;12]; reader.read_exact(&mut output).unwrap();
        assert_eq!(&output, b"abcdefghijkl");
        assert_eq!(player.status().title.as_deref(), Some("Tone"));
        player.stop(); assert_eq!(reader.read(&mut [0u8;1]).unwrap_err().kind(), io::ErrorKind::Other);
    }
    #[test]
    fn no_autoplay_and_bounded_volume() {
        let player = RadioPlayer::new();
        assert_eq!(player.status().phase, RadioPhase::Stopped);
        assert_eq!(player.status().volume,0.01);
        player.set_volume(5.); assert_eq!(player.status().volume, 1.);
        player.set_volume(f32::NAN); assert_eq!(player.status().volume, 1.);
        assert!(player.play("file:///tmp/tone.mp3",None).is_err());
        assert!(player.play("https://name:password@example.invalid",None).is_err());
        assert_eq!(player.status().phase, RadioPhase::Stopped);
    }
    #[test]
    fn pause_cancels_generation_without_queueing_reconnect() {
        let player = RadioPlayer::new();
        player.set_volume(0.42);
        {
            let mut state = player.shared.state.lock().unwrap();
            state.phase = RadioPhase::Playing;
            state.title = Some("Tone".into());
            state.source = Some(RadioSource::Primary);
        }
        let g = player.shared.generation.load(Ordering::Acquire);
        player.pause();
        assert!(!player.shared.active(g));
        assert_eq!(player.status().phase, RadioPhase::Paused);
        assert_eq!(player.status().volume,0.42);
        assert_eq!(player.status().title.as_deref(), Some("Tone"));
        assert!(player.shared.desired.lock().unwrap().is_none());
        player.stop();
        assert_eq!(player.status().phase, RadioPhase::Stopped);
        assert_eq!(player.status().title, None);
        assert_eq!(player.status().volume,0.42);
        assert_eq!(RadioPlayer::new().status().volume,0.01);
    }
    fn decode_synthetic_stream(source:&[u8], extension:&str) {
        let player=RadioPlayer::new();
        let meta=b"StreamTitle='Generated test tone';";
        let n=meta.len().div_ceil(16);
        let interval=100;
        let mut body=Vec::new();
        for chunk in source.chunks(interval){
            body.extend(chunk);
            if chunk.len()==interval {body.push(n as u8);body.extend(meta);body.extend(std::iter::repeat(0).take(n*16-meta.len()));}
        }
        let reader=IcyReader::new(io::Cursor::new(body),Some(interval),player.shared.clone(),0);
        let mss=MediaSourceStream::new(Box::new(reader),MediaSourceStreamOptions::default());
        let mut hint=Hint::new();hint.with_extension(extension);
        let mut format=symphonia::default::get_probe().format(&hint,mss,&FormatOptions::default(),&MetadataOptions::default()).unwrap().format;
        let track=format.default_track().unwrap();let id=track.id;
        let mut decoder=symphonia::default::get_codecs().make(&track.codec_params,&DecoderOptions::default()).unwrap();
        let(mut samples,mut peak)=(0usize,0f32);
        while let Ok(packet)=format.next_packet(){
            if packet.track_id()!=id{continue}
            let decoded=decoder.decode(&packet).unwrap();let spec=*decoded.spec();
            let mut buf=SampleBuffer::<f32>::new(decoded.capacity() as u64,spec);buf.copy_interleaved_ref(decoded);
            samples+=buf.samples().len();
            for v in buf.samples(){peak=peak.max(v.abs());}
        }
        assert!(samples>=6000&&peak>0.03&&peak<0.5);assert_eq!(player.status().title.as_deref(),Some("Generated test tone"));
    }
    #[test]
    fn real_mp3_and_adts_aac_decode_nonseekable_icy_synthetic_tones() {
        decode_synthetic_stream(include_bytes!("../tests/fixtures/radio-test-tone.mp3"),"mp3");
        decode_synthetic_stream(include_bytes!("../tests/fixtures/radio-test-tone.aac"),"aac");
    }
    #[test]
    fn failed_primary_falls_back_once_only_after_play() {
        use std::net::TcpListener;
        use std::io::Write;
        use std::time::Instant;
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let addr=listener.local_addr().unwrap();listener.set_nonblocking(true).unwrap();
        let hits=Arc::new(AtomicU32::new(0));let count=hits.clone();
        let done=Arc::new(AtomicBool::new(false));let worker_done=done.clone();
        let server=thread::spawn(move ||{
            let start=Instant::now();
            while !worker_done.load(Ordering::Acquire)&&start.elapsed()<Duration::from_secs(5){
                match listener.accept(){
                    Ok((mut stream,_))=>{
                        stream.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
                        let mut req=[0u8;1024];let _=stream.read(&mut req);
                        count.fetch_add(1,Ordering::AcqRel);
                        let _=stream.write_all(b"HTTP/1.1 503 Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    }
                    Err(e)if e.kind()==io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(5)),
                    Err(_)=>break,
                }
            }
        });
        let player=RadioPlayer::new();
        thread::sleep(Duration::from_millis(40));assert_eq!(hits.load(Ordering::Acquire),0);
        player.play(&format!("http://{addr}/primary"),Some(&format!("http://{addr}/reserve"))).unwrap();
        let start=Instant::now();
        while player.status().phase!=RadioPhase::Stopped&&start.elapsed()<Duration::from_secs(4){thread::sleep(Duration::from_millis(10));}
        assert_eq!(player.status().phase,RadioPhase::Stopped);assert_eq!(player.status().source,None);assert_eq!(player.status().error,None);
        thread::sleep(Duration::from_millis(50));assert_eq!(hits.load(Ordering::Acquire),2);
        player.stop();done.store(true,Ordering::Release);server.join().unwrap();
    }
    #[test]
    fn pause_during_request_does_not_fallback_and_explicit_play_reconnects() {
        use std::net::TcpListener;
        use std::io::Write;
        use std::time::Instant;
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();let addr=listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let hits=Arc::new(AtomicU32::new(0));let count=hits.clone();
        let done=Arc::new(AtomicBool::new(false));let worker_done=done.clone();
        let server=thread::spawn(move||{
            let start=Instant::now();
            while !worker_done.load(Ordering::Acquire)&&start.elapsed()<Duration::from_secs(6){
                match listener.accept(){
                    Ok((mut stream,_))=>{
                        stream.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
                        let mut req=[0u8;1024];let _=stream.read(&mut req);
                        count.fetch_add(1,Ordering::AcqRel);
                        thread::sleep(Duration::from_millis(350));
                        let _=stream.write_all(b"HTTP/1.1 503 Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    }
                    Err(e)if e.kind()==io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(5)),
                    Err(_)=>break,
                }
            }
        });
        let player=RadioPlayer::new();let primary=format!("http://{addr}/primary");let reserve=format!("http://{addr}/reserve");
        player.play(&primary,Some(&reserve)).unwrap();
        let await_hits=|n|{let start=Instant::now();while hits.load(Ordering::Acquire)<n&&start.elapsed()<Duration::from_secs(3){thread::sleep(Duration::from_millis(5));}assert_eq!(hits.load(Ordering::Acquire),n);};
        await_hits(1);player.pause();assert_eq!(player.status().phase,RadioPhase::Paused);
        thread::sleep(Duration::from_millis(600));assert_eq!(hits.load(Ordering::Acquire),1);assert_eq!(player.status().phase,RadioPhase::Paused);
        player.play(&primary,Some(&reserve)).unwrap();await_hits(2);
        player.stop();thread::sleep(Duration::from_millis(600));assert_eq!(hits.load(Ordering::Acquire),2);assert_eq!(player.status().phase,RadioPhase::Stopped);
        done.store(true,Ordering::Release);server.join().unwrap();
    }
    #[test]
    fn stalled_headers_and_invalid_trickle_are_bounded_and_try_reserve_once() {
        use std::{net::TcpListener,io::Write};
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();let addr=listener.local_addr().unwrap();listener.set_nonblocking(true).unwrap();
        let hits=Arc::new(AtomicU32::new(0));let count=hits.clone();let stop=Arc::new(AtomicBool::new(false));let stop_server=stop.clone();
        let server=thread::spawn(move||{
            let mut threads=vec![];
            while !stop_server.load(Ordering::Acquire){match listener.accept(){
                Ok((mut stream,_))=>{let n=count.fetch_add(1,Ordering::AcqRel);let stopped=stop_server.clone();threads.push(thread::spawn(move||{
                    stream.set_read_timeout(Some(Duration::from_millis(500))).unwrap();stream.set_write_timeout(Some(Duration::from_millis(500))).unwrap();
                    let mut request=[0;1024];let _=stream.read(&mut request);
                    let header=if n==0{&b"HTTP/1.1 200 OK\r\nX-Incomplete: "[..]}else{&b"HTTP/1.1 200 OK\r\nContent-Type: audio/mpeg\r\nConnection: close\r\n\r\n"[..]};
                    if stream.write_all(header).is_err(){return}
                    while !stopped.load(Ordering::Acquire){if stream.write_all(b"x").is_err(){break}thread::sleep(Duration::from_millis(28));}
                }));},
                Err(e)if e.kind()==io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(5)),Err(_)=>break,
            }}
            for t in threads{let _=t.join();}
        });
        let player=RadioPlayer::with_startup_limit(Duration::from_millis(220));let start=Instant::now();
        player.play(&format!("http://{addr}/primary"),Some(&format!("http://{addr}/reserve"))).unwrap();
        while player.status().phase!=RadioPhase::Stopped&&start.elapsed()<Duration::from_secs(3){thread::sleep(Duration::from_millis(8));}
        assert_eq!(player.status().phase,RadioPhase::Stopped);assert_eq!(player.status().error,None);assert_eq!(player.status().title,None);
        assert!(start.elapsed()<Duration::from_secs(2));assert_eq!(hits.load(Ordering::Acquire),2);thread::sleep(Duration::from_millis(100));assert_eq!(hits.load(Ordering::Acquire),2);
        stop.store(true,Ordering::Release);server.join().unwrap();
    }
    #[test]
    fn retired_attempt_cannot_publish_metadata_or_audio_phase(){
        let p=RadioPlayer::new();let a=Attempt::new();let g=p.shared.generation.load(Ordering::Acquire);p.shared.update(g,|s|s.phase=RadioPhase::Buffering);a.cancel();
        a.update(&p.shared,g,|s|s.title=Some("late".into()));p.shared.update_audio_phase(g,&a,RadioPhase::Playing);
        assert_eq!(p.status().phase,RadioPhase::Buffering);assert_eq!(p.status().title,None);
        let mut reader=IcyReader::new(io::Cursor::new(b"x"),None,p.shared.clone(),g).with_attempt(Arc::new(a));assert!(reader.read(&mut[0]).is_err());
    }
    #[test]
    fn resampler_synthetic_nonmusical_tone_is_continuous() {
        let mono: Vec<f32> = (0..441).map(|n| (n as f32*440.0*std::f32::consts::TAU/44100.0).sin()*0.3).collect();
        let mut a = Resampler::new(48000, 2);
        let whole = a.convert(&mono, 44100, 1);
        let mut b = Resampler::new(48000, 2);
        let mut split = b.convert(&mono[..200], 44100, 1);
        split.extend(b.convert(&mono[200..], 44100, 1));
        assert_eq!(whole, split);
        assert!((whole.len() as isize - 960).abs() <= 4);
        assert!(whole.chunks_exact(2).all(|f| f[0] == f[1] && f[0].abs() <= 0.31));
    }
}

#[cfg(test)]
#[test]fn volume_gain_slew_is_monotonic_and_reaches_exact_target(){
 let mut gain=GainSmoother::new(0.25,48000);let first=gain.next(0.9);assert!(first>0.25&&first<0.26);
 let mut prev=first;for _ in 0..9600{let v=gain.next(0.9);assert!(v>=prev&&v<=0.9);prev=v;}
 assert_eq!(prev,0.9);
 let first=gain.next(0.);assert!(first<0.9&&first>0.89);
 let mut prev=first;for _ in 0..9600{let v=gain.next(0.);assert!(v<=prev&&v>=0.);prev=v;}
 assert_eq!(prev,0.);
}
