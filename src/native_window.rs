use egui::{Context, CursorIcon, Id, PointerButton, Pos2, Rect, Response, Sense, Ui, ViewportCommand};
use egui::viewport::ResizeDirection;

#[cfg(windows)]
mod win {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    #[link(name = "user32")]
    unsafe extern "system" {
        fn IsWindow(hwnd: isize) -> i32;
        fn IsWindowVisible(hwnd: isize) -> i32;
        fn IsZoomed(hwnd: isize) -> i32;
        fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
        fn GetWindowThreadProcessId(hwnd: isize, process: *mut u32) -> u32;
        fn GetWindowLongPtrW(hwnd:isize,index:i32)->isize;
        fn SetWindowLongPtrW(hwnd:isize,index:i32,value:isize)->isize;
        fn GetClientRect(hwnd:isize,rect:*mut NativeRect)->i32;
        fn ClientToScreen(hwnd:isize,point:*mut NativePoint)->i32;
        fn MonitorFromWindow(hwnd:isize,flags:u32)->isize;
        fn GetMonitorInfoW(monitor:isize,info:*mut MonitorInfo)->i32;
        fn SetWindowPos(hwnd:isize,after:isize,x:i32,y:i32,cx:i32,cy:i32,flags:u32)->i32;
    }
    #[repr(C)]
    #[derive(Clone,Copy,Debug,Default)]
    struct NativeRect{left:i32,top:i32,right:i32,bottom:i32}
    #[repr(C)] struct NativePoint{x:i32,y:i32}
    #[repr(C)] struct MonitorInfo{size:u32,monitor:NativeRect,work:NativeRect,flags:u32}
    const GWL_STYLE:i32=-16;
    const GWL_EXSTYLE:i32=-20;
    // Only nonclient frame bits, never visibility, system menu, min/max,
    // ownership or z-order. Restore captured normal bits after fullscreen.
    const FRAME_BITS:isize=0x00c40000;
    const EX_FRAME_BITS:isize=0x00020301;
    const SWP_FLAGS:u32=0x0004|0x0010|0x0020; // NOZORDER|NOACTIVATE|FRAMECHANGED
    #[derive(Default)]
    pub(super) struct NativeFullscreen{normal:Option<(isize,isize)>,changed:bool}
    fn hwnd(frame:&eframe::Frame)->Option<isize>{
        let handle=frame.window_handle().ok()?;
        let RawWindowHandle::Win32(handle)=handle.as_raw() else{return None};
        let hwnd=handle.hwnd.get();
        unsafe{let mut pid=0; (IsWindow(hwnd)!=0&&GetWindowThreadProcessId(hwnd,&mut pid)!=0&&pid==std::process::id()&&IsWindowVisible(hwnd)!=0).then_some(hwnd)}
    }
    pub fn maximize(frame: &eframe::Frame) -> bool {
        let Some(hwnd)=hwnd(frame) else{return false};
        // Normal Win32 maximize, not fullscreen. Windows computes the work area.
        unsafe{if IsZoomed(hwnd)==0{ShowWindow(hwnd,3);}IsZoomed(hwnd)!=0}
    }
    impl NativeFullscreen{
        pub(super) fn actual_maximized(&self,frame:&eframe::Frame)->Option<bool>{hwnd(frame).map(|h|unsafe{IsZoomed(h)!=0})}
        pub(super) fn capture_normal(&mut self,frame:&eframe::Frame){
            if self.changed{return}
            if let Some(h)=hwnd(frame){unsafe{self.normal=Some((GetWindowLongPtrW(h,GWL_STYLE)&FRAME_BITS,GetWindowLongPtrW(h,GWL_EXSTYLE)&EX_FRAME_BITS));}}
        }
        /// Verify the *client* rectangle in physical screen pixels against
        /// this HWND's actual monitor, not the taskbar-limited work area.
        /// Called only after winit confirmed borderless fullscreen.
        pub(super) fn verify_and_repair(&mut self,frame:&eframe::Frame)->bool{
            let Some(h)=hwnd(frame) else{return false};
            unsafe{
                let monitor=MonitorFromWindow(h,2 /* MONITOR_DEFAULTTONEAREST */);
                let mut info=MonitorInfo{size:std::mem::size_of::<MonitorInfo>() as u32,monitor:NativeRect::default(),work:NativeRect::default(),flags:0};
                if monitor==0||GetMonitorInfoW(monitor,&mut info)==0{return false}
                let mut client=NativeRect::default();
                if GetClientRect(h,&mut client)==0{return false}
                let mut top=NativePoint{x:client.left,y:client.top};let mut bottom=NativePoint{x:client.right,y:client.bottom};
                if ClientToScreen(h,&mut top)==0||ClientToScreen(h,&mut bottom)==0{return false}
                let m=info.monitor;
                if super::client_covers_monitor([top.x,top.y,bottom.x,bottom.y],[m.left,m.top,m.right,m.bottom]){return true}
                // Never try to resize a still-maximized HWND into fullscreen:
                // the state machine has already requested restoration first.
                if IsZoomed(h)!=0{return false}
                let style=GetWindowLongPtrW(h,GWL_STYLE);let ex=GetWindowLongPtrW(h,GWL_EXSTYLE);
                let trimmed=style&!FRAME_BITS;let ex_trimmed=ex&!EX_FRAME_BITS;
                if trimmed!=style||ex_trimmed!=ex {
                    if self.normal.is_none(){return false}
                    // Capture normal bits before entering/keep winit in
                    // charge of all other styles; remove only residual frame.
                    if trimmed!=style{SetWindowLongPtrW(h,GWL_STYLE,trimmed);}
                    if ex_trimmed!=ex{SetWindowLongPtrW(h,GWL_EXSTYLE,ex_trimmed);}
                    self.changed=true;
                }
                let width=m.right.saturating_sub(m.left);let height=m.bottom.saturating_sub(m.top);
                if width<=0||height<=0{return false}
                SetWindowPos(h,0,m.left,m.top,width,height,SWP_FLAGS);
                false // Recheck the actual client bounds after Windows resize.
            }
        }
        pub(super) fn restore_frame(&mut self,frame:&eframe::Frame){
            if !self.changed{return}
            let Some((normal,normal_ex))=self.normal else{return};
            let Some(h)=hwnd(frame) else{return};
            unsafe{
                let s=GetWindowLongPtrW(h,GWL_STYLE);let ex=GetWindowLongPtrW(h,GWL_EXSTYLE);
                let restored=(s&!FRAME_BITS)|normal;let restored_ex=(ex&!EX_FRAME_BITS)|normal_ex;
                if s!=restored{SetWindowLongPtrW(h,GWL_STYLE,restored);}
                if ex!=restored_ex{SetWindowLongPtrW(h,GWL_EXSTYLE,restored_ex);}
                if s!=restored||ex!=restored_ex{SetWindowPos(h,0,0,0,0,0,SWP_FLAGS|0x0001|0x0002);}
            }
            self.changed=false;
        }
    }

}
#[cfg(windows)] pub use win::maximize;
#[cfg(not(windows))] pub fn maximize<T>(_: &T) -> bool { true }


