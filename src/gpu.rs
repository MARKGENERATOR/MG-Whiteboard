use crate::{model::*,render::Renderer,ui::{palette,canvas_color}};
use egui::{Color32, Context, Painter, Pos2, Rect, Shape, Stroke, TextureHandle, TextureOptions, ColorImage,pos2,vec2};
use std::{collections::HashMap,hash::{Hash,Hasher}};
struct TextLayer{texture:TextureHandle,pixels:u64,last_used:u64}
const TEXT_TILE:i32=1024;
const TEXT_GUTTER:i32=2;
const TEXT_CACHE_PIXELS:u64=32_000_000;
const TEXT_CACHE_LAYERS:usize=128;
pub struct GpuCanvas{layers:HashMap<u64,TextureHandle>,retained_pixels:u64,text_layers:HashMap<u64,TextLayer>,text_pixels:u64,interactive_zoom:bool,tick:u64,text_uploads:u64}
impl GpuCanvas{
 pub fn new()->Self{Self{layers:HashMap::new(),retained_pixels:0,text_layers:HashMap::new(),text_pixels:0,interactive_zoom:false,tick:0,text_uploads:0}}
 /// While the wheel is moving, use bounded 1.25× raster density buckets.
 /// The caller resets this after the debounce to refine at native DPI.
 pub fn set_interactive_zoom(&mut self,active:bool){self.interactive_zoom=active;}
 #[cfg(test)]pub fn cached_layers(&self)->usize{self.layers.len()+self.text_layers.len()}
 #[cfg(test)]pub fn text_texture_uploads(&self)->u64{self.text_uploads}
 #[cfg(test)]pub fn cached_texture_sizes(&self)->Vec<[usize;2]>{self.layers.values().map(|t|t.size()).chain(self.text_layers.values().map(|t|t.texture.size())).collect()}
 pub fn draw(&mut self,ctx:&Context,painter:&Painter,renderer:&mut Renderer,items:&[Item],draft:Option<&Item>,board:Rect,zoom:f32,offset:P,grid:Option<f32>){self.draw_except(ctx,painter,renderer,items,draft,board,zoom,offset,grid,None)}
 pub fn draw_except(&mut self,ctx:&Context,painter:&Painter,renderer:&mut Renderer,items:&[Item],draft:Option<&Item>,board:Rect,zoom:f32,offset:P,grid:Option<f32>,skip:Option<usize>){
  self.tick=self.tick.wrapping_add(1);
  let base=board.min+vec2(offset.x,offset.y);let screen=|p:P|base+vec2(p.x*zoom,p.y*zoom);let view=B{l:(board.left()-base.x)/zoom,t:(board.top()-base.y)/zoom,r:(board.right()-base.x)/zoom,b:(board.bottom()-base.y)/zoom};
  let theme=palette(ctx);painter.rect_filled(board,0.,theme.bg);
  if let Some(world_step)=grid{let step=(world_step*zoom).max(1.);let st=Stroke::new((step/32.*0.8).clamp(0.6,8.),theme.grid);let mut x=board.left()+offset.x.rem_euclid(step);while x<board.right(){painter.line_segment([pos2(x,board.top()),pos2(x,board.bottom())],st);x+=step;}let mut y=board.top()+offset.y.rem_euclid(step);while y<board.bottom(){painter.line_segment([pos2(board.left(),y),pos2(board.right(),y)],st);y+=step;}}
  for item in items.iter().enumerate().filter_map(|(n,i)|if Some(n)==skip{None}else{Some(i)}).chain(draft.into_iter()){let bounds=if item.kind=="Text"{item.bounds().grow(item.size*2.)}else{item.bounds()};if !view.intersects(bounds.grow(2./zoom)){continue}if gpu_eligible(item){self.vector(painter,item,zoom,screen)}else{self.raster_layer(ctx,painter,renderer,item,bounds,board,base,zoom);}}
 }
 fn vector(&self,p:&Painter,i:&Item,zoom:f32,screen:impl Fn(P)->Pos2){
  let col=parse_color(&i.color);let color=canvas_color(p.ctx(),Color32::from_rgb(col[0],col[1],col[2]));let width=(i.width*zoom).max(0.1);let fill=i.fill_color.as_ref().map(|v|{let q=parse_color(v);canvas_color(p.ctx(),Color32::from_rgb(q[0],q[1],q[2]))});let b=i.base();let ctr=b.center();
  let path:Vec<Pos2>=match i.kind.as_str(){
   "Pen"=>stroke_polyline(&i.points,i.smooth_radius,(0.10/(zoom*p.ctx().pixels_per_point().max(0.5))).max(0.0001)).into_iter().map(&screen).collect(),
   "Line"|"Arrow"=>vec![screen(P::new(i.x,i.y)),screen(P::new(i.x+i.w,i.y+i.h))],
   "Rectangle"|"Square"|"Triangle"|"Diamond"=>{let mut v:Vec<Pos2>=i.poly().into_iter().map(&screen).collect();if let Some(c)=fill{if v.len()>=3{p.add(Shape::convex_polygon(v.clone(),c,Stroke::NONE));}}if let Some(first)=v.first(){v.push(*first)}v},
   "Circle"|"Ellipse"|"Sectors"=>{let center=screen(ctr);let radius=vec2(b.w()*zoom/2.,b.h()*zoom/2.);if let Some(c)=fill{p.add(Shape::ellipse_filled(center,radius,c));}
    let segments=((std::f32::consts::PI*(radius.x.max(radius.y).max(1.)/(0.20/p.ctx().pixels_per_point().max(0.5))).sqrt()).ceil() as usize).clamp(24,1400);(0..=segments).map(|n|{let a=std::f32::consts::TAU*n as f32/segments as f32;center+vec2(radius.x*a.cos(),radius.y*a.sin())}).collect()},_=>vec![]};
  stroke(p,&path,width,color,&i.style);
  if i.kind=="Arrow"{let angle=i.h.atan2(i.w);let q=P::new(i.x+i.w,i.y+i.h);let l=(i.width*3.5).max(14.);for d in [-0.5f32,0.5]{let a=angle+d;stroke(p,&[screen(q),screen(P::new(q.x-l*a.cos(),q.y-l*a.sin()))],width,color,"Сплошная");}}
  if i.kind=="Sectors"{for k in 0..i.sectors.clamp(2,360){let a=std::f32::consts::TAU*k as f32/i.sectors.max(2) as f32-std::f32::consts::FRAC_PI_2;stroke(p,&[screen(ctr),screen(P::new(ctr.x+b.w()/2.*a.cos(),ctr.y+b.h()/2.*a.sin()))],width,color,"Сплошная");}}
 }
 /// Text is cached in object-local coordinates. Panning/moving an object
 /// changes only its screen transform, not texture identity. While wheeling,
 /// neighboring zoom levels share a density bucket; after idle, a native
 /// physical-DPI tile is inserted and displayed without rescaling.
 fn text_layer(&mut self,ctx:&Context,painter:&Painter,renderer:&mut Renderer,i:&Item,_b:B,board:Rect,base:Pos2,zoom:f32){
  if i.text.is_empty(){return}
  let density=ctx.pixels_per_point().clamp(0.5,8.);let native=zoom*density;
  if !native.is_finite()||native<=0.{return}
  let raster=if self.interactive_zoom{
   // One bounded re-raster per ~25% scale change, rather than every
   // wheel event. Large glyphs use a transient 384px preview while moving.
   let bucket=1.25f32.powf((native.ln()/1.25f32.ln()).round());
   bucket.min(384./i.size.max(0.001)).max(0.01)
  }else{native};
  let screen_scale=zoom/raster;
  let mut origin=base+vec2(i.x*zoom,i.y*zoom);
  // At rest, one texture pixel maps to exactly one framebuffer pixel.
  // Snap only the display translation, by <= 0.5px, not model/caret values.
  if !self.interactive_zoom{origin=pos2((origin.x*density).round()/density,(origin.y*density).round()/density);}
  let mut local=i.clone();local.translate(P::new(-i.x,-i.y));
  // Normalize negative zero so equivalent placements have the same content key.
  local.x=0.;local.y=0.;let local_bounds=local.bounds().grow(local.size*2.);
  let local_min=pos2(local_bounds.l*raster,local_bounds.t*raster);let local_max=pos2(local_bounds.r*raster,local_bounds.b*raster);
  if ![local_min.x,local_min.y,local_max.x,local_max.y].iter().all(|v|v.is_finite()){return}
  let object=Rect::from_min_max(local_min.floor(),local_max.ceil());
  let visible=Rect::from_min_max(pos2((board.left()-origin.x)/screen_scale,(board.top()-origin.y)/screen_scale),pos2((board.right()-origin.x)/screen_scale,(board.bottom()-origin.y)/screen_scale)).expand(2.).intersect(object);
  if !visible.is_positive(){return}
  let mut content_hasher=std::collections::hash_map::DefaultHasher::new();hash_item(&local,&mut content_hasher);ctx.style().visuals.dark_mode.hash(&mut content_hasher);raster.to_bits().hash(&mut content_hasher);let content=content_hasher.finish();
  let x0=((visible.left()-object.left())/TEXT_TILE as f32).floor() as i32;let x1=((visible.right()-object.left())/TEXT_TILE as f32).ceil() as i32;
  let y0=((visible.top()-object.top())/TEXT_TILE as f32).floor() as i32;let y1=((visible.bottom()-object.top())/TEXT_TILE as f32).ceil() as i32;
  let gutter=if object.width()>TEXT_TILE as f32||object.height()>TEXT_TILE as f32{TEXT_GUTTER}else{0};
  // Bound pathological dimensions before loops; ordinary viewport tiles
  // are much fewer (even a 4K framebuffer uses under 25 tiles).
  if x1.saturating_sub(x0)>128||y1.saturating_sub(y0)>128{return}
  let mut adapted=false;
  for ty in y0..y1{for tx in x0..x1{
   let tile_x=object.left()+tx as f32*TEXT_TILE as f32;let tile_y=object.top()+ty as f32*TEXT_TILE as f32;
   let core=Rect::from_min_size(pos2(tile_x,tile_y),vec2(TEXT_TILE as f32,TEXT_TILE as f32)).intersect(object);
   if !core.is_positive(){continue}
   let w=core.width() as u32;let h=core.height() as u32;
   let render_w=w+2*gutter as u32;let render_h=h+2*gutter as u32;
   let mut hs=std::collections::hash_map::DefaultHasher::new();content.hash(&mut hs);(core.min.x as i64).hash(&mut hs);(core.min.y as i64).hash(&mut hs);w.hash(&mut hs);h.hash(&mut hs);let key=hs.finish();
   if !self.text_layers.contains_key(&key){
    if !adapted&&ctx.style().visuals.dark_mode{let display=|s:&str|{let c=parse_color(s);color_string(canvas_color(ctx,Color32::from_rgb(c[0],c[1],c[2])).to_array())};local.color=display(&local.color);local.fill_color=local.fill_color.as_deref().map(display);adapted=true;}
    let pixels=render_w as u64*render_h as u64;
    while !self.text_layers.is_empty()&&(self.text_layers.len()>=TEXT_CACHE_LAYERS||self.text_pixels+pixels>TEXT_CACHE_PIXELS){
     if let Some((&old,_))=self.text_layers.iter().min_by_key(|(_,v)|v.last_used){if let Some(entry)=self.text_layers.remove(&old){self.text_pixels=self.text_pixels.saturating_sub(entry.pixels);}}else{break}
    }
    let off=P::new(-core.min.x+gutter as f32,-core.min.y+gutter as f32);
    if let Some(pix)=renderer.render(std::slice::from_ref(&local),render_w,render_h,raster,off,None,None,[0,0,0,0]){
     let texture=ctx.load_texture(format!("text-local-{key}"),ColorImage::from_rgba_premultiplied([render_w as usize,render_h as usize],pix.data()),TextureOptions::LINEAR);
     self.text_layers.insert(key,TextLayer{texture,pixels,last_used:self.tick});self.text_pixels+=pixels;self.text_uploads=self.text_uploads.saturating_add(1);
    }
   }
   if let Some(entry)=self.text_layers.get_mut(&key){
    entry.last_used=self.tick;
    let dst=Rect::from_min_size(origin+core.min.to_vec2()*screen_scale,core.size()*screen_scale);
    // Two-pixel gutters keep linearly scaled adjacent tiles seam-free.
    let uv=Rect::from_min_max(pos2(gutter as f32/render_w as f32,gutter as f32/render_h as f32),pos2((gutter as u32+w)as f32/render_w as f32,(gutter as u32+h)as f32/render_h as f32));
    painter.image(entry.texture.id(),dst,uv,Color32::WHITE);
   }
  }}
 }
 fn raster_layer(&mut self,ctx:&Context,painter:&Painter,renderer:&mut Renderer,i:&Item,b:B,board:Rect,base:Pos2,zoom:f32){
  if i.kind=="Text"{self.text_layer(ctx,painter,renderer,i,b,board,base,zoom);return}
  let sr=Rect::from_min_max(base+vec2(b.l*zoom,b.t*zoom),base+vec2(b.r*zoom,b.b*zoom)).expand(3.).intersect(board);if !sr.is_positive(){return}
  // Non-text complex layers retain the previous cropped-screen raster path.
  let density=1.;
  let lo=pos2((sr.min.x*density).floor(),(sr.min.y*density).floor());
  let hi=pos2((sr.max.x*density).ceil(),(sr.max.y*density).ceil());
  let width=(hi.x-lo.x).max(1.) as u32;let height=(hi.y-lo.y).max(1.) as u32;
  let tile=width.max(height).max(1);
  let scale=zoom*density;
  for y in (0..height).step_by(tile as usize){for x in (0..width).step_by(tile as usize){
   let w=(width-x).min(tile);let h=(height-y).min(tile);
   let tile_lo=lo+vec2(x as f32,y as f32);
   let off=P::new(base.x*density-tile_lo.x,base.y*density-tile_lo.y);
   let mut hasher=std::collections::hash_map::DefaultHasher::new();hash_item(i,&mut hasher);
   ctx.style().visuals.dark_mode.hash(&mut hasher);scale.to_bits().hash(&mut hasher);density.to_bits().hash(&mut hasher);
   off.x.to_bits().hash(&mut hasher);off.y.to_bits().hash(&mut hasher);w.hash(&mut hasher);h.hash(&mut hasher);let key=hasher.finish();
   if !self.layers.contains_key(&key){
    if self.layers.len()>=64||self.retained_pixels+(w as u64*h as u64)>32_000_000{self.layers.clear();self.retained_pixels=0;}
    // Preserve original document colors; only adapt display masks in dark theme.
    let adapted=if ctx.style().visuals.dark_mode&&i.kind!="Image"{let mut copy=i.clone();let display=|s:&str|{let c=parse_color(s);color_string(canvas_color(ctx,Color32::from_rgb(c[0],c[1],c[2])).to_array())};copy.color=display(&i.color);copy.fill_color=i.fill_color.as_deref().map(display);Some(copy)}else{None};let drawing=adapted.as_ref().unwrap_or(i);
    if let Some(pix)=renderer.render(std::slice::from_ref(drawing),w,h,scale,off,None,None,[0,0,0,0]){
     let tex=ctx.load_texture(format!("board-layer-{key}"),ColorImage::from_rgba_premultiplied([w as usize,h as usize],pix.data()),TextureOptions::LINEAR);self.layers.insert(key,tex);self.retained_pixels+=w as u64*h as u64;
    }
   }
   if let Some(tex)=self.layers.get(&key){let rect=Rect::from_min_size(pos2(tile_lo.x/density,tile_lo.y/density),vec2(w as f32/density,h as f32/density));painter.image(tex.id(),rect,Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),Color32::WHITE);}
  }}
 }

}
pub fn gpu_eligible(item:&Item)->bool{item.erasures.is_empty()&&item.kind!="Text"&&item.kind!="Image"&&!(item.kind=="Pen"&&item.fill_color.is_some())}
fn hash_item(i:&Item,h:&mut impl Hasher){i.kind.hash(h);i.color.hash(h);i.style.hash(h);i.fill_color.hash(h);i.width.to_bits().hash(h);i.smooth_radius.to_bits().hash(h);i.x.to_bits().hash(h);i.y.to_bits().hash(h);i.w.to_bits().hash(h);i.h.to_bits().hash(h);for q in &i.points{q.x.to_bits().hash(h);q.y.to_bits().hash(h)}for e in &i.erasures{e.width.to_bits().hash(h);for q in &e.points{q.x.to_bits().hash(h);q.y.to_bits().hash(h)}}i.sectors.hash(h);i.text.hash(h);i.font.hash(h);i.size.to_bits().hash(h);i.bold.hash(h);i.italic.hash(h);i.underline.hash(h);i.image.hash(h);}

