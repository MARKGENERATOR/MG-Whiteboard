use crate::{radio_panel::{self,PanelPhase,PanelState},ui};
use egui::*;
fn install_track_font(ctx:&Context){
 let mut defs=FontDefinitions::default();defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));crate::about::add_fonts(&mut defs,None);ctx.set_fonts(defs);
}
fn draw(ctx:&Context,logo:&mut radio_panel::RadioLogo,width:f32,phase:PanelPhase,title:Option<&str>,events:Vec<Event>)->(FullOutput,radio_panel::PanelLayout){
 let mut out=None;
 let result=ctx.run(RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(width,520.))),events,..Default::default()},|ctx|{
   TopBottomPanel::top("radio-test-header").exact_height(64.).frame(Frame::none().fill(ui::toolbar_fill(ctx)).inner_margin(Margin::symmetric(15.,7.))).show(ctx,|ui|{
    ui.spacing_mut().item_spacing=vec2(4.,4.);
    ui.horizontal_centered(|ui|{
      for n in ["File","Undo","Redo","Grid"]{ui::icon_button(ui,n,n,false,vec2(40.,44.));}
      ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
         ui::icon_button(ui,"Info","Info",false,vec2(40.,44.));ui::icon_button(ui,"Moon","Theme",false,vec2(40.,44.));
         out=Some(radio_panel::show(ui,&PanelState{phase,title,volume:0.25,error:None},logo));
      });
    });
   });
 });
 (result,out.unwrap())
}
#[test]fn radio_fits_actual_header_at_minimum_width_and_every_dpi(){
 for dark in [false,true]{for ppp in [1.0,1.25,1.5,2.0,3.0,4.0]{for w in [780.,1024.,1920.]{
    let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);ui::set_theme(&ctx,dark);ctx.set_pixels_per_point(ppp);let mut logo=radio_panel::RadioLogo::new(&ctx);
    let _=draw(&ctx,&mut logo,w,PanelPhase::Playing,Some("Synthetic metadata title that is deliberately very long to verify truncation"),vec![]);
    let(_,l)=draw(&ctx,&mut logo,w,PanelPhase::Playing,Some("Synthetic metadata title that is deliberately very long to verify truncation"),vec![]);
    assert!(l.rect.left()>180.&&l.rect.right()<w-90.,"overlaps prior toolbar buttons: {:?}",l.rect);
    assert!(l.rect.bottom()<=65.);
    for r in [l.logo,l.play,l.pause,l.stop,l.copy,l.slider,l.title,l.source]{assert!(l.rect.contains_rect(r),"radio child outside panel: {r:?}")}
    assert!(l.logo.right()<l.play.left()&&l.play.right()<l.pause.left()+0.1&&l.pause.right()<l.stop.left()+0.1&&l.stop.right()<l.copy.left()&&l.copy.right()<l.title.left()&&l.title.right()<l.slider.left()+0.1);
    assert_eq!(l.actions,Default::default(),"no autoplay and no spontaneous action");
 }}}
}
#[test]fn radio_controls_emit_actions_only_on_actual_click(){
 for dark in [false,true]{
   let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);ui::set_theme(&ctx,dark);
   let width=780.;let mut logo=radio_panel::RadioLogo::new(&ctx);
   let _=draw(&ctx,&mut logo,width,PanelPhase::Stopped,None,vec![]);
   let (_,l)=draw(&ctx,&mut logo,width,PanelPhase::Stopped,None,vec![]);
   assert_eq!(l.actions,Default::default());
   let mut click=|point:fn(&radio_panel::PanelLayout)->Pos2,phase:PanelPhase,title:Option<&str>|{
       for _ in 0..17{let _=draw(&ctx,&mut logo,width,phase,title,vec![]);}
       let (_,layout)=draw(&ctx,&mut logo,width,phase,title,vec![]);let p=point(&layout);
       let _=draw(&ctx,&mut logo,width,phase,title,vec![Event::PointerMoved(p),Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
       draw(&ctx,&mut logo,width,phase,title,vec![Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}])
   };
   let (_,p)=click(|l|l.play.center(),PanelPhase::Stopped,None);assert!(p.actions.play&&!p.actions.stop&&!p.actions.pause);
   let (_,p)=click(|l|l.stop.center(),PanelPhase::Stopped,None);assert!(!p.actions.stop);
   let (_,p)=click(|l|l.pause.center(),PanelPhase::Playing,None);assert!(p.actions.pause);
   let (_,p)=click(|l|l.play.center(),PanelPhase::Paused,None);assert!(p.actions.play);
   let (_,p)=click(|l|l.stop.center(),PanelPhase::Paused,None);assert!(p.actions.stop);
   let (_,p)=click(|l|l.stop.center(),PanelPhase::Buffering,None);assert!(p.actions.stop);
   let (_,p)=click(|l|l.copy.center(),PanelPhase::Playing,None);assert!(!p.actions.copied);
   let (out,p)=click(|l|l.copy.center(),PanelPhase::Playing,Some("Synthetic test title"));assert!(p.actions.copied);assert_eq!(out.platform_output.copied_text,"Synthetic test title");assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()=="Скопировано в буфер обмена")));
   let (_,p)=click(|l|pos2(l.slider.left()+l.slider.width()*0.75,l.slider.center().y),PanelPhase::Playing,None);assert!((p.actions.volume.unwrap()-0.75).abs()<0.03);
 }
}

