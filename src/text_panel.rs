use crate::ui::{card_for,palette,draw_icon};
use egui::*;

const PANEL_W:f32=415.;
const PANEL_H:f32=150.;
const MARGIN:f32=12.;
const TEXT_COLORS:[Color32;6]=[
 Color32::from_rgb(21,27,42),Color32::from_rgb(234,70,56),Color32::from_rgb(233,155,9),
 Color32::from_rgb(70,165,223),Color32::from_rgb(13,153,118),Color32::from_rgb(199,104,163)
];

pub struct PanelActions {
 pub changed:bool,pub color_pick:bool,pub delete:bool,pub undo:bool,pub redo:bool,
 pub rect:Rect
}
impl Default for PanelActions { fn default()->Self{Self{changed:false,color_pick:false,delete:false,undo:false,redo:false,rect:Rect::NOTHING}} }

// The panel owns exactly one finite-size rectangle. Every control is hit-tested
// and painted inside that rectangle; expanding font/size lists are separate popup
// layers. This prevents a horizontal child layout from absorbing the canvas height.
#[allow(clippy::too_many_arguments)]
pub fn format_panel(ctx:&Context,font:&mut String,size:&mut f32,color:&mut Color32,bold:&mut bool,italic:&mut bool,underline:&mut bool,font_names:&[String],text_custom:Color32,disabled:bool)->PanelActions{
 let mut a=PanelActions::default();
 let mut shown_popup:Option<PopupRequest>=None;
 let screen=ctx.screen_rect();
 let initial=pos2((screen.width()-PANEL_W).max(0.)/2.,75.);
 let position_id=Id::new("text-format-position-r10");
 let drag_id=Id::new("text-format-drag-r10");
 let constrain=|p:Pos2|pos2(p.x.clamp(screen.left(),(screen.right()-PANEL_W).max(screen.left())),p.y.clamp(screen.top(),(screen.bottom()-PANEL_H).max(screen.top())));
 let panel_pos=constrain(ctx.data_mut(|d|d.get_temp::<Pos2>(position_id)).unwrap_or(initial));
 let mut position_after=panel_pos;
 let area=Area::new(Id::new("text-format-panel-r7")).order(Order::Foreground)
  .fixed_pos(panel_pos).constrain(false).movable(false).show(ctx,|ui|{
   card_for(ctx).inner_margin(Margin::same(MARGIN)).show(ui,|ui|{
    if disabled{ui.disable()}
    let (panel,_)=ui.allocate_exact_size(vec2(PANEL_W-2.*MARGIN,PANEL_H-2.*MARGIN),Sense::hover());
    let at=|x,y,w,h|Rect::from_min_size(panel.min+vec2(x,y),vec2(w,h));
    // Only blank panel regions handle drag. Track the initial pointer
    // press and absolute displacement, not egui Area's per-frame pointer
    // delta, which can include movement from before a control click.
    if !disabled{
     for (n,r) in [at(238.,0.,153.,36.),at(82.,86.,309.,40.)].into_iter().enumerate(){
      let response=ui.interact(r,ui.id().with(("text-blank-drag",n)),Sense::drag());
      if response.drag_started(){if let Some(origin)=ctx.input(|i|i.pointer.press_origin()){ctx.data_mut(|d|d.insert_temp(drag_id,(panel_pos,origin)));}}
      if response.dragged(){if let (Some((start,origin)),Some(now))=(ctx.data_mut(|d|d.get_temp::<(Pos2,Pos2)>(drag_id)),ctx.input(|i|i.pointer.interact_pos())){position_after=constrain(start+(now-origin));ctx.request_repaint();}}
     }
    }

    // Row 1: six preset colors and one neutral checker-pattern custom swatch.
    for (n,c) in TEXT_COLORS.iter().copied().enumerate(){
     if swatch(ui,at(n as f32*34.,0.,32.,32.),Id::new(("text-swatch",n)),c,false,*color==c).clicked(){*color=c;a.changed=true;}
    }
    let custom_active=*color==text_custom&&!TEXT_COLORS.contains(color);
    if swatch(ui,at(6.*34.,0.,32.,32.),Id::new("text-custom-swatch"),text_custom,true,custom_active).clicked(){a.color_pick=true;}

    // Row 2: fixed 150-pixel font field and 80-pixel size field, with
    // independent scrolled popups. B/I/U and delete never change row width.
    let font_rect=at(0.,45.,150.,30.);
    let font_label=font.clone();
    if let Some(open)=dropdown(ui,font_rect,"text-font-field",&font_label,font_names.iter().map(String::as_str).collect(),font_names.iter().position(|f|f.as_str()==font.as_str()),false,disabled){
     shown_popup=Some(open);
    }
    let sizes:Vec<String>=(8..=128).map(|n|n.to_string()).collect();
    let idx=size.round().clamp(8.,128.) as usize-8;
    let size_label=format!("{:.0}",size);
    if let Some(open)=dropdown(ui,at(156.,45.,80.,30.),"text-size-field",&size_label,sizes.iter().map(String::as_str).collect(),Some(idx),true,disabled){
     shown_popup=Some(open);
    }
    for (n,(name,flag,tip)) in [("B",bold,"Жирный"),("I",italic,"Курсив"),("U",underline,"Подчёркнутый")].into_iter().enumerate(){
     if style_button(ui,at(242.+n as f32*37.,44.,34.,32.),name,*flag,tip).clicked(){*flag=!*flag;a.changed=true;}
    }
    if icon(ui,at(353.,44.,36.,32.),"Trash","Удалить текст").clicked(){a.delete=true;}

    // Row 3: undo/redo. Its empty right side and unused panel background
    // remain draggable through the Area's own movement interaction.
    if icon(ui,at(0.,88.,40.,38.),"Undo","Отменить").clicked(){a.undo=true;}
    if icon(ui,at(40.,88.,40.,38.),"Redo","Повторить").clicked(){a.redo=true;}
   });
  });
 a.rect=area.response.rect;ctx.data_mut(|d|d.insert_temp(position_id,position_after));
 // Render after the entire toolbar Area has been placed, using a distinct
 // interactive, higher order layer. A popup never shares the toolbar's
 // foreground z-index or its clip rectangle.
 if let Some(popup)=shown_popup{
  let centered=popup.centered;
  if let Some(chosen)=show_dropdown(ctx,popup){
   if centered{let value=(chosen+8) as f32;if *size!=value{*size=value;a.changed=true;}}
   else if let Some(f)=font_names.get(chosen){if *font!=*f{*font=f.clone();a.changed=true;}}
  }
 }
 a
}

