use crate::{model::{Item,P},render::Renderer,gpu::GpuCanvas};
use egui::{pos2,vec2,Rect,Context,RawInput,LayerId};
use std::time::Instant;

fn text()->Item{Item{kind:"Text".into(),font:"DejaVu Sans".into(),size:28.,text:"AV\nЁW".into(),x:100.,y:80.,..Default::default()}}

#[test]fn r10_shared_layout_caret_indices_and_kerning(){
 let mut renderer=Renderer::new();let i=text();let layout=renderer.text_layout(&i);
 assert_eq!(layout.carets.len(),i.text.chars().count()+1);
 for (n,c) in layout.carets.iter().enumerate(){assert_eq!(c.index,n);}
 assert_eq!(layout.lines.len(),2);assert_eq!((layout.lines[0].start,layout.lines[0].end),(0,2));assert_eq!((layout.lines[1].start,layout.lines[1].end),(3,5));
 assert_eq!(layout.caret(1).position.x,layout.glyphs[1].position.x,"caret agrees with kerned glyph origin");
 assert_eq!(layout.caret(3).position,P::new(0.,layout.line_height),"newline has next line's start caret");
 assert_eq!(layout.caret_world(3),P::new(i.x,i.y+layout.line_height));
 assert_eq!(layout.hit_test(layout.caret_world(4)),4);
 assert_eq!(renderer.text_metrics(&i),(layout.width,layout.height));
 let blank=renderer.text_layout(&Item{text:"\n\n".into(),..i});assert_eq!(blank.carets.len(),3);assert_eq!(blank.hit_test(blank.caret_world(2)),2);
}

fn draw(ctx:&Context,canvas:&mut GpuCanvas,renderer:&mut Renderer,i:&Item,zoom:f32,offset:P){
 let board=Rect::from_min_size(pos2(0.,0.),vec2(1000.,720.));
 let _=ctx.run(RawInput{screen_rect:Some(board),..Default::default()},|ctx|{let painter=ctx.layer_painter(LayerId::background());canvas.draw(ctx,&painter,renderer,std::slice::from_ref(i),None,board,zoom,offset,None);});
}
#[test]fn r10_wheel_cache_reuses_buckets_refines_and_pans(){
 let ctx=Context::default();crate::ui::init_style(&ctx);let mut renderer=Renderer::new();let mut i=text();let(w,h)=renderer.text_metrics(&i);i.w=w;i.h=h;
 let mut canvas=GpuCanvas::new();canvas.set_interactive_zoom(true);
 for n in 0..10{draw(&ctx,&mut canvas,&mut renderer,&i,1.+n as f32*0.01,P::new(n as f32*2.,-n as f32));}
 assert_eq!(canvas.text_texture_uploads(),1,"all events within density bucket must reuse the same tile");
 canvas.set_interactive_zoom(false);
 draw(&ctx,&mut canvas,&mut renderer,&i,1.09,P::new(21.,-11.));
 assert_eq!(canvas.text_texture_uploads(),2,"one native-resolution idle refinement");
 draw(&ctx,&mut canvas,&mut renderer,&i,1.09,P::new(53.17,24.5));
 i.translate(P::new(27.,19.));draw(&ctx,&mut canvas,&mut renderer,&i,1.09,P::new(60.,27.));
 assert_eq!(canvas.text_texture_uploads(),2,"pan and moving text reuse local textures");
}
#[test]fn r10_headless_wheel_upload_benchmark(){
 let mut renderer=Renderer::new();let mut i=text();i.text="Проверка текста / AV / Wi".into();let(w,h)=renderer.text_metrics(&i);i.w=w;i.h=h;
 let mut results=vec![];
 for interactive in [false,true]{
  let ctx=Context::default();crate::ui::init_style(&ctx);let mut canvas=GpuCanvas::new();canvas.set_interactive_zoom(interactive);let start=Instant::now();
  for n in 0..40{draw(&ctx,&mut canvas,&mut renderer,&i,1.+n as f32*0.008,P::new(n as f32*0.7,0.));}
  results.push((canvas.text_texture_uploads(),start.elapsed()));
 }
 println!("r10 CPU headless wheel benchmark (40 frames): native {:?}, interactive {:?}",results[0],results[1]);
 assert!(results[0].0>=30);assert!(results[1].0<=4);assert!(results[1].0*5<results[0].0);
}
#[test]fn r10_large_text_tiles_are_local_and_bounded(){
 let ctx=Context::default();crate::ui::init_style(&ctx);let mut renderer=Renderer::new();let mut i=text();i.text="W".repeat(350);let(w,h)=renderer.text_metrics(&i);i.w=w;i.h=h;
 let mut canvas=GpuCanvas::new();canvas.set_interactive_zoom(true);draw(&ctx,&mut canvas,&mut renderer,&i,3.,P::new(0.,-100.));
 let uploads=canvas.text_texture_uploads();assert!(uploads>0&&uploads<=6);
 assert!(canvas.cached_texture_sizes().iter().all(|s|s[0]<=1028&&s[1]<=1028));
 draw(&ctx,&mut canvas,&mut renderer,&i,3.,P::new(-30.,-100.));assert!(canvas.text_texture_uploads()<=uploads+1);
}