#[test]fn radio_gain_snaps_to_only_exact_one_percent_steps_and_status_is_plain(){
 for i in 0..=1000{
   let v=radio_panel::volume_step(i as f32/1000.);
   assert!((v*100.-(v*100.).round()).abs()<0.00002);
   assert!((v-i as f32/1000.).abs()<=0.00501);
 }
 for i in 0..=100{let v=i as f32/100.;assert_eq!(radio_panel::volume_step(v),v);}
 assert_eq!(radio_panel::volume_step(0.),0.);assert_eq!(radio_panel::volume_step(1.),1.);
 assert_eq!(radio_panel::volume_step(f32::NAN),0.01);assert_eq!(radio_panel::volume_step(0.01),0.01);
 for phase in [PanelPhase::Stopped,PanelPhase::Buffering,PanelPhase::Playing,PanelPhase::Paused,PanelPhase::Error]{
   let label=radio_panel::phase_label(phase);assert!(!label.contains("HTTP"));
 }
 let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);let mut logo=radio_panel::RadioLogo::new(&ctx);let width=1280.;
 let _=draw(&ctx,&mut logo,width,PanelPhase::Playing,None,vec![]);let (_,l)=draw(&ctx,&mut logo,width,PanelPhase::Playing,None,vec![]);
 for (fraction,expected) in [(0.02,0.02),(0.081,0.08),(0.374,0.37),(0.626,0.63),(0.98,0.98)]{
   let pos=pos2(l.slider.left()+l.slider.width()*fraction,l.slider.center().y);
   let _=draw(&ctx,&mut logo,width,PanelPhase::Playing,None,vec![Event::PointerMoved(pos),Event::PointerButton{pos,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
   let (_,l)=draw(&ctx,&mut logo,width,PanelPhase::Playing,None,vec![Event::PointerButton{pos,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
   assert_eq!(l.actions.volume,Some(expected),"fraction {fraction}");
 }
}
#[test]fn radio_title_uses_available_width_and_has_no_hover_hint(){
 let synthetic="Synthetic Artist - A Long but Ordinary Track Name";
 for w in [1280.,1920.] {
   let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);let mut logo=radio_panel::RadioLogo::new(&ctx);
   let _=draw(&ctx,&mut logo,w,PanelPhase::Playing,Some(synthetic),vec![]);
   let(out,l)=draw(&ctx,&mut logo,w,PanelPhase::Playing,Some(synthetic),vec![]);
   assert!(l.slider.left()-l.title.left()>300.,"metadata room {}",l.title.width());
   assert!((l.title.center().y-l.stop.center().y).abs()<0.01);
   let title=out.shapes.iter().find_map(|s| match &s.shape{Shape::Text(t) if t.galley.text()==synthetic=>Some(t),_=>None}).expect("track paint");
   assert!(!title.galley.elided,"ordinary track should fit");
   assert!(matches!(title.galley.job.sections[0].format.font_id.family,FontFamily::Name(_)),"track title must use genuine bold face");
   assert!(!out.shapes.iter().any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="Эфир")));
 }
 let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);let mut logo=radio_panel::RadioLogo::new(&ctx);
 ctx.style_mut(|s|s.interaction.tooltip_delay=0.);
 let long="Extremely long synthetic metadata title that must elide and still appear once on hover, with no redundant tooltip".repeat(4);
 let _=draw(&ctx,&mut logo,780.,PanelPhase::Playing,Some(&long),vec![]);
 let(_,l)=draw(&ctx,&mut logo,780.,PanelPhase::Playing,Some(&long),vec![]);
 let (out,_)=draw(&ctx,&mut logo,780.,PanelPhase::Playing,Some(&long),vec![Event::PointerMoved(l.title.center())]);
 let (out2,_)=draw(&ctx,&mut logo,780.,PanelPhase::Playing,Some(&long),vec![]);
 let count=|o:&FullOutput|o.shapes.iter().filter(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()==long)).count();
 assert!(out.shapes.iter().chain(out2.shapes.iter()).any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()==long&&t.galley.elided)));
 assert_eq!(count(&out),1,"no track tooltip");assert_eq!(count(&out2),1,"no track tooltip after hover settles");
}

