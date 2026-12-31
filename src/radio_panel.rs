//! Pure compact toolbar UI. It doesn't connect to a radio stream; it sends
//! explicit user actions to the independent background radio player.
use egui::*;
use crate::ui::palette;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PanelPhase { Stopped, Buffering, Playing, Paused, Error }
pub struct PanelState<'a>{
    pub phase: PanelPhase,
    pub title: Option<&'a str>,
    pub error: Option<&'a str>,
    pub volume: f32,
}
#[derive(Default,Debug,PartialEq)]
pub struct PanelActions { pub play:bool,pub pause:bool,pub stop:bool,pub volume:Option<f32>,pub copied:bool }
#[allow(dead_code)]
pub struct PanelLayout { pub rect:Rect,pub logo:Rect,pub play:Rect,pub pause:Rect,pub stop:Rect,pub copy:Rect,pub slider:Rect,pub title:Rect,pub source:Rect,pub actions:PanelActions }

// Epaint's feathered outline is retained underneath the inset gradient
// mesh, so these tiny icons remain smooth at fractional display scaling.
fn gradient_tones(enabled:bool,dark:bool)->(Color32,Color32){
    match(dark,enabled){
      (false,true)=>(Color32::from_gray(115),Color32::from_gray(80)),
      (false,false)=>(Color32::from_gray(190),Color32::from_gray(169)),
      (true,true)=>(Color32::from_gray(205),Color32::from_gray(160)),
      (true,false)=>(Color32::from_gray(100),Color32::from_gray(78)),
    }
}
fn gradient_gray(top:Color32,bottom:Color32,t:f32)->Color32{
    Color32::from_gray((top.r()as f32+(bottom.r()as f32-top.r()as f32)*t.clamp(0.,1.)).round()as u8)
}
fn gradient_icon(p:&Painter,points:Vec<Pos2>,enabled:bool,dark:bool){
    let (top,bottom)=gradient_tones(enabled,dark);
    let mix=|t:f32|gradient_gray(top,bottom,t);
    let center=points.iter().fold(Vec2::ZERO,|sum,x|sum+x.to_vec2())/points.len()as f32;
    let lo=points.iter().map(|p|p.y).fold(f32::INFINITY,f32::min);
    let hi=points.iter().map(|p|p.y).fold(f32::NEG_INFINITY,f32::max);
    p.add(Shape::convex_polygon(points.clone(),mix(0.5),Stroke::NONE));
    let mut mesh=egui::Mesh::default();
    // Inset by 0.35 logical px from the AA silhouette, rather than
    // drawing a hard mesh over its feathered outside edge.
    for point in &points{
      let toward=center-point.to_vec2();let inset=if toward.length()>0.5{toward.normalized()*0.35}else{Vec2::ZERO};
      mesh.colored_vertex(*point+inset,mix(((point.y-lo)/(hi-lo).max(0.001)).clamp(0.,1.)));
    }
    for i in 1..points.len()-1{mesh.add_triangle(0,i as u32,(i+1)as u32);}
    p.add(Shape::mesh(mesh));
}
fn round_icon(p:&Painter,r:Rect,radius:f32,enabled:bool,dark:bool){
    let mut points=Vec::with_capacity(20);
    for (c,a) in [(r.right_top()-vec2(radius,-radius),-std::f32::consts::FRAC_PI_2),(r.right_bottom()-vec2(radius,radius),0.),(r.left_bottom()+vec2(radius,-radius),std::f32::consts::FRAC_PI_2),(r.left_top()+vec2(radius,radius),std::f32::consts::PI)]{
      for step in 0..=4{let angle=a+std::f32::consts::FRAC_PI_2*step as f32/4.;points.push(c+vec2(angle.cos(),angle.sin())*radius);}
    }
    gradient_icon(p,points,enabled,dark);
}
/// Fine copy outline uses the exact neutral transport gradient, with
/// an antialiased base and subtle shaded contour on top.
fn copy_outline(p:&Painter,r:Rect,dark:bool,enabled:bool){
    let (top,bottom)=gradient_tones(enabled,dark);
    let radius=1.7;
    p.rect_stroke(r,radius,Stroke::new(1.2_f32,gradient_gray(top,bottom,0.5)));
    let mut corners=Vec::new();
    for (c,a) in [(r.right_top()-vec2(radius,-radius),-std::f32::consts::FRAC_PI_2),(r.right_bottom()-vec2(radius,radius),0.),(r.left_bottom()+vec2(radius,-radius),std::f32::consts::FRAC_PI_2),(r.left_top()+vec2(radius,radius),std::f32::consts::PI)]{
      for k in 0..=4{let theta=a+std::f32::consts::FRAC_PI_2*k as f32/4.;corners.push(c+vec2(theta.cos(),theta.sin())*radius);}
    }
    for i in 0..corners.len(){
      let a=corners[i];let b=corners[(i+1)%corners.len()];
      let count=(a.distance(b)/1.5).ceil().max(1.)as u32;
      for k in 0..count{let x=a.lerp(b,k as f32/count as f32);let y=a.lerp(b,(k+1)as f32/count as f32);
         let t=((x.y+y.y)*0.5-r.top())/r.height();
         p.line_segment([x,y],Stroke::new(1.0_f32,gradient_gray(top,bottom,t)));
      }
    }
}
fn control(ui:&mut Ui,rect:Rect,id:&str,enabled:bool,tip:&str,kind:&str)->Response{
    let p=ui.painter();
    let pal=palette(ui.ctx());
    let response=ui.interact(rect,ui.make_persistent_id(("radio-panel",id)),if enabled{Sense::click()}else{Sense::hover()});
    if enabled&&response.hovered(){p.rect_filled(rect,7.,pal.active);}
    let dark=ui.ctx().style().visuals.dark_mode;
    let center=rect.center();
    match kind {
      "play"=>gradient_icon(p,vec![center+vec2(-5.,-7.),center+vec2(7.,0.),center+vec2(-5.,7.)],enabled,dark),
      "pause"=>{round_icon(p,Rect::from_center_size(center-vec2(3.,0.),vec2(3.5,14.)),1.,enabled,dark);round_icon(p,Rect::from_center_size(center+vec2(3.,0.),vec2(3.5,14.)),1.,enabled,dark)},
      "stop"=>round_icon(p,Rect::from_center_size(center,vec2(14.,14.)),2.,enabled,dark),
      "check"=>{p.line_segment([center+vec2(-5.,0.),center+vec2(-1.,4.)],Stroke::new(1.8_f32,pal.blue));p.line_segment([center+vec2(-1.,4.),center+vec2(6.,-5.)],Stroke::new(1.8_f32,pal.blue));},
      _=>{
          copy_outline(p,Rect::from_center_size(center+vec2(-1.5,-1.5),vec2(9.5,9.8)),dark,enabled);
          p.rect_filled(Rect::from_center_size(center+vec2(1.5,1.5),vec2(9.5,9.8)),2.,if ui.ctx().style().visuals.dark_mode{pal.panel}else{Color32::WHITE});
          copy_outline(p,Rect::from_center_size(center+vec2(1.5,1.5),vec2(9.5,9.8)),dark,enabled);
      }
    };
    if tip.is_empty()||response.clicked(){response}else{response.on_hover_text(tip)}
}

