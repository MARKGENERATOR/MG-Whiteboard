use crate::model::*;
use tiny_skia::*;
use ab_glyph::{Font,FontArc,FontVec,ScaleFont,PxScale,GlyphId,point};
use std::{collections::HashMap,hash::{Hash,Hasher}};
pub const FALLBACK_FONT:&[u8]=include_bytes!("../assets/fonts/DejaVuSans.ttf");
const FALLBACK_BOLD:&[u8]=include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf");
const FALLBACK_ITALIC:&[u8]=include_bytes!("../assets/fonts/DejaVuSans-Oblique.ttf");
const FALLBACK_BOLD_ITALIC:&[u8]=include_bytes!("../assets/fonts/DejaVuSans-BoldOblique.ttf");
pub fn fallback_font(bold:bool,italic:bool)->&'static [u8]{match (bold,italic){(true,true)=>FALLBACK_BOLD_ITALIC,(true,false)=>FALLBACK_BOLD,(false,true)=>FALLBACK_ITALIC,_=>FALLBACK_FONT}}
// Small text uses cached single-channel glyph masks. The actual pixel scale
// and an eighth-pixel origin phase are key components, independent of color.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
struct GlyphKey{font:u64,id:u16,scale:u32,phase_x:u8,phase_y:u8}
struct GlyphMask{x:i32,y:i32,w:usize,h:usize,coverage:Vec<u8>}
const SMALL_GLYPH_PX:f32=24.;
const GLYPH_MASK_BUDGET:usize=8*1024*1024;
const GLYPH_CACHE_COUNT:usize=4096;
/// Positions are in document units, relative to the item's world origin.
/// Indices count Unicode characters (not UTF-8 bytes), including newlines.
#[derive(Clone,Copy,Debug)]
pub struct TextCaret{pub index:usize,pub position:P,pub height:f32,pub line:usize}
#[derive(Clone,Copy,Debug)]
pub struct TextGlyph{pub index:usize,pub position:P,pub advance:f32,pub glyph_id:GlyphId,pub fallback:bool}
#[derive(Clone,Copy,Debug)]
pub struct TextLine{pub start:usize,pub end:usize,pub y:f32,pub baseline:f32,pub width:f32}
#[derive(Clone,Debug)]
pub struct TextLayout{pub origin:P,pub width:f32,pub height:f32,pub line_height:f32,pub glyphs:Vec<TextGlyph>,pub carets:Vec<TextCaret>,pub lines:Vec<TextLine>}
impl TextLayout{
 pub fn caret(&self,index:usize)->TextCaret{self.carets[index.min(self.carets.len().saturating_sub(1))]}
 pub fn caret_world(&self,index:usize)->P{self.origin.add(self.caret(index).position)}
 pub fn hit_test(&self,world:P)->usize{
  let p=world.sub(self.origin);let row=(p.y/self.line_height.max(0.001)).floor().max(0.) as usize;
  let line=&self.lines[row.min(self.lines.len().saturating_sub(1))];
  (line.start..=line.end).min_by(|&a,&b|(self.carets[a].position.x-p.x).abs().total_cmp(&(self.carets[b].position.x-p.x).abs())).unwrap_or(line.start)
 }
}
pub struct Renderer{db:fontdb::Database,fonts:HashMap<(String,bool,bool),FontArc>,fallbacks:HashMap<(bool,bool),FontArc>,images:HashMap<u64,Pixmap>,glyphs:HashMap<GlyphKey,GlyphMask>,glyph_bytes:usize}
impl Renderer{
 pub fn new()->Self{let mut db=fontdb::Database::new();db.load_system_fonts();for font in [FALLBACK_FONT,FALLBACK_BOLD,FALLBACK_ITALIC,FALLBACK_BOLD_ITALIC]{db.load_font_data(font.to_vec());}Self{db,fonts:HashMap::new(),fallbacks:HashMap::new(),images:HashMap::new(),glyphs:HashMap::new(),glyph_bytes:0}}
 pub fn font_names(&self)->Vec<String>{let mut out:Vec<_>=self.db.faces().flat_map(|f|f.families.iter().map(|s|s.0.clone())).collect();out.sort();out.dedup();if out.is_empty(){out.push("Segoe UI".into())}out}
 pub fn font_data(&self,name:&str,bold:bool,italic:bool)->(Vec<u8>,u32){
  use fontdb::{Family,Query,Weight,Style};let weight=if bold{Weight::BOLD}else{Weight::NORMAL};let style=if italic{Style::Italic}else{Style::Normal};
  let fontdata=self.db.query(&Query{families:&[Family::Name(name),Family::Name("Segoe UI"),Family::Name("DejaVu Sans")],weight,style,..Default::default()}).and_then(|id|self.db.with_face_data(id,|bytes,index|(bytes.to_vec(),index)));
  fontdata.unwrap_or_else(||(fallback_font(bold,italic).to_vec(),0))
 }
 fn font(&mut self,name:&str,bold:bool,italic:bool)->Option<FontArc>{
  let key=(name.to_owned(),bold,italic);if let Some(f)=self.fonts.get(&key){return Some(f.clone())}
  let (bytes,index)=self.font_data(name,bold,italic);let f=FontArc::new(FontVec::try_from_vec_and_index(bytes,index).ok()?);self.fonts.insert(key,f.clone());Some(f)
 }
 fn fallback(&mut self,bold:bool,italic:bool)->Option<FontArc>{
  if let Some(f)=self.fallbacks.get(&(bold,italic)){return Some(f.clone())}
  let font=FontArc::try_from_slice(fallback_font(bold,italic)).ok()?;self.fallbacks.insert((bold,italic),font.clone());Some(font)
 }
 pub fn text_layout(&mut self,i:&Item)->TextLayout{
  let f=self.font(&i.font,i.bold,i.italic).or_else(||self.fallback(i.bold,i.italic)).expect("bundled fallback font");
  let size=i.size.max(0.001);let font=f.as_scaled(PxScale::from(size));
  let fallback=self.fallback(i.bold,i.italic);
  let fs=fallback.as_ref().map(|f|f.as_scaled(PxScale::from(size)));
  let line_height=size*1.25;let mut layout=TextLayout{origin:P::new(i.x,i.y),width:0.,height:line_height,line_height,glyphs:Vec::new(),carets:Vec::new(),lines:Vec::new()};
  let mut index=0usize;
  let line_count=i.text.split('\n').count();
  for (row,line) in i.text.split('\n').enumerate(){
   let top=row as f32*line_height;let baseline=top+font.ascent();let start=index;let mut x=0f32;let mut previous=None;
   layout.carets.push(TextCaret{index,position:P::new(0.,top),height:line_height,line:row});
   for ch in line.chars(){
    let primary_id=font.glyph_id(ch);let used_fallback=primary_id.0==0&&fs.is_some();
    let active=if used_fallback{fs.as_ref().unwrap()}else{&font};let id=active.glyph_id(ch);
    if !used_fallback{if let Some(prev)=previous{x+=font.kern(prev,id)}}
    // The caret between a kerning pair aligns to the next glyph's actual
    // origin, not to the previous glyph's unkerned nominal advance.
    if let Some(c)=layout.carets.last_mut(){c.position.x=x;}
    let advance=active.h_advance(id);
    layout.glyphs.push(TextGlyph{index,position:P::new(x,baseline),advance,glyph_id:id,fallback:used_fallback});
    x+=advance;index+=1;layout.carets.push(TextCaret{index,position:P::new(x,top),height:line_height,line:row});
    previous=if used_fallback{None}else{Some(id)};
   }
   layout.lines.push(TextLine{start,end:index,y:top,baseline,width:x});
   layout.width=layout.width.max(x);
   if row+1<line_count{index+=1;} // newline; the next row receives its own starting caret.
  }
  layout.width=(layout.width+size*0.15).max(size*0.5);layout.height=layout.lines.len() as f32*line_height;layout
 }
 pub fn text_metrics(&mut self,i:&Item)->(f32,f32){let layout=self.text_layout(i);(layout.width,layout.height)}

