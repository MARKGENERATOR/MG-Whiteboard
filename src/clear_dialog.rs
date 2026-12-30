use egui::*;
use crate::ui::{card_for,palette,BLUE};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ClearAction{Pending,Cancel,Clear}
const CONTENT:Vec2=vec2(304.,92.);
const MARGIN:f32=20.;
const BUTTON_SIZE:Vec2=vec2(140.,40.);
const GAP:f32=12.;
const TITLE_COLOR:Color32=Color32::from_rgb(69,69,69);
pub struct ClearResult{pub action:ClearAction,pub rect:Rect,pub cancel_rect:Rect,pub clear_rect:Rect}

/// The same compact confirmation is used by the File menu's Clear command.
/// Use explicit row geometry: centered horizontal layouts can absorb all of
/// the remaining Area height and push the buttons towards the bottom.
pub fn show_clear_dialog(ctx:&Context)->ClearResult{
 let mut result=ClearResult{action:ClearAction::Pending,rect:Rect::NOTHING,cancel_rect:Rect::NOTHING,clear_rect:Rect::NOTHING};
 let theme=palette(ctx);let dark=ctx.style().visuals.dark_mode;
 let title=if dark{theme.ink}else{TITLE_COLOR};
 let cancel_fill=if dark{theme.control}else{Color32::from_rgb(236,238,241)};
 let cancel_text=if dark{theme.ink}else{TITLE_COLOR};
 let size=CONTENT+Vec2::splat(MARGIN*2.);
 let origin=ctx.screen_rect().center()-size/2.;
 let area=Area::new(Id::new("clear-confirm-compact")).fixed_pos(origin).movable(false).order(Order::Foreground).show(ctx,|ui|{
  card_for(ctx).inner_margin(Margin::same(MARGIN)).show(ui,|ui|{
   let (content,_)=ui.allocate_exact_size(CONTENT,Sense::hover());
   ui.painter().text(content.center_top()+vec2(0.,13.),Align2::CENTER_CENTER,"Очистить всю доску?",FontId::proportional(18.),title);
   let midpoint=pos2(content.center().x,content.bottom()-BUTTON_SIZE.y/2.);
   let center_dx=(BUTTON_SIZE.x+GAP)/2.;
   let a=Rect::from_center_size(midpoint-vec2(center_dx,0.),BUTTON_SIZE);
   let b=Rect::from_center_size(midpoint+vec2(center_dx,0.),BUTTON_SIZE);
   let cancel=ui.put(a,Button::new(RichText::new("Отмена").size(15.).color(cancel_text)).fill(cancel_fill).stroke(Stroke::NONE).rounding(9.).min_size(BUTTON_SIZE));
   let clear=ui.put(b,Button::new(RichText::new("Очистить").size(15.).color(Color32::WHITE)).fill(BLUE).stroke(Stroke::NONE).rounding(9.).min_size(BUTTON_SIZE));
   result.cancel_rect=cancel.rect;result.clear_rect=clear.rect;
   if cancel.clicked(){result.action=ClearAction::Cancel}if clear.clicked(){result.action=ClearAction::Clear}
  });
 });
 result.rect=area.response.rect;
 if ctx.input(|i|i.key_pressed(Key::Escape)){result.action=ClearAction::Cancel;}
 result
}

#[cfg(test)]
mod tests{
 use super::*;
 fn frame(ctx:&Context,screen:Rect,events:Vec<Event>)->(ClearResult,FullOutput){
  let mut r=None;let out=ctx.run(RawInput{screen_rect:Some(screen),events,..Default::default()},|ctx|{r=Some(show_clear_dialog(ctx));});(r.unwrap(),out)
 }
 #[test]fn confirmation_is_compact_centered_equal_and_readable(){
  for dark in [false,true]{let ctx=Context::default();crate::ui::set_theme(&ctx,dark);
   for size in [vec2(780.,520.),vec2(1920.,1080.)]{let screen=Rect::from_min_size(Pos2::ZERO,size);frame(&ctx,screen,vec![]);let(r,out)=frame(&ctx,screen,vec![]);
    assert!((r.rect.width()-344.).abs()<=1.0,"{r:?}",r=r.rect);assert!((r.rect.height()-132.).abs()<=1.0,"{:?}",r.rect);
    assert!(r.rect.center().distance(screen.center())<=1.0);assert_eq!(r.cancel_rect.size(),r.clear_rect.size());assert!((r.cancel_rect.width()-BUTTON_SIZE.x).abs()<0.1);assert!((r.cancel_rect.height()-BUTTON_SIZE.y).abs()<0.1);
    assert!((r.cancel_rect.center().y-r.clear_rect.center().y).abs()<0.1);assert!(((r.cancel_rect.center().x+r.clear_rect.center().x)/2.-r.rect.center().x).abs()<0.1);
    assert!((r.clear_rect.left()-r.cancel_rect.right()-GAP).abs()<0.1);
    let text_color=if dark{palette(&ctx).ink}else{TITLE_COLOR};
    for (label,color,font_size) in [("Очистить всю доску?",text_color,18.),("Отмена",text_color,15.),("Очистить",Color32::WHITE,15.)]{
     assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()==label&&t.galley.job.sections.iter().all(|section|t.override_text_color.unwrap_or(if section.format.color==Color32::PLACEHOLDER{t.fallback_color}else{section.format.color})==color&&section.format.font_id.size==font_size))),"missing styled text {label}");
    }
   }
  }
 }
 #[test]fn confirmation_real_button_clicks_and_escape(){
  for action in [ClearAction::Cancel,ClearAction::Clear]{let ctx=Context::default();crate::ui::init_style(&ctx);let screen=Rect::from_min_size(Pos2::ZERO,vec2(1000.,700.));frame(&ctx,screen,vec![]);let(r,_)=frame(&ctx,screen,vec![]);let p=if action==ClearAction::Cancel{r.cancel_rect.center()}else{r.clear_rect.center()};let e=|pressed|Event::PointerButton{pos:p,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};frame(&ctx,screen,vec![Event::PointerMoved(p),e(true)]);let(r,_)=frame(&ctx,screen,vec![e(false)]);assert_eq!(r.action,action);}
  let ctx=Context::default();crate::ui::init_style(&ctx);let screen=Rect::from_min_size(Pos2::ZERO,vec2(1000.,700.));let(r,_)=frame(&ctx,screen,vec![Event::Key{key:Key::Escape,physical_key:None,pressed:true,repeat:false,modifiers:Modifiers::NONE}]);assert_eq!(r.action,ClearAction::Cancel);
 }
}