fn swatch(ui:&mut Ui,r:Rect,id:Id,col:Color32,custom:bool,selected:bool)->Response{
 let response=ui.interact(r,ui.id().with(id),Sense::click());
 let t=palette(ui.ctx());let p=ui.painter();let mid=r.center();
 if selected||response.hovered(){p.circle_stroke(mid,13.5,Stroke::new(1.4_f32,t.blue));}
 if custom {
  p.circle_filled(mid,11.,Color32::WHITE);
  // The checker cells are clipped geometrically to the circular boundary.
  let circle:Vec<Pos2>=(0..48).map(|n|{let a=std::f32::consts::TAU*n as f32/48.;mid+vec2(a.cos(),a.sin())*11.}).collect();
  let cell=4.4;
  for y in 0..5{for x in 0..5{if (x+y)%2!=0{continue}let lo=mid+vec2((x as f32-2.5)*cell,(y as f32-2.5)*cell);let hi=lo+vec2(cell,cell);let mut poly=circle.clone();
   for (axis,edge,lower) in [(0,lo.x,true),(0,hi.x,false),(1,lo.y,true),(1,hi.y,false)]{
    poly=clip_poly(&poly,axis,edge,lower);if poly.is_empty(){break}
   }
   if poly.len()>=3{p.add(Shape::convex_polygon(poly,Color32::from_rgb(176,186,197),Stroke::NONE));}
  }}
  let checker_outline=if ui.ctx().style().visuals.dark_mode{Stroke::new(0.8_f32,t.outline)}else{Stroke::new(0.7_f32,Color32::from_gray(145))};p.circle_stroke(mid,11.,checker_outline);
 }else{p.circle_filled(mid,11.,col);p.circle_stroke(mid,11.,Stroke::new(0.7_f32,t.outline));}
 response.on_hover_text(if custom{"Выбрать цвет"}else{"Цвет текста"})
}
fn clip_poly(input:&[Pos2],axis:usize,edge:f32,lower:bool)->Vec<Pos2>{
 if input.is_empty(){return vec![]}let coord=|p:Pos2|if axis==0{p.x}else{p.y};let inside=|p:Pos2|if lower{coord(p)>=edge}else{coord(p)<=edge};
 let mut result=Vec::new();let mut prev=*input.last().unwrap();let mut prev_in=inside(prev);
 for &next in input{let next_in=inside(next);if next_in!=prev_in{let t=(edge-coord(prev))/(coord(next)-coord(prev));result.push(prev+(next-prev)*t);}if next_in{result.push(next)}prev=next;prev_in=next_in;}
 result
}
fn icon(ui:&mut Ui,r:Rect,name:&str,tip:&str)->Response{
 let t=palette(ui.ctx());let response=ui.interact(r,ui.id().with(("text-icon",name)),Sense::click());
 if response.hovered(){ui.painter().rect_filled(r.shrink(1.),10.,t.active);}
 draw_icon(ui.painter(),name,r.center(),21.,t.icon);response.on_hover_text(tip)
}
fn style_button(ui:&mut Ui,r:Rect,name:&str,active:bool,tip:&str)->Response{
 let t=palette(ui.ctx());let response=ui.interact(r,ui.id().with(("text-style",name)),Sense::click());
 ui.painter().rect_filled(r.shrink(1.),8.,if active||response.hovered(){t.active}else{t.control});
 let color=if active{t.blue}else if ui.ctx().style().visuals.dark_mode{t.ink}else{t.icon};let center=r.center();
 match name{
  "B"=>{let f=FontId::proportional(15.);ui.painter().text(center-vec2(0.35,0.),Align2::CENTER_CENTER,"B",f.clone(),color);ui.painter().text(center+vec2(0.35,0.),Align2::CENTER_CENTER,"B",f,color);},
  "I"=>{let mut job=egui::text::LayoutJob::default();let mut format=TextFormat::simple(FontId::proportional(15.),color);format.italics=true;job.append("I",0.,format);let galley=ui.painter().layout_job(job);let pos=center-galley.size()/2.;ui.painter().galley(pos,galley,color);},
  _=>{ui.painter().text(center-vec2(0.,1.),Align2::CENTER_CENTER,"U",FontId::proportional(15.),color);ui.painter().line_segment([center+vec2(-5.,7.),center+vec2(5.,7.)],Stroke::new(1_f32,color));}
 };
 response.on_hover_text(tip)
}