 fn image(&mut self,bytes:&[u8])->Option<&Pixmap>{
  let mut hs=std::collections::hash_map::DefaultHasher::new();bytes.hash(&mut hs);let key=hs.finish();
  if !self.images.contains_key(&key){let img=image::load_from_memory(bytes).ok()?.to_rgba8();let (w,h)=img.dimensions();let mut px=img.into_raw();for p in px.chunks_exact_mut(4){let a=p[3] as u16;for k in 0..3{p[k]=((p[k] as u16*a+127)/255) as u8}}let pix=Pixmap::from_vec(px,IntSize::from_wh(w,h)?)?;if self.images.len()>64{self.images.clear()}self.images.insert(key,pix);}
  self.images.get(&key)
 }
 pub fn render(&mut self,items:&[Item],width:u32,height:u32,scale:f32,offset:P,grid:Option<f32>,draft:Option<&Item>,background:[u8;4])->Option<Pixmap>{
  self.render_with_grid_color(items,width,height,scale,offset,grid,draft,background,[221,229,237,255])
 }
 pub fn render_with_grid_color(&mut self,items:&[Item],width:u32,height:u32,scale:f32,offset:P,grid:Option<f32>,draft:Option<&Item>,background:[u8;4],grid_color:[u8;4])->Option<Pixmap>{
  if width==0||height==0||(width as u64)*(height as u64)>140_000_000{return None}
  let mut main=Pixmap::new(width,height)?;main.fill(Color::from_rgba8(background[0],background[1],background[2],background[3]));
  if let Some(world_step)=grid{let step=(world_step*scale).max(1.);let thickness=(step/32.*0.8).clamp(0.6,8.);let mut x=offset.x.rem_euclid(step);while x<width as f32{stroke_line(&mut main,P::new(x,0.),P::new(x,height as f32),grid_color,thickness,Transform::identity());x+=step}let mut y=offset.y.rem_euclid(step);while y<height as f32{stroke_line(&mut main,P::new(0.,y),P::new(width as f32,y),grid_color,thickness,Transform::identity());y+=step}}
  let transform=Transform::from_row(scale,0.,0.,scale,offset.x,offset.y);
  for item in items.iter().chain(draft.into_iter()){
   let view=B{l:-offset.x/scale,t:-offset.y/scale,r:(width as f32-offset.x)/scale,b:(height as f32-offset.y)/scale};if !view.intersects(item.bounds().grow(30.)){continue}
   if item.erasures.is_empty(){self.draw(&mut main,item,transform,scale,offset)}else if let Some(mut layer)=Pixmap::new(width,height){self.draw(&mut layer,item,transform,scale,offset);for e in &item.erasures{if let Some(path)=smooth_path(&e.points,false){let mut p=Paint::default();p.anti_alias=true;p.blend_mode=BlendMode::Clear;let stroke=Stroke{width:e.width,line_cap:LineCap::Round,line_join:LineJoin::Round,..Default::default()};layer.stroke_path(&path,&p,&stroke,transform,None);}}main.draw_pixmap(0,0,layer.as_ref(),&PixmapPaint::default(),Transform::identity(),None);}
  }Some(main)
 }
 fn draw(&mut self,pix:&mut Pixmap,i:&Item,ts:Transform,scale:f32,off:P){
  if i.kind=="Image"{if let Some(bytes)=&i.image{if let Some(img)=self.image(bytes){let b=i.base();let it=Transform::from_row(b.w()*scale/img.width() as f32,0.,0.,b.h()*scale/img.height() as f32,b.l*scale+off.x,b.t*scale+off.y);let p=PixmapPaint{quality:FilterQuality::Bilinear,..Default::default()};pix.draw_pixmap(0,0,img.as_ref(),&p,it,None);}}return}
  if i.kind=="Text"{self.draw_text(pix,i,scale,off);return}
  let b=i.base();let r=Rect::from_ltrb(b.l,b.t,b.r,b.b);
  let shape=match i.kind.as_str(){"Circle"|"Ellipse"|"Sectors"=>r.and_then(PathBuilder::from_oval),"Rectangle"|"Square"=>r.map(PathBuilder::from_rect),"Triangle"|"Diamond"=>poly_path(&i.poly(),true),"Pen"=>pen_path(&i.points,i.smooth_radius,false),"Line"|"Arrow"=>poly_path(&[P::new(i.x,i.y),P::new(i.x+i.w,i.y+i.h)],false),_=>None};
  let c=parse_color(&i.color);
  if let Some(path)=shape{
   if let Some(fill)=&i.fill_color{let mut p=paint(parse_color(fill));p.anti_alias=true;let closed=if i.kind=="Pen"{pen_path(&i.points,i.smooth_radius,true)}else{Some(path.clone())};if let Some(q)=closed{pix.fill_path(&q,&p,FillRule::Winding,ts,None);}}
   let mut p=paint(c);p.anti_alias=true;
   let dash=match i.style.as_str(){"Пунктир"=>StrokeDash::new(vec![i.width*2.5,i.width*1.6],0.),"Точки"=>StrokeDash::new(vec![0.01,i.width*3.],0.),_=>None};
   pix.stroke_path(&path,&p,&Stroke{width:i.width.max(0.1),line_cap:LineCap::Round,line_join:LineJoin::Round,dash,..Default::default()},ts,None)
  }
  if i.kind=="Arrow"{let angle=i.h.atan2(i.w);let q=P::new(i.x+i.w,i.y+i.h);let l=(i.width*3.5).max(14.);for d in [-0.5f32,0.5]{let a=angle+d;stroke_line(pix,q,P::new(q.x-l*a.cos(),q.y-l*a.sin()),c,i.width,ts)}}
  if i.kind=="Sectors"{let ctr=b.center();for k in 0..i.sectors.clamp(2,360){let a=std::f32::consts::TAU*k as f32/i.sectors.max(2) as f32-std::f32::consts::FRAC_PI_2;stroke_line(pix,ctr,P::new(ctr.x+b.w()/2.*a.cos(),ctr.y+b.h()/2.*a.sin()),c,i.width,ts)}}
 }
 #[cfg(test)] pub fn cached_glyphs(&self)->usize{self.glyphs.len()}
 fn draw_text(&mut self,pix:&mut Pixmap,i:&Item,scale:f32,off:P){
  let Some(f)=self.font(&i.font,i.bold,i.italic)else{return};
  let pixel_size=i.size*scale;if !pixel_size.is_finite()||pixel_size<=0.||pixel_size>8192.{return}
  let layout=self.text_layout(i);let c=parse_color(&i.color);
  let fallback=self.fallback(i.bold,i.italic);
  let mut hasher=std::collections::hash_map::DefaultHasher::new();i.font.hash(&mut hasher);i.bold.hash(&mut hasher);i.italic.hash(&mut hasher);let font_key=hasher.finish();
  let left=i.x*scale+off.x;let top=i.y*scale+off.y;let w=pix.width() as f32;let h=pix.height() as f32;
  // The same unscaled layout is consumed by the invisible editor's caret
  // and the actual raster renderer. Zoom cannot change kerning or advances.
  for glyph in &layout.glyphs{
   let x=left+glyph.position.x*scale;let y=top+glyph.position.y*scale;let id=glyph.glyph_id;
   if y-pixel_size*2.>h{break}
   if x+pixel_size*2.<0.||x-pixel_size*2.>w||y+pixel_size*2.<0.{continue}
   let af=if glyph.fallback{fallback.as_ref().unwrap_or(&f)}else{&f};
   if pixel_size<=SMALL_GLYPH_PX{
    let (ix,phase_x)=phase(x);let (iy,phase_y)=phase(y);
    let key=GlyphKey{font:font_key^if glyph.fallback{0x8cee_21e7_a806_4af1}else{0},id:id.0,scale:pixel_size.to_bits(),phase_x,phase_y};
    if !self.glyphs.contains_key(&key){
     if let Some(mask)=small_glyph_mask(af,id,pixel_size,phase_x,phase_y){
      if self.glyphs.len()>=GLYPH_CACHE_COUNT||self.glyph_bytes+mask.coverage.len()>GLYPH_MASK_BUDGET{self.glyphs.clear();self.glyph_bytes=0;}
      self.glyph_bytes+=mask.coverage.len();self.glyphs.insert(key,mask);
     }
    }
    if let Some(mask)=self.glyphs.get(&key){blend_mask(pix,mask,ix,iy,c);}
   }else{
    let g=id.with_scale_and_position(PxScale::from(pixel_size),point(x,y));
    if let Some(outline)=af.outline_glyph(g){
     let bb=outline.px_bounds();let bx=bb.min.x.floor() as i32;let by=bb.min.y.floor() as i32;
     if bb.max.x>0.&&bb.max.y>0.&&bb.min.x<w&&bb.min.y<h{
      let stride=pix.width() as usize;let height=pix.height() as i32;let bytes=pix.data_mut();
      outline.draw(|gx,gy,coverage|{let xx=bx+gx as i32;let yy=by+gy as i32;if xx>=0&&xx<stride as i32&&yy>=0&&yy<height{blend_pixel(bytes,(yy as usize*stride+xx as usize)*4,c,(coverage*255.).round().clamp(0.,255.) as u8);}});
     }
    }
   }
  }
  if i.underline{for line in &layout.lines{let y=top+line.baseline*scale+scale.max(1.);if y>=-pixel_size&&y<=h+pixel_size{stroke_line(pix,P::new(left,y),P::new(left+line.width*scale,y),c,(pixel_size/16.).max(0.5),Transform::identity())}}}

 }

}

