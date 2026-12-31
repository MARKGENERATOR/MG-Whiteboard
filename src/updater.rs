//! Manual official release checker + portable update. No network or
//! replacement occurs without an explicit user action.
use serde::Deserialize;
use std::{cmp::Ordering,fs::{self,File,OpenOptions},io::{Read,Write},path::{Path,PathBuf},time::Duration,sync::{Arc,atomic::{AtomicBool,Ordering as AtomicOrdering}}};
const MANIFEST:&str="https://raw.githubusercontent.com/MARKGENERATOR/MG-Whiteboard/main/update.json";
const RELEASE:&str="https://github.com/MARKGENERATOR/MG-Whiteboard/releases/download/";
const EXE:&str="MG-Whiteboard.exe";
const MAX_META:usize=64*1024;const MAX_ZIP:usize=128*1024*1024;const MAX_EXE:usize=128*1024*1024;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct ReleaseVersion{pub major:u16,pub month:u16,pub year:u16,pub revision:u16}
impl ReleaseVersion{
 pub fn parse(s:&str)->Result<Self,String>{
  let (date,rev)=s.strip_prefix('v').and_then(|s|s.split_once("-r")).ok_or("Некорректный тег версии")?;
  let parts:Vec<_>=date.split('.').collect();
  if parts.len()!=3||parts[1].len()!=2||parts[2].len()!=2||parts[0].is_empty()||rev.is_empty()||parts.iter().any(|x|!x.bytes().all(|b|b.is_ascii_digit()))||!rev.bytes().all(|b|b.is_ascii_digit()){return Err("Некорректный тег версии".into())}
  let parse=|p:&str|p.parse::<u16>().map_err(|_|"Некорректный номер версии".to_string());
  let v=Self{major:parse(parts[0])?,month:parse(parts[1])?,year:parse(parts[2])?,revision:parse(rev)?};
  if !(1..=12).contains(&v.month)||v.major==0||v.revision==0||v.tag()!=s{return Err("Некорректный тег версии".into())}Ok(v)
 }
 pub fn tag(self)->String{format!("v{}.{:02}.{:02}-r{}",self.major,self.month,self.year,self.revision)}
 fn fixed(self)->[u16;4]{[self.major,self.month,self.year,self.revision]}
}
impl Ord for ReleaseVersion{fn cmp(&self,o:&Self)->Ordering{(self.year,self.month,self.major,self.revision).cmp(&(o.year,o.month,o.major,o.revision))}}
impl PartialOrd for ReleaseVersion{fn partial_cmp(&self,o:&Self)->Option<Ordering>{Some(self.cmp(o))}}
#[derive(Clone,Debug)]
pub struct UpdateRelease{pub version:ReleaseVersion,pub tag:String,pub size:u64,pub asset_name:String,pub release_url:String,digest:[u8;32],download_url:String}
/// A missing official manifest is distinct from successful current-version
/// metadata and from permissions, rate limits, or transport failures.
#[derive(Clone,Debug)]
pub enum CheckOutcome{Available(UpdateRelease),Current,NotFound}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UpdateManifest{schema:u32,tag:String,size:u64,sha256:String,url:String}
fn parse_digest(s:&str)->Result<[u8;32],String>{
 let r=s.strip_prefix("sha256:").ok_or("Нет SHA-256 официального файла")?;
 if r.len()!=64||!r.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Некорректный SHA-256 официального файла".into())}
 let mut d=[0;32];for(i,b)in d.iter_mut().enumerate(){*b=u8::from_str_radix(&r[2*i..2*i+2],16).map_err(|_|"Некорректный SHA-256")?}Ok(d)
}
fn hex(d:&[u8])->String{d.iter().map(|x|format!("{x:02x}")).collect()}
fn digest(b:&[u8])->[u8;32]{ring::digest::digest(&ring::digest::SHA256,b).as_ref().try_into().unwrap()}
fn release_from_manifest(bytes:&[u8],current:ReleaseVersion)->Result<CheckOutcome,String>{
 if bytes.len()>MAX_META{return Err("Файл update.json слишком большой".into())}
 let r:UpdateManifest=serde_json::from_slice(bytes).map_err(|_|"Некорректный формат официального update.json")?;
 if r.schema!=1{return Err("Неподдерживаемая версия формата update.json".into())}
 let version=ReleaseVersion::parse(&r.tag)?;
 let name=format!("MG-Whiteboard-{}-win-x64.zip",r.tag);
 let url=format!("{RELEASE}{}/{name}",r.tag);
 let release_url=format!("https://github.com/MARKGENERATOR/MG-Whiteboard/releases/tag/{}",r.tag);
 if r.url!=url||r.size==0||r.size>MAX_ZIP as u64{return Err("Некорректный архив официального update.json".into())}
 // The static schema deliberately uses one canonical lowercase hex form.
 // The same exact SHA-256 is checked against the ZIP before extraction.
 if r.sha256.len()!=64||!r.sha256.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return Err("Некорректный SHA-256 в update.json".into())}
 let digest=parse_digest(&format!("sha256:{}",r.sha256))?;
 // Validate every field before deciding that the version is current.
 if version<current{return Err("В update.json указана более старая версия. Понижение версии запрещено.".into())}
 if version==current{return Ok(CheckOutcome::Current)}
 Ok(CheckOutcome::Available(UpdateRelease{version,tag:r.tag,size:r.size,asset_name:name,release_url,digest,download_url:url}))
}
#[derive(Clone)]
struct CachedManifest{etag:String,body:Vec<u8>}
static MANIFEST_CACHE:std::sync::Mutex<Option<CachedManifest>>=std::sync::Mutex::new(None);
fn valid_etag(s:&str)->bool{
 let tag=s.strip_prefix("W/").unwrap_or(s);let Some(inner)=tag.strip_prefix('"').and_then(|s|s.strip_suffix('"'))else{return false};
 s.len()<=256&&!inner.is_empty()&&inner.bytes().all(|b|(0x21..=0x7e).contains(&b)&&b!=b'"')
}
fn cached_manifest_result(cache:Option<&CachedManifest>,etag:Option<&str>,current:ReleaseVersion)->Result<CheckOutcome,String>{
 let c=cache.filter(|c|valid_etag(&c.etag)).ok_or("GitHub вернул HTTP 304 без проверенного локального манифеста")?;
 if etag.is_some_and(|s|s!=c.etag||!valid_etag(s)){return Err("ETag официального update.json изменился при HTTP 304".into())}
 // Revalidate all cached fields relative to the currently running
 // version. No persistent file/cache and no fallback on network failure.
 release_from_manifest(&c.body,current)
}
fn agent()->ureq::Agent{ureq::AgentBuilder::new().redirects(0).timeout_connect(Duration::from_secs(8)).timeout_read(Duration::from_secs(12)).timeout_write(Duration::from_secs(8)).timeout(Duration::from_secs(90)).user_agent("MG-Whiteboard-updater").build()}
fn bounded_read(mut r:impl Read,limit:usize)->Result<Vec<u8>,String>{
 let mut b=Vec::new();r.by_ref().take(limit as u64+1).read_to_end(&mut b).map_err(|_|"Ошибка чтения ответа")?;
 if b.len()>limit{return Err("Ответ превышает допустимый размер".into())}Ok(b)
}
fn classify_check_status(status:u16)->Result<Option<CheckOutcome>,String>{
 match status{
  200=>Ok(None),404=>Ok(Some(CheckOutcome::NotFound)),
  403=>Err("GitHub отклонил запрос (HTTP 403). Причина не подтверждена.".into()),
  _=>Err(format!("GitHub недоступен (HTTP {status})"))
 }
}
/// GitHub distinguishes primary quota exhaustion and secondary rate
/// limits from other forbidden responses. Do not guess from 403 alone.
/// Numeric retry headers are bounded and never trigger automatic retries.
fn rate_limit_delay(status:u16,remaining:Option<&str>,reset:Option<&str>,retry_after:Option<&str>,message:&str,now_epoch:u64)->Option<u64>{
 if status!=403&&status!=429{return None}
 let quota=remaining.and_then(|s|s.trim().parse::<u64>().ok())==Some(0);
 let retry=retry_after.and_then(|s|s.trim().parse::<u64>().ok());
 let m=message.to_ascii_lowercase();
 let explicit=m.contains("api rate limit exceeded")||m.contains("secondary rate limit")||m.contains("rate limit exceeded");
 if status!=429&&!quota&&retry.is_none()&&!explicit{return None}
 let reset_delay=if quota{reset.and_then(|s|s.trim().parse::<u64>().ok()).and_then(|v|v.checked_sub(now_epoch)).filter(|v|*v>0)}else{None};
 // Respect the longer of applicable Retry-After and primary quota reset,
 // with a one-hour cap to avoid lockout from a bad local clock/header.
 Some(match(retry,reset_delay){(Some(a),Some(b))=>a.max(b),(Some(a),None)=>a,(None,Some(b))=>b,(None,None)=>60}.clamp(1,3600))
}
#[derive(Clone,Copy)]
struct CheckPause{status:u16,until:std::time::Instant}
static CHECK_PAUSE:std::sync::Mutex<Option<CheckPause>>=std::sync::Mutex::new(None);
static CHECK_BUSY:AtomicBool=AtomicBool::new(false);
struct CheckGuard;
impl Drop for CheckGuard{fn drop(&mut self){CHECK_BUSY.store(false,AtomicOrdering::Release);}}
fn rate_message(status:u16,seconds:u64)->String{
 let seconds=seconds.max(1);
 let wait=if seconds>=60{format!("{} мин {} с",seconds/60,seconds%60)}else{format!("{seconds} с")};
 format!("GitHub ограничил частоту запросов (HTTP {status}). Повторите через {wait}.")
}
fn check_gate()->Result<CheckGuard,String>{
 // Acquire the in-flight guard first so a worker cannot set a pause
 // just between another worker reading pause and starting a request.
 if CHECK_BUSY.compare_exchange(false,true,AtomicOrdering::AcqRel,AtomicOrdering::Acquire).is_err(){return Err("Предыдущая проверка GitHub ещё завершается. Повторите позже.".into())}
 let guard=CheckGuard;
 let mut pause=CHECK_PAUSE.lock().map_err(|_|"Не удалось проверить ограничение запросов")?;
 if let Some(p)=*pause{
  let left=p.until.saturating_duration_since(std::time::Instant::now());
  if !left.is_zero(){return Err(rate_message(p.status,left.as_secs().saturating_add(1)))}
  *pause=None;
 }
 drop(pause);Ok(guard)
}
fn classify_check_response(response:ureq::Response)->Result<CheckOutcome,String>{
 let status=response.status();
 if status==403||status==429{
  let remaining=response.header("X-RateLimit-Remaining").map(str::to_owned);
  let reset=response.header("X-RateLimit-Reset").map(str::to_owned);
  let retry=response.header("Retry-After").map(str::to_owned);
  // Only inspect a short JSON error message. Never display arbitrary
  // proxy/remote content, nor follow instructions from an error body.
  let body=bounded_read(response.into_reader(),16*1024).ok();
  let message=body.as_deref().and_then(|b|serde_json::from_slice::<serde_json::Value>(b).ok()).and_then(|v|v.get("message").and_then(|m|m.as_str()).map(str::to_owned)).unwrap_or_default();
  let epoch=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().map(|d|d.as_secs()).unwrap_or(0);
  if let Some(wait)=rate_limit_delay(status,remaining.as_deref(),reset.as_deref(),retry.as_deref(),&message,epoch){
   if let Ok(mut pause)=CHECK_PAUSE.lock(){*pause=Some(CheckPause{status,until:std::time::Instant::now()+Duration::from_secs(wait)});}
   return Err(rate_message(status,wait));
  }
 }
 classify_check_status(status)?.ok_or_else(||"Неожиданный ответ GitHub".into())
}
pub fn check_latest(current_tag:&str)->Result<CheckOutcome,String>{
 let current=ReleaseVersion::parse(current_tag)?;
 let _guard=check_gate()?;
 let cached=MANIFEST_CACHE.lock().map_err(|_|"Не удалось прочитать локальный кэш проверки")?.clone();
 let mut req=agent().get(MANIFEST).set("Accept","application/json").set("Cache-Control","no-cache");
 if let Some(c)=cached.as_ref().filter(|c|valid_etag(&c.etag)){req=req.set("If-None-Match",&c.etag);}
 // Exactly one manual HTTPS request to the canonical raw file. No API
 // fallback, redirect, token, query-string bypass or automatic retry.
 let r=match req.call(){
  Ok(response)=>response,
  Err(ureq::Error::Status(_,response))=>response,
  Err(_)=>return Err("Не удалось подключиться к GitHub по HTTPS".into())
 };
 let status=r.status();
 match status{
  200=>{
   let etag=r.header("ETag").filter(|s|valid_etag(s)).map(str::to_owned);
   let bytes=bounded_read(r.into_reader(),MAX_META);
   let mut cache=MANIFEST_CACHE.lock().map_err(|_|"Не удалось обновить локальный кэш проверки")?;
   *cache=None;
   let bytes=bytes?;let outcome=release_from_manifest(&bytes,current)?;
   if let Some(etag)=etag{*cache=Some(CachedManifest{etag,body:bytes});}
   Ok(outcome)
  }
  304=>{let outcome=cached_manifest_result(cached.as_ref(),r.header("ETag"),current);if outcome.is_err(){if let Ok(mut cache)=MANIFEST_CACHE.lock(){*cache=None;}}outcome},
  404=>{if let Ok(mut cache)=MANIFEST_CACHE.lock(){*cache=None;}Ok(CheckOutcome::NotFound)}
  _=>classify_check_response(r)
 }
}
fn allowed_asset_url(s:&str,initial:&str)->bool{
 let Ok(u)=url::Url::parse(s)else{return false};
 u.scheme()=="https"&&u.username().is_empty()&&u.password().is_none()&&u.fragment().is_none()&&u.port().is_none()&&(s==initial||matches!(u.host_str(),Some("release-assets.githubusercontent.com"|"objects.githubusercontent.com")))
}
fn verify_archive(b:&[u8],r:&UpdateRelease)->Result<(),String>{
 if b.len() as u64!=r.size{return Err("Размер архива не совпадает с данными GitHub".into())}
 if digest(b)!=r.digest{return Err("SHA-256 архива не совпадает; обновление остановлено".into())}Ok(())
}
fn download(r:&UpdateRelease)->Result<Vec<u8>,String>{
 let mut next=r.download_url.clone();let a=agent();
 for _ in 0..=4{
  if !allowed_asset_url(&next,&r.download_url){return Err("Недопустимое перенаправление загрузки GitHub".into())}
  let response=a.get(&next).set("Accept","application/octet-stream").call().map_err(|e|match e{ureq::Error::Status(s,_)=>format!("Загрузка недоступна (HTTP {s})"),_=>"Ошибка HTTPS при загрузке".into()})?;
  match response.status(){
   200=>{if let Some(l)=response.header("Content-Length"){if l.parse::<u64>().ok()!=Some(r.size){return Err("Размер архива не совпадает с данными GitHub".into())}}
    let b=bounded_read(response.into_reader(),r.size as usize)?;verify_archive(&b,r)?;return Ok(b)}
   301|302|303|307|308=>next=response.header("Location").ok_or("GitHub не указал адрес загрузки")?.to_owned(),
   _=>return Err("Неожиданный ответ при загрузке GitHub".into())
  }
 }Err("Слишком много перенаправлений загрузки GitHub".into())
}
fn valid_zip_name(n:&str)->bool{
 !n.is_empty()&&n.len()<=512&&!n.starts_with('/')&&!n.contains(['\\',':','\0'])&&n.trim_end_matches('/').split('/').all(|s|!s.is_empty()&&s!="."&&s!=".."&&!s.ends_with(['.',' '])&&!s.chars().any(char::is_control))
}
fn extract_exe(bytes:&[u8],r:&UpdateRelease)->Result<Vec<u8>,String>{
 verify_archive(bytes,r)?;
 let mut z=zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_|"Повреждённый ZIP-архив")?;
 if z.len()==0||z.len()>4096{return Err("Слишком много файлов в ZIP".into())}
 let(mut total,mut exe_index)=(0_u64,None);let mut names=std::collections::HashSet::new();
 for i in 0..z.len(){
  let e=z.by_index(i).map_err(|_|"Повреждённая запись ZIP")?;let n=e.name();
  if !valid_zip_name(n)||!names.insert(n.trim_end_matches('/').to_ascii_lowercase())||e.enclosed_name().is_none(){return Err("Небезопасный путь или дубликат в ZIP".into())}
  if let Some(mode)=e.unix_mode(){let k=mode&0o170000;if k!=0&&k!=0o100000&&k!=0o040000{return Err("Небезопасная ссылка или специальный файл в ZIP".into())}}
  total=total.checked_add(e.size()).ok_or("Слишком большой ZIP")?;if total>256*1024*1024{return Err("Слишком большой распакованный ZIP".into())}
  if n.eq_ignore_ascii_case(EXE){if n!=EXE||e.is_dir()||exe_index.is_some()||e.size()==0||e.size()>MAX_EXE as u64{return Err("Некорректный EXE в ZIP".into())}exe_index=Some(i)}
  else if n.to_ascii_lowercase().ends_with(".exe"){return Err("Неожиданный EXE в ZIP".into())}
 }
 let e=z.by_index(exe_index.ok_or("Архив не содержит MG-Whiteboard.exe")?).map_err(|_|"Не удалось открыть EXE")?;
 let size=e.size() as usize;let exe=bounded_read(e,size.min(MAX_EXE))?;
 if exe.len()!=size{return Err("Размер EXE не совпадает с ZIP".into())}validate_pe(&exe,r.version)?;Ok(exe)
}
fn u16at(b:&[u8],p:usize)->Option<u16>{Some(u16::from_le_bytes(b.get(p..p.checked_add(2)?)?.try_into().ok()?))}
fn u32at(b:&[u8],p:usize)->Option<u32>{Some(u32::from_le_bytes(b.get(p..p.checked_add(4)?)?.try_into().ok()?))}
fn slice_at(b:&[u8],p:usize,n:usize)->Option<&[u8]>{b.get(p..p.checked_add(n)?)}
struct Pe<'a>{data:&'a[u8],sections:usize,n:usize,resource_rva:u32,resource_size:u32}
impl<'a> Pe<'a>{
 fn parse(data:&'a[u8])->Option<Self>{
  if !data.starts_with(b"MZ"){return None}let p=u32at(data,0x3c)? as usize;
  if slice_at(data,p,4)?!=b"PE\0\0"||u16at(data,p+4)?!=0x8664{return None}
  let n=u16at(data,p+6)? as usize;let opt_len=u16at(data,p+20)? as usize;let flags=u16at(data,p+22)?;
  if n==0||n>96||opt_len<136||flags&2==0||flags&0x2000!=0{return None}
  let opt=p+24;let sections=opt.checked_add(opt_len)?;
  if u16at(data,opt)?!=0x20b||u32at(data,opt+108)?<3{return None}
  slice_at(data,sections,n.checked_mul(40)?)?;
  let resource_rva=u32at(data,opt+128)?;let resource_size=u32at(data,opt+132)?;
  if resource_rva==0||resource_size<24||resource_size>16*1024*1024{return None}
  Some(Self{data,sections,n,resource_rva,resource_size})
 }
 fn rva(&self,rva:u32,len:u32)->Option<&'a[u8]>{
  for i in 0..self.n{
   let p=self.sections+i*40;let va=u32at(self.data,p+12)?;let size=u32at(self.data,p+16)?;let offset=u32at(self.data,p+20)?;
   let Some(delta)=rva.checked_sub(va)else{continue};if delta>size||len>size-delta{continue}
   return slice_at(self.data,offset.checked_add(delta)? as usize,len as usize)
  }None
 }
}
fn resource_entries(r:&[u8],at:usize)->Option<Vec<(u32,u32)>>{
 let n=u16at(r,at.checked_add(12)?)? as usize+u16at(r,at.checked_add(14)?)? as usize;
 if n==0||n>256{return None}let start=at.checked_add(16)?;slice_at(r,start,n.checked_mul(8)?)?;
 (0..n).map(|i|Some((u32at(r,start+i*8)?,u32at(r,start+i*8+4)?))).collect()
}
fn fixed_version_resource(data:&[u8])->Option<[u16;4]>{
 let length=u16at(data,0)? as usize;let value_len=u16at(data,2)? as usize;
 if length>data.len()||value_len!=52||u16at(data,4)?!=0{return None}
 let mut pos=6usize;for unit in "VS_VERSION_INFO".encode_utf16().chain(std::iter::once(0)){if u16at(data,pos)?!=unit{return None}pos+=2}
 pos=(pos+3)&!3;if pos.checked_add(52)?>length||u32at(data,pos)?!=0xfeef04bd||u32at(data,pos+4)?!=0x10000{return None}
 let ms=u32at(data,pos+8)?;let ls=u32at(data,pos+12)?;
 if u32at(data,pos+16)?!=ms||u32at(data,pos+20)?!=ls||u32at(data,pos+36)?!=1{return None}
 Some([(ms>>16) as u16,ms as u16,(ls>>16) as u16,ls as u16])
}
fn pe_versions(data:&[u8])->Option<Vec<[u16;4]>>{
 let pe=Pe::parse(data)?;let r=pe.rva(pe.resource_rva,pe.resource_size)?;
 let mut types=resource_entries(r,0)?.into_iter().filter(|(id,_)|*id==16);
 let(_,entry)=types.next()?;if types.next().is_some()||entry&0x80000000==0{return None}
 let mut versions=Vec::new();
 for(_,name)in resource_entries(r,(entry&0x7fffffff) as usize)?{
  if name&0x80000000==0{return None}
  for(_,lang)in resource_entries(r,(name&0x7fffffff) as usize)?{
   if lang&0x80000000!=0{return None}let at=lang as usize;
   versions.push(fixed_version_resource(pe.rva(u32at(r,at)?,u32at(r,at.checked_add(4)?)?)?)?);
   if versions.len()>32{return None}
  }
 }(!versions.is_empty()).then_some(versions)
}
fn validate_pe(bytes:&[u8],expected:ReleaseVersion)->Result<(),String>{
 if pe_versions(bytes).is_none_or(|vs|vs.iter().any(|v|*v!=expected.fixed())){return Err("Файл не является MG Whiteboard Windows x64 с заявленной числовой версией".into())}Ok(())
}
#[derive(Clone,Debug)]
pub struct StagedUpdate{pub version:ReleaseVersion,pub path:PathBuf,pub target:PathBuf,digest:[u8;32],cleanup:Arc<AtomicBool>}
fn random_suffix()->Result<String,String>{use ring::rand::SecureRandom;let mut b=[0;16];ring::rand::SystemRandom::new().fill(&mut b).map_err(|_|"Не удалось создать временный файл")?;Ok(hex(&b))}
fn ordinary_file(p:&Path)->bool{fs::symlink_metadata(p).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink())}
fn own_name(p:&Path,prefix:&str,suffix:&str)->bool{p.file_name().and_then(|s|s.to_str()).is_some_and(|s|s.strip_prefix(prefix).and_then(|s|s.strip_suffix(suffix)).is_some_and(|x|x.len()==32&&x.bytes().all(|b|b.is_ascii_hexdigit())))}
fn file_hash(p:&Path)->Result<[u8;32],String>{
 let file=File::open(p).map_err(|_|"Не удалось открыть файл обновления")?;let mut r=file.take(MAX_EXE as u64+1);let mut ctx=ring::digest::Context::new(&ring::digest::SHA256);let mut total=0;let mut buf=[0;64*1024];
 loop{let n=r.read(&mut buf).map_err(|_|"Не удалось прочитать файл обновления")?;if n==0{break}total+=n;if total>MAX_EXE{return Err("Слишком большой файл обновления".into())}ctx.update(&buf[..n]);}Ok(ctx.finish().as_ref().try_into().unwrap())
}
fn stage_exe(exe:&[u8],r:&UpdateRelease,portable:&Path)->Result<StagedUpdate,String>{
 if !ordinary_file(portable)||portable.file_name().and_then(|s|s.to_str())!=Some(EXE){return Err("Обновление доступно только для обычного MG-Whiteboard.exe".into())}
 let target=fs::canonicalize(portable).map_err(|_|"Не удалось определить путь программы")?;
 let parent=target.parent().ok_or("Не найдена папка программы")?;
 let path=parent.join(format!(".mg-whiteboard-update-{}.pending",random_suffix()?));
 let mut f=OpenOptions::new().create_new(true).write(true).open(&path).map_err(|_|"Нет доступа для записи обновления рядом с программой")?;
 if f.write_all(exe).and_then(|_|f.sync_all()).is_err(){drop(f);let _=fs::remove_file(&path);return Err("Не удалось сохранить подготовленный файл".into())}drop(f);
 let d=digest(exe);if file_hash(&path).ok()!=Some(d){let _=fs::remove_file(&path);return Err("Не удалось проверить подготовленный файл".into())}
 Ok(StagedUpdate{version:r.version,path,target,digest:d,cleanup:Arc::new(AtomicBool::new(true))})
}
pub fn download_and_stage(r:&UpdateRelease,portable:&Path)->Result<StagedUpdate,String>{let bytes=download(r)?;let exe=extract_exe(&bytes,r)?;stage_exe(&exe,r,portable)}
fn verify_staged(s:&StagedUpdate)->Result<(),String>{
 if !own_name(&s.path,".mg-whiteboard-update-",".pending")||s.path.parent()!=s.target.parent()||s.target.file_name().and_then(|s|s.to_str())!=Some(EXE)||!ordinary_file(&s.path)||!ordinary_file(&s.target){return Err("Недопустимый путь подготовленного обновления".into())}
 if file_hash(&s.path)?!=s.digest{return Err("Подготовленный файл изменился после загрузки".into())}
 let read=|p:&Path|bounded_read(File::open(p).map_err(|_|"Не удалось открыть EXE")?,MAX_EXE);
 validate_pe(&read(&s.path)?,s.version)?;
 let vs=pe_versions(&read(&s.target)?).ok_or("Не удалось проверить текущую версию программы")?;let old=vs[0];let prev=ReleaseVersion{major:old[0],month:old[1],year:old[2],revision:old[3]};
 if vs.iter().any(|v|*v!=old)||s.version<=prev{return Err("Обновление не новее текущего EXE".into())}Ok(())
}
impl Drop for StagedUpdate{fn drop(&mut self){if Arc::strong_count(&self.cleanup)==1&&self.cleanup.load(AtomicOrdering::Acquire)&&self.path.parent()==self.target.parent()&&own_name(&self.path,".mg-whiteboard-update-",".pending")&&ordinary_file(&self.path)&&file_hash(&self.path).ok()==Some(self.digest){let _=fs::remove_file(&self.path);}}}
pub fn discard_stage(s:StagedUpdate){drop(s)}
#[cfg(not(windows))]pub fn launch_install_after_clean_exit(_: &StagedUpdate)->Result<(),String>{Err("Автоматическая замена поддерживается только в Windows".into())}
#[cfg(not(windows))]pub fn run_helper_if_requested()->bool{false}
#[cfg(windows)]
mod windows_install{
 use super::*;use std::{ffi::OsStr,os::windows::{ffi::{OsStrExt,OsStringExt},process::CommandExt},process::Command,time::Instant};
 type Handle=*mut std::ffi::c_void;
 #[link(name="kernel32")]
 extern "system"{
  fn OpenProcess(access:u32,inherit:i32,pid:u32)->Handle;
  fn CloseHandle(h:Handle)->i32;
  fn WaitForSingleObject(h:Handle,ms:u32)->u32;
  fn GetExitCodeProcess(h:Handle,code:*mut u32)->i32;
  fn QueryFullProcessImageNameW(h:Handle,flags:u32,path:*mut u16,len:*mut u32)->i32;
  fn ReplaceFileW(target:*const u16,replacement:*const u16,backup:*const u16,flags:u32,reserved:*mut std::ffi::c_void,exclude:*mut std::ffi::c_void)->i32;
 }
 #[link(name="user32")]extern "system"{fn MessageBoxW(hwnd:Handle,text:*const u16,caption:*const u16,flags:u32)->i32;}
 fn wide(s:&OsStr)->Vec<u16>{s.encode_wide().chain(std::iter::once(0)).collect()}
 fn error_box(s:&str){let s=wide(OsStr::new(s));let title=wide(OsStr::new("MG Whiteboard — обновление"));unsafe{MessageBoxW(std::ptr::null_mut(),s.as_ptr(),title.as_ptr(),0x10);}}
 struct OwnedHandle(Handle);impl Drop for OwnedHandle{fn drop(&mut self){unsafe{CloseHandle(self.0);}}}
 fn same_file(a:&Path,b:&Path)->bool{match(fs::canonicalize(a),fs::canonicalize(b)){(Ok(a),Ok(b))=>a==b,_=>false}}
 fn parent_handle(pid:u32,target:&Path)->Result<OwnedHandle,String>{
  if pid==0||pid==std::process::id(){return Err("Некорректный процесс обновления".into())}
  let h=unsafe{OpenProcess(0x00100000|0x1000,0,pid)};if h.is_null(){return Err("Не найден исходный процесс MG Whiteboard".into())}
  let h=OwnedHandle(h);let mut b=vec![0u16;32768];let mut len=b.len() as u32;
  if unsafe{QueryFullProcessImageNameW(h.0,0,b.as_mut_ptr(),&mut len)}==0{return Err("Не удалось проверить исходный процесс".into())}
  let p=PathBuf::from(std::ffi::OsString::from_wide(&b[..len as usize]));
  if !same_file(&p,target){return Err("Исходный процесс не соответствует MG-Whiteboard.exe".into())}Ok(h)
 }
 fn replace(target:&Path,new:&Path,backup:Option<&Path>)->Result<(),String>{
  let a=wide(target.as_os_str());let b=wide(new.as_os_str());let c=backup.map(|p|wide(p.as_os_str()));
  let cp=c.as_ref().map_or(std::ptr::null(),|v|v.as_ptr());
  if unsafe{ReplaceFileW(a.as_ptr(),b.as_ptr(),cp,0,std::ptr::null_mut(),std::ptr::null_mut())}==0{return Err(format!("Windows не смог заменить EXE: {}",std::io::Error::last_os_error()))}Ok(())
 }
 fn spawn_app(target:&Path)->Result<std::process::Child,String>{Command::new(target).current_dir(target.parent().ok_or("Не найдена папка приложения")?).spawn().map_err(|_|"Не удалось запустить MG Whiteboard".into())}
 pub(super) fn launch(staged:&StagedUpdate)->Result<(),String>{
  verify_staged(staged)?;
  if !same_file(&std::env::current_exe().map_err(|_|"Не найден запущенный EXE")?,&staged.target){return Err("Подготовленное обновление относится к другому EXE".into())}
  let parent=staged.target.parent().ok_or("Не найдена папка приложения")?;
  let id=random_suffix()?;let helper=parent.join(format!(".mg-whiteboard-helper-{id}.exe"));let ready=parent.join(format!(".mg-whiteboard-ready-{id}.tmp"));
  // Use a verified copy of the currently running program as helper;
  // do not execute the newly downloaded candidate as an installer.
  let mut source=File::open(&staged.target).map_err(|_|"Не удалось открыть текущий EXE")?;
  let mut dest=OpenOptions::new().create_new(true).write(true).open(&helper).map_err(|_|"Не удалось создать помощник обновления")?;
  if std::io::copy(&mut source,&mut dest).and_then(|_|dest.sync_all()).is_err(){drop(dest);let _=fs::remove_file(&helper);return Err("Не удалось подготовить помощник обновления".into())}drop(dest);
  if file_hash(&helper)?!=file_hash(&staged.target)?{let _=fs::remove_file(&helper);return Err("Не удалось проверить помощник обновления".into())}
  let stage_name=staged.path.file_name().ok_or("Не найден подготовленный файл")?;
  let mut child=match Command::new(&helper).current_dir(parent).creation_flags(0x08000000).arg("--mg-whiteboard-update-helper").arg(std::process::id().to_string()).arg(stage_name).arg(staged.version.tag()).arg(hex(&staged.digest)).arg(&id).spawn(){
   Ok(c)=>c,Err(_)=>{let _=fs::remove_file(&helper);return Err("Не удалось запустить помощник обновления".into())}
  };
  // Exit only after helper opens and validates the actual live process
  // handle. This prevents waiting on a recycled PID.
  let until=Instant::now()+Duration::from_secs(5);
  loop{
   if ordinary_file(&ready)&&fs::read(&ready).ok().as_deref()==Some(id.as_bytes()){
    let _=fs::remove_file(&ready);staged.cleanup.store(false,AtomicOrdering::Release);return Ok(())
   }
   if child.try_wait().ok().flatten().is_some()||Instant::now()>=until{
    let _=child.kill();let _=child.wait();let _=fs::remove_file(&helper);let _=fs::remove_file(&ready);
    return Err("Помощник не подтвердил готовность. Программа не изменена".into())
   }
   std::thread::sleep(Duration::from_millis(40))
  }
 }
 fn install(args:&[std::ffi::OsString])->Result<(),String>{
  if args.len()!=6{return Err("Некорректная команда обновления".into())}
  let s=|i:usize|args[i].to_str().ok_or("Некорректный параметр обновления");
  let pid=s(1)?.parse::<u32>().map_err(|_|"Некорректный процесс")?;let ver=ReleaseVersion::parse(s(3)?)?;let d=parse_digest(&format!("sha256:{}",s(4)?))?;let id=s(5)?;
  let helper=fs::canonicalize(std::env::current_exe().map_err(|_|"Не найден помощник")?).map_err(|_|"Не найден помощник")?;
  if !own_name(&helper,".mg-whiteboard-helper-",".exe")||helper.file_name()!=Some(OsStr::new(&format!(".mg-whiteboard-helper-{id}.exe"))){return Err("Недопустимое место помощника".into())}
  let parent=helper.parent().ok_or("Не найдена папка приложения")?;let stage_name=Path::new(&args[2]);
  if stage_name.components().count()!=1||!own_name(stage_name,".mg-whiteboard-update-",".pending"){return Err("Недопустимый путь обновления".into())}
  let staged=StagedUpdate{version:ver,path:parent.join(stage_name),target:parent.join(EXE),digest:d,cleanup:Arc::new(AtomicBool::new(false))};
  verify_staged(&staged)?;
  let old_digest=file_hash(&staged.target)?;
  if file_hash(&helper)?!=old_digest{return Err("Помощник не совпадает с исходным EXE".into())}
  let process=parent_handle(pid,&staged.target)?;
  let ready=parent.join(format!(".mg-whiteboard-ready-{id}.tmp"));
  let mut ack=OpenOptions::new().create_new(true).write(true).open(&ready).map_err(|_|"Не удалось подтвердить готовность помощника")?;
  ack.write_all(id.as_bytes()).and_then(|_|ack.sync_all()).map_err(|_|"Не удалось подтвердить готовность")?;drop(ack);
  // No forced close; wait for the saved/empty parent to exit normally.
  if unsafe{WaitForSingleObject(process.0,120_000)}!=0{return Err("Программа не закрылась. Обновление отменено".into())}
  let mut code=1;if unsafe{GetExitCodeProcess(process.0,&mut code)}==0||code!=0{return Err("Программа завершилась ненормально; обновление отменено".into())}drop(process);
  verify_staged(&staged)?;
  if file_hash(&staged.target)?!=old_digest{return Err("Исходный EXE изменился; обновление отменено".into())}
  let backup=parent.join(format!(".mg-whiteboard-backup-{id}.exe"));
  if fs::symlink_metadata(&backup).is_ok(){return Err("Резервная копия уже существует".into())}
  if let Err(e)=replace(&staged.target,&staged.path,Some(&backup)){
   if fs::symlink_metadata(&staged.target).is_err()&&ordinary_file(&backup)&&file_hash(&backup).ok()==Some(old_digest){let _=fs::rename(&backup,&staged.target);}return Err(e)
  }
  let rollback=||->Result<(),String>{
   if !ordinary_file(&backup)||file_hash(&backup)?!=old_digest{return Err("Резервная копия не прошла проверку".into())}
   if !ordinary_file(&staged.target)||file_hash(&staged.target)?!=staged.digest{return Err("Новый EXE изменился; резервная копия сохранена".into())}
   replace(&staged.target,&backup,None)
  };
  if file_hash(&staged.target).ok()!=Some(staged.digest)||!ordinary_file(&backup)||file_hash(&backup).ok()!=Some(old_digest){let _=rollback();return Err("Установленная программа или резервная копия не прошла проверку. Проверьте папку программы".into())}
  match spawn_app(&staged.target){
   Ok(mut child)=>{std::thread::sleep(Duration::from_millis(900));if child.try_wait().ok().flatten().is_some_and(|s|!s.success()){rollback()?;let _=spawn_app(&staged.target);return Err("Новая программа завершилась с ошибкой. Предыдущая версия восстановлена".into())}},
   Err(_)=>{rollback()?;let _=spawn_app(&staged.target);return Err("Новая программа не запустилась. Предыдущая версия восстановлена".into())}
  }
  // Keep verified previous EXE for manual rollback; running helper cannot
  // self-delete safely without another process or administrative action.
  Ok(())
 }
 pub(super) fn run_if_requested()->bool{
  let args:Vec<_>=std::env::args_os().skip(1).collect();
  if args.first().and_then(|s|s.to_str())!=Some("--mg-whiteboard-update-helper"){return false}
  if let Err(e)=install(&args){error_box(&format!("{e}\nПри необходимости используйте резервную копию в папке программы."))}
  true
 }
}
#[cfg(windows)]pub fn launch_install_after_clean_exit(s:&StagedUpdate)->Result<(),String>{windows_install::launch(s)}
#[cfg(windows)]pub fn run_helper_if_requested()->bool{windows_install::run_if_requested()}
#[cfg(test)]
mod tests{
 use super::*;use serde_json::json;
 fn ver(s:&str)->ReleaseVersion{ReleaseVersion::parse(s).unwrap()}
 fn put16(b:&mut[u8],p:usize,v:u16){b[p..p+2].copy_from_slice(&v.to_le_bytes())}
 fn put32(b:&mut[u8],p:usize,v:u32){b[p..p+4].copy_from_slice(&v.to_le_bytes())}
 // Inert PE fixture, no code or entry point, valid numeric version block.
 fn pe(v:ReleaseVersion)->Vec<u8>{
  let mut b=vec![0;1024];b[..2].copy_from_slice(b"MZ");put32(&mut b,0x3c,0x80);b[0x80..0x84].copy_from_slice(b"PE\0\0");put16(&mut b,0x84,0x8664);put16(&mut b,0x86,1);put16(&mut b,0x94,240);put16(&mut b,0x96,2);
  let o=0x98;put16(&mut b,o,0x20b);put32(&mut b,o+108,16);put32(&mut b,o+128,0x1000);put32(&mut b,o+132,0x200);
  let s=o+240;b[s..s+5].copy_from_slice(b".rsrc");put32(&mut b,s+8,0x200);put32(&mut b,s+12,0x1000);put32(&mut b,s+16,0x200);put32(&mut b,s+20,0x200);
  let r=0x200;for(a,id,dst)in [(0,16,0x80000018),(24,1,0x80000030),(48,1033,72)]{put16(&mut b,r+a+14,1);put32(&mut b,r+a+16,id);put32(&mut b,r+a+20,dst)}put32(&mut b,r+72,0x1060);put32(&mut b,r+76,92);
  let q=r+96;put16(&mut b,q,92);put16(&mut b,q+2,52);for(i,c)in "VS_VERSION_INFO".encode_utf16().chain(std::iter::once(0)).enumerate(){put16(&mut b,q+6+i*2,c)}
  let f=q+40;put32(&mut b,f,0xfeef04bd);put32(&mut b,f+4,0x10000);let ms=((v.major as u32)<<16)|v.month as u32;let ls=((v.year as u32)<<16)|v.revision as u32;put32(&mut b,f+8,ms);put32(&mut b,f+12,ls);put32(&mut b,f+16,ms);put32(&mut b,f+20,ls);put32(&mut b,f+36,1);b
 }
 fn archive(entries:&[(&str,&[u8])])->Vec<u8>{let mut z=zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));for(n,b)in entries{z.start_file(*n,zip::write::SimpleFileOptions::default()).unwrap();z.write_all(b).unwrap()}z.finish().unwrap().into_inner()}
 fn meta(v:ReleaseVersion,b:&[u8])->serde_json::Value{let tag=v.tag();let name=format!("MG-Whiteboard-{tag}-win-x64.zip");json!({"schema":1,"tag":tag,"size":b.len(),"sha256":hex(&digest(b)),"url":format!("{RELEASE}{tag}/{name}")})}
 fn parse(m:&serde_json::Value)->Result<CheckOutcome,String>{release_from_manifest(&serde_json::to_vec(m).unwrap(),ver("v2.01.27-r12"))}
 fn release(b:&[u8])->UpdateRelease{match parse(&meta(ver("v2.01.27-r13"),b)).unwrap(){CheckOutcome::Available(r)=>r,_=>panic!("expected update fixture")}}
 #[test]fn updater_calendar_and_revision(){assert!(ver("v2.01.27-r12")>ver("v2.01.27-r9"));assert!(ver("v2.01.28-r1")>ver("v2.12.27-r999"));for s in ["v2.00.27-r1","v2.13.27-r1","v2.1.27-r1","v2.01.27-r0","v2.01.27-r01","v2.01.27-r12-beta","v2.01.27-r65536"]{assert!(ReleaseVersion::parse(s).is_err())}}
 #[test]fn updater_static_manifest_schema_url_size_digest_and_downgrade(){
  let m=meta(ver("v2.01.27-r13"),b"test");
  assert_eq!(MANIFEST,"https://raw.githubusercontent.com/MARKGENERATOR/MG-Whiteboard/main/update.json");
  assert!(matches!(parse(&m),Ok(CheckOutcome::Available(r)) if r.tag=="v2.01.27-r13"&&r.asset_name=="MG-Whiteboard-v2.01.27-r13-win-x64.zip"&&r.size==4));
  for(k,v)in [("schema",json!(2)),("tag",json!("v2.01.27-r13-beta")),("sha256",json!(null)),("sha256",json!("00")),("sha256",json!("ABCDEF".repeat(10)+"ABCD")),("size",json!(0)),("size",json!(MAX_ZIP+1)),("url",json!("https://evil.org/a")),("url",json!("https://github.com/MARKGENERATOR/MG-Whiteboard/releases/download/v2.01.27-r13/OTHER.zip"))]{
   let mut x=m.clone();x[k]=v;assert!(parse(&x).is_err(),"{k}");
  }
  let mut x=m.clone();x["extra"]=json!(true);assert!(parse(&x).is_err());let mut x=m.clone();x["url"]=json!(format!("{}?x=1",m["url"].as_str().unwrap()));assert!(parse(&x).is_err());
  for k in ["schema","tag","size","sha256","url"]{let mut x=m.clone();x.as_object_mut().unwrap().remove(k);assert!(parse(&x).is_err(),"{k}");}
  let serialized=serde_json::to_string(&m).unwrap();let duplicate=format!(r#"{{"schema":1,{}"#,serialized.strip_prefix('{').unwrap());
  assert!(release_from_manifest(duplicate.as_bytes(),ver("v2.01.27-r12")).is_err());
  let eq=meta(ver("v2.01.27-r12"),b"test");assert!(matches!(parse(&eq),Ok(CheckOutcome::Current)));
  let mut eq_bad=eq.clone();eq_bad["sha256"]=json!("bad");assert!(parse(&eq_bad).is_err(),"current must validate digest");
  assert!(parse(&meta(ver("v2.01.27-r11"),b"test")).unwrap_err().contains("Понижение"));
  assert!(release_from_manifest(&vec![b' ';MAX_META+1],ver("v2.01.27-r12")).is_err());
 }
 #[test]fn updater_manifest_cache_requires_exact_etag_and_valid_reparse(){
  let body=serde_json::to_vec(&meta(ver("v2.01.27-r13"),b"test")).unwrap();let c=CachedManifest{etag:"W/\"abc\"".into(),body};
  assert!(valid_etag(&c.etag));assert!(valid_etag("\"abcd\""));for bad in ["","a","\"a\r\n\"","\"\"","\"a\"b\""]{assert!(!valid_etag(bad),"{bad:?}");}
  assert!(matches!(cached_manifest_result(Some(&c),Some(&c.etag),ver("v2.01.27-r12")),Ok(CheckOutcome::Available(_))));
  assert!(matches!(cached_manifest_result(Some(&c),None,ver("v2.01.27-r13")),Ok(CheckOutcome::Current)));
  assert!(cached_manifest_result(None,None,ver("v2.01.27-r12")).is_err());
  assert!(cached_manifest_result(Some(&c),Some("\"other\""),ver("v2.01.27-r12")).is_err());
  assert!(cached_manifest_result(Some(&c),None,ver("v2.01.27-r14")).is_err());
  let invalid=CachedManifest{etag:c.etag.clone(),body:b"{}" .to_vec()};assert!(cached_manifest_result(Some(&invalid),None,ver("v2.01.27-r12")).is_err());
 }
 #[test]fn updater_latest_http_status_distinguishes_not_found_from_failure(){
  assert!(matches!(classify_check_status(200),Ok(None)));
  assert!(matches!(classify_check_status(404),Ok(Some(CheckOutcome::NotFound))));
  for status in [204,301,302,303,304,307,308,401,403,410,429,500,502,503]{
   let err=classify_check_status(status).unwrap_err();assert!(err.contains(&format!("HTTP {status}")),"{status}: {err}");
  }
 }
 #[test]fn updater_rate_limit_only_confirmed_403_or_429_and_bounded_backoff(){
  assert_eq!(rate_limit_delay(403,Some("45"),Some("1200"),None,"Forbidden",1000),None);
  assert_eq!(rate_limit_delay(404,Some("0"),Some("1200"),Some("90"),"API rate limit exceeded",1000),None);
  assert_eq!(rate_limit_delay(403,Some("0"),Some("1200"),None,"API rate limit exceeded",1000),Some(200));
  assert_eq!(rate_limit_delay(403,Some("0"),Some("1200"),Some("300"),"",1000),Some(300));
  assert_eq!(rate_limit_delay(403,Some("10"),None,Some("55"),"secondary rate limit",1000),Some(55));
  assert_eq!(rate_limit_delay(403,None,None,None,"You have exceeded a secondary rate limit.",1000),Some(60));
  assert_eq!(rate_limit_delay(429,None,None,None,"",1000),Some(60));
  assert_eq!(rate_limit_delay(403,Some("0"),Some("999999999999"),None,"",1000),Some(3600));
  assert_eq!(rate_limit_delay(403,Some("0"),Some("900"),None,"",1000),Some(60));
  assert_eq!(rate_limit_delay(429,None,None,Some("invalid"),"",1000),Some(60));
  assert_eq!(rate_limit_delay(429,None,None,Some("0"),"",1000),Some(1));
  assert!(rate_message(403,200).contains("3 мин 20 с"));
  assert!(classify_check_status(403).unwrap_err().contains("Причина не подтверждена"));
 }
 #[test]fn updater_rate_pause_and_inflight_gate_do_not_trigger_requests(){
  *CHECK_PAUSE.lock().unwrap()=Some(CheckPause{status:429,until:std::time::Instant::now()+Duration::from_secs(3)});
  assert!(check_gate().err().unwrap().contains("HTTP 429"));
  *CHECK_PAUSE.lock().unwrap()=Some(CheckPause{status:403,until:std::time::Instant::now()});
  let guard=check_gate().unwrap();
  assert!(check_gate().err().unwrap().contains("Предыдущая проверка"));
  drop(guard);assert!(check_gate().is_ok());
 }
 #[test]fn updater_redirect_allowlist(){let r=release(b"test");assert!(allowed_asset_url(&r.download_url,&r.download_url));assert!(allowed_asset_url("https://release-assets.githubusercontent.com/object?token=x",&r.download_url));for s in ["http://release-assets.githubusercontent.com/a","https://release-assets.githubusercontent.com.evil.org/a","https://evil.org/a","https://a@release-assets.githubusercontent.com/a","https://release-assets.githubusercontent.com:444/a","https://github.com/other/repo"]{assert!(!allowed_asset_url(s,&r.download_url),"{s}")}}
 #[test]fn updater_pe_arch_and_numeric_version(){
  let v=ver("v2.01.27-r13");let p=pe(v);assert!(validate_pe(&p,v).is_ok());assert!(validate_pe(&p,ver("v2.01.27-r12")).is_err());
  let mut bad=p.clone();put16(&mut bad,0x84,0x14c);assert!(validate_pe(&bad,v).is_err());let mut bad=p.clone();put32(&mut bad,0x200+72,u32::MAX);assert!(validate_pe(&bad,v).is_err());for n in [0,2,60,130,300,600]{assert!(validate_pe(&p[..n],v).is_err())}
 }
 #[test]fn updater_archive_sha_path_and_exe(){
  let p=pe(ver("v2.01.27-r13"));let good=archive(&[(EXE,&p),("notices/LICENSE.txt",b"notice")]);let r=release(&good);assert_eq!(extract_exe(&good,&r).unwrap(),p);let mut bad=good;bad[12]^=1;assert!(extract_exe(&bad,&r).is_err());
  for name in ["../outside.txt","C:/outside.txt","/outside.txt","folder/../outside.txt","folder\\outside.txt","other.exe","MG Whiteboard.exe","mg-whiteboard.exe"]{let zip=archive(&[(EXE,&p),(name,b"bad")]);assert!(extract_exe(&zip,&release(&zip)).is_err(),"{name}")}
  let bad=archive(&[(EXE,b"not a PE")]);assert!(extract_exe(&bad,&release(&bad)).is_err());
 }
 #[test]fn updater_stage_drop_no_overwrite(){
  let dir=std::env::temp_dir().join(format!("mg-upd-test-{}",random_suffix().unwrap()));fs::create_dir(&dir).unwrap();let target=dir.join(EXE);let old=pe(ver("v2.01.27-r12"));fs::write(&target,&old).unwrap();
  let p=pe(ver("v2.01.27-r13"));let z=archive(&[(EXE,&p)]);let stage=stage_exe(&p,&release(&z),&target).unwrap();assert_eq!(fs::read(&target).unwrap(),old);assert!(verify_staged(&stage).is_ok());
  let pending=stage.path.clone();let copy=stage.clone();drop(stage);assert!(pending.exists());discard_stage(copy);assert!(!pending.exists());assert_eq!(fs::read(&target).unwrap(),old);fs::remove_dir_all(dir).unwrap();
 }
}