struct PopupRequest{id:Id,button:Rect,options:Vec<String>,selected:Option<usize>,centered:bool}
fn dropdown(ui:&mut Ui,r:Rect,id:&str,label:&str,options:Vec<&str>,selected:Option<usize>,centered:bool,disabled:bool)->Option<PopupRequest>{
 let t=palette(ui.ctx());let popup=ui.make_persistent_id(id);let response=ui.interact(r,popup.with("button"),Sense::click());let p=ui.painter();
 p.rect_filled(r,6.,if response.hovered(){t.active}else{t.control});
 p.rect_stroke(r,6.,Stroke::new(0.8_f32,t.outline));
 let clip=Rect::from_min_max(r.min+vec2(6.,0.),r.max-vec2(20.,0.));
 p.with_clip_rect(clip).text(clip.center(),Align2::CENTER_CENTER,label,FontId::proportional(13.),t.ink);
 let ar=pos2(r.right()-11.,r.center().y);p.add(Shape::convex_polygon(vec![ar+vec2(-4.,-2.),ar+vec2(4.,-2.),ar+vec2(0.,3.)],t.ink,Stroke::NONE));
 if disabled{if ui.memory(|m|m.is_popup_open(popup)){ui.memory_mut(|m|m.close_popup());}return None}
 if response.clicked(){ui.memory_mut(|m|m.toggle_popup(popup));}
 ui.memory(|m|m.is_popup_open(popup)).then(||PopupRequest{id:popup,button:r,options:options.into_iter().map(str::to_owned).collect(),selected,centered})
}
const POPUP_MARGIN:f32=4.;
const POPUP_ROW:f32=28.;
const POPUP_MAX_H:f32=240.;
fn popup_geometry(screen:Rect,button:Rect,count:usize,centered:bool)->(Pos2,f32,f32){
 let width=(if centered{80_f32}else{260_f32}).min((screen.width()-2.*POPUP_MARGIN).max(32.));
 let wanted=(count as f32*POPUP_ROW).min(POPUP_MAX_H)+2.*POPUP_MARGIN;
 let below=(screen.bottom()-button.bottom()-2.*POPUP_MARGIN).max(0.);
 let above=(button.top()-screen.top()-2.*POPUP_MARGIN).max(0.);
 let down=wanted<=below||below>=above;
 let height=wanted.min(if down{below}else{above}).max(2.*POPUP_MARGIN+1.);
 let y=if down{button.bottom()+POPUP_MARGIN}else{button.top()-POPUP_MARGIN-height};
 let x=button.left().clamp(screen.left()+POPUP_MARGIN,(screen.right()-width-POPUP_MARGIN).max(screen.left()+POPUP_MARGIN));
 (pos2(x,y),width,(height-2.*POPUP_MARGIN).max(1.))
}
fn show_dropdown(ctx:&Context,popup:PopupRequest)->Option<usize>{
 if !ctx.memory(|m|m.is_popup_open(popup.id)){return None}
 let t=palette(ctx);let screen=ctx.screen_rect();let (pos,width,content_height)=popup_geometry(screen,popup.button,popup.options.len(),popup.centered);
 let mut result=None;
 let panel=Area::new(popup.id.with("above-toolbar")).order(Order::Tooltip).fixed_pos(pos).movable(false).interactable(true).constrain(false).show(ctx,|ui|{
  Frame::none().fill(t.panel).stroke(Stroke::new(0.8,t.outline)).rounding(9.).inner_margin(Margin::same(POPUP_MARGIN)).shadow(egui::epaint::Shadow{offset:vec2(0.,3.),blur:10.,spread:0.,color:Color32::from_black_alpha(35)}).show(ui,|ui|{
   let inner_w=width-2.*POPUP_MARGIN;ui.set_width(inner_w);
   // Reserve a small scrollbar gutter to ensure the frame never overflows
   // when the list gets a vertical scrollbar.
   let scrolls=popup.options.len() as f32*POPUP_ROW>content_height+0.1;
   let row_w=(inner_w-if scrolls{14.}else{0.}).max(12.);
   ScrollArea::vertical().max_height(content_height).auto_shrink([false,true]).show(ui,|ui|{
    ui.spacing_mut().item_spacing=vec2(0.,0.);
    for (n,label) in popup.options.iter().enumerate(){
     let (rr,rs)=ui.allocate_exact_size(vec2(row_w,POPUP_ROW),Sense::click());
     if popup.selected==Some(n)||rs.hovered(){ui.painter().rect_filled(rr,5.,t.active);}
     let text=ui.painter().with_clip_rect(rr.shrink(4.));
     if popup.centered{text.text(rr.center(),Align2::CENTER_CENTER,label,FontId::proportional(13.),t.ink);}
     else{text.text(pos2(rr.left()+7.,rr.center().y),Align2::LEFT_CENTER,label,FontId::proportional(13.),t.ink);}
     if rs.clicked(){result=Some(n);}
    }
   });
  });
 });
 // Escape and pointer press outside close the menu; clicking an option
 // within its higher layer can finish normally before popup memory is reset.
 let close=ctx.input(|i|i.key_pressed(Key::Escape)||i.pointer.any_pressed()&&i.pointer.interact_pos().is_some_and(|p|!popup.button.contains(p)&&!panel.response.rect.contains(p)));
 if result.is_some()||close{ctx.memory_mut(|m|m.close_popup());}
 result
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn text_format_panel_has_bounded_rect_at_both_window_sizes(){
  for height in [520.,1080.]{
   let ctx=Context::default();crate::ui::init_style(&ctx);let mut font="Segoe UI".to_string();let mut size=28.;let mut color=TEXT_COLORS[0];let mut bold=false;let mut italic=false;let mut underline=false;
   let fonts:Vec<String>=(0..350).map(|i|format!("Unusually long system font family {i}")).collect();let mut bounds=Rect::NOTHING;
   let viewport=Rect::from_min_size(Pos2::ZERO,vec2(1000.,height));
   for _ in 0..2{let _=ctx.run(RawInput{screen_rect:Some(viewport),..Default::default()},|ctx|{let response=format_panel(ctx,&mut font,&mut size,&mut color,&mut bold,&mut italic,&mut underline,&fonts,Color32::LIGHT_BLUE,false);bounds=response.rect;});}
   assert!((395.0..=435.0).contains(&bounds.width()),"width {}",bounds.width());
   assert!((145.0..=175.0).contains(&bounds.height()),"height {}",bounds.height());
   assert!(bounds.max.y<=height);
  }
 }
 #[test]fn text_panel_format_controls_receive_actual_clicks(){
  let ctx=Context::default();crate::ui::init_style(&ctx);let mut font="Segoe UI".to_string();let mut size=28.;let mut color=TEXT_COLORS[0];let mut bold=false;let mut italic=false;let mut underline=false;let fonts=vec!["Segoe UI".to_string(),"DejaVu Sans".to_string(),"Arial".to_string()];let viewport=Rect::from_min_size(Pos2::ZERO,vec2(1000.,800.));
  let mut run=|events:Vec<Event>|{let mut actions=PanelActions::default();let _=ctx.run(RawInput{screen_rect:Some(viewport),events,..Default::default()},|ctx|{actions=format_panel(ctx,&mut font,&mut size,&mut color,&mut bold,&mut italic,&mut underline,&fonts,Color32::LIGHT_BLUE,false);});actions};
  run(vec![]);let b=run(vec![]).rect;
  let point=b.min+vec2(12.+75.,12.+45.+15.);
  let button=|pos,pressed|Event::PointerButton{pos,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
  run(vec![Event::PointerMoved(point),button(point,true)]);run(vec![button(point,false)]);run(vec![]);
  let option=pos2(point.x,b.min.y+12.+45.+30.+42.);
  run(vec![Event::PointerMoved(option),button(option,true)]);run(vec![button(option,false)]);
  let bpoint=b.min+vec2(12.+242.+17.,12.+44.+16.);
  run(vec![Event::PointerMoved(bpoint),button(bpoint,true)]);let a=run(vec![button(bpoint,false)]);
  drop(run);
  assert_eq!(font,"DejaVu Sans");assert!(bold&&a.changed);assert_eq!(size,28.);
 }

 #[test]fn dropdown_first_row_above_toolbar_after_drag_and_screen_edge(){
  let ctx=Context::default();crate::ui::init_style(&ctx);
  let mut font="Segoe UI".to_string();let mut size=28.;let mut color=TEXT_COLORS[0];let mut bold=false;let mut italic=false;let mut underline=false;
  let fonts:Vec<String>=["Arial","Segoe UI","DejaVu Sans","Times New Roman","Calibri","Courier New","Cambria","Tahoma","Verdana","Consolas"].into_iter().map(str::to_owned).collect();
  let viewport=Rect::from_min_size(Pos2::ZERO,vec2(780.,520.));
  let button=|pos,pressed|Event::PointerButton{pos,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
  let mut run=|events:Vec<Event>|{let mut actions=PanelActions::default();let _=ctx.run(RawInput{screen_rect:Some(viewport),events,..Default::default()},|ctx|{actions=format_panel(ctx,&mut font,&mut size,&mut color,&mut bold,&mut italic,&mut underline,&fonts,Color32::LIGHT_BLUE,false);});actions};
  run(vec![]);let b=run(vec![]).rect;
  // First row's center is inside the toolbar background: it must receive
  // the popup click, not the undo/backdrop beneath it.
  let field=Rect::from_min_size(b.min+vec2(12.,57.),vec2(150.,30.));let open=field.center();
  run(vec![Event::PointerMoved(open),button(open,true)]);run(vec![button(open,false)]);run(vec![]);
  let (pos,_,_)=popup_geometry(viewport,field,fonts.len(),false);
  let choice=pos+vec2(30.,POPUP_MARGIN+POPUP_ROW*0.5);
  assert!(b.contains(choice),"first option should deliberately overlap the panel");
  run(vec![Event::PointerMoved(choice),button(choice,true)]);let a=run(vec![button(choice,false)]);assert!(a.changed&&!a.undo&&!a.redo);
  // Move by dragging an unused part of the text card into the lower-right
  // part of the screen, where the font list must open upwards.
  let grab=b.min+vec2(313.,22.);
  let target=grab+vec2(180.,350.);
  run(vec![Event::PointerMoved(grab),button(grab,true)]);run(vec![Event::PointerMoved(target)]);run(vec![button(target,false)]);let moved=run(vec![]).rect;
  assert!(moved.min.distance(b.min)>50.,"toolbar did not move: {b:?}, {moved:?}");
  let field=Rect::from_min_size(moved.min+vec2(12.+156.,57.),vec2(80.,30.));let open=field.center();
  run(vec![Event::PointerMoved(open),button(open,true)]);run(vec![button(open,false)]);run(vec![]);
  let(pos,width,height)=popup_geometry(viewport,field,121,true);
  assert!(pos.y<field.top(),"size menu should open upwards near bottom");
  assert!(pos.x>=viewport.left()&&pos.x+width<=viewport.right());
  assert!(pos.y>=viewport.top()&&pos.y+height+2.*POPUP_MARGIN<=viewport.bottom());
  let choice=pos+vec2(25.,POPUP_MARGIN+POPUP_ROW*0.5);
  run(vec![Event::PointerMoved(choice),button(choice,true)]);let a=run(vec![button(choice,false)]);assert!(a.changed);
  drop(run);assert_eq!(font,"Arial");assert_eq!(size,8.);
 }

}
