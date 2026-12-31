//! Explicit board-image paste. Windows owns the clipboard memory; copy only
//! bounded image blocks while the clipboard is open, never retain its handles.
use image::{ImageEncoder,ExtendedColorType};
pub const MAX_DIMENSION:u32=16384;
pub const MAX_PIXELS:u64=40_000_000;
const MAX_CLIPBOARD_BYTES:usize=180*1024*1024;
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ClipboardImage{pub png:Vec<u8>,pub width:u32,pub height:u32}

/// The sequence is metadata, not clipboard content. An internal copy made
/// while the OS clipboard has sequence S wins until another app updates it.
/// A zero/unavailable sequence never displaces a valid internal copy.
pub fn prefer_external(current:Option<u32>,internal:Option<u32>,has_internal:bool)->bool{
 !has_internal||matches!((current,internal),(Some(a),Some(b)) if a!=b)
}
fn checked_pixels(w:u32,h:u32)->Result<usize,String>{
 if w==0||h==0||w>MAX_DIMENSION||h>MAX_DIMENSION||u64::from(w)*u64::from(h)>MAX_PIXELS{
  return Err("Изображение из буфера слишком большое (до 16384 px и 40 Мп).".into());
 }
 Ok(w as usize*h as usize)
}
fn malformed()->String{"Некорректное изображение в буфере обмена.".into()}
fn png_output(w:u32,h:u32,rgba:&[u8])->Result<ClipboardImage,String>{
 let pixels=checked_pixels(w,h)?;
 if rgba.len()!=pixels*4{return Err(malformed())}
 let mut png=Vec::new();
 image::codecs::png::PngEncoder::new(&mut png).write_image(rgba,w,h,ExtendedColorType::Rgba8).map_err(|e|format!("Не удалось сохранить изображение из буфера: {e}"))?;
 Ok(ClipboardImage{png,width:w,height:h})
}
fn read_u16(b:&[u8],p:usize)->Result<u16,String>{Ok(u16::from_le_bytes(b.get(p..p+2).ok_or_else(malformed)?.try_into().unwrap()))}
fn read_u32(b:&[u8],p:usize)->Result<u32,String>{Ok(u32::from_le_bytes(b.get(p..p+4).ok_or_else(malformed)?.try_into().unwrap()))}
fn read_i32(b:&[u8],p:usize)->Result<i32,String>{Ok(read_u32(b,p)? as i32)}
fn mask_value(value:u32,mask:u32)->u8{
 if mask==0{return 0}
 let shift=mask.trailing_zeros();let m=mask>>shift;let n=(value&mask)>>shift;
 ((u64::from(n)*255+u64::from(m)/2)/u64::from(m)) as u8
}
fn valid_mask(mask:u32,bpp:u16)->bool{
 if mask==0{return false}
 let shifted=mask>>mask.trailing_zeros();
 (bpp==32||mask<(1u32<<bpp))&&(shifted&shifted.wrapping_add(1))==0
}

