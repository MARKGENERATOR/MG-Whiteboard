//! Printing through explicit custom in-app confirmation or optional native
//! Windows printer dialog. No enumeration/preview creates spool jobs. Pure page layout
//! and rasterization are shared with smoke tests; no tests send print jobs.
use crate::{model::{Item,B,P,parse_color,color_string},render::Renderer,export::Export,ui::{set_theme,palette,canvas_color}};
use tiny_skia::Pixmap;
const MAX_PIXELS:u64=48_000_000;
const MAX_RENDER_DPI:f64=600.0;
const MARGIN_INCH:f64=10.0/25.4;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PrinterInfo{pub name:String,pub is_default:bool}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PaperInfo{pub code:u16,pub name:String,pub tenth_mm:Option<(u32,u32)>}
#[derive(Clone,Debug)]
pub struct PrinterOptions{pub papers:Vec<PaperInfo>,pub default_paper:Option<u16>,pub landscape:bool,pub orientation_supported:bool}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PrintSelection{pub printer:String,pub paper:Option<u16>,pub landscape:Option<bool>,pub copies:u16}
impl PrintSelection{pub fn validate(&self)->Result<(),String>{if self.printer.trim().is_empty()||self.printer.contains('\0')||!(1..=99).contains(&self.copies){Err("Недопустимые настройки печати".into())}else{Ok(())}}}
#[derive(Clone,Copy,Debug)]
pub struct PrinterGeometry{pub metrics:PrinterMetrics,pub full_width:u32,pub full_height:u32,pub offset_x:u32,pub offset_y:u32}
impl PrinterGeometry{
 fn from_metrics(metrics:PrinterMetrics)->Self{Self{full_width:metrics.width,full_height:metrics.height,offset_x:0,offset_y:0,metrics}}
 fn preview_dpi(self)->f64{let(pw,ph)=self.paper_inches();(850./pw.max(ph).max(0.01)).floor().clamp(1.,96.)}

 pub fn paper_inches(self)->(f64,f64){(self.full_width as f64/self.metrics.dpi_x.max(1) as f64,self.full_height as f64/self.metrics.dpi_y.max(1) as f64)}
 pub fn printable_fraction(self)->[f32;4]{let w=self.full_width.max(1) as f32;let h=self.full_height.max(1) as f32;[(self.offset_x as f32/w).clamp(0.,1.),(self.offset_y as f32/h).clamp(0.,1.),((self.offset_x.saturating_add(self.metrics.width)) as f32/w).clamp(0.,1.),((self.offset_y.saturating_add(self.metrics.height)) as f32/h).clamp(0.,1.)]}
 pub fn preview_metrics(self)->PrinterMetrics{let dpi=self.preview_dpi() as u32;PrinterMetrics{width:((self.metrics.width as f64/self.metrics.dpi_x.max(1) as f64)*dpi as f64).round().clamp(1.,850.) as u32,height:((self.metrics.height as f64/self.metrics.dpi_y.max(1) as f64)*dpi as f64).round().clamp(1.,850.) as u32,dpi_x:dpi,dpi_y:dpi}}
}
#[derive(Clone,Copy,Debug)]
pub struct PrinterMetrics{pub width:u32,pub height:u32,pub dpi_x:u32,pub dpi_y:u32}
#[derive(Clone,Copy,Debug)]
pub struct PageFit{pub width:u32,pub height:u32,pub dpi:f64,pub scale:f32,pub offset:P,pub limited:bool}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PrintOutcome{Cancelled,Submitted{dpi:u32,limited:bool}}