#[test]fn playback_icons_have_muted_gradient_and_distinct_disabled_tones(){
 for dark in [false,true]{
   let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);ui::set_theme(&ctx,dark);
   let mut logo=radio_panel::RadioLogo::new(&ctx);let _=draw(&ctx,&mut logo,1280.,PanelPhase::Stopped,None,vec![]);
   let (out,l)=draw(&ctx,&mut logo,1280.,PanelPhase::Stopped,None,vec![]);
   for (rect,enabled) in [(l.play,true),(l.pause,false),(l.stop,false)]{
     let meshes:Vec<_>=out.shapes.iter().filter_map(|s|match &s.shape{Shape::Mesh(m) if m.vertices.iter().all(|v|rect.contains(v.pos))=>Some(m),_=>None}).collect();
     assert!(!meshes.is_empty(),"missing gradient mesh");
     let levels:std::collections::HashSet<_>=meshes.iter().flat_map(|m|m.vertices.iter().map(|v|v.color.r())).collect();
     assert!(levels.len()>1,"gradient flattened");
     for level in levels{assert!(if dark{if enabled{(160..=205).contains(&level)}else{(78..=100).contains(&level)}}else if enabled{(80..=115).contains(&level)}else{(169..=190).contains(&level)});}
   }
 }
}