/// Decode common modern packed DIB screenshot data (24/32-bit RGB, and
/// 16/32-bit bitfields). BI_RGB's unused 32-bit byte is not alpha; bitfield
/// alpha or the clipboard PNG format preserve actual transparency.
pub fn decode_dib(bytes:&[u8])->Result<ClipboardImage,String>{
 if bytes.len()>MAX_CLIPBOARD_BYTES{return Err("Буфер изображения слишком большой.".into())}
 let header=read_u32(bytes,0)? as usize;
 if !matches!(header,40|52|56|108|124)||header>bytes.len(){return Err(malformed())}
 let w=read_i32(bytes,4)?;let signed_h=read_i32(bytes,8)?;
 if w<=0||signed_h==0||signed_h==i32::MIN||read_u16(bytes,12)?!=1{return Err(malformed())}
 let w=w as u32;let h=signed_h.unsigned_abs();let pixels=checked_pixels(w,h)?;
 let bpp=read_u16(bytes,14)?;let compression=read_u32(bytes,16)?;
 let mut offset=header;
 let mut masks=[0u32;4];
 match (compression,bpp){
  (0,24|32)=>{},
  (0,16)=>masks=[0x7c00,0x03e0,0x001f,0],
  (3|6,16|32)=>{
   if header==40{
    let count=if compression==6{4}else{3};
    for i in 0..count{masks[i]=read_u32(bytes,offset+i*4)?;}
    offset=offset.checked_add(count*4).ok_or_else(malformed)?;
   }else{
    for i in 0..3{masks[i]=read_u32(bytes,40+i*4)?}
    if header>=56{masks[3]=read_u32(bytes,52)?;}
   }
   if compression==6&&masks[3]==0{return Err(malformed())}
   for i in 0..4{
    if i==3&&masks[i]==0{continue}
    if !valid_mask(masks[i],bpp)||masks[..i].iter().any(|m|*m&masks[i]!=0){return Err(malformed())}
   }
  },
  _=>return Err("Этот формат изображения в буфере не поддерживается.".into()),
 }
 // Truecolor DIBs can contain an optional color table before the bits.
 let colors=read_u32(bytes,32)? as usize;
 if colors>65536{return Err(malformed())}
 offset=offset.checked_add(colors.checked_mul(4).ok_or_else(malformed)?).ok_or_else(malformed)?;
 let stride=(w as usize*bpp as usize+31)/32*4;
 let image_len=stride.checked_mul(h as usize).ok_or_else(malformed)?;
 // V5 profile data can be before or after the bits. Respect a packed
 // profile immediately before the pixels; reject intersecting ranges.
 if header==124{
  let p=read_u32(bytes,112)? as usize;let len=read_u32(bytes,116)? as usize;
  if len>0{
   let end=p.checked_add(len).ok_or_else(malformed)?;
   if p<header||end>bytes.len(){return Err(malformed())}
   if p==offset{offset=end;}else if p<offset.checked_add(image_len).ok_or_else(malformed)?{return Err(malformed())}
  }
 }
 let data=bytes.get(offset..offset.checked_add(image_len).ok_or_else(malformed)?).ok_or_else(malformed)?;
 let mut rgba=vec![0u8;pixels*4];let channels=bpp as usize/8;
 for y in 0..h as usize{
  let src_y=if signed_h<0{y}else{h as usize-1-y};
  let row=&data[src_y*stride..(src_y+1)*stride];
  let dst=&mut rgba[y*w as usize*4..(y+1)*w as usize*4];
  for x in 0..w as usize{
   let p=x*channels;let q=x*4;
   if compression==0&&bpp!=16{
    dst[q..q+4].copy_from_slice(&[row[p+2],row[p+1],row[p],255]);
   }else{
    let v=if bpp==16{u16::from_le_bytes(row[p..p+2].try_into().unwrap()) as u32}else{u32::from_le_bytes(row[p..p+4].try_into().unwrap())};
    dst[q..q+4].copy_from_slice(&[mask_value(v,masks[0]),mask_value(v,masks[1]),mask_value(v,masks[2]),if masks[3]==0{255}else{mask_value(v,masks[3])}]);
   }
  }
 }
 png_output(w,h,&rgba)
}
pub fn decode_png(bytes:&[u8])->Result<ClipboardImage,String>{
 if bytes.len()>MAX_CLIPBOARD_BYTES{return Err("Буфер изображения слишком большой.".into())}
 if bytes.get(..8)!=Some(b"\x89PNG\r\n\x1a\n")||bytes.get(12..16)!=Some(b"IHDR"){return Err(malformed())}
 let w=u32::from_be_bytes(bytes.get(16..20).ok_or_else(malformed)?.try_into().unwrap());
 let h=u32::from_be_bytes(bytes.get(20..24).ok_or_else(malformed)?.try_into().unwrap());
 checked_pixels(w,h)?;
 let rgba=image::load_from_memory_with_format(bytes,image::ImageFormat::Png).map_err(|_|malformed())?.into_rgba8();
 if rgba.dimensions()!=(w,h){return Err(malformed())}
 png_output(w,h,rgba.as_raw())
}
#[cfg(windows)]
mod platform{
 use super::*;
 use std::ffi::c_void;
 type Handle=*mut c_void;
 #[link(name="user32")] extern "system"{
  fn GetClipboardSequenceNumber()->u32;
  fn OpenClipboard(window:Handle)->i32;
  fn CloseClipboard()->i32;
  fn IsClipboardFormatAvailable(format:u32)->i32;
  fn RegisterClipboardFormatW(name:*const u16)->u32;
  fn GetClipboardData(format:u32)->Handle;
 }
 #[link(name="kernel32")] extern "system"{
  fn GlobalSize(memory:Handle)->usize;
  fn GlobalLock(memory:Handle)->Handle;
  fn GlobalUnlock(memory:Handle)->i32;
 }
 pub fn sequence()->Option<u32>{let n=unsafe{GetClipboardSequenceNumber()};(n!=0).then_some(n)}
 struct Open;
 impl Open{fn new()->Result<Self,String>{if unsafe{OpenClipboard(std::ptr::null_mut())}!=0{Ok(Self)}else{Err("Буфер обмена занят. Повтори Ctrl+V.".into())}}}
 impl Drop for Open{fn drop(&mut self){unsafe{CloseClipboard();}}}
 struct Locked(Handle);
 impl Drop for Locked{fn drop(&mut self){unsafe{GlobalUnlock(self.0);}}}
 fn raw(format:u32)->Result<Option<Vec<u8>>,String>{
  if format==0{return Ok(None)}
  let _open=Open::new()?;
  if unsafe{IsClipboardFormatAvailable(format)}==0{return Ok(None)}
  let h=unsafe{GetClipboardData(format)};
  if h.is_null(){return Err(malformed())}
  let size=unsafe{GlobalSize(h)};
  if size==0||size>MAX_CLIPBOARD_BYTES{return Err("Буфер изображения слишком большой или недоступен.".into())}
  let pointer=unsafe{GlobalLock(h)};
  if pointer.is_null(){return Err(malformed())}
  let _lock=Locked(h);
  // Windows retains ownership of the handle. The copied length is bounded
  // by the native allocation and checked before any dereference.
  Ok(Some(unsafe{std::slice::from_raw_parts(pointer.cast::<u8>(),size)}.to_vec()))
 }
 pub fn read_image()->Result<Option<ClipboardImage>,String>{
  let png_format=unsafe{RegisterClipboardFormatW([80u16,78,71,0].as_ptr())};
  let mut error=None;
  for (format,is_png) in [(png_format,true),(17,false),(8,false)]{
   match raw(format){
    Ok(Some(bytes))=>match if is_png{decode_png(&bytes)}else{decode_dib(&bytes)}{
     Ok(image)=>return Ok(Some(image)),Err(e)=>{error=Some(e)}
    },
    Ok(None)=>{},Err(e)=>{error=Some(e)}
   }
  }
  if let Some(error)=error{Err(error)}else{Ok(None)}
 }
}
#[cfg(windows)]pub use platform::{read_image,sequence};
#[cfg(not(windows))]pub fn sequence()->Option<u32>{None}
#[cfg(not(windows))]pub fn read_image()->Result<Option<ClipboardImage>,String>{Ok(None)}