/// Device pixels may have unequal horizontal and vertical DPI. Fit against
/// actual physical printable inches, then rasterize to a square-pixel source;
/// GDI maps it onto the printer's (potentially non-square) device pixels.
/// Use exactly the PDF preset's content bounds and automatic orientation.
pub fn auto_landscape(bounds:Option<B>)->bool{bounds.is_some_and(|b|{let(w,h)=Export::default().paper(b);w>h})}
/// Print-only visible content bounds. Non-rendering empty objects do not
/// influence the fit. Scan erased vector objects in bounded transparent local
/// masks; retain conservative geometric bounds if the scan is uncertain or
/// its budget is exhausted. Same padding as Export::rect, without changing PDF.
pub fn visible_bounds(renderer:&mut Renderer,items:&[Item])->Option<B>{
    const MASK_LIMIT:u32=768;const TOTAL_LIMIT:u64=16_000_000;
    let mut pixels=0u64;let mut result:Option<B>=None;
    for item in items{
        if item.kind=="Pen"&&item.points.is_empty()||item.kind=="Text"&&item.text.trim().is_empty()||item.kind=="Image"&&item.image.as_ref().is_none_or(|bytes|image::guess_format(bytes).is_err()){continue}
        if !matches!(item.kind.as_str(),"Pen"|"Text"|"Image"|"Circle"|"Ellipse"|"Sectors"|"Rectangle"|"Square"|"Triangle"|"Diamond"|"Line"|"Arrow"){continue}
        let b=item.bounds();if ![b.l,b.r,b.t,b.b,b.w(),b.h()].iter().all(|v|v.is_finite()){continue}
        let mut visible=Some(b);
        if !item.erasures.is_empty()&&!matches!(item.kind.as_str(),"Image"|"Text"){
            let extent=b.w().max(b.h()).max(1.);let scale=((MASK_LIMIT-16) as f32/extent).min(4.);
            // Only trim a mask if the stroke and eraser widths are resolved by
            // several source pixels. Huge or very thin objects remain intact.
            let resolved=scale>=1.&&item.width*scale>=3.&&item.erasures.iter().all(|e|e.width.is_finite()&&e.width*scale>=3.);
            let width=(b.w()*scale).ceil().max(1.) as u32+16;let height=(b.h()*scale).ceil().max(1.) as u32+16;
            let count=width as u64*height as u64;
            if resolved&&width<=MASK_LIMIT&&height<=MASK_LIMIT&&pixels.saturating_add(count)<=TOTAL_LIMIT{
                pixels+=count;let mut local=item.clone();local.translate(P::new(-b.l,-b.t));
                // The entire object fits with a detector border. Alpha only,
                // no grid, no background, no drawing pixels leave the computer.
                if let Some(mask)=renderer.render_with_grid_color(&[local],width,height,scale,P::new(8.,8.),None,None,[0,0,0,0],[0,0,0,0]){
                    let mut lo_x=width;let mut lo_y=height;let mut hi_x=0;let mut hi_y=0;
                    for (k,p) in mask.data().chunks_exact(4).enumerate(){if p[3]!=0{let x=k as u32%width;let y=k as u32/width;lo_x=lo_x.min(x);lo_y=lo_y.min(y);hi_x=hi_x.max(x+1);hi_y=hi_y.max(y+1);}}
                    if lo_x==width{visible=None}else if lo_x>0&&lo_y>0&&hi_x<width&&hi_y<height{
                        // Grow by 3 mask pixels to cover AA and detector sample
                        // uncertainty. Never exceed the original geometry.
                        visible=Some(B{l:(b.l+(lo_x as f32-11.)/scale).max(b.l),r:(b.l+(hi_x as f32-5.)/scale).min(b.r),t:(b.t+(lo_y as f32-11.)/scale).max(b.t),b:(b.t+(hi_y as f32-5.)/scale).min(b.b)});
                    }
                }
            }
        }
        if let Some(b)=visible{result=Some(result.map_or(b,|a|a.union(b)));}
    }
    result.map(|b|{let x=10f32.max(b.w()*0.025);let y=10f32.max(b.h()*0.025);B{l:b.l-x,r:b.r+x,t:b.t-y,b:b.b+y}})
}
/// DMPAPER_A4=9, with an exact physical A4 fallback for custom driver codes.
pub fn preferred_paper(options:&PrinterOptions)->Option<u16>{
    options.papers.iter().find(|p|p.code==9).or_else(||options.papers.iter().find(|p|p.tenth_mm.is_some_and(|(w,h)|w.min(h).abs_diff(2100)<=5&&w.max(h).abs_diff(2970)<=5))).map(|p|p.code).or(options.default_paper)
}
pub fn fit_page(bounds:B,m:PrinterMetrics)->Result<PageFit,String>{fit_geometry(bounds,PrinterGeometry::from_metrics(m),MAX_RENDER_DPI)}
fn fit_geometry(bounds:B,g:PrinterGeometry,cap:f64)->Result<PageFit,String>{
    let m=g.metrics;
    if m.width==0||m.height==0||m.dpi_x==0||m.dpi_y==0||![bounds.l,bounds.r,bounds.t,bounds.b,bounds.w(),bounds.h()].iter().all(|f|f.is_finite())||bounds.w()<=0.||bounds.h()<=0.{return Err("Недопустимые размеры страницы или рисунка".into())}
    let pw=m.width as f64/m.dpi_x as f64;let ph=m.height as f64/m.dpi_y as f64;
    let requested=(m.dpi_x.min(m.dpi_y) as f64).min(cap).min(MAX_RENDER_DPI);
    let max_by_area=(MAX_PIXELS as f64/(pw*ph)).sqrt();
    // Bounded reduction; floor to allow integer dimensions without exceeding cap.
    let mut dpi=requested.min(max_by_area).floor();
    if !dpi.is_finite()||dpi<1.{return Err("Размер страницы превышает предел растровой печати".into())}
    let (width,height)=loop{
        let w=(pw*dpi).floor().max(1.) as u64;let h=(ph*dpi).floor().max(1.) as u64;
        if w<=i32::MAX as u64&&h<=i32::MAX as u64&&w.saturating_mul(h)<=MAX_PIXELS{break(w as u32,h as u32)}
        dpi-=1.;if dpi<1.{return Err("Размер страницы превышает предел растровой печати".into())}
    };
    // Same 10 mm physical sheet inset as PDF, never add it again to
    // hard printer margins. A printer that cannot reach 10 mm simply
    // uses the larger driver margin. Small labels scale the inset down.
    let (sheet_w,sheet_h)=g.paper_inches();
    let margin=MARGIN_INCH.min(sheet_w.min(sheet_h)*0.12);
    let left=g.offset_x as f64/m.dpi_x as f64;let top=g.offset_y as f64/m.dpi_y as f64;
    let right=(sheet_w-left-pw).max(0.);let bottom=(sheet_h-top-ph).max(0.);
    let l=((margin-left).max(0.)*dpi).min(width as f64*0.24);
    let r=((margin-right).max(0.)*dpi).min(width as f64*0.24);
    let t=((margin-top).max(0.)*dpi).min(height as f64*0.24);
    let b=((margin-bottom).max(0.)*dpi).min(height as f64*0.24);
    let avail_w=(width as f64-l-r).max(1.);let avail_h=(height as f64-t-b).max(1.);
    let s=(avail_w/bounds.w() as f64).min(avail_h/bounds.h() as f64);
    let off=P::new((l+(avail_w-bounds.w() as f64*s)*0.5-bounds.l as f64*s) as f32,(t+(avail_h-bounds.h() as f64*s)*0.5-bounds.t as f64*s) as f32);
    let scale=s as f32;
    if !scale.is_finite()||scale<=0.||!off.x.is_finite()||!off.y.is_finite(){return Err("Рисунок слишком велик для печати".into())}
    Ok(PageFit{width,height,dpi,scale,offset:off,limited:dpi<(m.dpi_x.max(m.dpi_y) as f64)})
}