/// A deliberately bounded transition: restore the ordinary maximized
/// window first, then request true borderless fullscreen on a later
/// frame. Exit fullscreen first, then restore prior normal maximize state.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum FullscreenPhase{Normal,Unmaximize,Entering,Full,Leaving,RestoreMax}
#[derive(Default)]
#[cfg(not(windows))]
struct NativeFullscreen;
#[cfg(windows)]
use win::NativeFullscreen;
pub struct FullscreenController{
    phase:FullscreenPhase,restore_maximized:bool,since:f64,next_probe:f64,probes:u8,last_native_max:Option<bool>,native:NativeFullscreen
}
impl Default for FullscreenController{fn default()->Self{Self{phase:FullscreenPhase::Normal,restore_maximized:false,since:0.,next_probe:0.,probes:0,last_native_max:None,native:NativeFullscreen::default()}}}
fn transition_id()->Id{Id::new("native-fullscreen-transition")}
pub fn client_covers_monitor(client:[i32;4],monitor:[i32;4])->bool{
    client[2]>client[0]&&client[3]>client[1]&&monitor[2]>monitor[0]&&monitor[3]>monitor[1]&&client.iter().zip(monitor).all(|(a,b)|a.abs_diff(b)<=1)
}
impl FullscreenController{
    pub fn active(&self)->bool{self.phase!=FullscreenPhase::Normal}
    pub fn selected(&self)->bool{matches!(self.phase,FullscreenPhase::Unmaximize|FullscreenPhase::Entering|FullscreenPhase::Full)}
    fn native_restored(&self)->bool{
        #[cfg(windows)]{self.last_native_max==Some(false)}
        #[cfg(not(windows))]{self.last_native_max!=Some(true)}
    }
    fn native_maximized(&self)->bool{
        #[cfg(windows)]{self.last_native_max==Some(true)}
        #[cfg(not(windows))]{self.last_native_max!=Some(false)}
    }
    fn transition(&mut self,ctx:&Context,next:FullscreenPhase){
        self.phase=next;self.since=ctx.input(|i|i.time);
        ctx.data_mut(|d|d.insert_temp(transition_id(),self.active()));
        if self.active(){ctx.request_repaint_after(std::time::Duration::from_millis(30));}
    }
    fn restore_normal(&mut self,ctx:&Context){
        if self.restore_maximized{ctx.send_viewport_cmd(ViewportCommand::Maximized(true));self.transition(ctx,FullscreenPhase::RestoreMax);}
        else{self.transition(ctx,FullscreenPhase::Normal);}
    }
    pub fn toggle(&mut self,ctx:&Context){
        match self.phase{
            FullscreenPhase::Normal=>{
                self.restore_maximized=ctx.input(|i|i.viewport().maximized==Some(true))||self.last_native_max==Some(true);
                if self.restore_maximized||!self.native_restored(){ctx.send_viewport_cmd(ViewportCommand::Maximized(false));self.transition(ctx,FullscreenPhase::Unmaximize);}
                else{ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));self.transition(ctx,FullscreenPhase::Entering);}
            }
            FullscreenPhase::Unmaximize=>self.restore_normal(ctx),
            FullscreenPhase::Entering|FullscreenPhase::Full=>{
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));self.transition(ctx,FullscreenPhase::Leaving);
            }
            FullscreenPhase::Leaving|FullscreenPhase::RestoreMax=>{} // no overlapping OS transitions
        }
    }
    fn advance(&mut self,ctx:&Context){
        let (now,max,full)=ctx.input(|i|(i.time,i.viewport().maximized,i.viewport().fullscreen));
        let elapsed=(now-self.since).max(0.);
        match self.phase{
            FullscreenPhase::Normal=>{},
            FullscreenPhase::Unmaximize=>{
                if max==Some(false)&&self.native_restored(){ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));self.transition(ctx,FullscreenPhase::Entering);}
                else if elapsed>=2.0{self.restore_normal(ctx);}
            }
            FullscreenPhase::Entering=>{
                if full==Some(true){self.transition(ctx,FullscreenPhase::Full);self.next_probe=now+0.12;self.probes=0;}
                else if elapsed>=2.0{ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));self.transition(ctx,FullscreenPhase::Leaving);}
            }
            FullscreenPhase::Full=>{
                if full==Some(false){self.restore_normal(ctx);}
            }
            FullscreenPhase::Leaving=>{
                if full==Some(false){self.restore_normal(ctx);}
                else if elapsed>=2.0{
                    // OS still reports fullscreen: retain selected state
                    // and permit a subsequent explicit exit attempt.
                    self.transition(ctx,FullscreenPhase::Full);self.next_probe=now+0.12;self.probes=0;
                }
            }
            FullscreenPhase::RestoreMax=>{
                if (max==Some(true)&&self.native_maximized())||elapsed>=2.0{self.transition(ctx,FullscreenPhase::Normal);}
            }
        }
        if matches!(self.phase,FullscreenPhase::Unmaximize|FullscreenPhase::Entering|FullscreenPhase::Leaving|FullscreenPhase::RestoreMax){
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
    }
    #[cfg(windows)]
    pub fn update(&mut self,ctx:&Context,frame:&eframe::Frame){
        self.last_native_max=self.native.actual_maximized(frame);
        if self.phase==FullscreenPhase::Normal{self.native.capture_normal(frame);}
        if matches!(self.phase,FullscreenPhase::Leaving|FullscreenPhase::Full)&&ctx.input(|i|i.viewport().fullscreen==Some(false)){
            self.native.restore_frame(frame);
        }
        self.advance(ctx);
        if self.phase==FullscreenPhase::Full&&self.probes<4{
            let now=ctx.input(|i|i.time);
            if now>=self.next_probe{
                self.probes+=1;
                if self.native.verify_and_repair(frame){self.probes=4;}
                else{self.next_probe=now+0.12;}
            }
            if self.probes<4{ctx.request_repaint_after(std::time::Duration::from_millis(120));}
        }
    }
    #[cfg(not(windows))]
    pub fn update<T>(&mut self,ctx:&Context,_:&T){self.advance(ctx);}
}

