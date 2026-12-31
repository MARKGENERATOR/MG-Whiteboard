use egui::*;
use crate::{about,about_logo,ui,render};
fn context(dark:bool,ppp:f32)->Context{
    let ctx=Context::default();
    ui::init_style(&ctx);
    ui::set_theme(&ctx,dark);
    ctx.style_mut(|style|style.animation_time=0.); // inspect settled opaque paint, not Area fade-in
    let mut defs=FontDefinitions::default();
    defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(render::FALLBACK_FONT));
    defs.families.entry(FontFamily::Proportional).or_default().push("embedded-cyrillic".into());
    about::add_fonts(&mut defs,None);
    ui::add_bottom_fonts(&mut defs);
    ctx.set_fonts(defs);
    ctx.set_pixels_per_point(ppp);
    ctx
}
fn frame(ctx:&Context,screen:Rect,tex:&TextureHandle,px:u32,events:Vec<Event>)->(FullOutput,about::AboutLayout){
    let mut layout=None;
    let out=ctx.run(RawInput{screen_rect:Some(screen),events,..Default::default()},|ctx|{
        layout=Some(about::show(ctx,tex,px));
    });
    (out,layout.unwrap())
}
#[test]
fn actual_about_layout_is_centered_and_native_pixel_aligned(){
    for dark in [false,true]{
        for ppp in [1.0,1.25,1.5,2.0,2.5,3.0,4.0]{
            let ctx=context(dark,ppp);
            // Apply context's font definitions and zoom before first logo.
            let _=ctx.run(RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(780.,520.))),..Default::default()},|_|{});
            let screen=Rect::from_min_size(Pos2::ZERO,vec2(780.,520.));
            let actual=ctx.pixels_per_point();
            let px=about::logo_pixels(actual);
            let tex=about_logo::render_logo(&ctx,px,dark);
            for _ in 0..3 {frame(&ctx,screen,&tex,px,vec![]);}
            let(out,l)=frame(&ctx,screen,&tex,px,vec![]);
            assert!(screen.contains_rect(l.card),"card outside screen, dark {dark}, dpi {actual}: {:?}",l.card);
            assert!((l.card.center()-screen.center()).length()<2.,"card center: {:?}",l.card);
            let columns=l.version_ink.width().max(l.developer_ink.width()).max(l.update_ink.right()-l.github_ink.left());
            let needed=l.title_ink.width().max(2.*columns-l.title_ink.width()).max(l.logo.width()+22.);
            assert!((l.card.width()-needed-32.).abs()<2./actual,"symmetric card width follows the centered title guide and full metadata: {:?}, needed {needed}",l.card);
            assert!(l.card.height()<350.,"compact card without large buttons: {:?}",l.card);
            for r in [l.logo,l.title,l.version,l.developer,l.github,l.youtube,l.update,l.close]{assert!(l.card.contains_rect(r),"control clipped: {r:?}")}
            assert!(l.update.width()<40.&&l.close.width()<32.,"icon controls must not be large buttons");
            assert!(l.update.contains_rect(l.update_ink)&&l.close.contains_rect(l.close_ink));
            assert!((l.card.right()-l.close_ink.right()-(l.close_ink.top()-l.card.top())).abs()<1./actual,"X margins not symmetric");
            assert!(l.close_ink.top()-l.card.top()>=12.);assert!(!l.close_ink.intersects(l.logo));
            for r in [l.logo,l.title_ink]{assert!((r.center().x-l.card.center().x).abs()<2.,"centered element offset {r:?} card {:?} DPI {actual}",l.card);}
            assert!((l.title_ink.left()-l.version_ink.left()).abs()<0.01,"version not on actual title ink guide");assert!((l.title_ink.left()-l.developer_ink.left()).abs()<0.01,"developer not on actual title ink guide");
            assert!((l.title_ink.left()-l.github_ink.left()).abs()<0.01,"icon row not on actual title ink guide");
            assert!(l.version_ink.left()-l.card.left()>=15.,"metadata column lacks left padding");
            let metadata_right=l.version_ink.right().max(l.developer_ink.right()).max(l.update_ink.right());
            assert!((metadata_right-l.card.right()).abs()>=15.,"metadata column lacks right padding");
            assert!(metadata_right<=l.card.right()-15.,"metadata clipped by centered title guide: {:?} vs {metadata_right}",l.card);
            let gap=(6.*actual).round()/actual;
            let row=[l.github_ink,l.youtube_ink,l.update_ink];
            for r in row{assert!((r.height()-row[0].height()).abs()<0.01);assert!((r.center().y-row[0].center().y).abs()<0.01);}
            for pair in row.windows(2){assert!((pair[1].left()-pair[0].right()-gap).abs()<1./actual,"unequal icon ink gap");}
            for (a,b) in [(l.title_ink,l.version_ink),(l.version_ink,l.developer_ink),(l.developer_ink,l.github_ink)]{
                assert!((b.top()-a.bottom()-gap).abs()<=1.1/actual,"vertical ink gap {} at DPI {actual}",b.top()-a.bottom());
            }
            assert!((l.card.bottom()-row[0].bottom()-(l.logo.top()-l.card.top())).abs()<=1.5/actual,"bottom optical pad");
            assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Circle(c) if c.fill==ui::palette(&ctx).icon&&c.center.distance(l.github_ink.center())<0.1&&(c.radius*2.-l.github_ink.height()).abs()<0.1)),"actual GitHub vector mark dark={dark} dpi={actual} expected={:?} ink={:?} circles={:?}",ui::palette(&ctx).icon,l.github_ink,out.shapes.iter().filter_map(|s|match &s.shape{Shape::Circle(c)=>Some((c.center,c.radius,c.fill)),_=>None}).collect::<Vec<_>>());
            assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Rect(r) if r.fill==Color32::from_rgb(239,36,36)&&r.rect==l.youtube_ink)),"actual YouTube play mark");
            assert!(!out.shapes.iter().any(|s|matches!(&s.shape,Shape::Rect(r) if r.fill!=Color32::TRANSPARENT&&[l.close,l.update].iter().any(|control|control.contains_rect(r.rect)&&r.rect.width()>8.&&r.rect.height()>8.))),"unexpected filled update/close tile");
            assert!((l.logo.width()*actual-px as f32).abs()<0.01);
            assert!((l.logo.min.x*actual).fract().abs()<0.001 || ((l.logo.min.x*actual).fract().abs()-1.).abs()<0.001);
            assert!((l.logo.min.y*actual).fract().abs()<0.001 || ((l.logo.min.y*actual).fract().abs()-1.).abs()<0.001);
            let mesh=ctx.tessellate(out.shapes,out.pixels_per_point);
            assert!(mesh.iter().any(|m|matches!(&m.primitive,egui::epaint::Primitive::Mesh(m) if m.texture_id==tex.id())));
            assert_eq!(about::VERSION,"v2.01.27 r21");
            assert!(matches!(about::title_font().family,FontFamily::Name(_)));
        }
    }
}
#[test]
fn actual_about_links_emit_exact_url_only_after_click_and_close_dismisses(){
    assert_eq!(about::GITHUB_URL,"https://github.com/MARKGENERATOR/MG-Whiteboard");
    assert_eq!(about::YOUTUBE_URL,"https://www.youtube.com/@MARKGENERATOR");
    for dark in [false,true]{
        let ctx=context(dark,1.);
        let screen=Rect::from_min_size(Pos2::ZERO,vec2(1000.,700.));
        let _=ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|_|{});
        let px=about::logo_pixels(ctx.pixels_per_point());
        let tex=about_logo::render_logo(&ctx,px,dark);
        frame(&ctx,screen,&tex,px,vec![]);
        let (out,l)=frame(&ctx,screen,&tex,px,vec![]);
        assert!(out.platform_output.open_url.is_none());
        for (r,url) in [(l.github,about::GITHUB_URL),(l.youtube,about::YOUTUBE_URL)]{
            let pos=r.center();
            let (_,_) = frame(&ctx,screen,&tex,px,vec![Event::PointerMoved(pos),Event::PointerButton{pos,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
            let(out,updated)=frame(&ctx,screen,&tex,px,vec![Event::PointerButton{pos,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
            assert!(!updated.dismissed);
            assert_eq!(out.platform_output.open_url.as_ref().map(|u|u.url.as_str()),Some(url),"wrong click for {url}");
        }
        let pos=l.update.center();
        frame(&ctx,screen,&tex,px,vec![Event::PointerMoved(pos),Event::PointerButton{pos,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
        let(out,updated)=frame(&ctx,screen,&tex,px,vec![Event::PointerButton{pos,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
        assert!(updated.check_update);assert!(!updated.dismissed);assert!(out.platform_output.open_url.is_none());
        let pos=l.close.center();
        frame(&ctx,screen,&tex,px,vec![Event::PointerMoved(pos),Event::PointerButton{pos,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
        let(out,updated)=frame(&ctx,screen,&tex,px,vec![Event::PointerButton{pos,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
        assert!(updated.dismissed,"close button didn't dismiss");
        assert!(out.platform_output.open_url.is_none());
    }
}

#[test]
fn about_text_supersampled_masks_are_grayscale_and_physical(){
    for (label,size,bold) in [("MG Whiteboard",29.,true),("Версия v2.01.27 r21",15.,false),("Разработчик: MARK GENERATOR",15.,false)]{
        let mut last=[0,0];
        for ppp in [1.0,1.25,1.5,2.,3.,4.]{
            let image=about::text_mask(label,size,ppp,bold);
            assert!(image.size[0]>last[0]&&image.size[1]>last[1]);last=image.size;
            assert!(image.pixels.iter().all(|p|p.r()==p.g()&&p.g()==p.b()&&p.b()==p.a()),"single-channel premultiplied coverage only");
            assert!(image.pixels.iter().any(|p|p.a()==0));
            assert!(image.pixels.iter().any(|p|p.a()==255));
            let levels:std::collections::HashSet<_>=image.pixels.iter().filter_map(|p|(p.a()>0&&p.a()<255).then_some(p.a())).collect();
            assert!(levels.len()>24,"glyph edges should carry continuous alpha, not binary stair steps");
        }
    }
}
#[test]
fn about_text_actual_upload_nearest_native_pixels_and_cached(){
    let ctx=context(false,1.25);let screen=Rect::from_min_size(Pos2::ZERO,vec2(1000.,700.));
    let _=ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|_|{});
    let ppp=ctx.pixels_per_point();let px=about::logo_pixels(ppp);let tex=about_logo::render_logo(&ctx,px,false);
    let(out,l)=frame(&ctx,screen,&tex,px,vec![]);
    let text_uploads:Vec<_>=out.textures_delta.set.iter().filter(|(id,delta)|*id!=tex.id()&&delta.options==TextureOptions::NEAREST&&delta.image.size()[0]>10).collect();
    assert_eq!(text_uploads.len(),3,"three independent static white AA text textures; icon controls are vectors");
    for r in [l.title,l.version,l.developer]{for value in [r.min.x*ppp,r.min.y*ppp,r.width()*ppp,r.height()*ppp]{assert!((value-value.round()).abs()<0.001);}}
    // egui may size a freshly created Area invisibly on its initial frame;
    // inspect the steady visible mesh, not the initial measurement pass.
    let ids:Vec<_>=text_uploads.iter().map(|(id,_)|*id).collect();
    let(next,l)=frame(&ctx,screen,&tex,px,vec![]);
    assert!(!next.textures_delta.set.iter().any(|(id,d)|*id!=tex.id()&&d.options==TextureOptions::NEAREST&&d.image.size()[0]>10),"static text reused at unchanged DPI");
    let(visible,_)=frame(&ctx,screen,&tex,px,vec![]);
    let mesh=ctx.tessellate(visible.shapes,visible.pixels_per_point);
    for id in ids{assert!(mesh.iter().any(|m|matches!(&m.primitive,egui::epaint::Primitive::Mesh(m) if m.texture_id==id)));}
    assert!(l.title.center().x.is_finite());
}

fn inline_frame(ctx:&Context,screen:Rect,tex:&TextureHandle,px:u32,status:about::InlineUpdate<'_>,time:f64,events:Vec<Event>)->(FullOutput,about::AboutLayout){
    let mut layout=None;
    let out=ctx.run(RawInput{screen_rect:Some(screen),time:Some(time),events,..Default::default()},|ctx|{layout=Some(about::show_with_update(ctx,tex,px,status));});
    (out,layout.unwrap())
}
#[test]
fn inline_update_states_are_compact_distinct_and_explicit(){
    use about::InlineUpdate::*;
    for dark in [false,true]{for ppp in [1.,1.25,2.]{
        let ctx=context(dark,ppp);let screen=Rect::from_min_size(Pos2::ZERO,vec2(780.,620.));
        let _=ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|_|{});
        let px=about::logo_pixels(ctx.pixels_per_point());
        let tex=ctx.load_texture("inline-test-logo",ColorImage::new([px as usize,px as usize],Color32::WHITE),TextureOptions::NEAREST);
        let states=[(Idle,""),(Checking,"Проверка…"),(Available{version:"v2.01.27 r21"},"Новая версия v2.01.27 r21"),(Downloading,"Загрузка…"),(Current,"Новых версий нет"),(NotFound,"Релиз не найден"),(Error{detail:"HTTP 403: доступ запрещён"},"Ошибка запроса")];
        let mut time=1.;
        let mut idle_h=0.;
        for (status,label) in states{
            let _=inline_frame(&ctx,screen,&tex,px,status,time,vec![]);time+=0.05;
            let(out,l)=inline_frame(&ctx,screen,&tex,px,status,time,vec![]);time+=0.05;
            assert!(screen.contains_rect(l.card));assert!(!l.check_update&&!l.install_update&&!l.decline_update&&!l.dismissed);
            assert!(out.platform_output.open_url.is_none());
            assert!(!l.github.intersects(l.youtube)&&!l.youtube.intersects(l.update),"6pt gaps may not produce overlapping targets");
            if status==Idle{idle_h=l.card.height();assert_eq!(l.status_ink,Rect::NOTHING);continue}
            assert!(l.card.height()>idle_h&&l.card.height()<440.);
            assert!(l.card.contains_rect(l.status_ink));
            assert!((l.status_ink.left()-l.title_ink.left()).abs()<0.1);
            assert!((l.status_ink.top()-l.github_ink.bottom()-(6.*ppp).round()/ppp).abs()<1.1/ppp);
            assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()==label)),"expected visible distinct state: {status:?}");
            if matches!(status,Error{..}){
                assert!(l.card.contains_rect(l.status_detail_ink));assert!((l.status_detail_ink.left()-l.title_ink.left()).abs()<0.1);
                assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()=="HTTP 403: доступ запрещён")));
                assert!(!out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()=="Новых версий нет")));
            }
            if matches!(status,Available{..}){
                assert!(l.card.contains_rect(l.install_rect)&&l.card.contains_rect(l.decline_rect));
                assert!(!l.install_rect.intersects(l.decline_rect));
                assert!((l.install_rect.size()-l.decline_rect.size()).length()<0.001,"equal button geometry apart from float rounding");
                for (rect,install) in [(l.install_rect,true),(l.decline_rect,false)]{
                    let pos=rect.center();let event=|pressed|Event::PointerButton{pos,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
                    let _=inline_frame(&ctx,screen,&tex,px,status,time,vec![Event::PointerMoved(pos),event(true)]);time+=0.05;
                    let(_,clicked)=inline_frame(&ctx,screen,&tex,px,status,time,vec![event(false)]);time+=0.05;
                    assert_eq!(clicked.install_update,install);assert_eq!(clicked.decline_update,!install);assert!(!clicked.check_update);
                }
            }else{assert_eq!(l.install_rect,Rect::NOTHING);assert_eq!(l.decline_rect,Rect::NOTHING);}
            if matches!(status,Checking|Downloading){
                let pos=l.update.center();let event=|pressed|Event::PointerButton{pos,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
                let _=inline_frame(&ctx,screen,&tex,px,status,time,vec![Event::PointerMoved(pos),event(true)]);time+=0.05;
                let(_,clicked)=inline_frame(&ctx,screen,&tex,px,status,time,vec![event(false)]);time+=0.05;
                assert!(!clicked.check_update&&!clicked.install_update&&!clicked.decline_update,"busy refresh cannot trigger a second request");
            }
        }
    }}
}
#[test]
fn checking_refresh_rotates_one_turn_per_second_without_moving_layout(){
    use about::InlineUpdate::Checking;
    let ctx=context(false,1.25);let screen=Rect::from_min_size(Pos2::ZERO,vec2(780.,620.));
    let _=ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|_|{});
    let px=about::logo_pixels(ctx.pixels_per_point());
    let tex=ctx.load_texture("rotation-test-logo",ColorImage::new([px as usize,px as usize],Color32::WHITE),TextureOptions::NEAREST);
    let _=inline_frame(&ctx,screen,&tex,px,Checking,0.5,vec![]);
    let mut baseline=None;let mut anchors=Vec::new();
    for time in [1.,1.25,1.5,1.75,2.]{
        let(out,l)=inline_frame(&ctx,screen,&tex,px,Checking,time,vec![]);
        let group=[l.card,l.github_ink,l.youtube_ink,l.update_ink,l.status_ink];
        if let Some(old)=baseline{assert_eq!(old,group,"spinner rotation moved card or icon row");}else{baseline=Some(group);}
        let paths:Vec<_>=out.shapes.iter().filter_map(|s|match &s.shape{
            Shape::Path(path) if path.fill==Color32::TRANSPARENT&&path.stroke.width>0.&&l.update.contains_rect(path.visual_bounding_rect())=>Some(path),_=>None
        }).collect();
        assert_eq!(paths.len(),2,"arc and arrow must be actual vector geometry");
        for p in &paths{assert!(l.update_ink.expand(0.1).contains_rect(p.visual_bounding_rect()),"rotation exceeds fixed ink envelope");}
        anchors.push(paths[0].points[0]-l.update_ink.center());
        assert!(!l.check_update);
    }
    for pair in anchors.windows(2){assert!(pair[0].dot(pair[1]).abs()<0.02);assert!(pair[0].x*pair[1].y-pair[0].y*pair[1].x>0.);}
    assert!((anchors[0]-anchors[4]).length()<0.02);
}