pub fn render_page(renderer:&mut Renderer,items:&[Item],grid:Option<f32>,dark:bool,m:PrinterMetrics)->Result<(Pixmap,PageFit),String>{
    render_geometry(renderer,items,grid,dark,PrinterGeometry::from_metrics(m),MAX_RENDER_DPI)
}
pub fn render_preview(renderer:&mut Renderer,items:&[Item],grid:Option<f32>,dark:bool,geometry:PrinterGeometry)->Result<(Pixmap,PageFit),String>{
    render_geometry(renderer,items,grid,dark,geometry,geometry.preview_dpi())
}
fn render_geometry(renderer:&mut Renderer,items:&[Item],grid:Option<f32>,dark:bool,geometry:PrinterGeometry,cap:f64)->Result<(Pixmap,PageFit),String>{
    let bounds=visible_bounds(renderer,items).ok_or("Доска пуста")?;let fit=fit_geometry(bounds,geometry,cap)?;
    if items.iter().any(|i|i.kind=="Text"&&i.size*fit.scale>1500.){return Err("Текст превышает допустимый растровый размер глифа для печати (1500 px).".into())}
    let ctx=egui::Context::default();set_theme(&ctx,dark);let pal=palette(&ctx);
    let grid=grid.filter(|s|s.is_finite()&&*s>0.).and_then(|s|{let mut s=s;while s*fit.scale<4.{s*=2.;if !s.is_finite(){return None}}Some(s)});
    // Keep very distant infinite-canvas coordinates out of f32 rasterizer
    // transforms. Shift by whole grid periods to preserve grid phase.
    let distant=fit.offset.x.abs().max(fit.offset.y.abs())>65536.;
    let anchor=if distant{let center=bounds.center();if let Some(step)=grid{P::new((center.x as f64/step as f64).round() as f32*step,(center.y as f64/step as f64).round() as f32*step)}else{center}}else{P::default()};
    let shifted=anchor.x!=0.||anchor.y!=0.;
    let raster_fit=if shifted{fit_geometry(B{l:bounds.l-anchor.x,r:bounds.r-anchor.x,t:bounds.t-anchor.y,b:bounds.b-anchor.y},geometry,cap)?}else{fit};
    // Use exactly canvas/export display colors, never mutate project items.
    let adjusted=(dark||shifted).then(||items.iter().map(|i|{
        let mut copy=i.clone();if shifted{copy.translate(P::new(-anchor.x,-anchor.y));}if dark&&i.kind!="Image"{let display=|s:&str|{let [r,g,b,_]=parse_color(s);color_string(canvas_color(&ctx,egui::Color32::from_rgb(r,g,b)).to_array())};copy.color=display(&i.color);copy.fill_color=i.fill_color.as_deref().map(display);}copy
    }).collect::<Vec<_>>());
    let content=adjusted.as_deref().unwrap_or(items);
    let background=if dark{pal.bg.to_array()}else{[255,255,255,255]};
    let pix=renderer.render_with_grid_color(content,raster_fit.width,raster_fit.height,raster_fit.scale,raster_fit.offset,grid,None,background,pal.grid.to_array()).ok_or("Недостаточно памяти для печати")?;

    Ok((pix,fit))
}