#[test]fn radio_card_animates_to_metadata_width_and_copy_is_fourth_control(){
 for dark in [false,true]{for w in [1280.,1920.]{
   let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);ui::set_theme(&ctx,dark);
   let mut logo=radio_panel::RadioLogo::new(&ctx);
   let short="Test Station - Short";
   let long="Synthetic Artist - A Moderately Long Example Title For Testing";
   let settle=|logo:&mut radio_panel::RadioLogo,title:&str|{
     for _ in 0..20{let _=draw(&ctx,logo,w,PanelPhase::Playing,Some(title),vec![]);}
     draw(&ctx,logo,w,PanelPhase::Playing,Some(title),vec![])
   };
   let(out,a)=settle(&mut logo,short);
   assert_eq!(a.copy.size(),a.stop.size());
   assert!((a.copy.left()-a.stop.right()-1.).abs()<0.01);
   assert!((a.copy.center().y-a.stop.center().y).abs()<0.01);
   let ink=out.shapes.iter().find_map(|s|match &s.shape{Shape::Text(t) if t.galley.text()==short=>Some(t.galley.mesh_bounds.translate(t.pos.to_vec2())),_=>None}).unwrap();
   assert!(ink.left()>a.copy.right()+3.&&ink.right()<a.slider.left()-3.);
   assert!((ink.center().x-a.title.center().x).abs()<0.25,"track ink not centered");
   let visual_copy_right=out.shapes.iter().filter_map(|s|match &s.shape{
     Shape::Rect(r) if a.copy.contains_rect(r.rect)&&r.stroke.width>0.=>Some(r.rect.right()+r.stroke.width/2.),
     Shape::LineSegment{points,stroke} if points.iter().all(|p|a.copy.contains(*p))=>Some(points[0].x.max(points[1].x)+stroke.width/2.),
     _=>None,
   }).fold(f32::NEG_INFINITY,f32::max);
   assert!(visual_copy_right.is_finite());
   let gap_left=ink.left()-visual_copy_right;let gap_right=(a.slider.left()-5.)-ink.right();
   assert!((gap_left-gap_right).abs()<1.,"unequal visible gaps {gap_left} / {gap_right}");
   assert!((gap_left-12.6).abs()<2.5&&(gap_right-12.6).abs()<2.5,"desired 12.6pt gaps {gap_left} / {gap_right}");

   let (_,b)=draw(&ctx,&mut logo,w,PanelPhase::Playing,Some(long),vec![]);
   assert!((b.rect.right()-a.rect.right()).abs()<0.01,"right edge moved");
   let (_,c)=settle(&mut logo,long);
   assert!(b.rect.width()>=a.rect.width()-0.1&&b.rect.width()<c.rect.width()-1.,"not animated {:?} {:?} {:?}",a.rect,b.rect,c.rect);
   assert!(c.rect.width()>a.rect.width()+30.&&c.rect.right()==a.rect.right());
   let (_,d)=settle(&mut logo,short);
   assert!((d.rect.width()-a.rect.width()).abs()<0.5,"card didn't shrink");
 }}
}
#[test]fn radio_drag_thumb_tracks_pointer_continuously_but_commits_one_percent_step(){
 let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);let mut logo=radio_panel::RadioLogo::new(&ctx);
 let _=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,None,vec![]);
 let(_,l)=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,None,vec![]);
 let a=pos2(l.slider.left()+l.slider.width()*0.25,l.slider.center().y);
 let _=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,None,vec![Event::PointerMoved(a),Event::PointerButton{pos:a,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
 let b=pos2(l.slider.left()+l.slider.width()*0.373,l.slider.center().y);
 let(out,l2)=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,None,vec![Event::PointerMoved(b)]);
 let thumb=|o:&FullOutput|o.shapes.iter().find_map(|s|match &s.shape{Shape::Circle(c) if (c.radius-5.).abs()<0.1&&l.slider.contains(c.center)=>Some(c.center),_=>None}).unwrap();
 assert_eq!(l2.actions.volume,Some(0.37));assert!((thumb(&out).x-b.x).abs()<0.1,"thumb should follow continuous drag");
 let(out,l2)=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,None,vec![Event::PointerButton{pos:b,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
 assert_eq!(l2.actions.volume,Some(0.37));assert!((thumb(&out).x-(l.slider.left()+l.slider.width()*0.37)).abs()<0.1,"thumb should snap to committed step");
}
#[test]fn radio_focused_slider_keyboard_changes_exactly_one_percent(){
 let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);let mut logo=radio_panel::RadioLogo::new(&ctx);
 let _=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,None,vec![]);
 let(_,l)=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,None,vec![]);
 let p=pos2(l.slider.left()+l.slider.width()*0.25,l.slider.center().y);
 let _=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,None,vec![Event::PointerMoved(p),Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
 let _=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,None,vec![Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
 for (key,expected) in [(Key::ArrowRight,0.26),(Key::ArrowLeft,0.24)]{
  let(_,l)=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,None,vec![Event::Key{key,physical_key:Some(key),pressed:true,repeat:false,modifiers:Modifiers::NONE}]);
  assert_eq!(l.actions.volume,Some(expected),"keyboard should use one-percent step");
  let _=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,None,vec![Event::Key{key,physical_key:Some(key),pressed:false,repeat:false,modifiers:Modifiers::NONE}]);
 }
}

