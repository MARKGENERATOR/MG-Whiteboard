//! Manual update UI; no network or process launching is performed here.
use egui::*;
use crate::ui::{bottom_font,card_for,palette,BLUE};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Action{None,Cancel,Install,Restart,OfficialPage}
#[derive(Clone,Copy)]pub enum View<'a>{Checking,Available{version:&'a str},Downloading,Ready{version:&'a str,needs_save:bool},Message{title:&'a str,detail:&'a str,official_page:bool}}
#[allow(dead_code)]pub struct Layout{pub card:Rect,pub title:Rect,pub detail:Rect,pub primary:Rect,pub cancel:Rect,pub action:Action}
pub fn show(ctx:&Context,view:View<'_>)->Layout{
 let mut result=Layout{card:Rect::NOTHING,title:Rect::NOTHING,detail:Rect::NOTHING,primary:Rect::NOTHING,cancel:Rect::NOTHING,action:Action::None};
 let pal=palette(ctx);let(title,detail,primary,act)=match view{
  View::Checking=>("Проверка обновлений","Проверяем официальный GitHub…".to_owned(),None,Action::None),
  View::Available{version}=>("Доступно обновление",format!("Новая версия: {version}\nСкачать обновление с официального GitHub?"),Some("Установить обновление"),Action::Install),
  View::Downloading=>("Загрузка обновления","Скачиваем и проверяем целостность файла…".to_owned(),None,Action::None),
  View::Ready{version,needs_save}=>("Обновление готово",format!("Версия {version} проверена.\n{}",if needs_save{"Сохрани проект перед перезапуском программы."}else{"Для установки программа будет закрыта и перезапущена."}),Some(if needs_save{"Сохранить и перезапустить"}else{"Установить и перезапустить"}),Action::Restart),
  View::Message{title,detail,official_page}=>(title,detail.to_owned(),official_page.then_some("Официальный релиз"),Action::OfficialPage),
 };
 // Measure the real wrapped text and button captions. Single-line status
 // cards no longer inherit the height of a multi-line install confirmation.
 let pad_x=20.;let pad_y=16.;let text_gap=8.;let action_gap=14.;let button_h=38.;let button_gap=10.;
 let cancel_text=if primary.is_some(){"Отмена"}else{"Закрыть"};
 let caption_font=bottom_font(17.5);
 let caption_width=|label:&str|ctx.fonts(|f|f.layout_no_wrap(label.to_owned(),caption_font.clone(),pal.ink).size().x);
 let cancel_w=104_f32.max(caption_width(cancel_text)+24.);
 let primary_w=primary.map(|label|caption_width(label)+24.).unwrap_or(0.);
 let desired_actions=if primary.is_some(){cancel_w+button_gap+primary_w}else{140.};
 let title_unwrapped=ctx.fonts(|f|f.layout_no_wrap(title.to_owned(),bottom_font(20.5),pal.ink).size().x);
 let max_w=(ctx.screen_rect().width()-24.).max(1.).min(420.);
 let w=(desired_actions+2.*pad_x).max(title_unwrapped+2.*pad_x).max(320.).min(max_w);
 let inner_w=(w-2.*pad_x).max(1.);
 let centered=|text:&str,font:FontId,color:Color32|{
  let mut job=egui::text::LayoutJob::simple(text.to_owned(),font,color,inner_w);
  job.halign=Align::Center;ctx.fonts(|f|f.layout_job(job))
 };
 let title_galley=centered(title,bottom_font(20.5),pal.ink);
 let detail_galley=centered(&detail,bottom_font(16.),pal.soft);
 let title_h=title_galley.size().y;let detail_h=detail_galley.size().y;
 let stacked=primary.is_some()&&desired_actions>inner_w;
 let action_h=if stacked{2.*button_h+button_gap}else{button_h};
 let h=2.*pad_y+title_h+text_gap+detail_h+action_gap+action_h;
 let origin=ctx.screen_rect().center()-vec2(w,h)/2.;
 Area::new(Id::new("manual-update-card")).fixed_pos(origin).order(Order::Foreground).movable(false).show(ctx,|ui|{
  let (card,_)=ui.allocate_exact_size(vec2(w,h),Sense::hover());result.card=card;ui.painter().add(card_for(ctx).paint(card));
  let paint_centered=|galley:std::sync::Arc<Galley>,top:f32,color:Color32|{
    let position=pos2(card.center().x-galley.rect.center().x,top-galley.rect.top());
    let ink=galley.mesh_bounds.translate(position.to_vec2());
    ui.painter().galley(position,galley,color);ink
  };
  result.title=paint_centered(title_galley,card.top()+pad_y,pal.ink);
  result.detail=paint_centered(detail_galley,card.top()+pad_y+title_h+text_gap,pal.soft);
  let cy=card.top()+pad_y+title_h+text_gap+detail_h+action_gap+button_h/2.;
  if let Some(label)=primary{
   if stacked{
    result.cancel=Rect::from_center_size(pos2(card.center().x,cy+button_h+button_gap),vec2(cancel_w.min(inner_w),button_h));
    result.primary=Rect::from_center_size(pos2(card.center().x,cy),vec2(primary_w.min(inner_w),button_h));
   }else{
    let start=card.center().x-desired_actions/2.;
    result.cancel=Rect::from_min_size(pos2(start,cy-button_h/2.),vec2(cancel_w,button_h));
    result.primary=Rect::from_min_size(pos2(start+cancel_w+button_gap,cy-button_h/2.),vec2(primary_w,button_h));
   }
   if ui.put(result.primary,Button::new(RichText::new(label).font(caption_font.clone()).color(Color32::WHITE)).fill(BLUE).stroke(Stroke::NONE).rounding(9.)).clicked(){result.action=act;}
  }else{result.cancel=Rect::from_center_size(pos2(card.center().x,cy),vec2(140_f32.min(inner_w),button_h));}
  if ui.put(result.cancel,Button::new(RichText::new(cancel_text).font(caption_font).color(pal.ink)).fill(pal.control).stroke(Stroke::NONE).rounding(9.)).clicked(){result.action=Action::Cancel;}
 });
 if ctx.input(|i|i.key_pressed(Key::Escape)){result.action=Action::Cancel;}
 result
}
#[cfg(test)]mod tests{use super::*;
 fn run(ctx:&Context,events:Vec<Event>)->Layout{let mut out=None;let _=ctx.run(RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(1280.,720.))),events,..Default::default()},|ctx|{out=Some(show(ctx,View::Available{version:"v2.01.27 r13"}));});out.unwrap()}
 #[test]fn install_requires_explicit_click_and_escape_cancels(){for dark in [false,true]{let ctx=Context::default();crate::ui::init_style(&ctx);crate::ui::set_theme(&ctx,dark);let mut fonts=FontDefinitions::default();crate::ui::add_bottom_fonts(&mut fonts);ctx.set_fonts(fonts);let _=run(&ctx,vec![]);let l=run(&ctx,vec![]);assert_eq!(l.action,Action::None);assert!(l.card.contains_rect(l.primary)&&l.card.contains_rect(l.cancel));assert!(l.cancel.right()<l.primary.left());let p=l.primary.center();let _=run(&ctx,vec![Event::PointerMoved(p),Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);assert_eq!(run(&ctx,vec![Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]).action,Action::Install);assert_eq!(run(&ctx,vec![Event::Key{key:Key::Escape,physical_key:Some(Key::Escape),pressed:true,repeat:false,modifiers:Modifiers::NONE}]).action,Action::Cancel);}}
 #[test]fn dialogs_measure_content_and_keep_compact_vertical_rhythm(){
  for dark in [false,true]{for ppp in [1.,1.25,1.5,2.]{
   let ctx=Context::default();crate::ui::init_style(&ctx);crate::ui::set_theme(&ctx,dark);
   let mut fonts=FontDefinitions::default();crate::ui::add_bottom_fonts(&mut fonts);
   fonts.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));
   fonts.families.entry(FontFamily::Proportional).or_default().push("embedded-cyrillic".into());ctx.set_fonts(fonts);ctx.set_pixels_per_point(ppp);
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(1280.,720.));
   let views=[View::Message{title:"Проверка не удалась",detail:"GitHub недоступен (HTTP 403)",official_page:true},
    View::Checking,View::Downloading,View::Available{version:"v2.01.27-r15"},
    View::Ready{version:"v2.01.27-r15",needs_save:false},View::Ready{version:"v2.01.27-r15",needs_save:true},
    View::Message{title:"У тебя последняя версия",detail:"Новых стабильных обновлений нет.",official_page:false},
    View::Message{title:"Загрузка не удалась",detail:"Не удалось проверить целостность загруженного файла. Попробуйте ещё раз или откройте официальный релиз.",official_page:true}];
   let mut first=0.;
   for (i,v) in views.into_iter().enumerate(){let mut result=None;
    for _ in 0..3{let _=ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|ctx|{result=Some(show(ctx,v));});}
    let l=result.unwrap();let buttons=l.cancel.union(l.primary);
    assert!(screen.contains_rect(l.card)&&l.card.contains_rect(l.title)&&l.card.contains_rect(l.detail)&&l.card.contains_rect(buttons));
    assert!((l.card.center()-screen.center()).length()<2.);
    assert!((l.title.center().x-l.card.center().x).abs()<2.0&&(l.detail.center().x-l.card.center().x).abs()<2.0);
    assert!((0.0..=20.).contains(&(l.detail.top()-l.title.bottom())),"title-detail gap {:?}",l.detail.top()-l.title.bottom());
    assert!((0.0..=22.).contains(&(buttons.top()-l.detail.bottom())),"detail-action gap {:?}",buttons.top()-l.detail.bottom());
    assert!((l.card.bottom()-buttons.bottom()-16.).abs()<1.);
    assert!((buttons.center().x-l.card.center().x).abs()<2.);
    assert_eq!(l.action,Action::None);
    if i==0 {first=l.card.height();eprintln!("HTTP 403 dark={dark} dpi={ppp}: {:?} title-detail={} detail-button={}",l.card.size(),l.detail.top()-l.title.bottom(),buttons.top()-l.detail.bottom());assert!(first<146.,"single-line HTTP error still oversized: {first}");}
    if i==7 {assert!(l.card.height()>first,"long wrapped error should expand");}
   }
  }}
 }

}