#[cfg(windows)]
mod win{
    use super::*;
    use std::{ffi::c_void,mem::{size_of,zeroed},ptr::{null,null_mut}};
    type Handle=isize;
    #[repr(C)]
    struct PrintDlg{
        size:u32,owner:Handle,dev_mode:Handle,dev_names:Handle,dc:Handle,flags:u32,
        from:u16,to:u16,min:u16,max:u16,copies:u16,instance:Handle,custom:isize,
        print_hook:usize,setup_hook:usize,print_template:*const u16,setup_template:*const u16,
        print_handle:Handle,setup_handle:Handle,
    }
    #[repr(C)]
    struct DocInfo{size:i32,name:*const u16,output:*const u16,datatype:*const u16,kind:u32}
    #[repr(C)]
    struct BitmapHeader{size:u32,width:i32,height:i32,planes:u16,bit_count:u16,compression:u32,size_image:u32,x_ppm:i32,y_ppm:i32,colors_used:u32,colors_important:u32}
    #[repr(C)]
    struct BitmapInfo{header:BitmapHeader,color:[u8;4]}
    // Windows x64 uses default pointer alignment for PRINTDLGW. Its 32-bit
    // version is packed differently; this product is deliberately x64 only.
    #[cfg(target_pointer_width="64")]
    const _:()={assert!(size_of::<PrintDlg>()==120);assert!(std::mem::offset_of!(PrintDlg,dc)==32);assert!(std::mem::offset_of!(PrintDlg,flags)==40);assert!(std::mem::offset_of!(PrintDlg,instance)==56);assert!(size_of::<DocInfo>()==40);assert!(size_of::<BitmapHeader>()==40);};
    #[link(name="comdlg32")]
    unsafe extern "system"{fn PrintDlgW(dialog:*mut PrintDlg)->i32;fn CommDlgExtendedError()->u32;}
    #[link(name="gdi32")]
    unsafe extern "system"{
        fn DeleteDC(dc:Handle)->i32;fn GetDeviceCaps(dc:Handle,index:i32)->i32;
        fn CreateDCW(driver:*const u16,device:*const u16,port:*const u16,devmode:*const c_void)->Handle;
        fn StartDocW(dc:Handle,doc:*const DocInfo)->i32;fn EndDoc(dc:Handle)->i32;fn AbortDoc(dc:Handle)->i32;
        fn StartPage(dc:Handle)->i32;fn EndPage(dc:Handle)->i32;fn SetStretchBltMode(dc:Handle,mode:i32)->i32;
        fn StretchDIBits(dc:Handle,x:i32,y:i32,w:i32,h:i32,sx:i32,sy:i32,sw:i32,sh:i32,bits:*const c_void,info:*const BitmapInfo,usage:u32,rop:u32)->i32;
    }
    #[link(name="winspool")]
    unsafe extern "system"{
        fn EnumPrintersW(flags:u32,name:*mut u16,level:u32,buffer:*mut u8,size:u32,needed:*mut u32,count:*mut u32)->i32;
        fn GetDefaultPrinterW(name:*mut u16,size:*mut u32)->i32;
        fn OpenPrinterW(name:*mut u16,printer:*mut Handle,defaults:*mut c_void)->i32;
        fn ClosePrinter(printer:Handle)->i32;
        fn GetPrinterW(printer:Handle,level:u32,buffer:*mut u8,size:u32,needed:*mut u32)->i32;
        fn DocumentPropertiesW(hwnd:Handle,printer:Handle,device:*mut u16,output:*mut c_void,input:*mut c_void,mode:u32)->i32;
        fn DeviceCapabilitiesW(device:*const u16,port:*const u16,capability:u16,output:*mut u16,devmode:*const c_void)->i32;
    }
    #[link(name="kernel32")]
    unsafe extern "system"{fn GlobalFree(memory:Handle)->Handle;}
    #[link(name="user32")]
    unsafe extern "system"{fn GetActiveWindow()->Handle;fn GetWindowThreadProcessId(hwnd:Handle,pid:*mut u32)->u32;}
    struct Resources(PrintDlg);
    impl Drop for Resources{fn drop(&mut self){unsafe{if self.0.dc!=0{DeleteDC(self.0.dc);}if self.0.dev_mode!=0{GlobalFree(self.0.dev_mode);}if self.0.dev_names!=0{GlobalFree(self.0.dev_names);}}}}
    fn current_owner(candidate:Handle)->Handle{unsafe{let hwnd=if candidate!=0{candidate}else{GetActiveWindow()};let mut pid=0;if hwnd!=0&&GetWindowThreadProcessId(hwnd,&mut pid)!=0&&pid==std::process::id(){hwnd}else{0}}}
    fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
    fn failure(stage:&str)->String{format!("Печать: {stage} ({})",std::io::Error::last_os_error())}
    // Drivers can append private DEVMODE bytes. Keep the entire bounded,
    // aligned buffer intact; only use documented public DEVMODEW fields.
    struct Buffer{storage:Vec<u64>,len:usize}
    impl Buffer{
        fn new(len:usize)->Result<Self,String>{if len==0||len>16*1024*1024{return Err("Недопустимый размер данных драйвера".into())}Ok(Self{storage:vec![0;(len+7)/8],len})}
        fn ptr(&self)->*const u8{self.storage.as_ptr().cast()}
        fn mut_ptr(&mut self)->*mut u8{self.storage.as_mut_ptr().cast()}
        fn bytes(&self)->&[u8]{unsafe{std::slice::from_raw_parts(self.ptr(),self.len)}}
        fn bytes_mut(&mut self)->&mut[u8]{unsafe{std::slice::from_raw_parts_mut(self.mut_ptr(),self.len)}}
        fn u16(&self,o:usize)->u16{u16::from_le_bytes(self.bytes()[o..o+2].try_into().unwrap())}
        fn u32(&self,o:usize)->u32{u32::from_le_bytes(self.bytes()[o..o+4].try_into().unwrap())}
        fn put16(&mut self,o:usize,v:u16){self.bytes_mut()[o..o+2].copy_from_slice(&v.to_le_bytes())}
        fn put32(&mut self,o:usize,v:u32){self.bytes_mut()[o..o+4].copy_from_slice(&v.to_le_bytes())}
        fn pointer_at(&self,o:usize)->Option<usize>{let n=size_of::<usize>();self.bytes().get(o..o+n).map(|s|usize::from_le_bytes(s.try_into().unwrap()))}
        fn string_at(&self,p:usize)->Option<String>{let o=p.checked_sub(self.ptr() as usize)?;if o%2!=0||o>=self.len{return None}let data=self.bytes().get(o..)?;let mut units=Vec::new();for b in data.chunks_exact(2).take(32768){let x=u16::from_le_bytes([b[0],b[1]]);if x==0{return Some(String::from_utf16_lossy(&units))}units.push(x)}None}
        fn valid_devmode(&self)->bool{self.len>=92&&self.u16(68) as usize>=92&&(self.u16(68) as usize+self.u16(70) as usize)<=self.len}
    }
    struct Printer(Handle);impl Drop for Printer{fn drop(&mut self){unsafe{ClosePrinter(self.0);}}}
    struct Device(Handle);impl Drop for Device{fn drop(&mut self){unsafe{DeleteDC(self.0);}}}
    fn default_name()->Option<String>{let mut count=0;unsafe{GetDefaultPrinterW(null_mut(),&mut count)};if count==0||count>32768{return None}let mut buf=vec![0u16;count as usize];if unsafe{GetDefaultPrinterW(buf.as_mut_ptr(),&mut count)}==0{return None}Some(String::from_utf16_lossy(&buf[..buf.iter().position(|v|*v==0).unwrap_or(buf.len())]))}
    pub fn printers()->Result<Vec<PrinterInfo>,String>{
        let mut needed=0;let mut count=0;let flags=2|4; // local and connected Windows printers
        let initial=unsafe{EnumPrintersW(flags,null_mut(),4,null_mut(),0,&mut needed,&mut count)};
        if needed==0{return if initial!=0{Ok(Vec::new())}else{Err(failure("не удалось получить список принтеров"))}}
        let mut buffer=Buffer::new(needed as usize)?;
        if unsafe{EnumPrintersW(flags,null_mut(),4,buffer.mut_ptr(),buffer.len as u32,&mut needed,&mut count)}==0{return Err(failure("не удалось получить список принтеров"))}
        let stride=if size_of::<usize>()==8{24}else{12};if count as usize*stride>buffer.len{return Err("Повреждённый список принтеров".into())}
        let default=default_name();let mut result=Vec::new();
        for n in 0..count as usize{if let Some(name)=buffer.pointer_at(n*stride).and_then(|p|buffer.string_at(p)){if !name.is_empty()&&!result.iter().any(|i:&PrinterInfo|i.name==name){result.push(PrinterInfo{is_default:default.as_deref()==Some(name.as_str()),name});}}}
        result.sort_by(|a,b|b.is_default.cmp(&a.is_default).then_with(||a.name.to_lowercase().cmp(&b.name.to_lowercase())));Ok(result)
    }
    fn open_printer(name:&str)->Result<(Printer,Vec<u16>),String>{if name.contains('\0')||name.is_empty(){return Err("Выберите принтер".into())}let mut device=wide(name);let mut h=0;if unsafe{OpenPrinterW(device.as_mut_ptr(),&mut h,null_mut())}==0||h==0{return Err(failure("не удалось открыть выбранный принтер"))}Ok((Printer(h),device))}
    fn get_port(printer:&Printer)->Option<Vec<u16>>{let mut bytes=0;unsafe{GetPrinterW(printer.0,2,null_mut(),0,&mut bytes)};let mut b=Buffer::new(bytes as usize).ok()?;if unsafe{GetPrinterW(printer.0,2,b.mut_ptr(),b.len as u32,&mut bytes)}==0{return None}let port=b.pointer_at(3*size_of::<usize>()).and_then(|p|b.string_at(p))?;Some(wide(&port))}
    fn get_devmode(printer:&Printer,device:&mut[u16],owner:Handle)->Result<Buffer,String>{
        let n=unsafe{DocumentPropertiesW(owner,printer.0,device.as_mut_ptr(),null_mut(),null_mut(),0)};if n<92{return Err(failure("не удалось получить настройки драйвера"))}
        let mut mode=Buffer::new(n as usize)?;if unsafe{DocumentPropertiesW(owner,printer.0,device.as_mut_ptr(),mode.mut_ptr().cast(),null_mut(),2)}!=1||!mode.valid_devmode(){return Err("Драйвер не предоставил корректные настройки принтера".into())}Ok(mode)
    }
    pub fn options(name:&str)->Result<PrinterOptions,String>{
        let(printer,mut device)=open_printer(name)?;let mode=get_devmode(&printer,&mut device,0)?;let port=get_port(&printer);let port=port.as_ref().map_or(null(),|p|p.as_ptr());
        let cap=|n,out|unsafe{DeviceCapabilitiesW(device.as_ptr(),port,n,out,mode.ptr().cast())};
        // These APIs do not take an output size; reserve a generous bound for
        // the 16-bit paper identifiers instead of trusting a changing count.
        const LIMIT:usize=65536;let reported=cap(2,null_mut());let mut papers=Vec::new();
        if reported>0&&reported as usize<=LIMIT{
            let mut codes=vec![0u16;LIMIT];let n=cap(2,codes.as_mut_ptr());
            if n>0&&n as usize<=LIMIT{
                let mut names=vec![0u16;LIMIT*64];let names_n=cap(16,names.as_mut_ptr());
                let mut sizes=vec![[0i32;2];LIMIT];let sizes_n=cap(3,sizes.as_mut_ptr().cast());
                for i in 0..n as usize{let code=codes[i];if code==0||papers.iter().any(|p:&PaperInfo|p.code==code){continue}
                    let name=if names_n==n{let line=&names[i*64..(i+1)*64];String::from_utf16_lossy(&line[..line.iter().position(|c|*c==0).unwrap_or(64)])}else{String::new()};
                    let tenth_mm=if sizes_n==n&&sizes[i][0]>0&&sizes[i][1]>0{Some((sizes[i][0] as u32,sizes[i][1] as u32))}else{None};
                    papers.push(PaperInfo{code,name:if name.trim().is_empty(){format!("Формат {code}")}else{name.trim().to_owned()},tenth_mm});
                }
            }
        }
        let fields=mode.u32(72);let default_paper=(fields&2!=0).then(||mode.u16(78)).filter(|code|papers.iter().any(|p|p.code==*code));
        Ok(PrinterOptions{papers,default_paper,landscape:fields&1!=0&&mode.u16(76)==2,orientation_supported:fields&1!=0||cap(17,null_mut())>0})
    }
    fn create_device(selected:&PrintSelection,owner:Handle)->Result<Device,String>{
        selected.validate()?;let(printer,mut device)=open_printer(&selected.printer)?;let mut mode=get_devmode(&printer,&mut device,owner)?;
        let mut fields=mode.u32(72);
        if let Some(v)=selected.landscape{fields|=1;mode.put16(76,if v{2}else{1});}
        if let Some(code)=selected.paper{fields=(fields|2)&!(4|8);mode.put16(78,code);mode.put16(80,0);mode.put16(82,0);}
        // The application sends precisely N pages; prevent accidental driver
        // multiplication. Do not enable an unsupported dmCopies field.
        if fields&0x100!=0{mode.put16(86,1);}
        mode.put32(72,fields);
        let p=mode.mut_ptr().cast::<c_void>();if unsafe{DocumentPropertiesW(owner,printer.0,device.as_mut_ptr(),p,p,2|8)}!=1||!mode.valid_devmode(){return Err("Драйвер не принял выбранные настройки печати".into())}
        let accepted=mode.u32(72);
        if let Some(v)=selected.landscape{if accepted&1==0||mode.u16(76)!=if v{2}else{1}{return Err("Принтер не поддерживает выбранную ориентацию".into())}}
        if let Some(code)=selected.paper{if accepted&2==0||mode.u16(78)!=code{return Err("Принтер не поддерживает выбранный формат бумаги".into())}}
        if accepted&0x100!=0&&mode.u16(86)!=1{return Err("Драйвер не позволяет установить одну копию; выберите системное окно дополнительных параметров".into())}
        let driver=wide("WINSPOOL");let dc=unsafe{CreateDCW(driver.as_ptr(),device.as_ptr(),null(),mode.ptr().cast())};if dc==0{return Err(failure("не удалось открыть выбранные параметры принтера"))}Ok(Device(dc))
    }
    fn geometry(dc:Handle)->Result<PrinterGeometry,String>{
        let cap=|n|unsafe{GetDeviceCaps(dc,n)}.max(0) as u32;let metrics=PrinterMetrics{width:cap(8),height:cap(10),dpi_x:cap(88),dpi_y:cap(90)};
        if metrics.width==0||metrics.height==0||metrics.dpi_x==0||metrics.dpi_y==0{return Err("Принтер не предоставил размер области печати".into())}
        let offset_x=cap(112);let offset_y=cap(113);let full_width=cap(110).max(offset_x.saturating_add(metrics.width));let full_height=cap(111).max(offset_y.saturating_add(metrics.height));
        Ok(PrinterGeometry{metrics,full_width,full_height,offset_x,offset_y})
    }
    pub fn inspect(selected:&PrintSelection)->Result<PrinterGeometry,String>{let device=create_device(selected,0)?;geometry(device.0)}
    pub fn submit(renderer:&mut Renderer,items:&[Item],grid:Option<f32>,dark:bool,owner:Handle,selected:PrintSelection)->Result<PrintOutcome,String>{
        if items.is_empty(){return Err("Доска пуста".into())}selected.validate()?;let device=create_device(&selected,current_owner(owner))?;
        spool(device.0,renderer,items,grid,dark,selected.copies,false)
    }
    /// Returns only after Windows accepts a native spool job or cancels it.
    /// Success means submitted, not that physical paper was printed.
    pub fn print(renderer:&mut Renderer,items:&[Item],grid:Option<f32>,dark:bool,owner:Handle)->Result<PrintOutcome,String>{
        if items.is_empty(){return Err("Доска пуста".into())}
        let mut resources=Resources(unsafe{zeroed()});let d=&mut resources.0;
        d.size=size_of::<PrintDlg>() as u32;d.owner=current_owner(owner);d.flags=0x100|0x4|0x8|0x40000;d.from=1;d.to=1;d.min=1;d.max=1;d.copies=1;
        // PD_RETURNDC | PD_NOSELECTION | PD_NOPAGENUMS |
        // PD_USEDEVMODECOPIESANDCOLLATE. No PD_RETURNDEFAULT, no setup-only.
        if unsafe{PrintDlgW(d)}==0{let code=unsafe{CommDlgExtendedError()};return if code==0{Ok(PrintOutcome::Cancelled)}else{Err(format!("Не удалось открыть окно печати Windows (0x{code:04X})"))}}
        let dc=d.dc;if dc==0{return Err("Выбранный принтер не предоставил контекст печати".into())}
        spool(dc,renderer,items,grid,dark,1,d.flags&0x20!=0)
    }
    // Called ONLY after a custom explicit Print click or successful native
    // PrintDlg. Preview and capability inspection never enter this routine.
    fn spool(dc:Handle,renderer:&mut Renderer,items:&[Item],grid:Option<f32>,dark:bool,copies:u16,print_to_file:bool)->Result<PrintOutcome,String>{
        let geo=geometry(dc)?;let metrics=geo.metrics;
        let (mut page,fit)=render_geometry(renderer,items,grid,dark,geo,MAX_RENDER_DPI)?;
        // GDI 32-bit BI_RGB top-down DIB uses B,G,R,reserved, whereas tiny-skia
        // stores opaque premultiplied R,G,B,A; one in-place swizzle, no extra page.
        for pixel in page.data_mut().chunks_exact_mut(4){pixel.swap(0,2);pixel[3]=0;}
        let info=BitmapInfo{header:BitmapHeader{size:40,width:fit.width as i32,height:-(fit.height as i32),planes:1,bit_count:32,compression:0,size_image:fit.width*fit.height*4,x_ppm:(fit.dpi/0.0254).round() as i32,y_ppm:(fit.dpi/0.0254).round() as i32,colors_used:0,colors_important:0},color:[0;4]};
        let title=wide("MG Whiteboard");let file=wide("FILE:");let doc=DocInfo{size:size_of::<DocInfo>() as i32,name:title.as_ptr(),output:if print_to_file{file.as_ptr()}else{null()},datatype:null(),kind:0};
        // Explicit PrintDlg success above is the only route to StartDoc.
        unsafe{
            let job=StartDocW(dc,&doc);if job==-3{return Ok(PrintOutcome::Cancelled)}if job<=0{return Err(failure("документ не принят принтером"))}
            for _ in 0..copies{
                if StartPage(dc)<=0{let e=failure("не удалось начать страницу");AbortDoc(dc);return Err(e)}
                SetStretchBltMode(dc,4 /* HALFTONE */);
                let copied=StretchDIBits(dc,0,0,metrics.width as i32,metrics.height as i32,0,0,fit.width as i32,fit.height as i32,page.data().as_ptr().cast(),&info,0,0x00CC0020);
                if copied<=0{let e=failure("не удалось передать рисунок принтеру");AbortDoc(dc);return Err(e)}
                if EndPage(dc)<=0{let e=failure("не удалось завершить страницу");AbortDoc(dc);return Err(e)}
            }
            if EndDoc(dc)<=0{let e=failure("задание печати не завершено");AbortDoc(dc);return Err(e)}
        }
        Ok(PrintOutcome::Submitted{dpi:fit.dpi as u32,limited:fit.limited})
    }
}
#[cfg(windows)] pub use win::{print,printers,options,inspect,submit};
#[cfg(not(windows))] pub fn printers()->Result<Vec<PrinterInfo>,String>{Ok(vec![])}
#[cfg(not(windows))] pub fn options(_:&str)->Result<PrinterOptions,String>{Err("Печать доступна в Windows-версии".into())}
#[cfg(not(windows))] pub fn inspect(_:&PrintSelection)->Result<PrinterGeometry,String>{Err("Печать доступна в Windows-версии".into())}
#[cfg(not(windows))] pub fn submit(_:&mut Renderer,_:&[Item],_:Option<f32>,_:bool,_:isize,_:PrintSelection)->Result<PrintOutcome,String>{Err("Печать доступна в Windows-версии".into())}
#[cfg(not(windows))] pub fn print(_: &mut Renderer,_:&[Item],_:Option<f32>,_:bool,_:isize)->Result<PrintOutcome,String>{Err("Печать доступна в Windows-версии".into())}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn page_fit_uses_physical_aspect_and_limits_memory(){
        let b=B{l:-20.,t:5.,r:180.,b:105.};
        let f=fit_page(b,PrinterMetrics{width:4800,height:7200,dpi_x:600,dpi_y:1200}).unwrap();
        assert_eq!((f.width,f.height),(4800,3600));assert_eq!(f.dpi,600.);assert!(f.limited);
        let center=P::new((b.l+b.r)*0.5,(b.t+b.b)*0.5).mul(f.scale).add(f.offset);
        assert!((center.x-f.width as f32/2.).abs()<0.01&&(center.y-f.height as f32/2.).abs()<0.01);
        assert!((b.w()*f.scale)/(b.h()*f.scale)>1.99);
        let huge=fit_page(b,PrinterMetrics{width:48000,height:48000,dpi_x:600,dpi_y:600}).unwrap();assert!(huge.limited&&huge.width as u64*huge.height as u64<=MAX_PIXELS);
        assert!(fit_page(b,PrinterMetrics{width:0,height:100,dpi_x:600,dpi_y:600}).is_err());
    }
    fn synthetic(x:f32,y:f32,w:f32,h:f32)->Item{Item{kind:"Rectangle".into(),x,y,w,h,color:"#151b2a".into(),..Default::default()}}
    #[test]fn automatic_orientation_matches_pdf_and_a4_supported_preferred(){
        let wide=[synthetic(1_000_000.,-1_000_000.,300.,80.)];let tall=[synthetic(-300.,-100.,80.,300.)];let square=[synthetic(0.,0.,100.,100.)];
        let mut renderer=Renderer::new();assert!(auto_landscape(visible_bounds(&mut renderer,&wide)));assert!(!auto_landscape(visible_bounds(&mut renderer,&tall)));assert!(!auto_landscape(visible_bounds(&mut renderer,&square)));assert!(!auto_landscape(None));
        let mut options=PrinterOptions{papers:vec![PaperInfo{code:1,name:"Letter".into(),tenth_mm:Some((2159,2794))},PaperInfo{code:9,name:"A4".into(),tenth_mm:None}],default_paper:Some(1),landscape:false,orientation_supported:true};
        assert_eq!(preferred_paper(&options),Some(9));options.papers[1].code=42;options.papers[1].tenth_mm=Some((2970,2100));assert_eq!(preferred_paper(&options),Some(42));options.papers.pop();assert_eq!(preferred_paper(&options),Some(1));
    }
    #[test]fn asymmetric_hard_margins_preview_and_print_share_normalized_fit(){
        // 8.3x11.7 inch A4-ish device; left hard margin exceeds 10 mm, right is smaller.
        let geo=PrinterGeometry{metrics:PrinterMetrics{width:4500,height:6660,dpi_x:600,dpi_y:600},full_width:4980,full_height:7020,offset_x:300,offset_y:120};
        let bounds=Export::rect(&[synthetic(2000.,-4000.,140.,310.)]).unwrap();
        let full=fit_geometry(bounds,geo,600.).unwrap();let low=fit_geometry(bounds,geo,geo.preview_dpi()).unwrap();
        let placement=|f:PageFit|{let a=bounds.l as f64*f.scale as f64+f.offset.x as f64;let b=bounds.t as f64*f.scale as f64+f.offset.y as f64;[a/f.width as f64,b/f.height as f64,(a+bounds.w() as f64*f.scale as f64)/f.width as f64,(b+bounds.h() as f64*f.scale as f64)/f.height as f64]};
        let a=placement(full);let b=placement(low);for (x,y) in a.into_iter().zip(b){assert!((x-y).abs()<0.005,"{x} vs {y}");assert!((-0.00001..=1.00001).contains(&x)&&(-0.00001..=1.00001).contains(&y),"boundary {x} {y}");}
        // Top hard margin .2in <10mm, so the fit begins at 10mm from sheet edge,
        // not 10mm plus 0.2in. Tall drawing is height constrained here.
        let top=geo.offset_y as f64/600.+a[1]*(geo.metrics.height as f64/600.);assert!((top-MARGIN_INCH).abs()<0.003,"top physical margin {top}");
    }
    #[test]fn far_negative_and_positive_canvas_offsets_render_same_content_both_themes(){
        let mut renderer=Renderer::new();let centered=[synthetic(0.,0.,120.,50.)];let far=[synthetic(-1_000_000.,1_000_000.,120.,50.)];
        let geo=PrinterGeometry{metrics:PrinterMetrics{width:700,height:480,dpi_x:60,dpi_y:60},full_width:720,full_height:500,offset_x:10,offset_y:10};
        for dark in [false,true]{let(a,_)=render_preview(&mut renderer,&centered,None,dark,geo).unwrap();let(b,_)=render_preview(&mut renderer,&far,None,dark,geo).unwrap();let diff=a.data().iter().zip(b.data()).filter(|(x,y)|x.abs_diff(**y)>8).count();assert!(diff<a.data().len()/500,"far offset altered rendered output: {diff}");assert_eq!(far[0].x,-1_000_000.);assert_eq!(far[0].y,1_000_000.);}
    }
    #[test]fn erased_outlier_and_empty_objects_do_not_shrink_visible_print(){
        use crate::model::Erasure;
        let mut renderer=Renderer::new();let visible=synthetic(3000.,1000.,220.,80.);
        let mut erased=Item{kind:"Pen".into(),points:vec![P::new(-5000.,0.),P::new(-4900.,0.)],smooth_radius:0.,width:6.,..Default::default()};
        erased.erasures.push(Erasure{width:40.,points:vec![P::new(-5010.,0.),P::new(-4890.,0.)]});
        let empty=Item::default();let text=Item{kind:"Text".into(),text:"   ".into(),x:-10000.,..Default::default()};
        let expected=visible_bounds(&mut renderer,std::slice::from_ref(&visible)).unwrap();let items=[erased,empty,text,visible];
        assert_eq!(visible_bounds(&mut renderer,&items),Some(expected));assert!(auto_landscape(Some(expected)));
        let geo=PrinterGeometry::from_metrics(PrinterMetrics{width:700,height:480,dpi_x:60,dpi_y:60});
        let (pix,_)=render_preview(&mut renderer,&items,None,false,geo).unwrap();
        let mut min_x=pix.width();let mut max_x=0;for (k,p) in pix.data().chunks_exact(4).enumerate(){if p[0]<128&&p[1]<128&&p[2]<128{let x=k as u32%pix.width();min_x=min_x.min(x);max_x=max_x.max(x);}}
        assert!(max_x-min_x>pix.width()/2);assert!((min_x as i32+max_x as i32-pix.width() as i32).abs()<4);
    }
    #[test]fn print_render_preserves_theme_grid_and_project(){
        let mut r=Renderer::new();let items=vec![Item{kind:"Rectangle".into(),x:10.,y:20.,w:80.,h:40.,color:"#151b2a".into(),..Default::default()}];
        let m=PrinterMetrics{width:300,height:200,dpi_x:100,dpi_y:100};
        let (light,f)=render_page(&mut r,&items,None,false,m).unwrap();assert_eq!((light.width(),light.height()),(f.width,f.height));assert_eq!(&light.data()[..4],&[255,255,255,255]);
        let (dark,_)=render_page(&mut r,&items,None,true,m).unwrap();assert_ne!(&dark.data()[..4],&light.data()[..4]);
        let (grid,_)=render_page(&mut r,&items,Some(20.),true,m).unwrap();assert_ne!(grid.data(),dark.data());assert_eq!(items[0].color,"#151b2a");
    }
}
