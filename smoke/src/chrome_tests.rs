use crate::{chrome,native_window,radio_panel,ui,about};
use egui::*;
fn draw(ctx:&Context,brand:&mut chrome::BrandLogo,radio:&mut radio_panel::RadioLogo,w:f32,maximized:bool,events:Vec<Event>)->(FullOutput,Vec<Rect>,radio_panel::PanelLayout){draw_phase(ctx,brand,radio,w,maximized,events,radio_panel::PanelPhase::Stopped)}
fn draw_phase(ctx:&Context,brand:&mut chrome::BrandLogo,radio:&mut radio_panel::RadioLogo,w:f32,maximized:bool,events:Vec<Event>,phase:radio_panel::PanelPhase)->(FullOutput,Vec<Rect>,radio_panel::PanelLayout){
 let mut left=vec![]; let mut right=vec![];let mut player=None;
 let out=ctx.run(RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(w,520.))),events,..Default::default()},|ctx|{
 let m=chrome::metrics(w);let active_tools=ctx.data(|d|d.get_temp::<bool>(Id::new("chrome-test-active-tools"))).unwrap_or(true);
 TopBottomPanel::top("header").exact_height(64.).frame(Frame::none().fill(Color32::TRANSPARENT).stroke(Stroke::new(0.7_f32,ui::palette(ctx).outline)).inner_margin(Margin::symmetric(15.,7.))).show(ctx,|ui|{
 chrome::paint_header_background(ui);
 ui.spacing_mut().item_spacing=vec2(m.spacing,4.);
 ui.horizontal_centered(|ui|{
 let r=chrome::brand(ui,brand,m);native_window::drag_region(ui,r);left.push(r);
 ui.scope(|ui|{ui.spacing_mut().item_spacing.x=0.;for n in ["File","Undo","Redo","Grid","Straighten","LC","Calculator"]{left.push(chrome::tool_button(ui,n,n,active_tools&&matches!(n,"Grid"|"LC"),n!="Straighten",m).rect);if matches!(n,"File"|"Redo"){chrome::optical_separator(ui);}}});
 ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
 ui.spacing_mut().item_spacing.x=0.;
 for n in [chrome::Caption::Close,chrome::Caption::Maximize,chrome::Caption::Minimize]{right.push(chrome::caption_button(ui,n,m.caption,maximized).rect);}
 ui.add_enabled_ui(true,|ui|{for n in ["Info",if ctx.style().visuals.dark_mode{"Sun"}else{"Moon"}]{right.push(chrome::tool_button(ui,n,n,false,true,m).rect);}});
 chrome::radio_optical_space(ui);
 player=Some(radio_panel::show(ui,&radio_panel::PanelState{phase,title:Some("Long synthetic metadata title"),volume:0.01,error:None},radio));
 let player_rect=player.as_ref().unwrap().rect;let free_left=left.last().unwrap().right()+m.spacing;let free_right=player_rect.left()-m.spacing;if free_right-free_left>8.{native_window::drag_region(ui,Rect::from_min_max(pos2(free_left,player_rect.top()),pos2(free_right,player_rect.bottom())));}
 });
 });
 });
 });
 left.extend(right.into_iter().rev());(out,left,player.unwrap())
}
#[test]fn unified_chrome_no_overlap_at_all_dpis(){
 for dark in [false,true]{for ppp in [1.,1.25,1.5,2.,3.,4.]{for w in [780.,800.,1024.,1120.,1920.]{
 let ctx=Context::default();ui::init_style(&ctx);ui::set_theme(&ctx,dark);ctx.set_pixels_per_point(ppp);
 let mut defs=FontDefinitions::default();defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));about::add_fonts(&mut defs,None);ui::add_bottom_fonts(&mut defs);ctx.set_fonts(defs);let mut b=chrome::BrandLogo::new(&ctx);let mut r=radio_panel::RadioLogo::new(&ctx);
 let _=draw(&ctx,&mut b,&mut r,w,true,vec![]);
 let (out,mut rects,p)=draw(&ctx,&mut b,&mut r,w,true,vec![]);
 let title=out.shapes.iter().find_map(|clipped|match &clipped.shape{Shape::Mesh(t) if t.texture_id==b.title_texture()=>Some((t,clipped.clip_rect)),_=>None}).expect("full title texture drawn");
 let ink=title.0.vertices.iter().fold(Rect::NOTHING,|r,v|r.union(Rect::from_min_max(v.pos,v.pos)));
 assert!(rects[0].contains_rect(ink),"title ink outside brand: {ink:?}, {:?}",rects[0]);
 assert!(title.1.contains_rect(ink),"title clipped: {ink:?} by {:?}",title.1);
 assert!(ink.right()+2.<=rects[1].left(),"title touches Save");
 for q in [ink.left(),ink.top(),ink.width(),ink.height()]{let p=q*ctx.pixels_per_point();assert!((p-p.round()).abs()<0.001);}
 assert!(!out.textures_delta.set.iter().any(|(id,_)|*id==b.title_texture()),"brand title reuploaded at steady DPI/theme");
 assert!(rects[7].right()<=p.rect.left() && p.rect.right()<=rects[8].left(),"w {w} dpi {ppp}: {rects:?} player {:?}",p.rect);
 rects.insert(8,p.rect);
 for pair in rects.windows(2){assert!(pair[0].right()<=pair[1].left()+0.1,"w {w} dpi {ppp} overlap {pair:?}");}
 for rect in rects{assert!(rect.left()>=0.&&rect.right()<=w&&rect.bottom()<=65.,"w {w} dpi {ppp} clip {rect:?}");}
 for x in [p.logo,p.play,p.pause,p.stop,p.title,p.copy,p.slider,p.source]{assert!(p.rect.contains_rect(x));}
 for r in [p.title,p.copy,p.slider,p.source]{assert_eq!(r.size(),Vec2::ZERO,"idle control must be hidden");}assert!(p.rect.width()<145.,"idle card should be compact");
 }}}
}
#[test]fn unified_chrome_emits_only_clicked_caption_command(){
 let ctx=Context::default();ui::init_style(&ctx);let mut defs=FontDefinitions::default();defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));about::add_fonts(&mut defs,None);ui::add_bottom_fonts(&mut defs);ctx.set_fonts(defs);let mut b=chrome::BrandLogo::new(&ctx);let mut r=radio_panel::RadioLogo::new(&ctx);
 let _=draw(&ctx,&mut b,&mut r,780.,false,vec![]);
 let (_,rects,_)=draw(&ctx,&mut b,&mut r,780.,false,vec![]);
 for (idx,max,expected) in [(10,false,ViewportCommand::Minimized(true)),(11,false,ViewportCommand::Maximized(true)),(11,true,ViewportCommand::Maximized(false)),(12,true,ViewportCommand::Close)]{
 let pos=rects[idx].center();
 let _=draw(&ctx,&mut b,&mut r,780.,max,vec![Event::PointerMoved(pos),Event::PointerButton{pos,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
 let (out,_,_)=draw(&ctx,&mut b,&mut r,780.,max,vec![Event::PointerButton{pos,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
 assert!(out.viewport_output[&ViewportId::ROOT].commands.contains(&expected),"expected {expected:?}, got {:?}",out.viewport_output[&ViewportId::ROOT].commands);
 }
}

#[test]fn unified_chrome_radio_play_click_not_consumed_by_drag_region(){
 for dark in [false,true]{for w in [780.,1280.,1920.]{
 let ctx=Context::default();ui::init_style(&ctx);ui::set_theme(&ctx,dark);let mut defs=FontDefinitions::default();defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));about::add_fonts(&mut defs,None);ui::add_bottom_fonts(&mut defs);ctx.set_fonts(defs);let mut b=chrome::BrandLogo::new(&ctx);let mut r=radio_panel::RadioLogo::new(&ctx);
 let _=draw(&ctx,&mut b,&mut r,w,true,vec![]);let (_,_,player)=draw(&ctx,&mut b,&mut r,w,true,vec![]);
 let pos=player.play.center();let _=draw(&ctx,&mut b,&mut r,w,true,vec![Event::PointerMoved(pos),Event::PointerButton{pos,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
 let(out,_,player)=draw(&ctx,&mut b,&mut r,w,true,vec![Event::PointerButton{pos,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
 assert!(player.actions.play,"play click swallowed w {w} dark {dark}");
 assert!(!out.viewport_output[&ViewportId::ROOT].commands.iter().any(|c|matches!(c,ViewportCommand::StartDrag|ViewportCommand::Maximized(_))));
 }}
}

#[test]fn brand_gradient_real_glyph_coverage_and_theme_contrast(){
 for dark in [false,true]{for dpi in [1.,1.25,2.,4.]{
  let img=chrome::title_image(17.5,dpi,dark);
  let opaque:Vec<_>=img.pixels.iter().enumerate().filter(|(_,p)|p.a()==255).collect();
  assert!(!opaque.is_empty());
  let first=opaque.first().unwrap().1.r();let last=opaque.last().unwrap().1.r();
  if dark{assert!(first>last&&last>=181);}else{assert!(first<last&&last<=89);}
  assert!(img.pixels.iter().all(|p|p.r()==p.g()&&p.g()==p.b()&&p.r()<=p.a()));
  assert!(img.pixels.iter().any(|p|p.a()>0&&p.a()<255));
 }}
}

#[test]fn calculator_tools_do_not_overlap_active_radio_at_real_minimum(){
 for dark in [false,true]{for ppp in [1.,1.25,1.5,2.]{for w in [1280.,1920.]{
  let ctx=Context::default();ui::init_style(&ctx);ui::set_theme(&ctx,dark);ctx.style_mut(|s|s.animation_time=0.);
  let mut defs=FontDefinitions::default();defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));about::add_fonts(&mut defs,None);ui::add_bottom_fonts(&mut defs);ctx.set_fonts(defs);ctx.set_pixels_per_point(ppp);
  let mut brand=chrome::BrandLogo::new(&ctx);let mut radio=radio_panel::RadioLogo::new(&ctx);
  let _=draw_phase(&ctx,&mut brand,&mut radio,w,true,vec![],radio_panel::PanelPhase::Playing);
  let (_,rects,p)=draw_phase(&ctx,&mut brand,&mut radio,w,true,vec![],radio_panel::PanelPhase::Playing);
  assert!(rects[7].right()<=p.rect.left()&&p.rect.right()<=rects[8].left());
  for r in [p.logo,p.play,p.pause,p.stop,p.copy,p.slider,p.title,p.source]{assert!(p.rect.contains_rect(r));}
  assert!(p.slider.width()>0.&&p.copy.width()>0.,"actual active radio controls must remain available at {w} {ppp}");
 }}
 }
}

#[test]fn header_measured_optical_gaps_match_floppy_reference_and_stay_stable(){
 for dark in [false,true]{for dpi in [1.,1.25,2.]{for w in [1024.,1920.]{for maximized in [false,true]{
  let ctx=Context::default();ui::set_theme(&ctx,dark);ctx.set_pixels_per_point(dpi);ctx.style_mut(|s|s.animation_time=0.);
  let mut defs=FontDefinitions::default();defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));about::add_fonts(&mut defs,None);ui::add_bottom_fonts(&mut defs);ctx.set_fonts(defs);
  let mut brand=chrome::BrandLogo::new(&ctx);let mut radio=radio_panel::RadioLogo::new(&ctx);
  let _=draw(&ctx,&mut brand,&mut radio,w,maximized,vec![]);let(out,hits,player)=draw(&ctx,&mut brand,&mut radio,w,maximized,vec![]);
  // These bounds come from the actual emitted painter shapes, not hitbox
  // center distances or a screenshot approximation. Active grid + LC fill
  // intentionally supply their entire background edges as references.
  let painted=|hit:Rect|out.shapes.iter().filter_map(|s|{
    let b=s.shape.visual_bounding_rect();(b.is_finite()&&b.width()>0.&&b.height()>0.&&hit.contains_rect(b)).then_some(b)
  }).fold(Rect::NOTHING,Rect::union);
  let mut seps:Vec<Rect>=out.shapes.iter().filter_map(|s|match &s.shape{
    Shape::LineSegment{points,stroke} if (points[0].x-points[1].x).abs()<0.001&&(stroke.width-0.7).abs()<0.001&&(points[1].y-points[0].y).abs()>25.=>Some(s.shape.visual_bounding_rect()),_=>None}).collect();
  seps.sort_by(|a,b|a.left().total_cmp(&b.left()));assert_eq!(seps.len(),2);
  let ink:Vec<_>=hits.iter().map(|r|painted(*r)).collect();
  assert!(ink[1..].iter().all(|b|b.is_finite()),"missing visible glyphs {ink:?}");
  let left=[ink[1],seps[0],ink[2],ink[3],seps[1],ink[4],ink[5],ink[6],ink[7]];
  let card=out.shapes.iter().find_map(|s|match &s.shape{Shape::Rect(r) if (r.stroke.width-0.7).abs()<0.001&&r.rect==player.rect=>Some(s.shape.visual_bounding_rect()),_=>None}).expect("actual radio outline");
  let right=[card,ink[8],ink[9],ink[10],ink[11],ink[12]];
  let reference=seps[0].left()-ink[1].right();let expected=chrome::optical_gap(&ctx);
  assert!((reference-expected).abs()<0.05&&reference>10.&&reference<13.);
  for group in [left.as_slice(),right.as_slice()]{for pair in group.windows(2){let actual=pair[1].left()-pair[0].right();assert!((actual-reference).abs()<0.15,"dark={dark} dpi={dpi} w={w} max={maximized}: actual {actual} reference {reference} pair {pair:?}");}}
  ctx.data_mut(|d|d.insert_temp(Id::new("chrome-test-active-tools"),false));
  let(_,idle_without_active,p)=draw_phase(&ctx,&mut brand,&mut radio,w,maximized,vec![Event::PointerMoved(hits[3].center())],radio_panel::PanelPhase::Playing);
  assert_eq!(idle_without_active,hits,"hover/selection or expanded radio shifted neighboring hit targets");assert!((p.rect.right()-player.rect.right()).abs()<0.01);
  assert!(p.rect.left()<=player.rect.left()&&hits[7].right()<=p.rect.left());
 }}}}
}
