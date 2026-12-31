use egui::*;
use crate::ui::{card_for,palette,BLUE,ICON_INK};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ClearAction{Pending,Cancel,Clear}
const MARGIN:f32=16.;
const BUTTON_H:f32=36.;
const BUTTON_MIN_W:f32=100.;
const BUTTON_INSET:f32=12.;
const GAP:f32=10.;
const TITLE_GAP:f32=12.;
const TITLE_SIZE:f32=21.5;
const BUTTON_FONT_SIZE:f32=17.;
const TITLE_COLOR:Color32=ICON_INK;
pub struct ClearResult{pub action:ClearAction,pub rect:Rect,pub cancel_rect:Rect,pub clear_rect:Rect}
/// Use the real installed bold face already registered by About (runtime
/// Arial Black if available, licensed bundled bold fallback), never fake
/// text weight. Match every position to the glyph mesh's visible bounds.
fn bold_font(size:f32)->FontId{FontId::new(size,crate::about::title_font().family)}

pub fn show_clear_dialog(ctx:&Context)->ClearResult{
 let mut result=ClearResult{action:ClearAction::Pending,rect:Rect::NOTHING,cancel_rect:Rect::NOTHING,clear_rect:Rect::NOTHING};
 let theme=palette(ctx);let dark=ctx.style().visuals.dark_mode;
 let title_color=if dark{theme.ink}else{TITLE_COLOR};
 let cancel_fill=if dark{theme.control}else{Color32::from_rgb(236,238,241)};
 let cancel_text=if dark{theme.ink}else{TITLE_COLOR};
 let title=ctx.fonts(|f|f.layout_no_wrap("Очистить всю доску?".to_owned(),bold_font(TITLE_SIZE),title_color));
 let cancel=ctx.fonts(|f|f.layout_no_wrap("Отмена".to_owned(),bold_font(BUTTON_FONT_SIZE),cancel_text));
 let clear=ctx.fonts(|f|f.layout_no_wrap("Очистить".to_owned(),bold_font(BUTTON_FONT_SIZE),Color32::WHITE));
 let min_button=BUTTON_MIN_W.max(cancel.mesh_bounds.width().max(clear.mesh_bounds.width())+2.*BUTTON_INSET);
 let content_w=title.mesh_bounds.width().max(2.*min_button+GAP);
 let button_size=vec2((content_w-GAP)/2.,BUTTON_H);
 let size=vec2(content_w+2.*MARGIN,2.*MARGIN+title.mesh_bounds.height()+TITLE_GAP+BUTTON_H);
 let origin=ctx.screen_rect().center()-size/2.;
 Area::new(Id::new("clear-confirm-compact")).fixed_pos(origin).movable(false).order(Order::Foreground).show(ctx,|ui|{
  let(card,_)=ui.allocate_exact_size(size,Sense::hover());result.rect=card;ui.painter().add(card_for(ctx).paint(card));
  let title_pos=pos2(card.center().x-title.mesh_bounds.center().x,card.top()+MARGIN-title.mesh_bounds.top());
  ui.painter().galley(title_pos,title.clone(),title_color);
  let top=card.top()+MARGIN+title.mesh_bounds.height()+TITLE_GAP;
  result.cancel_rect=Rect::from_min_size(pos2(card.left()+MARGIN,top),button_size);
  result.clear_rect=Rect::from_min_size(pos2(result.cancel_rect.right()+GAP,top),button_size);
  for (rect,g,fill,color,label,action) in [
   (result.cancel_rect,cancel.clone(),cancel_fill,cancel_text,"Отмена",ClearAction::Cancel),
   (result.clear_rect,clear.clone(),BLUE,Color32::WHITE,"Очистить",ClearAction::Clear)
  ]{
   let response=ui.interact(rect,Id::new(("clear-confirm",label)),Sense::click());
   response.widget_info(||WidgetInfo::labeled(WidgetType::Button,true,label));
   let fill=if response.is_pointer_button_down_on(){fill.gamma_multiply(0.85)}else if response.hovered(){fill.gamma_multiply(0.93)}else{fill};
   ui.painter().rect_filled(rect,9.,fill);
   ui.painter().galley(rect.center()-g.mesh_bounds.center().to_vec2(),g,color);
   if response.hovered(){ctx.set_cursor_icon(CursorIcon::PointingHand)}
   if response.clicked(){result.action=action;}
  }
 });
 if ctx.input(|i|i.key_pressed(Key::Escape)){result.action=ClearAction::Cancel;}
 result
}