#[test]fn radio_idle_has_only_logo_three_buttons_and_animated_active_expansion(){
 for dark in [false,true]{for w in [1280.,1920.]{
 let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);ui::set_theme(&ctx,dark);let mut logo=radio_panel::RadioLogo::new(&ctx);
 let _=draw(&ctx,&mut logo,w,PanelPhase::Stopped,None,vec![]);
 let(out,idle)=draw(&ctx,&mut logo,w,PanelPhase::Stopped,None,vec![]);
 assert!(idle.rect.width()<145.,"idle card not compact {}",idle.rect.width());
 for r in [idle.title,idle.copy,idle.slider,idle.source]{assert_eq!(r.size(),Vec2::ZERO);}
 assert!(!out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()=="NJOY Radio"||t.galley.text()=="Радио выключено"||t.galley.text().ends_with('%'))));
 let title="Synthetic Artist - Test track";
 let(_,early)=draw(&ctx,&mut logo,w,PanelPhase::Playing,Some(title),vec![]);
 assert!((early.rect.right()-idle.rect.right()).abs()<0.01);
 for _ in 0..20{let _=draw(&ctx,&mut logo,w,PanelPhase::Playing,Some(title),vec![]);}
 let(_,active)=draw(&ctx,&mut logo,w,PanelPhase::Playing,Some(title),vec![]);
 assert!(active.rect.width()>early.rect.width()+20.);
 assert_eq!(active.copy.size(),active.stop.size());assert!(active.slider.width()>20.);
 assert!((active.copy.left()-active.stop.right()-1.).abs()<0.01);
 let(_,stopping)=draw(&ctx,&mut logo,w,PanelPhase::Stopped,None,vec![]);
 for r in [stopping.title,stopping.copy,stopping.slider,stopping.source]{assert_eq!(r.size(),Vec2::ZERO);}
 for _ in 0..20{let _=draw(&ctx,&mut logo,w,PanelPhase::Stopped,None,vec![]);}
 let(_,again)=draw(&ctx,&mut logo,w,PanelPhase::Stopped,None,vec![]);
 assert!((again.rect.width()-idle.rect.width()).abs()<0.5);
 }}
}

#[test]fn copy_outline_gradient_and_size_match_the_playback_controls(){
 for dark in [false,true]{
  let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);ui::set_theme(&ctx,dark);
  let mut logo=radio_panel::RadioLogo::new(&ctx);let _=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,Some("Synthetic track"),vec![]);
  let(out,l)=draw(&ctx,&mut logo,1280.,PanelPhase::Playing,Some("Synthetic track"),vec![]);
  assert_eq!(l.copy.size(),l.stop.size());
  for control in [l.play,l.pause,l.stop]{let ink=out.shapes.iter().filter_map(|s|match &s.shape{Shape::Path(path) if !path.points.is_empty()&&path.points.iter().all(|p|control.contains(*p))=>Some(path.points.iter().fold(Rect::NOTHING,|r,p|r.union(Rect::from_min_max(*p,*p)))),_=>None}).fold(Rect::NOTHING,|a,b|a.union(b));assert!((ink.height()-14.).abs()<0.1&&(ink.center().y-control.center().y).abs()<0.05,"transport ink bounds {ink:?}");}
  let mut colors=std::collections::HashSet::new();let mut bounds=Rect::NOTHING;
  for s in out.shapes{
   if let Shape::LineSegment{points,stroke}=s.shape{if points.iter().all(|p|l.copy.contains(*p)){if let egui::epaint::ColorMode::Solid(c)=stroke.color{colors.insert(c.r());}bounds=bounds.union(Rect::from_two_pos(points[0],points[1]).expand(stroke.width/2.));}}
  }
  assert!(colors.len()>3,"copy outline missing neutral gradient");
  assert!(colors.iter().all(|v|if dark{(160..=205).contains(v)}else{(80..=115).contains(v)}));
  assert!((12.0..16.0).contains(&bounds.width())&&(bounds.height()-14.).abs()<0.3,"copy visual icon height mismatch {bounds:?}");
  assert!((bounds.center().y-l.stop.center().y).abs()<0.05);
 }
}

#[test]fn single_station_logo_has_no_selector_or_play_action(){
 for dark in [false,true]{for dpi in [1.,1.5]{
  let ctx=Context::default();ui::init_style(&ctx);install_track_font(&ctx);ui::set_theme(&ctx,dark);ctx.set_pixels_per_point(dpi);let mut logo=radio_panel::RadioLogo::new(&ctx);
  let _=draw(&ctx,&mut logo,1280.,PanelPhase::Stopped,None,vec![]);
  let (_,l)=draw(&ctx,&mut logo,1280.,PanelPhase::Stopped,None,vec![]);let p=l.logo.center();
  let _=draw(&ctx,&mut logo,1280.,PanelPhase::Stopped,None,vec![Event::PointerMoved(p),Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
  let (_,l)=draw(&ctx,&mut logo,1280.,PanelPhase::Stopped,None,vec![Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
  assert_eq!(l.actions,Default::default());assert!(!ctx.memory(|m|m.any_popup_open()),"static single-station logo must not open a selector");
 }}
}