// Keep the normal minimum 1280×720, proportionally reducing it on small
// logical screens to avoid unreachable controls, with room for taskbar.
pub const NORMAL_MIN: egui::Vec2 = egui::vec2(1280.,720.);
pub fn safe_minimum(monitor: Option<egui::Vec2>) -> egui::Vec2 {
    let Some(size)=monitor.filter(|s|s.is_finite()&&s.x>0.&&s.y>0.) else{return NORMAL_MIN};
    let usable=egui::vec2((size.x-48.).max(1.),(size.y-48.).max(1.));
    let factor=(usable.x/NORMAL_MIN.x).min(usable.y/NORMAL_MIN.y).min(1.);
    NORMAL_MIN*factor
}
pub fn update_minimum(ctx:&Context) {
    let monitor=ctx.input(|i|i.viewport().monitor_size);
    let minimum=safe_minimum(monitor);
    let id=Id::new("native-window-minimum");
    let old=ctx.data(|d|d.get_temp::<egui::Vec2>(id));
    if old!=Some(minimum) {
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(minimum));
        ctx.data_mut(|d|d.insert_temp(id,minimum));
    }
}

const EDGE: f32 = 6.0;
const CORNER: f32 = 14.0;
fn edge_latch() -> Id { Id::new("native-resize-latch") }

