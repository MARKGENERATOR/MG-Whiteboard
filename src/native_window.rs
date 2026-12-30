#[cfg(windows)]
mod win{
 use raw_window_handle::{HasWindowHandle,RawWindowHandle};
 #[link(name="user32")]
 unsafe extern "system" {
  fn IsWindow(hwnd:isize)->i32;
  fn IsWindowVisible(hwnd:isize)->i32;
  fn IsZoomed(hwnd:isize)->i32;
  fn ShowWindow(hwnd:isize,cmd:i32)->i32;
  fn GetWindowThreadProcessId(hwnd:isize,process:*mut u32)->u32;
 }
 #[link(name="dwmapi")]
 unsafe extern "system"{fn DwmSetWindowAttribute(hwnd:isize,attr:u32,pv:*const std::ffi::c_void,cb:u32)->i32;}
 pub fn maximize(frame:&eframe::Frame)->bool{
  let Ok(handle)=frame.window_handle()else{return false};let RawWindowHandle::Win32(handle)=handle.as_raw()else{return false};let hwnd=handle.hwnd.get();
  // The handle is obtained from this application's live eframe window, never a
  // title search or another program. Recheck ownership to guard a stale HWND.
  unsafe{let mut pid=0u32;if IsWindow(hwnd)==0||GetWindowThreadProcessId(hwnd,&mut pid)==0||pid!=std::process::id()||IsWindowVisible(hwnd)==0{return false}
   let light=0i32;let p=&light as *const i32 as *const std::ffi::c_void;let result=DwmSetWindowAttribute(hwnd,20,p,std::mem::size_of::<i32>() as u32);if result<0{let _=DwmSetWindowAttribute(hwnd,19,p,std::mem::size_of::<i32>() as u32);}
   if IsZoomed(hwnd)==0{ShowWindow(hwnd,3 /* SW_MAXIMIZE */);}IsZoomed(hwnd)!=0
  }
 }
}
#[cfg(windows)]pub use win::maximize;
#[cfg(not(windows))]pub fn maximize(_: &eframe::Frame)->bool{true}