// Stroke coverage is a single continuous strip, not a pile of translucent
// capsules. The old full disk at every mouse sample overlapped the edge
// feather on both adjacent segments. At fractional zoom those repeated
// alpha blends turned a smooth red/blue edge into an opaque stair step.
// Share one cross section at each smooth join; only endpoints and genuinely
// sharp reversals have round caps. Extrusions are limited to radius+feather/2,
// so there are no acute-angle miter spikes.
#[derive(Clone,Copy)]
struct Coverage { inner:f32, outer:f32, solid:Color32 }
impl Coverage {
 fn new(width:f32,color:Color32,feather:f32)->Self {
  let width=width.max(0.01);let feather=feather.clamp(0.04,3.);
  // Box-filter footprint: a subpixel line has a lower, finite-width
  // coverage plateau instead of the former triangular under-estimate.
  let inner=(width-feather).abs()*0.5;let outer=(width+feather)*0.5;
  let solid=color.gamma_multiply((width/feather).min(1.));
  Self{inner,outer,solid}
 }
}
fn normal(d:egui::Vec2)->egui::Vec2 {vec2(-d.y,d.x)}
fn unit(d:egui::Vec2)->egui::Vec2{let l=d.length();if l>0.000001{d/l}else{vec2(1.,0.)}}
fn append_cap(mesh:&mut egui::Mesh,point:Pos2,side:egui::Vec2,outward:egui::Vec2,coverage:Coverage,full:bool) {
 let sweep=if full{std::f32::consts::TAU}else{std::f32::consts::PI};
 let count=((sweep*(coverage.outer/0.12).sqrt()).ceil() as usize).clamp(if full{16}else{8},if full{160}else{80});
 let base=mesh.vertices.len() as u32;mesh.colored_vertex(point,coverage.solid);
 for n in 0..=count{
  // Exact shared endpoints avoid tiny cap/strip seam gaps from sin(pi).
  let d=if n==0||full&&n==count{side}else if !full&&n==count{-side}else{let angle=sweep*n as f32/count as f32;side*angle.cos()+outward*angle.sin()};
  mesh.colored_vertex(point+d*coverage.inner,coverage.solid);
  mesh.colored_vertex(point+d*coverage.outer,Color32::TRANSPARENT);
 }
 for n in 0..count as u32{let i=base+1+2*n;let j=i+2;mesh.add_triangle(base,i,j);mesh.add_triangle(i,i+1,j+1);mesh.add_triangle(i,j+1,j);}
}
fn append_run(mesh:&mut egui::Mesh,points:&[Pos2],coverage:Coverage,closed:bool){
 if points.is_empty(){return}
 if points.len()==1{append_cap(mesh,points[0],vec2(1.,0.),vec2(0.,1.),coverage,true);return}
 let count=if closed{points.len()-1}else{points.len()};if count<2{return}
 let dirs:Vec<_>=points.windows(2).map(|p|unit(p[1]-p[0])).collect();
 let base=mesh.vertices.len() as u32;
 for k in 0..count{
  let p=points[k];
  let n=if k==0{if closed{unit(normal(dirs[count-1])+normal(dirs[0]))}else{normal(dirs[0])}}
   else if k==count-1&&!closed{normal(dirs[k-1])}
   else{unit(normal(dirs[k-1])+normal(dirs[k]))};
  for (dist,c) in [(-coverage.outer,Color32::TRANSPARENT),(-coverage.inner,coverage.solid),(coverage.inner,coverage.solid),(coverage.outer,Color32::TRANSPARENT)]{mesh.colored_vertex(p+n*dist,c);}
 }
 let edges=if closed{count}else{count-1};
 for k in 0..edges{
  let a=base+4*k as u32;let b=base+4*((k+1)%count) as u32;
  for j in 0..3{mesh.add_triangle(a+j,a+j+1,b+j+1);mesh.add_triangle(a+j,b+j+1,b+j);}
 }
 if !closed{
  append_cap(mesh,points[0],normal(dirs[0]),-dirs[0],coverage,false);
  let d=*dirs.last().unwrap();append_cap(mesh,points[count-1],normal(d),d,coverage,false);
 }
}
pub fn capsule_mesh(points:&[Pos2],width:f32,color:Color32,feather:f32)->egui::Mesh{
 let mut mesh=egui::Mesh::default();let coverage=Coverage::new(width,color,feather);
 let clean:Vec<_>=points.iter().copied().filter(|p|p.x.is_finite()&&p.y.is_finite()).fold(Vec::<Pos2>::new(),|mut acc,p|{if acc.last().is_none_or(|q|q.distance(p)>0.001){acc.push(p);}acc});
 if clean.len()<2{append_run(&mut mesh,&clean,coverage,false);return mesh}
 let sharp=|a:Pos2,b:Pos2,c:Pos2|unit(b-a).dot(unit(c-b))<0.15;
 let closed=clean.len()>3&&clean[0].distance(*clean.last().unwrap())<0.001;
 if closed&&!clean.windows(3).any(|p|sharp(p[0],p[1],p[2]))&&!sharp(clean[clean.len()-2],clean[0],clean[1]){
  append_run(&mut mesh,&clean,coverage,true);return mesh
 }
 let mut start=0;
 for k in 1..clean.len()-1{if sharp(clean[k-1],clean[k],clean[k+1]){append_run(&mut mesh,&clean[start..=k],coverage,false);start=k;}}
 append_run(&mut mesh,&clean[start..],coverage,false);mesh
}
// Liang–Barsky clipping in parametric segment distance. Intervals are
// computed in f64 so a very long off-screen line/dash does not require
// tessellating every missing dash, and phase remains exact after clipping.
pub(crate) fn visible_interval(a:Pos2,b:Pos2,r:Rect)->Option<(f64,f64)>{
 let (dx,dy)=((b.x-a.x)as f64,(b.y-a.y)as f64);let len=dx.hypot(dy);
 if len<1e-8{return None}
 let mut lo=0f64;let mut hi=1f64;
 for (p,q) in [(-dx,(a.x-r.left())as f64),(dx,(r.right()-a.x)as f64),(-dy,(a.y-r.top())as f64),(dy,(r.bottom()-a.y)as f64)]{
  if p.abs()<1e-12{if q<0.{return None}}else{let t=q/p;if p<0.{lo=lo.max(t);}else{hi=hi.min(t);}if lo>hi{return None}}
 }
 Some((lo*len,hi*len))
}
fn draw_mesh(p:&Painter,points:&[Pos2],width:f32,color:Color32,feather:f32){if !points.is_empty(){p.add(Shape::mesh(capsule_mesh(points,width,color,feather)));}}
fn physical_feather(p:&Painter)->f32{1.5/p.ctx().pixels_per_point().max(0.5)}
fn round_path(p:&Painter,points:&[Pos2],width:f32,color:Color32){
 if points.is_empty(){return}
 let feather=physical_feather(p);let clip=p.clip_rect().expand(width*0.5+feather+2.);
 if points.len()==1{if clip.contains(points[0]){draw_mesh(p,points,width,color,feather)}return}
 // Fast normal case: a short visible stroke remains a single GPU mesh.
 if points.iter().all(|q|clip.contains(*q)){draw_mesh(p,points,width,color,feather);return}
 let mut run=Vec::new();
 for seg in points.windows(2){
  let (a,b)=(seg[0],seg[1]);let len=a.distance(b) as f64;if len<1e-8{continue}
  if let Some((lo,hi))=visible_interval(a,b,clip){
   let d=(b-a)/(len as f32);let first=a+d*lo as f32;let last=a+d*hi as f32;
   if run.last().is_some_and(|q:&Pos2|q.distance(first)>0.01){draw_mesh(p,&run,width,color,feather);run.clear();}
   if run.is_empty(){run.push(first)}run.push(last);
   if hi<len-0.001{draw_mesh(p,&run,width,color,feather);run.clear();}
  }else if !run.is_empty(){draw_mesh(p,&run,width,color,feather);run.clear();}
 }
 draw_mesh(p,&run,width,color,feather);
}
fn stroke(p:&Painter,points:&[Pos2],width:f32,color:Color32,style:&str){
 if points.len()<2||style=="Сплошная"{round_path(p,points,width,color);return}
 let dots=style=="Точки";let on=(width*2.5).max(0.2) as f64;let off=(width*1.6).max(0.2) as f64;let period=if dots{(width*3.).max(0.2) as f64}else{on+off};
 let feather=physical_feather(p);let clip=p.clip_rect().expand(width*0.5+feather+2.);
 let mut phase=0f64;let mut dash=Vec::<Pos2>::new();
 for seg in points.windows(2){
  let (a,b)=(seg[0],seg[1]);let len=a.distance(b) as f64;if len<1e-8{continue}let d=(b-a)/(len as f32);
  if let Some((lo,hi))=visible_interval(a,b,clip){
   if dots{
    let start=(-phase).rem_euclid(period);let mut at=start+((lo-start)/period).ceil().max(0.)*period;
    while at<hi&&at<len{draw_mesh(p,&[a+d*at as f32],width,color,feather);at+=period;}
   }else{
    if lo>0.001&&!dash.is_empty(){draw_mesh(p,&dash,width,color,feather);dash.clear();}
    let mut at=lo;let mut pattern=(phase+lo).rem_euclid(period);
    while at<hi-1e-7{
     let active=pattern<on;let boundary=if active{on}else{period};let distance=(boundary-pattern).max(1e-7);let take=distance.min(hi-at);
     if active{let first=a+d*at as f32;if dash.last().is_some_and(|q|q.distance(first)>0.01){draw_mesh(p,&dash,width,color,feather);dash.clear();}if dash.is_empty(){dash.push(first)}dash.push(a+d*(at+take) as f32);}
     if take+1e-6>=distance{if active{draw_mesh(p,&dash,width,color,feather);dash.clear();pattern=on}else{pattern=0.;}}else{pattern+=take;}
     at+=take;
    }
    if hi<len-0.001&&!dash.is_empty(){draw_mesh(p,&dash,width,color,feather);dash.clear();}
   }
  }else if !dash.is_empty(){draw_mesh(p,&dash,width,color,feather);dash.clear();}
  phase=(phase+len).rem_euclid(period);
 }
 draw_mesh(p,&dash,width,color,feather);
}