pub struct RadioLogo{texture:TextureHandle,px:u32}
impl RadioLogo{
    pub fn new(ctx:&Context)->Self{let px=logo_px(ctx);Self{texture:load_logo(ctx,px),px}}
    fn ensure(&mut self,ctx:&Context){let px=logo_px(ctx);if px!=self.px{self.texture=load_logo(ctx,px);self.px=px;}}
}
fn logo_px(ctx:&Context)->u32{(32.*ctx.pixels_per_point()).round().clamp(1.,256.) as u32}
/// The exact user-provided static station emblem, preserving 1:1 aspect;
/// apply coverage only to the UI's soft rounded corners.
fn logo_image(px:u32)->ColorImage {
    let mut image=image::load_from_memory(include_bytes!("../assets/njoy-logo-384.png")).expect("bundled NJOY logo").resize_exact(px,px,image::imageops::FilterType::Lanczos3).to_rgba8();
    let radius=px as f32*0.18;
    for(y,row)in image.rows_mut().enumerate(){for(x,p)in row.enumerate(){
      let dx=(radius-(x as f32+0.5)).max((x as f32+0.5)-(px as f32-radius)).max(0.);
      let dy=(radius-(y as f32+0.5)).max((y as f32+0.5)-(px as f32-radius)).max(0.);
      p.0[3]=((radius+0.5-(dx*dx+dy*dy).sqrt()).clamp(0.,1.)*255.).round() as u8;
    }}
    ColorImage::from_rgba_unmultiplied([px as usize;2],image.as_raw())
}
fn load_logo(ctx:&Context,px:u32)->TextureHandle{ctx.load_texture("njoy-static-logo",logo_image(px),TextureOptions::NEAREST)}