#[cfg(test)]
mod tests{
 use super::*;
 fn context(dark:bool)->Context{
  let ctx=Context::default();
  crate::ui::set_theme(&ctx,dark);
  ctx.style_mut(|s|s.animation_time=0.);
  let mut defs=FontDefinitions::default();
  crate::ui::add_bottom_fonts(&mut defs);
  defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));
  crate::about::add_fonts(&mut defs,None);
  ctx.set_fonts(defs);
  ctx
 }
 fn frame(ctx:&Context,screen:Rect,events:Vec<Event>)->(ClearResult,FullOutput){
  let mut r=None;let out=ctx.run(RawInput{screen_rect:Some(screen),events,..Default::default()},|ctx|{r=Some(show_clear_dialog(ctx));});(r.unwrap(),out)
 }
 #[test]fn confirmation_is_compact_centered_equal_and_readable(){
  for dark in [false,true]{let ctx=context(dark);
   for size in [vec2(780.,520.),vec2(1920.,1080.)]{let screen=Rect::from_min_size(Pos2::ZERO,size);frame(&ctx,screen,vec![]);let(r,out)=frame(&ctx,screen,vec![]);
    assert!(r.rect.width()<320.&&r.rect.height()<118.,"compact card {:?}",r.rect);
    assert!(r.rect.center().distance(screen.center())<=1.0);assert_eq!(r.cancel_rect.size(),r.clear_rect.size());assert!(r.cancel_rect.width()>=BUTTON_MIN_W);assert!((r.cancel_rect.height()-BUTTON_H).abs()<0.1);
    assert!((r.cancel_rect.center().y-r.clear_rect.center().y).abs()<0.1);assert!(((r.cancel_rect.center().x+r.clear_rect.center().x)/2.-r.rect.center().x).abs()<0.1);
    assert!((r.clear_rect.left()-r.cancel_rect.right()-GAP).abs()<0.1);
    for gap in [r.cancel_rect.left()-r.rect.left(),r.rect.right()-r.clear_rect.right(),r.rect.bottom()-r.clear_rect.bottom()]{assert!((gap-MARGIN).abs()<0.1);}
    let text_color=if dark{palette(&ctx).ink}else{TITLE_COLOR};
    for (label,color,font_size) in [("Очистить всю доску?",text_color,TITLE_SIZE),("Отмена",text_color,BUTTON_FONT_SIZE),("Очистить",Color32::WHITE,BUTTON_FONT_SIZE)]{
     assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()==label&&t.galley.job.sections.iter().all(|section|t.override_text_color.unwrap_or(if section.format.color==Color32::PLACEHOLDER{t.fallback_color}else{section.format.color})==color&&section.format.font_id==bold_font(font_size)))),"missing styled text {label}");
     let ink=out.shapes.iter().find_map(|s|match &s.shape{Shape::Text(t) if t.galley.text()==label=>Some(t.galley.mesh_bounds.translate(t.pos.to_vec2())),_=>None}).unwrap();
     let target=match label{"Отмена"=>r.cancel_rect,"Очистить"=>r.clear_rect,_=>Rect::from_center_size(pos2(r.rect.center().x,ink.center().y),vec2(r.rect.width(),ink.height()))};
     assert!((ink.center().x-target.center().x).abs()<0.1,"{label} horizontally off center");
     if label!="Очистить всю доску?"{assert!((ink.center().y-target.center().y).abs()<0.1,"{label} vertically off center");assert!(target.contains_rect(ink));}
     else{assert!((ink.top()-r.rect.top()-MARGIN).abs()<0.1);assert!((r.cancel_rect.top()-ink.bottom()-TITLE_GAP).abs()<0.1);assert!(ink.left()-r.rect.left()>=MARGIN-0.1);}
    }
   }
  }
 }
 #[test]fn confirmation_real_button_clicks_and_escape(){
  for dark in [false,true]{for action in [ClearAction::Cancel,ClearAction::Clear]{let ctx=context(dark);let screen=Rect::from_min_size(Pos2::ZERO,vec2(1000.,700.));frame(&ctx,screen,vec![]);let(r,_)=frame(&ctx,screen,vec![]);let p=if action==ClearAction::Cancel{r.cancel_rect.center()}else{r.clear_rect.center()};let e=|pressed|Event::PointerButton{pos:p,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};frame(&ctx,screen,vec![Event::PointerMoved(p),e(true)]);let(r,_)=frame(&ctx,screen,vec![e(false)]);assert_eq!(r.action,action);}}
  let ctx=context(false);let screen=Rect::from_min_size(Pos2::ZERO,vec2(1000.,700.));let(r,_)=frame(&ctx,screen,vec![Event::Key{key:Key::Escape,physical_key:None,pressed:true,repeat:false,modifiers:Modifiers::NONE}]);assert_eq!(r.action,ClearAction::Cancel);
  let ctx=context(false);frame(&ctx,screen,vec![]);let(r,_)=frame(&ctx,screen,vec![Event::Key{key:Key::Enter,physical_key:None,pressed:true,repeat:false,modifiers:Modifiers::NONE}]);assert_eq!(r.action,ClearAction::Pending,"Enter must not erase without deliberate activation");
 }
}