#[cfg(test)]mod tests{
 use super::*;
 fn dib(w:i32,h:i32,bpp:u16,header:usize,compression:u32,body:&[u8])->Vec<u8>{
  let mut d=vec![0u8;header];
  d[..4].copy_from_slice(&(header as u32).to_le_bytes());d[4..8].copy_from_slice(&w.to_le_bytes());d[8..12].copy_from_slice(&h.to_le_bytes());d[12..14].copy_from_slice(&1u16.to_le_bytes());d[14..16].copy_from_slice(&bpp.to_le_bytes());d[16..20].copy_from_slice(&compression.to_le_bytes());d.extend_from_slice(body);d
 }
 fn pixels(image:&ClipboardImage)->Vec<u8>{image::load_from_memory(&image.png).unwrap().into_rgba8().into_raw()}
 #[test]fn packed_dib_bottom_up_and_row_padding(){
  let d=dib(1,2,24,40,0,&[0,255,0,77, 0,0,255,99]);
  let i=decode_dib(&d).unwrap();assert_eq!((i.width,i.height),(1,2));assert_eq!(pixels(&i),[255,0,0,255,0,255,0,255]);
 }
 #[test]fn v5_top_down_alpha_masks_preserved(){
  let mut d=dib(2,-1,32,124,3,&[3,2,1,64,90,80,70,0]);
  for (i,m) in [0x00ff0000u32,0x0000ff00,0x000000ff,0xff000000].into_iter().enumerate(){d[40+i*4..44+i*4].copy_from_slice(&m.to_le_bytes())}
  assert_eq!(pixels(&decode_dib(&d).unwrap()),[1,2,3,64,70,80,90,0]);
  let opaque=dib(1,-1,32,40,0,&[3,2,1,0]);assert_eq!(pixels(&decode_dib(&opaque).unwrap()),[1,2,3,255]);
 }
 #[test]fn png_alpha_and_limits(){
  let valid=png_output(1,1,&[12,20,30,17]).unwrap();assert_eq!(pixels(&decode_png(&valid.png).unwrap()),[12,20,30,17]);
  let mut bad=valid.png.clone();bad[16..20].copy_from_slice(&u32::MAX.to_be_bytes());assert!(decode_png(&bad).is_err());
  assert!(decode_dib(&dib(i32::MAX,1,32,40,0,&[])).is_err());assert!(decode_dib(&dib(1,i32::MIN,32,40,0,&[])).is_err());assert!(decode_dib(&dib(2,2,24,40,0,&[1,2,3])).is_err());
 }
 #[test]fn internal_copy_has_precedence_until_os_clipboard_changes(){
  assert!(!prefer_external(Some(42),Some(42),true));
  assert!(prefer_external(Some(43),Some(42),true));
  assert!(prefer_external(Some(42),None,false));
  assert!(!prefer_external(None,Some(42),true));
 }
}