/// A manually painted elided single-row galley avoids egui Label's
/// automatic elision tooltip. No track hover popup at all; the copy
/// button retains the exact original text.
fn line_galley(ui:&Ui,rect:Rect,text:&str,size:f32,color:Color32,id:&str)->std::sync::Arc<egui::Galley>{
    let font=if id=="radio-title"{FontId::new(size,crate::about::title_font().family)}else{FontId::proportional(size)};
    let mut job=egui::text::LayoutJob::simple_singleline(text.to_owned(),font,color);
    job.wrap.max_width=(rect.width()-1.).max(1.);job.wrap.max_rows=1;job.wrap.break_anywhere=true;
    ui.fonts(|f|f.layout_job(job))
}
fn paint_line(ui:&mut Ui,rect:Rect,galley:std::sync::Arc<egui::Galley>,color:Color32,id:&str)->Response {
    let at=pos2(rect.center().x-galley.mesh_bounds.center().x,rect.center().y-galley.size().y*0.5);
    ui.painter().with_clip_rect(rect).galley(at,galley,color);
    ui.interact(rect,ui.make_persistent_id(id),Sense::hover())
}
fn title_line(ui:&mut Ui,rect:Rect,text:&str,size:f32,color:Color32,id:&str)->Response {
    let galley=line_galley(ui,rect,text,size,color,id);
    paint_line(ui,rect,galley,color,id)
}
/// Only the 101 exact one-percent steps are exposed in the toolbar.
pub fn volume_step(value:f32)->f32{ if value.is_finite(){(value.clamp(0.,1.)*100.).round()/100.}else{0.01} }
pub fn phase_label(phase:PanelPhase)->&'static str{
    match phase{PanelPhase::Stopped=>"",PanelPhase::Buffering=>"Подключение…",PanelPhase::Playing=>"Эфир",PanelPhase::Paused=>"Пауза",PanelPhase::Error=>"Ошибка подключения"}
}
pub fn show(ui:&mut Ui,state:&PanelState<'_>,logo:&mut RadioLogo)->PanelLayout{
    logo.ensure(ui.ctx());
    // Right-aligned header callers allocate this exact width from the
    // right edge. Measure the true font before allocation and animate
    // only this card, never the neighboring window/theme controls.
    let pal=palette(ui.ctx());
    let available=ui.available_width().min(780.).max(0.);
    let ppp=ui.ctx().pixels_per_point();
    let side=logo.px as f32/ppp;
    let session=matches!(state.phase,PanelPhase::Buffering|PanelPhase::Playing|PanelPhase::Paused);
    let title=state.title.filter(|s|session&&!s.trim().is_empty());
    let has_title=title.is_some();
    let track_only=state.phase==PanelPhase::Playing&&has_title;
    let status=if track_only{""}else{phase_label(state.phase)};
    let volume_w=if available>=570.{120.}else if available>=300.{82.}else{58.};
    let title_width=title.map(|title|ui.fonts(|f|{
        let g=f.layout_no_wrap(title.to_owned(),FontId::new(14.5,crate::about::title_font().family),pal.ink);
        g.size().x.max(g.mesh_bounds.max.x)
    })).unwrap_or(0.);
    let status_width=if status.is_empty(){0.}else{ui.fonts(|f|f.layout_no_wrap(status.to_owned(),FontId::proportional(10.5),pal.soft).size().x)};
    // Compact idle: logo + identical three transport buttons, nothing else.
    // A valid session reserves right-aligned gain. Actual metadata adds the
    // fourth equal-spaced button beside STOP plus a separate centered title.
    let base=side+93.+8.;
    let title_w=title_width.max(status_width);
    const OPTICAL_GAP:f32=12.6;
    const COPY_INK_HALF:f32=7.;
    const THUMB_RADIUS:f32=5.;
    // Reserve equal optical gaps from visible copy/slider boundaries,
    // including the farthest extent of the volume thumb.
    let metadata_pad=if has_title{(2.*OPTICAL_GAP+COPY_INK_HALF+THUMB_RADIUS-13.5-8.).max(2.)+2.}else{16.};
    let desired=(base+if has_title{28.}else{0.}+if title_w>0.{title_w+metadata_pad}else{0.}+if session{volume_w+8.}else{0.}).min(available);
    let id=Id::new("radio-card-width");
    let width=ui.ctx().animate_value_with_time(id,desired,0.20).clamp(base.min(available),available);
    if (width-desired).abs()>0.05{ui.ctx().request_repaint();}
    let(rect,_)=ui.allocate_exact_size(vec2(width,44.),Sense::hover());
    ui.painter().rect_filled(rect,9.,pal.panel);
    ui.painter().rect_stroke(rect,9.,Stroke::new(0.7_f32,pal.outline));
    let active=matches!(state.phase,PanelPhase::Buffering|PanelPhase::Playing);
    let logo_min=pos2(((rect.left()+6.)*ppp).round()/ppp,((rect.center().y-side/2.)*ppp).round()/ppp);
    let logo_rect=Rect::from_min_size(logo_min,vec2(side,side));
    ui.painter().image(logo.texture.id(),logo_rect,Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),Color32::WHITE);
    let play=Rect::from_min_size(pos2(logo_rect.right()+4.,rect.top()+5.),vec2(27.,34.));
    let pause=Rect::from_min_size(pos2(play.right()+1.,play.top()),vec2(27.,34.));
    let stop=Rect::from_min_size(pos2(pause.right()+1.,pause.top()),vec2(27.,34.));
    let mut actions=PanelActions::default();
    actions.play=control(ui,play,"play",!active,"Включить NJOY Radio","play").clicked()&&!active;
    actions.pause=control(ui,pause,"pause",active,"Пауза (возобновление с текущего эфира)","pause").clicked()&&active;
    let can_stop=active||state.phase==PanelPhase::Paused;
    actions.stop=control(ui,stop,"stop",can_stop,"Остановить радио","stop").clicked()&&can_stop;

    let empty=Rect::from_min_size(pos2(stop.right()+1.,rect.center().y),Vec2::ZERO);
    let show_volume=session&&rect.right()-stop.right()>=volume_w+16.;
    let slider=if show_volume{
        Rect::from_min_size(pos2(rect.right()-volume_w-8.,rect.center().y-11.),vec2(volume_w-32.,22.))
    }else{empty};
    let right=if show_volume{slider.left()-if has_title{THUMB_RADIUS+OPTICAL_GAP}else{8.}}else{rect.right()-8.};
    // All four control hitboxes have identical 27×34 dimensions, equal
    // one-point interbutton gaps, and common center. Copy appears only
    // for actual metadata in an active (including paused) radio session.
    let show_copy=has_title&&show_volume&&right-stop.right()>=35.;
    let copy=if show_copy{Rect::from_min_size(pos2(stop.right()+1.,stop.top()),stop.size())}else{empty};
    let content_left=if show_copy{copy.center().x+COPY_INK_HALF+OPTICAL_GAP}else{stop.right()+8.};
    let mut title_rect=empty;let mut source_rect=empty;
    if right-content_left>4.&&(show_volume||state.phase==PanelPhase::Error){
      if let Some(title)=title.filter(|_|show_copy){
        title_rect=Rect::from_min_max(pos2(content_left,rect.top()+4.),pos2(right,if track_only{rect.bottom()-4.}else{rect.center().y+1.}));
        let galley=line_galley(ui,title_rect,title,14.5,pal.ink,"radio-title");
        let _=paint_line(ui,title_rect,galley,pal.ink,"radio-title");
        if !status.is_empty(){source_rect=Rect::from_min_max(pos2(content_left,rect.center().y-1.),pos2(right,rect.bottom()-4.));}
      }else if !status.is_empty()&&!has_title{
        source_rect=Rect::from_min_max(pos2(content_left,rect.top()+4.),pos2(right,rect.bottom()-4.));
      }
      if source_rect.width()>4.{
        let response=title_line(ui,source_rect,status,10.5,pal.soft,"radio-status");
        if let Some(e)=state.error{response.on_hover_text(e);}
      }
    }
    let toast_id=Id::new("radio-track-copy-confirmation");
    let now=ui.ctx().input(|i|i.time);
    let toast_until=ui.ctx().data(|d|d.get_temp::<f64>(toast_id)).unwrap_or(0.);
    if show_copy{
      let tip=if now<toast_until{""}else{"Копировать название трека"};
      if control(ui,copy,"copy",true,tip,if now<toast_until{"check"}else{"copy"}).clicked(){
        ui.ctx().copy_text(title.unwrap().to_owned());
        ui.ctx().data_mut(|d|d.insert_temp(toast_id,now+1.8));
        actions.copied=true;
      }
      if actions.copied||now<toast_until{
        let message="Скопировано в буфер обмена";
        let width=ui.fonts(|f|f.layout_no_wrap(message.to_owned(),FontId::proportional(12.5),pal.ink).size().x)+40.;
        let size=vec2(width.max(190.),31.);
        let screen=ui.ctx().screen_rect();
        let cx=copy.center().x.clamp(screen.left()+size.x/2.+4.,screen.right()-size.x/2.-4.);
        let toast=Rect::from_center_size(pos2(cx,rect.bottom()+size.y/2.+12.),size);
        let painter=ui.ctx().layer_painter(LayerId::new(Order::Tooltip,toast_id));
        painter.rect_filled(toast,8.,pal.panel);
        painter.rect_stroke(toast,8.,Stroke::new(0.8_f32,pal.outline));
        let at=toast.left_center()+vec2(15.,0.);
        painter.line_segment([at+vec2(-4.,0.),at+vec2(-1.,3.)],Stroke::new(1.8_f32,pal.blue));
        painter.line_segment([at+vec2(-1.,3.),at+vec2(5.,-4.)],Stroke::new(1.8_f32,pal.blue));
        painter.text(toast.center()+vec2(8.,0.),Align2::CENTER_CENTER,message,FontId::proportional(12.5),pal.ink);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
      }
    }else if !session&&toast_until>now{ui.ctx().data_mut(|d|d.remove::<f64>(toast_id));}
    if show_volume{
    let val=volume_step(state.volume);
    let s=ui.interact(slider,ui.make_persistent_id("radio-volume"),Sense::click_and_drag());
    let raw=if s.clicked()||s.dragged()||s.drag_stopped()||s.is_pointer_button_down_on(){
        s.interact_pointer_pos().or_else(||ui.ctx().input(|i|i.pointer.interact_pos())).map(|p|((p.x-slider.left())/slider.width()).clamp(0.,1.))
    }else{None};
    if let Some(raw)=raw{actions.volume=Some(volume_step(raw));s.request_focus();}
    if s.has_focus(){ui.ctx().memory_mut(|m|m.set_focus_lock_filter(s.id,EventFilter{horizontal_arrows:true,vertical_arrows:true,..Default::default()}));}
    if s.has_focus()&&raw.is_none(){
      let step=ui.ctx().input(|i|{
        let n=i.num_presses(Key::ArrowRight)+i.num_presses(Key::ArrowUp);
        let m=i.num_presses(Key::ArrowLeft)+i.num_presses(Key::ArrowDown);
        n as f32-m as f32
      });
      if step!=0.{actions.volume=Some(volume_step(val+step/100.));}
    }
    let current=actions.volume.unwrap_or(val);
    // The effective volume and percent remain quantized; only the visual
    // thumb follows the continuous pointer during an intentional drag.
    // On release it immediately snaps to the actual one-percent value.
    let visual=if s.is_pointer_button_down_on(){raw.unwrap_or(current)}else{current};
    let y=slider.center().y;
    let x=slider.left()+slider.width()*visual;
    ui.painter().line_segment([pos2(slider.left(),y),pos2(slider.right(),y)],Stroke::new(3.0_f32,pal.outline));
    ui.painter().line_segment([pos2(slider.left(),y),pos2(x,y)],Stroke::new(3.0_f32,pal.blue));
    ui.painter().circle_filled(pos2(x,y),THUMB_RADIUS,pal.blue);
    ui.painter().text(pos2(slider.right()+4.,slider.center().y),Align2::LEFT_CENTER,format!("{}%",(current*100.).round() as u32),FontId::proportional(10.5),pal.soft);
    s.on_hover_text(format!("Громкость: {}%",(current*100.).round() as u32));
    }
    PanelLayout{rect,logo:logo_rect,play,pause,stop,copy,slider,title:title_rect,source:source_rect,actions}
}
