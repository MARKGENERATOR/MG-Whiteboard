use crate::{model::{Item,P},render::Renderer,gpu::GpuCanvas};
use egui::{pos2,vec2,Rect,Context,RawInput,LayerId,ViewportId};

fn text(size:f32)->Item{Item{kind:"Text".into(),text:"АаШ Wi".into(),font:"DejaVu Sans".into(),size,x:6.3,y:8.2,color:"#ef4144".into(),..Default::default()}}

#[test]fn r9_tiny_text_grayscale_premultiplied_coverage_and_cache(){
 let mut r=Renderer::new();let mut i=text(12.);let (w,h)=r.text_metrics(&i);i.w=w;i.h=h;
 let first=r.render(&[i.clone()],160,80,1.,P::default(),None,None,[0,0,0,0]).unwrap();
 assert!(first.data().chunks_exact(4).any(|p|p[3]>0&&p[3]<255));
 assert!(first.data().chunks_exact(4).any(|p|p[3]>100));
 for p in first.data().chunks_exact(4){for k in 0..3{let expected=[239,65,68][k] as f32*p[3] as f32/255.;assert!((p[k] as f32-expected).abs()<2.1,"colored fringe: {p:?}");}}
 let cached=r.cached_glyphs();assert!(cached>0);
 i.color="#377fe9".into();let second=r.render(&[i],160,80,1.,P::default(),None,None,[0,0,0,0]).unwrap();
 assert_eq!(cached,r.cached_glyphs(),"glyph mask cache must not depend on RGB");
 assert!(first.data().chunks_exact(4).zip(second.data().chunks_exact(4)).all(|(a,b)|a[3]==b[3]));
}

#[test]fn r9_native_high_dpi_text_retains_size_not_1500_px_cap(){
 let mut r=Renderer::new();let mut i=text(100.);i.text="H".into();i.x=2.;i.y=2.;let (w,h)=r.text_metrics(&i);i.w=w;i.h=h;
 let measure=|pix:&tiny_skia::Pixmap|{let width=pix.width() as usize;let mut min=(usize::MAX,usize::MAX);let mut max=(0,0);for (n,p) in pix.data().chunks_exact(4).enumerate(){if p[3]>128{min.0=min.0.min(n%width);min.1=min.1.min(n/width);max.0=max.0.max(n%width);max.1=max.1.max(n/width);}}assert!(min.0!=usize::MAX);(max.0-min.0+1,max.1-min.1+1)};
 let lo=r.render(&[i.clone()],160,160,1.,P::default(),None,None,[0,0,0,0]).unwrap();
 let hi=r.render(&[i],2560,2560,16.,P::default(),None,None,[0,0,0,0]).unwrap();
 let l=measure(&lo);let h=measure(&hi);
 assert!((h.0 as f32/l.0 as f32-16.).abs()<0.9);assert!((h.1 as f32/l.1 as f32-16.).abs()<0.9);
 assert!(hi.data().chunks_exact(4).any(|p|p[3]>0&&p[3]<255));
}

#[test]fn r9_canvas_text_textures_use_native_framebuffer_pixels(){
 let mut dims=Vec::new();for density in [1.,2.]{
  let ctx=Context::default();crate::ui::init_style(&ctx);let mut gpu=GpuCanvas::new();let mut renderer=Renderer::new();
  let mut i=text(18.);let(w,h)=renderer.text_metrics(&i);i.w=w;i.h=h;
  let board=Rect::from_min_size(pos2(0.,0.),vec2(400.,240.));
  let mut input=RawInput{screen_rect:Some(board),..Default::default()};input.viewports.entry(ViewportId::ROOT).or_default().native_pixels_per_point=Some(density);
  let _=ctx.run(input,|ctx|{assert!((ctx.pixels_per_point()-density).abs()<0.01);let p=ctx.layer_painter(LayerId::background());gpu.draw(ctx,&p,&mut renderer,std::slice::from_ref(&i),None,board,1.,P::default(),None);});
  assert_eq!(gpu.cached_layers(),1);let size=gpu.cached_texture_sizes()[0];dims.push(size);
 }
 assert!((dims[1][0] as i32-2*dims[0][0] as i32).abs()<=2);
 assert!((dims[1][1] as i32-2*dims[0][1] as i32).abs()<=2);
}
