use std::fmt::Write as FmtWrite;
use crate::{model::*,render::{Renderer,pen_path,poly_path},ui::{palette,canvas_color,set_theme}};
use std::io::{Cursor,Write,Seek,SeekFrom};
use image::{DynamicImage,ImageFormat,RgbaImage};
use tiny_skia::{Path,PathBuilder,PathSegment,Rect};
pub const FORMATS:[&str;6]=["PNG","JPG","WebP","BMP","TIFF","PDF"];
pub const PRESETS:[&str;12]=["HD","Full HD","2K","4K","8K","Для почты","A0","A1","A2","A3","A4","A5"];
pub const SHEETS:[&str;8]=["A0","A1","A2","A3","A4","A5","Letter","Legal"];
pub const ORIENT:[&str;3]=["Авто","Книжная","Альбомная"];
pub const DPI_VALUES:[u32;5]=[600,900,1200,1800,2400];
pub const DPI_LABELS:[&str;5]=["600","900","1200","1800","2400"];
const MAX_RASTER_PIXELS:u64=48_000_000;
const MAX_STREAM_PIXELS:u64=400_000_000;
const MAX_FILE_BYTES:u64=256*1024*1024;
#[derive(Clone,Debug,PartialEq,Eq,Hash)]pub struct Export{pub fmt:usize,pub preset:usize,pub quality:u8,pub dpi:u32,pub sheet:usize,pub orient:usize,pub dark:bool}
impl Default for Export{fn default()->Self{Self{fmt:0,preset:1,quality:100,dpi:600,sheet:4,orient:0,dark:false}}}
impl Export{
 pub fn rect(items:&[Item])->Option<B>{let b=bounds(items)?;let x=10f32.max(b.w()*0.025);let y=10f32.max(b.h()*0.025);Some(B{l:b.l-x,r:b.r+x,t:b.t-y,b:b.b+y})}
 fn landscape(&self,b:B)->bool{self.orient==2||(self.orient==0&&b.w()>b.h())}
 fn paper_for(&self,sheet:usize,b:B)->(f32,f32){let (mut w,mut h)=match sheet{0=>(841.,1189.),1=>(594.,841.),2=>(420.,594.),3=>(297.,420.),5=>(148.,210.),6=>(215.9,279.4),7=>(215.9,355.6),_=>(210.,297.)};if self.landscape(b){std::mem::swap(&mut w,&mut h)}(w,h)}
 pub fn dimensions(&self,b:B)->(u32,u32){if self.preset>=6{let (w,h)=self.paper_for(self.preset-6,b);return ((w*self.dpi as f32/25.4).round() as u32,(h*self.dpi as f32/25.4).round() as u32)}
 let (long,short)=match self.preset{0=>(1280,720),1|5=>(1920,1080),2=>(2560,1440),3=>(3840,2160),4=>(7680,4320),_=>(1920,1080)};if self.landscape(b){(long,short)}else{(short,long)}}
 pub fn paper(&self,b:B)->(f32,f32){self.paper_for(self.sheet,b)}
 pub fn generate(&self,renderer:&mut Renderer,items:&[Item],grid:Option<f32>)->Result<Vec<u8>,String>{
  let b=Self::rect(items).ok_or("Доска пуста")?;
  if ![b.l,b.r,b.t,b.b,b.w(),b.h()].iter().all(|x|x.is_finite())||b.w()<=0.||b.h()<=0.{return Err("Недопустимые границы рисунка".into())}
  let theme=ExportPalette::new(self.dark);
  // Transform a temporary copy only: serialized drawing colors and image bytes remain unchanged.
  let adjusted=self.dark.then(|| items.iter().map(|i|theme.adapt(i)).collect::<Vec<_>>());
  let items=adjusted.as_deref().unwrap_or(items);
  if self.fmt==5{return self.pdf(renderer,items,b,grid,&theme)}
  let(w,h)=self.dimensions(b);encode(renderer,items,b,w,h,self.dpi,self.fmt,self.quality,grid,&theme)
 }
 fn pdf(&self,renderer:&mut Renderer,items:&[Item],b:B,grid:Option<f32>,theme:&ExportPalette)->Result<Vec<u8>,String>{
  let (mw,mh)=self.paper(b);let (pw,ph)=(mw*72./25.4,mh*72./25.4);let margin=10.*72./25.4;
  let sx=((pw-2.*margin)/b.w()).min((ph-2.*margin)/b.h());let dw=b.w()*sx;let dh=b.h()*sx;let left=(pw-dw)/2.-b.l*sx;let top=ph-(ph-dh)/2.+b.t*sx;
  let mut commands=String::new();
  if self.dark {let [r,g,b,_]=theme.background;writeln!(&mut commands,"q {:.3} {:.3} {:.3} rg 0 0 {pw:.3} {ph:.3} re f Q",r as f32/255.,g as f32/255.,b as f32/255.).unwrap();}
  if let Some(step)=grid {commands.push_str(&grid_commands(PdfGrid{step:step*sx,x_origin:left,y_origin:top},pw,ph,theme.grid));}
  let mut pdf=Pdf::new();let mut resources=String::new();let mut total_pixels=0u64;
  // Vector shapes remain resolution independent: PDF does not require allocating a page-size bitmap.
  // For a complex object, rasterize only its own transparent layer at the chosen DPI.
  // This retains draw order and lets erasures reveal earlier objects and the page grid.
  for item in items{
   if let Some(path)=vector_path(item){
    if item.erasures.is_empty(){
     write!(&mut commands,"q {sx:.8} 0 0 -{sx:.8} {left:.8} {top:.8} cm\n").unwrap();
     vector_commands(&mut commands,item,&path);commands.push_str("Q\n");continue
    }
   }
   if item.kind=="Pen"&&item.points.is_empty(){continue}
   let r=item.bounds().grow(2.);let scale=sx*self.dpi as f32/72.;
   let w=(r.w()*scale).ceil().max(1.) as u32;let h=(r.h()*scale).ceil().max(1.) as u32;
   let pixels=w as u64*h as u64;total_pixels=total_pixels.saturating_add(pixels);
   if pixels>MAX_RASTER_PIXELS||total_pixels>MAX_RASTER_PIXELS||w>65535||h>65535{
    return Err(format!("PDF: сложные элементы требуют {w} × {h} px при {} DPI. Превышен безопасный предел растровой обработки (48 Мп на документ). Выберите меньший лист или DPI; векторные фигуры не ограничены.",self.dpi))
   }
   if item.kind=="Text"&&item.size*scale>1500.{return Err(format!("PDF: текст при {} DPI превышает поддерживаемый размер глифа (1500 px). Выберите меньший лист или DPI.",self.dpi))}
   let (jpg,alpha)=pdf_artwork(renderer,std::slice::from_ref(item),r,w,h,scale,theme.background)?;
   let mask=pdf.stream(format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode"),&alpha)?;
   let im=pdf.stream(format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /SMask {mask} 0 R"),&jpg)?;
   let name=format!("Im{im}");write!(&mut resources,"/{name} {im} 0 R ").unwrap();
   let x=left+r.l*sx;let y=top-r.t*sx-h as f32*72./self.dpi as f32;let rw=w as f32*72./self.dpi as f32;let rh=h as f32*72./self.dpi as f32;
   write!(&mut commands,"q {rw:.6} 0 0 {rh:.6} {x:.6} {y:.6} cm /{name} Do Q\n").unwrap();
  }
  pdf.finish(pw,ph,&resources,&commands)
 }
}
// Use the same palette and contrast transformation as the GPU canvas.
struct ExportPalette{ctx:egui::Context,background:[u8;4],grid:[u8;4]}
impl ExportPalette{
 fn new(dark:bool)->Self{
  let ctx=egui::Context::default();set_theme(&ctx,dark);let t=palette(&ctx);
  Self{ctx,background:if dark{t.bg.to_array()}else{[255,255,255,255]},grid:t.grid.to_array()}
 }
 fn adapt(&self,i:&Item)->Item{
  let mut copy=i.clone();
  if i.kind!="Image"{
   let display=|s:&str|{let [r,g,b,_]=parse_color(s);color_string(canvas_color(&self.ctx,egui::Color32::from_rgb(r,g,b)).to_array())};
   copy.color=display(&i.color);copy.fill_color=i.fill_color.as_deref().map(display);
  }
  copy
 }
}
fn check_image(w:u32,h:u32,fmt:usize)->Result<(),String>{
 if w==0||h==0{return Err("Недопустимые размеры изображения".into())}
 let codec_limit=match fmt{1=>65535,2=>16383,_=>u32::MAX};
 if w>codec_limit||h>codec_limit{return Err(format!("{}: размер {w} × {h} px превышает ограничение формата {codec_limit} px на сторону. Выберите меньший формат или DPI.",FORMATS.get(fmt).unwrap_or(&"Изображение")))}
 let limit=if fmt==0{MAX_STREAM_PIXELS}else if fmt==4{64_000_000}else{MAX_RASTER_PIXELS};if w as u64*h as u64>limit{return Err(format!("Размер {w} × {h} px превышает безопасный предел {} Мп. Выберите меньший формат или DPI.",limit/1_000_000))}
 Ok(())
}
fn encode(renderer:&mut Renderer,items:&[Item],b:B,w:u32,h:u32,dpi:u32,fmt:usize,quality:u8,grid:Option<f32>,theme:&ExportPalette)->Result<Vec<u8>,String>{
 check_image(w,h,fmt)?;let s=(w as f32/b.w()).min(h as f32/b.h());let off=P::new((w as f32-b.w()*s)/2.-b.l*s,(h as f32-b.h()*s)/2.-b.t*s);
 if items.iter().any(|i|i.kind=="Text"&&i.size*s>1500.){return Err("Размер растрового текста превышает предел глифа (1500 px). Выберите меньший размер изображения.".into())}
 let grid=grid.filter(|v|v.is_finite()&&*v>0.).map(|v|{let mut v=v;while v*s<4.{v*=2.;}v});
 if fmt==0||fmt==4{return encode_bands(renderer,items,w,h,s,off,dpi,fmt,grid,theme)}
 let pix=renderer.render_with_grid_color(items,w,h,s,off,grid,None,theme.background,theme.grid).ok_or("Недостаточно памяти")?;let raw=pix.data();
 let d=DynamicImage::ImageRgba8(RgbaImage::from_raw(w,h,raw.to_vec()).ok_or("Повреждённые данные")?);let mut out=Cursor::new(Vec::new());
 if fmt==1{let rgb=d.to_rgb8();let mut enc=image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out,quality);enc.encode_image(&rgb).map_err(|e|e.to_string())?;}else{let f=match fmt{2=>ImageFormat::WebP,3=>ImageFormat::Bmp,_=>return Err("Неизвестный формат".into())};d.write_to(&mut out,f).map_err(|e|e.to_string())?}
 let mut data=out.into_inner();if fmt==1{if let Some(pos)=data.windows(5).position(|q|q==b"JFIF\0"){if data.len()>=pos+12{data[pos+7]=1;let a=(dpi.min(65535) as u16).to_be_bytes();data[pos+8..pos+10].copy_from_slice(&a);data[pos+10..pos+12].copy_from_slice(&a);}}else{let a=(dpi.min(65535) as u16).to_be_bytes();let seg=[0xff,0xe0,0,16,b'J',b'F',b'I',b'F',0,1,1,1,a[0],a[1],a[0],a[1],0,0];data.splice(2..2,seg);}}if fmt==3&&data.len()>46{let ppm=((dpi as f32/0.0254).round() as u32).to_le_bytes();data[38..42].copy_from_slice(&ppm);data[42..46].copy_from_slice(&ppm);}
 if fmt==2{webp_dpi(&mut data,w,h,dpi)?}Ok(data)
}
// Stream high-resolution PNG/TIFF in narrow overlapping strips; no page-size RGBA allocation.
// Limit the encoded in-memory preview itself as well as total work.
#[derive(Default)]struct LimitedBuffer(Cursor<Vec<u8>>);
impl Write for LimitedBuffer{fn write(&mut self,data:&[u8])->std::io::Result<usize>{if self.0.position().saturating_add(data.len() as u64)>MAX_FILE_BYTES{return Err(std::io::Error::other("Размер файла превышает безопасный предел 256 МБ. Выберите меньший размер или DPI."));}self.0.write(data)}fn flush(&mut self)->std::io::Result<()>{self.0.flush()}}
impl Seek for LimitedBuffer{fn seek(&mut self,p:SeekFrom)->std::io::Result<u64>{let n=self.0.seek(p)?;if n>MAX_FILE_BYTES{Err(std::io::Error::other("Размер файла превышает 256 МБ."))}else{Ok(n)}}}
fn encode_bands(renderer:&mut Renderer,items:&[Item],w:u32,h:u32,s:f32,off:P,dpi:u32,fmt:usize,grid:Option<f32>,theme:&ExportPalette)->Result<Vec<u8>,String>{
 let rows=(4_000_000/w.max(1)).clamp(1,512);let mut out=LimitedBuffer::default();
 let mut band=|y:u32,n:u32,write:&mut dyn FnMut(&[u8])->Result<(),String>|->Result<(),String>{
  let start=y.saturating_sub(12);let end=(y+n+12).min(h);let pix=renderer.render_with_grid_color(items,w,end-start,s,P::new(off.x,off.y-start as f32),grid,None,theme.background,theme.grid).ok_or("Недостаточно памяти для полосы экспорта")?;
  let stride=w as usize*4;let a=(y-start)as usize*stride;write(&pix.data()[a..a+n as usize*stride])
 };
 if fmt==0{
  {let mut e=png::Encoder::new(&mut out,w,h);e.set_color(png::ColorType::Rgba);e.set_depth(png::BitDepth::Eight);let ppm=(dpi as f32/0.0254).round() as u32;e.set_pixel_dims(Some(png::PixelDimensions{xppu:ppm,yppu:ppm,unit:png::Unit::Meter}));let mut writer=e.write_header().map_err(|e|e.to_string())?;
   let mut stream=writer.stream_writer_with_size(64*1024).map_err(|e|e.to_string())?;for y in (0..h).step_by(rows as usize){band(y,rows.min(h-y),&mut|data|stream.write_all(data).map_err(|e|e.to_string()))?}stream.finish().map_err(|e|e.to_string())?;writer.finish().map_err(|e|e.to_string())?;
  }
 }else{
  {let mut enc=tiff::encoder::TiffEncoder::new(&mut out).map_err(|e|e.to_string())?;
   let mut im=enc.new_image::<tiff::encoder::colortype::RGBA8>(w,h).map_err(|e|e.to_string())?;im.rows_per_strip(rows).map_err(|e|e.to_string())?;im.resolution(tiff::tags::ResolutionUnit::Inch,tiff::encoder::Rational{n:dpi,d:1});for y in (0..h).step_by(rows as usize){band(y,rows.min(h-y),&mut|data|im.write_strip(data).map_err(|e|e.to_string()))?}im.finish().map_err(|e|e.to_string())?;
  }
 }
 Ok(out.0.into_inner())
}
fn webp_dpi(data:&mut Vec<u8>,w:u32,h:u32,dpi:u32)->Result<(),String>{
 // WebP has no pHYs-like chunk. Store the requested print density using an EXIF TIFF IFD.
 if data.len()<20||&data[..4]!=b"RIFF"||&data[8..12]!=b"WEBP"{return Err("Некорректный WebP".into())}
 if &data[12..16]==b"VP8X"{data[20]|=8;}else{let mut x=vec![b'V',b'P',b'8',b'X',10,0,0,0,8,0,0,0];x.extend(&(w-1).to_le_bytes()[..3]);x.extend(&(h-1).to_le_bytes()[..3]);data.splice(12..12,x);}
 let mut exif=b"II*\0\x08\0\0\0".to_vec();exif.extend(3u16.to_le_bytes());
 for (tag,typ,count,value) in [(0x011au16,5u16,1u32,50u32),(0x011bu16,5,1,58),(0x0128u16,3,1,2)]{exif.extend(tag.to_le_bytes());exif.extend(typ.to_le_bytes());exif.extend(count.to_le_bytes());exif.extend(value.to_le_bytes());}
 exif.extend(0u32.to_le_bytes());for _ in 0..2{exif.extend(dpi.to_le_bytes());exif.extend(1u32.to_le_bytes());}
 data.extend(b"EXIF");data.extend((exif.len() as u32).to_le_bytes());data.extend(exif);if data.len()%2!=0{data.push(0)}let n=(data.len()-8) as u32;data[4..8].copy_from_slice(&n.to_le_bytes());Ok(())
}
struct PdfGrid{step:f32,x_origin:f32,y_origin:f32}
fn pdf_artwork(renderer:&mut Renderer,items:&[Item],b:B,w:u32,h:u32,scale:f32,background:[u8;4])->Result<(Vec<u8>,Vec<u8>),String>{
 use flate2::{Compression,write::ZlibEncoder};
 let off=P::new(-b.l*scale,-b.t*scale);
 let pix=renderer.render(items,w,h,scale,off,None,None,[0,0,0,0]).ok_or("Недостаточно памяти")?;
 let mut rgb=Vec::with_capacity(w as usize*h as usize*3);let mut mask=ZlibEncoder::new(Vec::new(),Compression::fast());
 let mut alpha_row=Vec::with_capacity(w as usize);
 for row in pix.data().chunks_exact(w as usize*4){alpha_row.clear();for px in row.chunks_exact(4){let a=px[3] as u32;alpha_row.push(px[3]);for (channel,&v) in px[..3].iter().enumerate(){rgb.push(if a==0{background[channel]}else{((v as u32*255+a/2)/a).min(255) as u8});}}mask.write_all(&alpha_row).map_err(|e|e.to_string())?;}
 let alpha=mask.finish().map_err(|e|e.to_string())?;let mut jpg=Vec::new();image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg,100).encode(&rgb,w,h,image::ExtendedColorType::Rgb8).map_err(|e|e.to_string())?;Ok((jpg,alpha))
}
fn grid_commands(g:PdfGrid,pw:f32,ph:f32,color:[u8;4])->String{
 use std::fmt::Write as FmtWrite;
 let mut step=g.step;if !step.is_finite()||step<=0.0{return String::new()}while step<1.0{step*=2.0;}let thickness=(step*0.025).clamp(0.12,0.8);let mut commands=format!("q {:.3} {:.3} {:.3} RG {thickness:.3} w\n",color[0] as f32/255.,color[1] as f32/255.,color[2] as f32/255.);
 let mut x=g.x_origin.rem_euclid(step);while x<=pw{writeln!(&mut commands,"{x:.3} 0 m {x:.3} {ph:.3} l").unwrap();x+=step;}
 let mut y=g.y_origin.rem_euclid(step);while y<=ph{writeln!(&mut commands,"0 {y:.3} m {pw:.3} {y:.3} l").unwrap();y+=step;}commands.push_str("S Q\n");commands
}
fn vector_path(i:&Item)->Option<Path>{
 let b=i.base();let r=Rect::from_ltrb(b.l,b.t,b.r,b.b);
 match i.kind.as_str(){"Circle"|"Ellipse"|"Sectors"=>r.and_then(PathBuilder::from_oval),"Rectangle"|"Square"=>r.map(PathBuilder::from_rect),"Triangle"|"Diamond"=>poly_path(&i.poly(),true),"Pen"=>pen_path(&i.points,i.smooth_radius,false),"Line"|"Arrow"=>poly_path(&[P::new(i.x,i.y),P::new(i.x+i.w,i.y+i.h)],false),_=>None}
}
fn pdf_path(out:&mut String,path:&Path){
 use std::fmt::Write as FmtWrite;
 let mut prev=tiny_skia::Point::from_xy(0.,0.);
 for segment in path.segments(){match segment{
  PathSegment::MoveTo(p)=>{writeln!(out,"{:.6} {:.6} m",p.x,p.y).unwrap();prev=p;}
  PathSegment::LineTo(p)=>{writeln!(out,"{:.6} {:.6} l",p.x,p.y).unwrap();prev=p;}
  PathSegment::QuadTo(a,b)=>{let c1=tiny_skia::Point::from_xy(prev.x+(a.x-prev.x)*(2./3.),prev.y+(a.y-prev.y)*(2./3.));let c2=tiny_skia::Point::from_xy(b.x+(a.x-b.x)*(2./3.),b.y+(a.y-b.y)*(2./3.));writeln!(out,"{:.6} {:.6} {:.6} {:.6} {:.6} {:.6} c",c1.x,c1.y,c2.x,c2.y,b.x,b.y).unwrap();prev=b;}
  PathSegment::CubicTo(a,b,c)=>{writeln!(out,"{:.6} {:.6} {:.6} {:.6} {:.6} {:.6} c",a.x,a.y,b.x,b.y,c.x,c.y).unwrap();prev=c;}
  PathSegment::Close=>out.push_str("h\n")
 }}
}
fn vector_commands(out:&mut String,i:&Item,path:&Path){
 use std::fmt::Write as FmtWrite;
 let color=parse_color(&i.color);let width=i.width.max(0.1);
 if let Some(fill)=&i.fill_color{let c=parse_color(fill);writeln!(out,"{:.6} {:.6} {:.6} rg",c[0] as f32/255.,c[1] as f32/255.,c[2] as f32/255.).unwrap();if i.kind=="Pen"{if let Some(closed)=pen_path(&i.points,i.smooth_radius,true){pdf_path(out,&closed);}}else{pdf_path(out,path);}out.push_str("f\n");}
 writeln!(out,"{:.6} {:.6} {:.6} RG {width:.6} w 1 J 1 j",color[0] as f32/255.,color[1] as f32/255.,color[2] as f32/255.).unwrap();
 match i.style.as_str(){"Пунктир"=>writeln!(out,"[{:.6} {:.6}] 0 d",width*2.5,width*1.6).unwrap(),"Точки"=>writeln!(out,"[0.010000 {:.6}] 0 d",width*3.).unwrap(),_=>out.push_str("[] 0 d\n")}
 pdf_path(out,path);out.push_str("S\n[] 0 d\n");
 let mut line=|a:P,b:P|{writeln!(out,"{:.6} {:.6} m {:.6} {:.6} l S",a.x,a.y,b.x,b.y).unwrap();};
 if i.kind=="Arrow"{let angle=i.h.atan2(i.w);let q=P::new(i.x+i.w,i.y+i.h);let l=(i.width*3.5).max(14.);for d in [-0.5f32,0.5]{let a=angle+d;line(q,P::new(q.x-l*a.cos(),q.y-l*a.sin()));}}
 if i.kind=="Sectors"{let b=i.base();let ctr=b.center();for k in 0..i.sectors.clamp(2,360){let a=std::f32::consts::TAU*k as f32/i.sectors.max(2) as f32-std::f32::consts::FRAC_PI_2;line(ctr,P::new(ctr.x+b.w()/2.*a.cos(),ctr.y+b.h()/2.*a.sin()));}}
}
struct Pdf{bytes:Vec<u8>,offsets:Vec<usize>}
impl Pdf{
 fn new()->Self{Self{bytes:b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec(),offsets:vec![0;5]}}
 fn object(&mut self,n:usize,data:&[u8])->Result<(),String>{self.offsets[n]=self.bytes.len();write!(&mut self.bytes,"{n} 0 obj\n").map_err(|e|e.to_string())?;self.bytes.extend(data);self.bytes.extend(b"\nendobj\n");Ok(())}
 fn stream(&mut self,dict:String,data:&[u8])->Result<usize,String>{let n=self.offsets.len();self.offsets.push(self.bytes.len());write!(&mut self.bytes,"{n} 0 obj\n<< {dict} /Length {} >>\nstream\n",data.len()).map_err(|e|e.to_string())?;self.bytes.extend(data);self.bytes.extend(b"\nendstream\nendobj\n");Ok(n)}
 fn finish(mut self,pw:f32,ph:f32,resources:&str,commands:&str)->Result<Vec<u8>,String>{
 let contents=self.stream(String::new(),commands.as_bytes())?;
 self.object(1,b"<< /Type /Catalog /Pages 2 0 R >>")?;self.object(2,b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>")?;self.object(3,format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw:.3} {ph:.3}] /Resources << /XObject << {resources} >> >> /Contents {contents} 0 R >>").as_bytes())?;self.object(4,b"<< /Title (MG Whiteboard) /Author (PLAV) >>")?;
 let size=self.offsets.len();let xref=self.bytes.len();write!(&mut self.bytes,"xref\n0 {size}\n0000000000 65535 f \n").map_err(|e|e.to_string())?;for pos in &self.offsets[1..]{write!(&mut self.bytes,"{pos:010} 00000 n \n").map_err(|e|e.to_string())?}write!(&mut self.bytes,"trailer\n<< /Size {size} /Root 1 0 R /Info 4 0 R >>\nstartxref\n{xref}\n%%EOF\n").map_err(|e|e.to_string())?;Ok(self.bytes)
 }
}