/// egui-winit consumes Ctrl+V key-down when the OS clipboard has no text,
/// so no egui Paste event is generated for a screenshot. Observe the
/// actual Ctrl+V message only on our own application's window, not via
/// a global keyboard hook or polling. Let winit process the same message
/// normally for editable text.
#[cfg(all(windows,not(test)))]
mod native_shortcut{
 use std::sync::atomic::{AtomicBool,AtomicIsize,Ordering};
 use raw_window_handle::{HasWindowHandle,RawWindowHandle};
 type Proc=unsafe extern "system" fn(isize,u32,usize,isize,usize,usize)->isize;
 const SUBCLASS_ID:usize=0x4d475742;
 static INSTALLED:AtomicIsize=AtomicIsize::new(0);
 static PENDING:AtomicBool=AtomicBool::new(false);
 #[link(name="comctl32")] extern "system"{
  fn SetWindowSubclass(hwnd:isize,callback:Proc,id:usize,data:usize)->i32;
  fn RemoveWindowSubclass(hwnd:isize,callback:Proc,id:usize)->i32;
  fn DefSubclassProc(hwnd:isize,msg:u32,wparam:usize,lparam:isize)->isize;
 }
 #[link(name="user32")] extern "system"{
  fn GetKeyState(key:i32)->i16;
  fn GetWindowThreadProcessId(hwnd:isize,process:*mut u32)->u32;
 }
 #[link(name="kernel32")] extern "system"{fn GetCurrentThreadId()->u32;}
 unsafe extern "system" fn callback(hwnd:isize,msg:u32,wparam:usize,lparam:isize,id:usize,_:usize)->isize{
  // WM_KEYDOWN, VK_V, no autorepeat; Control key state for this message
  // queue, and not AltGr. No other keys are collected or retained.
  if msg==0x0100&&wparam==0x56&&(lparam&(1<<30))==0&&GetKeyState(0x11)<0&&GetKeyState(0x12)>=0{
   PENDING.store(true,Ordering::Release);
  }
  if msg==0x0082{
   RemoveWindowSubclass(hwnd,callback,id);
   if INSTALLED.compare_exchange(hwnd,0,Ordering::AcqRel,Ordering::Acquire).is_ok(){PENDING.store(false,Ordering::Release);}
  }
  DefSubclassProc(hwnd,msg,wparam,lparam)
 }
 pub fn ensure(frame:&eframe::Frame){
  let Ok(handle)=frame.window_handle()else{return};
  let RawWindowHandle::Win32(handle)=handle.as_raw()else{return};
  let hwnd=handle.hwnd.get();
  if INSTALLED.load(Ordering::Acquire)==hwnd{return}
  let mut pid=0u32;
  unsafe{
   if GetWindowThreadProcessId(hwnd,&mut pid)!=GetCurrentThreadId()||pid!=std::process::id(){return}
   if SetWindowSubclass(hwnd,callback,SUBCLASS_ID,0)!=0{INSTALLED.store(hwnd,Ordering::Release);}
  }
 }
 pub fn take()->(bool,bool){(PENDING.swap(false,Ordering::AcqRel),INSTALLED.load(Ordering::Acquire)!=0)}
}
#[cfg(all(windows,not(test)))]pub use native_shortcut::ensure as ensure_shortcut;
#[cfg(not(all(windows,not(test))))]pub fn ensure_shortcut<T>(_:&T){}
/// Fallback for other platforms or unexpected subclass failure. On
/// Windows winit emits V release even when it suppressed V press.
pub fn paste_requested(events:&[egui::Event],native:bool,installed:bool)->bool{
 native||events.iter().any(|event|match event{
  egui::Event::Paste(_)=>true,
  egui::Event::Key{key,physical_key,pressed,modifiers,..} if !installed&&(*key==egui::Key::V||*physical_key==Some(egui::Key::V))&&modifiers.command=>!pressed,
  _=>false,
 })
}
pub fn take_shortcut(ctx:&egui::Context)->bool{
 #[cfg(all(windows,not(test)))]let (native,installed)=native_shortcut::take();
 #[cfg(not(all(windows,not(test))))]let (native,installed)=(false,false);
 ctx.input(|i|paste_requested(&i.events,native,installed))
}

#[cfg(test)]#[test]fn synthesize_winit_shortcut_without_clipboard_text(){
 use egui::{Event,Key,Modifiers};
 let v=Event::Key{key:Key::V,physical_key:Some(Key::V),pressed:false,repeat:false,modifiers:Modifiers{ctrl:true,command:true,..Modifiers::NONE}};
 assert!(paste_requested(&[],true,true)); // actual native WM_KEYDOWN path
 assert!(!paste_requested(&[v.clone()],false,true)); // avoid duplicate on release
 assert!(paste_requested(&[v],false,false)); // fallback if subclass unavailable
 assert!(paste_requested(&[Event::Paste("text".into())],false,true)); // existing text path
 assert!(!paste_requested(&[],false,false));
}