/// Classifies only the outer strip in logical points. A corner can be reached
/// along either adjacent edge. The central drawable region is never involved.
fn edge_direction(rect: Rect, p: Pos2) -> Option<ResizeDirection> {
    use ResizeDirection::*;
    if !rect.is_finite() || !p.x.is_finite() || !p.y.is_finite() || !rect.contains(p) { return None; }
    let (l, r, t, b) = (p.x-rect.left(),rect.right()-p.x,p.y-rect.top(),rect.bottom()-p.y);
    if l<=EDGE && t<=CORNER || t<=EDGE && l<=CORNER { Some(NorthWest) }
    else if r<=EDGE && t<=CORNER || t<=EDGE && r<=CORNER { Some(NorthEast) }
    else if l<=EDGE && b<=CORNER || b<=EDGE && l<=CORNER { Some(SouthWest) }
    else if r<=EDGE && b<=CORNER || b<=EDGE && r<=CORNER { Some(SouthEast) }
    else if l<=EDGE { Some(West) }
    else if r<=EDGE { Some(East) }
    else if t<=EDGE { Some(North) }
    else if b<=EDGE { Some(South) }
    else { None }
}
fn resize_cursor(direction: ResizeDirection) -> CursorIcon {
    use ResizeDirection::*;
    match direction {
        North|South => CursorIcon::ResizeVertical,
        East|West => CursorIcon::ResizeHorizontal,
        NorthWest|SouthEast => CursorIcon::ResizeNwSe,
        NorthEast|SouthWest => CursorIcon::ResizeNeSw,
    }
}
fn restored(ctx: &Context) -> bool {
    ctx.input(|i| !i.viewport().maximized.unwrap_or(false) && !i.viewport().fullscreen.unwrap_or(false))
}
/// Call once before canvas input. True means the outer edge owns this pointer
/// now, so the caller must avoid initiating a canvas action/cursor. A drag that
/// began on the canvas stays on the canvas even if it later reaches an edge.
pub fn resize_edges(ctx: &Context) -> bool {
    if !restored(ctx) {
        ctx.data_mut(|d| d.remove::<ResizeDirection>(edge_latch()));
        return false;
    }
    let (pos, pressed, down, any_down, released) = ctx.input(|i| (
        i.pointer.hover_pos().or(i.pointer.interact_pos()),
        i.pointer.button_pressed(PointerButton::Primary),
        i.pointer.button_down(PointerButton::Primary),
        i.pointer.any_down(),
        i.pointer.any_released(),
    ));
    let latched = ctx.data(|d| d.get_temp::<ResizeDirection>(edge_latch()));
    if let Some(direction) = latched {
        if down {
            ctx.set_cursor_icon(resize_cursor(direction));
            return true;
        }
        // The release is part of the resize interaction too; don't turn it
        // into a drawing input if the OS ended its interactive resize loop.
        ctx.data_mut(|d| d.remove::<ResizeDirection>(edge_latch()));
        return true;
    }
    if (any_down || released) && !pressed { return false; }
    let Some(direction) = pos.and_then(|p| edge_direction(ctx.screen_rect(), p)) else { return false; };
    ctx.set_cursor_icon(resize_cursor(direction));
    if pressed {
        ctx.data_mut(|d| d.insert_temp(edge_latch(),direction));
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
    true
}

/// Use an exclusive, otherwise-empty custom title-bar rectangle. A click is
/// harmless; primary dragging requests the native window drag and a primary
/// double-click toggles normal maximize/restore, independently of F11.
pub fn drag_region(ui: &mut Ui, rect: Rect) -> Response {
    let response = ui.interact(rect, ui.id().with(("native-title-drag",rect.min.x.to_bits(),rect.min.y.to_bits())), Sense::click_and_drag());
    let ctx = ui.ctx();
    let (fullscreen,maximized) = ctx.input(|i| (i.viewport().fullscreen.unwrap_or(false),i.viewport().maximized.unwrap_or(false)));
    let resizing = ctx.data(|d| d.get_temp::<ResizeDirection>(edge_latch()).is_some());
    let edge_press = restored(ctx) && ctx.input(|i| i.pointer.press_origin()).and_then(|p|edge_direction(ctx.screen_rect(),p)).is_some();
    let transitioning=ctx.data(|d|d.get_temp::<bool>(transition_id()).unwrap_or(false));
    if !fullscreen && !transitioning && !resizing && !edge_press {
        if response.double_clicked_by(PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        } else if response.drag_started_by(PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2,vec2,Event,Modifiers,RawInput,ViewportId};
    fn viewport() -> Rect { Rect::from_min_size(pos2(0.,0.),vec2(800.,600.)) }
    #[test]
    fn fullscreen_geometry_uses_physical_monitor_not_work_area() {
        assert!(client_covers_monitor([0,0,1920,1080],[0,0,1920,1080]));
        // Actual reported symptom: client ends at taskbar work area y1032.
        assert!(!client_covers_monitor([0,0,1920,1032],[0,0,1920,1080]));
        assert!(!client_covers_monitor([7,0,1913,1072],[0,0,1920,1080]));
        assert!(client_covers_monitor([-2560,-120,0,1320],[-2560,-120,0,1320]));
        assert!(client_covers_monitor([0,0,1919,1079],[0,0,1920,1080]));
        assert!(!client_covers_monitor([0,0,0,0],[0,0,1920,1080]));
    }
    fn full_frame(c:&mut FullscreenController,ctx:&Context,max:bool,full:bool,time:f64,toggle:bool)->Vec<ViewportCommand>{
        let mut raw=input(vec![],max,full);raw.time=Some(time);
        let out=ctx.run(raw,|ctx|{if toggle{c.toggle(ctx)}else{c.advance(ctx)}});
        out.viewport_output[&ViewportId::ROOT].commands.clone()
    }
    #[test]
    fn fullscreen_restore_enter_exit_restore_maximize_in_order(){
        let ctx=Context::default();let mut c=FullscreenController::default();
        let first=full_frame(&mut c,&ctx,true,false,0.,true);
        assert!(first.contains(&ViewportCommand::Maximized(false)));
        assert!(!first.contains(&ViewportCommand::Fullscreen(true)));assert!(c.active()&&c.selected());
        let waiting=full_frame(&mut c,&ctx,true,false,0.1,false);
        assert!(!waiting.contains(&ViewportCommand::Fullscreen(true)));
        c.last_native_max=Some(true);let waiting=full_frame(&mut c,&ctx,false,false,0.15,false);assert!(!waiting.contains(&ViewportCommand::Fullscreen(true)));
        c.last_native_max=Some(false);let enter=full_frame(&mut c,&ctx,false,false,0.2,false);
        assert!(enter.contains(&ViewportCommand::Fullscreen(true)));assert!(!enter.contains(&ViewportCommand::Maximized(true)));
        let full=full_frame(&mut c,&ctx,false,true,0.3,false);
        assert!(c.selected());assert!(!full.contains(&ViewportCommand::Maximized(true)));
        let exit=full_frame(&mut c,&ctx,false,true,0.4,true);
        assert!(exit.contains(&ViewportCommand::Fullscreen(false)));assert!(!exit.contains(&ViewportCommand::Maximized(true)));assert!(c.active()&&!c.selected());
        let waiting=full_frame(&mut c,&ctx,false,true,0.5,false);
        assert!(!waiting.contains(&ViewportCommand::Maximized(true)));
        let restore=full_frame(&mut c,&ctx,false,false,0.6,false);
        assert!(restore.contains(&ViewportCommand::Maximized(true)));
        c.last_native_max=Some(true);let _=full_frame(&mut c,&ctx,true,false,0.7,false);assert!(!c.active());
    }
    #[test]
    fn fullscreen_restored_window_does_not_maximize_on_exit(){
        let ctx=Context::default();let mut c=FullscreenController::default();
        let enter=full_frame(&mut c,&ctx,false,false,0.,true);
        assert!(enter.contains(&ViewportCommand::Fullscreen(true)));assert!(!enter.contains(&ViewportCommand::Maximized(false)));
        let _=full_frame(&mut c,&ctx,false,true,0.2,false);
        let exit=full_frame(&mut c,&ctx,false,true,0.3,true);assert!(exit.contains(&ViewportCommand::Fullscreen(false)));
        let normal=full_frame(&mut c,&ctx,false,false,0.4,false);
        assert!(!normal.contains(&ViewportCommand::Maximized(true)));assert!(!c.active());
    }
    #[test]
    fn fullscreen_timeout_and_double_toggle_never_stack_commands(){
        let ctx=Context::default();let mut c=FullscreenController::default();
        let _=full_frame(&mut c,&ctx,true,false,0.,true);
        let aborted=full_frame(&mut c,&ctx,true,false,2.1,false);
        assert!(aborted.contains(&ViewportCommand::Maximized(true)));assert!(!aborted.contains(&ViewportCommand::Fullscreen(true)));
        let _=full_frame(&mut c,&ctx,true,false,2.2,false);assert!(!c.active());
        let _=full_frame(&mut c,&ctx,false,false,3.,true);
        let cancelled=full_frame(&mut c,&ctx,false,false,3.1,true);
        assert!(cancelled.contains(&ViewportCommand::Fullscreen(false)));
        let blocked=full_frame(&mut c,&ctx,false,false,3.2,true);
        assert!(!blocked.contains(&ViewportCommand::Fullscreen(true)));
        let _=full_frame(&mut c,&ctx,false,false,3.3,false);assert!(!c.active());
    }
    #[test]
    fn eight_resize_directions_and_center() {
        use ResizeDirection::*;
        let r=viewport();
        for (p,d) in [(pos2(0.,0.),NorthWest),(pos2(799.,0.),NorthEast),(pos2(0.,599.),SouthWest),
            (pos2(799.,599.),SouthEast),(pos2(400.,2.),North),(pos2(400.,598.),South),
            (pos2(2.,300.),West),(pos2(798.,300.),East),(pos2(10.,2.),NorthWest)] {
            assert_eq!(edge_direction(r,p),Some(d));
        }
        assert_eq!(edge_direction(r,pos2(400.,300.)),None);
        assert_eq!(edge_direction(r,pos2(8.,300.)),None);
        assert_eq!(edge_direction(r,pos2(-1.,300.)),None);
    }
    fn input(events:Vec<Event>,maximized:bool,fullscreen:bool)->RawInput{
        let mut i=RawInput{screen_rect:Some(viewport()),events,..Default::default()};
        let v=i.viewports.get_mut(&ViewportId::ROOT).unwrap();
        v.maximized=Some(maximized);v.fullscreen=Some(fullscreen);i
    }
    fn click(p:Pos2,pressed:bool)->Event{Event::PointerButton{pos:p,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE}}
    #[test]
    fn resize_command_only_after_press_on_restored_edge() {
        let ctx=Context::default();let edge=pos2(1.,300.);
        for state in [(true,false),(false,true)] {
            let out=ctx.run(input(vec![Event::PointerMoved(edge)],state.0,state.1),|c|assert!(!resize_edges(c)));
            assert!(!out.viewport_output[&ViewportId::ROOT].commands.iter().any(|c|matches!(c,ViewportCommand::BeginResize(_))));
        }
        let out=ctx.run(input(vec![Event::PointerMoved(edge)],false,false),|c|assert!(resize_edges(c)));
        assert!(!out.viewport_output[&ViewportId::ROOT].commands.iter().any(|c|matches!(c,ViewportCommand::BeginResize(_))));
        let out=ctx.run(input(vec![click(edge,true)],false,false),|c|assert!(resize_edges(c)));
        assert!(out.viewport_output[&ViewportId::ROOT].commands.iter().any(|c|matches!(c,ViewportCommand::BeginResize(ResizeDirection::West))));
        let out=ctx.run(input(vec![click(edge,false)],false,false),|c|assert!(resize_edges(c)));
        assert!(!out.viewport_output[&ViewportId::ROOT].commands.iter().any(|c|matches!(c,ViewportCommand::BeginResize(_))));
    }
    #[test]
    fn canvas_drag_crossing_edge_is_not_stolen() {
        let ctx=Context::default();let center=pos2(400.,300.);let edge=pos2(2.,300.);
        let _=ctx.run(input(vec![Event::PointerMoved(center),click(center,true)],false,false),|c|assert!(!resize_edges(c)));
        let out=ctx.run(input(vec![Event::PointerMoved(edge)],false,false),|c|assert!(!resize_edges(c)));
        assert!(!out.viewport_output[&ViewportId::ROOT].commands.iter().any(|c|matches!(c,ViewportCommand::BeginResize(_))));
        let _=ctx.run(input(vec![click(edge,false)],false,false),|c|assert!(!resize_edges(c)));
    }
    #[test]
    fn title_primary_drag_and_double_click_issue_native_commands() {
        let area=Rect::from_min_max(pos2(20.,10.),pos2(600.,50.));
        let show=|c:&Context|{egui::CentralPanel::default().show(c,|ui|{let _=drag_region(ui,area);});};
        let ctx=Context::default();let p=pos2(100.,25.);
        let _=ctx.run(input(vec![Event::PointerMoved(p)],false,false),show);
        let pressed=ctx.run(input(vec![click(p,true)],false,false),show);
        assert!(!pressed.viewport_output[&ViewportId::ROOT].commands.iter().any(|c|matches!(c,ViewportCommand::StartDrag)));
        let moving=ctx.run(input(vec![Event::PointerMoved(pos2(140.,25.))],false,false),show);
        assert!(moving.viewport_output[&ViewportId::ROOT].commands.iter().any(|c|matches!(c,ViewportCommand::StartDrag)));
        let ctx=Context::default();let _=ctx.run(input(vec![Event::PointerMoved(p)],false,false),show);
        for _ in 0..1 {let _=ctx.run(input(vec![click(p,true)],false,false),show);let _=ctx.run(input(vec![click(p,false)],false,false),show);}
        let _=ctx.run(input(vec![click(p,true)],false,false),show);
        let second=ctx.run(input(vec![click(p,false)],false,false),show);
        assert!(second.viewport_output[&ViewportId::ROOT].commands.iter().any(|c|matches!(c,ViewportCommand::Maximized(true))));
    }
    #[test]
    fn title_and_controls_are_disjoint_and_fullscreen_does_not_toggle() {
        let ctx=Context::default();let drag=Rect::from_min_max(pos2(10.,10.),pos2(650.,45.));
        let controls=Rect::from_min_max(pos2(660.,10.),pos2(790.,45.));
        assert!(!drag.intersects(controls));
        let show=|c:&Context|{egui::CentralPanel::default().show(c,|ui|{let _=drag_region(ui,drag);let _=ui.interact(controls,ui.id().with("controls"),Sense::click());});};
        let _=ctx.run(input(vec![],false,true),show);
        for events in [vec![Event::PointerMoved(pos2(100.,25.)),click(pos2(100.,25.),true)],
            vec![Event::PointerMoved(pos2(140.,25.))],vec![click(pos2(140.,25.),false)]] {
            let out=ctx.run(input(events,false,true),show);
            assert!(!out.viewport_output[&ViewportId::ROOT].commands.iter().any(|c|matches!(c,ViewportCommand::StartDrag|ViewportCommand::Maximized(_))));
        }
    }
}

#[cfg(test)]
#[test]
fn normal_minimum_is_1280_by_720_and_smaller_monitors_keep_controls_reachable(){
    assert_eq!(safe_minimum(None),NORMAL_MIN);
    assert_eq!(safe_minimum(Some(egui::vec2(1920.,1080.))),NORMAL_MIN);
    let small=safe_minimum(Some(egui::vec2(1280.,720.)));
    assert!(small.x<1280.&&small.y<720.);
    assert!((small.x/small.y-16./9.).abs()<0.0001);
    let ctx=Context::default();let mut input=egui::RawInput::default();
    input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().monitor_size=Some(egui::vec2(1920.,1080.));
    let out=ctx.run(input,update_minimum);
    assert!(out.viewport_output[&egui::ViewportId::ROOT].commands.contains(&ViewportCommand::MinInnerSize(NORMAL_MIN)));
}