// Quantize only the small glyph cache key to 1/8 physical pixel: the
// displacement is at most 0.0625 px and stops panning from exploding cache.
fn phase(v:f32)->(i32,u8){let q=(v*8.).round()/8.;let base=q.floor();(base as i32,((q-base)*8.).round().clamp(0.,7.) as u8)}
fn small_glyph_mask(font:&FontArc,id:GlyphId,size:f32,px:u8,py:u8)->Option<GlyphMask>{
 let x=px as f32/8.;let y=py as f32/8.;
 let native=font.outline_glyph(id.with_scale_and_position(PxScale::from(size),point(x,y)))?;
 let b=native.px_bounds();let bx=b.min.x.floor() as i32;let by=b.min.y.floor() as i32;
 let w=(b.max.x.ceil() as i32-bx).max(0) as usize;let h=(b.max.y.ceil() as i32-by).max(0) as usize;
 if w==0||h==0||w*h>16384{return None}
 // 3× analytic coverage of one tiny glyph, area averaged back to the exact
 // native physical-pixel grid. No RGB ClearType or full-canvas supersampling.
 const SS:i32=3;let z=SS as f32;
 let high=font.outline_glyph(id.with_scale_and_position(PxScale::from(size*z),point(x*z,y*z)))?;
 let bounds=high.px_bounds();let hx=bounds.min.x.floor() as i32;let hy=bounds.min.y.floor() as i32;let mut sum=vec![0f32;w*h];
 high.draw(|gx,gy,c|{let ix=(hx+gx as i32).div_euclid(SS)-bx;let iy=(hy+gy as i32).div_euclid(SS)-by;if ix>=0&&ix<w as i32&&iy>=0&&iy<h as i32{sum[iy as usize*w+ix as usize]+=c.clamp(0.,1.);}});
 let coverage=sum.into_iter().map(|v|(v*255./(SS*SS) as f32).round().clamp(0.,255.) as u8).collect();
 Some(GlyphMask{x:bx,y:by,w,h,coverage})
}
fn blend_mask(pix:&mut Pixmap,mask:&GlyphMask,x:i32,y:i32,color:[u8;4]){
 let w=pix.width() as i32;let h=pix.height() as i32;let bytes=pix.data_mut();let bx=x+mask.x;let by=y+mask.y;
 let row0=(-by).max(0).min(mask.h as i32);let row1=(h-by).max(0).min(mask.h as i32);
 let col0=(-bx).max(0).min(mask.w as i32);let col1=(w-bx).max(0).min(mask.w as i32);
 for row in row0..row1{for col in col0..col1{let coverage=mask.coverage[row as usize*mask.w+col as usize];if coverage>0{blend_pixel(bytes,(((by+row) as usize*w as usize+(bx+col) as usize)*4),color,coverage);}}}
}
#[inline]
fn blend_pixel(bytes:&mut[u8],at:usize,color:[u8;4],coverage:u8){
 // grayscale coverage and premultiplied source-over. Identical alpha for
 // all RGB channels prevents colored edge fringes on transparent exports.
 let src=(coverage as u32*color[3] as u32+127)/255;let remain=255-src;
 for z in 0..3{bytes[at+z]=((color[z] as u32*src+bytes[at+z] as u32*remain+127)/255) as u8;}
 bytes[at+3]=(src+(bytes[at+3] as u32*remain+127)/255).min(255) as u8;
}
fn paint(c:[u8;4])->Paint<'static>{let mut p=Paint::default();p.set_color_rgba8(c[0],c[1],c[2],c[3]);p}
pub fn poly_path(points:&[P],close:bool)->Option<Path>{let first=points.first()?;let mut b=PathBuilder::new();b.move_to(first.x,first.y);for p in &points[1..]{b.line_to(p.x,p.y)}if points.len()==1{b.line_to(first.x+0.001,first.y)}if close{b.close()}b.finish()}
pub fn smooth_path(points:&[P],close:bool)->Option<Path>{let first=*points.first()?;let mut b=PathBuilder::new();b.move_to(first.x,first.y);let segments=smooth_segments(points);if segments.is_empty(){b.line_to(first.x+0.001,first.y)}else{for s in segments{b.cubic_to(s.c1.x,s.c1.y,s.c2.x,s.c2.y,s.b.x,s.b.y)}}if close{b.close()}b.finish()}
pub fn pen_path(points:&[P],radius:f32,close:bool)->Option<Path>{if radius==0.{poly_path(points,close)}else{smooth_path(&filtered_points(points,radius),close)}}
fn stroke_line(pix:&mut Pixmap,a:P,b:P,c:[u8;4],w:f32,ts:Transform){if let Some(path)=poly_path(&[a,b],false){let stroke=Stroke{width:w.max(0.1),line_cap:LineCap::Round,line_join:LineJoin::Round,..Default::default()};pix.stroke_path(&path,&paint(c),&stroke,ts,None)}}
