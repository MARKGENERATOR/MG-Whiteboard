//! The About card is deliberately isolated so the actual UI entry point can
//! be exercised without creating a native OS window or launching a browser.
use egui::*;
use crate::ui::{bottom_font,card_for,palette,BLUE};
use ab_glyph::{Font,FontArc,FontVec,PxScale,ScaleFont,point};
use std::sync::OnceLock;

pub const VERSION: &str = "v2.01.27 r21";
pub const GITHUB_URL: &str = "https://github.com/MARKGENERATOR/MG-Whiteboard";
pub const YOUTUBE_URL: &str = "https://www.youtube.com/@MARKGENERATOR";
const TITLE_FONT:&str="about-bold";
const TITLE_SIZE:f32=29.0;
const LABEL_SIZE:f32=16.5;
const INK_GAP:f32=6.;
const CARD_PAD_X:f32=16.;
const CARD_PAD_Y:f32=24.;
const CLOSE_INSET:f32=14.;
const SUPERSAMPLE:i32=4;
static SYSTEM_TITLE:OnceLock<FontArc>=OnceLock::new();
static BUNDLED_TITLE:OnceLock<FontArc>=OnceLock::new();
static BUNDLED_REGULAR:OnceLock<FontArc>=OnceLock::new();
static MEDIUM_FACE:OnceLock<FontArc>=OnceLock::new();
fn title_face()->&'static FontArc{SYSTEM_TITLE.get().unwrap_or_else(||BUNDLED_TITLE.get_or_init(||FontArc::try_from_slice(include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf")).expect("bundled bold font")))}
fn regular_face()->&'static FontArc{BUNDLED_REGULAR.get_or_init(||FontArc::try_from_slice(include_bytes!("../assets/fonts/DejaVuSans.ttf")).expect("bundled regular font"))}

fn medium_face()->&'static FontArc{MEDIUM_FACE.get_or_init(||{
 #[cfg(windows)]{
  let mut db=fontdb::Database::new();db.load_system_fonts();
  let face=db.faces().filter(|f|f.style==fontdb::Style::Normal&&matches!(f.weight.0,500|600)&&f.families.iter().any(|(name,_)|name.eq_ignore_ascii_case("Segoe UI")||name.eq_ignore_ascii_case("Segoe UI Semibold")||name.eq_ignore_ascii_case("Segoe UI Medium"))).max_by_key(|f|f.weight.0).map(|f|f.id);
  if let Some(id)=face{if let Some(Some(font))=db.with_face_data(id,|bytes,index|FontVec::try_from_vec_and_index(bytes.to_vec(),index).ok().map(FontArc::new)){return font}}
 }
 FontArc::try_from_slice(include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf")).expect("bundled medium fallback")
})}

/// The actual embedded bold face, not a simulated weight.
pub fn add_fonts(defs:&mut FontDefinitions,system_black:Option<(Vec<u8>,u32)>){
    // Arial Black, if present on the device, is read at runtime only;
    // it is not redistributed. Otherwise use the bundled licensed bold.
    let face=if let Some((bytes,index))=system_black{if let Ok(font)=FontVec::try_from_vec_and_index(bytes.clone(),index){let _=SYSTEM_TITLE.set(FontArc::new(font));}let mut f=FontData::from_owned(bytes);f.index=index;f}else{FontData::from_static(include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf"))};
    defs.font_data.insert(TITLE_FONT.into(),face);
    defs.families.insert(FontFamily::Name(TITLE_FONT.into()),vec![TITLE_FONT.into(),"embedded-cyrillic".into()]);
}
pub fn title_font()->FontId{FontId::new(TITLE_SIZE,FontFamily::Name(TITLE_FONT.into()))}
/// Render transparent white glyphs at 4x physical resolution, composite one
/// channel of coverage (never colored subpixels), then area-average each
/// physical pixel once. The actual decoded glyph face supplies kerning and
/// advances; there is no nearest sampling of a lower-resolution font atlas.
/// White premultiplied coverage can be tinted for either theme on the GPU.
pub fn text_mask(text:&str,points:f32,ppp:f32,bold:bool)->ColorImage{
    text_mask_face(text,points,ppp,if bold{title_face()}else{regular_face()})
}
pub fn medium_mask(text:&str,points:f32,ppp:f32)->ColorImage{text_mask_face(text,points,ppp,medium_face())}
fn text_mask_face(text:&str,points:f32,ppp:f32,font:&FontArc)->ColorImage{
    let px=(points*ppp).clamp(1.,512.);
    let scale=PxScale::from(px*SUPERSAMPLE as f32);
    let scaled=font.as_scaled(scale);
    let mut x=0.;let baseline=scaled.ascent();let mut previous=None;
    let mut outlines=Vec::new();
    for ch in text.chars(){
        let id=scaled.glyph_id(ch);
        if let Some(prev)=previous{x+=scaled.kern(prev,id);}
        if let Some(outline)=font.outline_glyph(id.with_scale_and_position(scale,point(x,baseline))){outlines.push(outline);}
        x+=scaled.h_advance(id);previous=Some(id);
    }
    if outlines.is_empty(){return ColorImage::new([1,1],Color32::TRANSPARENT)}
    let min_x=outlines.iter().map(|g|g.px_bounds().min.x.floor() as i32).min().unwrap().div_euclid(SUPERSAMPLE);
    let min_y=outlines.iter().map(|g|g.px_bounds().min.y.floor() as i32).min().unwrap().div_euclid(SUPERSAMPLE);
    let max_x=(outlines.iter().map(|g|g.px_bounds().max.x.ceil() as i32).max().unwrap()+SUPERSAMPLE-1).div_euclid(SUPERSAMPLE);
    let max_y=(outlines.iter().map(|g|g.px_bounds().max.y.ceil() as i32).max().unwrap()+SUPERSAMPLE-1).div_euclid(SUPERSAMPLE);
    let ink_w=(max_x-min_x).max(1);let ink_h=(max_y-min_y).max(1);
    let w=(ink_w+2) as usize;
    let h=(ink_h+2).max((px*1.15).ceil() as i32) as usize;
    let trim_x=min_x-1;let trim_y=min_y-((h as i32-ink_h)/2);
    let ss=SUPERSAMPLE as usize;let hi_w=w*ss;let hi_h=h*ss;
    // Static short labels, bounded scale; guard an accidental giant request.
    if hi_w.saturating_mul(hi_h)>24*1024*1024{return ColorImage::new([1,1],Color32::TRANSPARENT)}
    let mut high=vec![0u8;hi_w*hi_h];
    for outline in outlines{
        let b=outline.px_bounds();let ox=b.min.x.floor() as i32-trim_x*SUPERSAMPLE;let oy=b.min.y.floor() as i32-trim_y*SUPERSAMPLE;
        outline.draw(|gx,gy,c|{
            let a=ox+gx as i32;let b=oy+gy as i32;
            if a>=0&&b>=0&&(a as usize)<hi_w&&(b as usize)<hi_h{
                let i=b as usize*hi_w+a as usize;let src=(c.clamp(0.,1.)*255.).round() as u32;
                high[i]=(src+(high[i] as u32*(255-src)+127)/255).min(255) as u8;
            }
        });
    }
    let mut result=ColorImage::new([w,h],Color32::TRANSPARENT);
    for y in 0..h{for x in 0..w{
        let mut sum=0u32;for dy in 0..ss{for dx in 0..ss{sum+=high[(y*ss+dy)*hi_w+x*ss+dx] as u32;}}
        let a=((sum+(ss*ss/2) as u32)/(ss*ss) as u32) as u8;
        result.pixels[y*w+x]=Color32::from_rgba_premultiplied(a,a,a,a);
    }}
    result
}
#[derive(Clone)]
struct InkMask{texture:TextureHandle,ink_px:Rect}
#[derive(Clone)]
struct AboutTextTextures{dpi:u32,title:InkMask,version:InkMask,developer:InkMask}
fn image_mask(ctx:&Context,name:&str,image:ColorImage)->InkMask{
 let mut ink=Rect::NOTHING;let w=image.size[0];
 for(y,row)in image.pixels.chunks(w).enumerate(){for(x,p)in row.iter().enumerate(){if p.a()>12{ink=ink.union(Rect::from_min_size(pos2(x as f32,y as f32),Vec2::splat(1.)));}}}
 let texture=ctx.load_texture(name,image,TextureOptions::NEAREST);InkMask{texture,ink_px:ink}
}
fn static_texts(ctx:&Context)->AboutTextTextures{
 let ppp=ctx.pixels_per_point();let dpi=ppp.to_bits();let id=Id::new("about-static-textures");
 if let Some(cached)=ctx.data(|d|d.get_temp::<AboutTextTextures>(id)){if cached.dpi==dpi{return cached}}
 let textures=AboutTextTextures{
  dpi,title:image_mask(ctx,"about-title-aa",text_mask("MG Whiteboard",TITLE_SIZE,ppp,true)),
  version:image_mask(ctx,"about-version-aa",medium_mask(&format!("Версия {VERSION}"),LABEL_SIZE,ppp)),
  developer:image_mask(ctx,"about-developer-aa",medium_mask("Разработчик: MARK GENERATOR",LABEL_SIZE,ppp))
 };
 ctx.data_mut(|d|d.insert_temp(id,textures.clone()));textures
}
fn mask_size(texture:&TextureHandle,ppp:f32)->Vec2{
    let [w,h]=texture.size();vec2(w as f32/ppp,h as f32/ppp)
}
fn paint_static_text(ui:&mut Ui,texture:&TextureHandle,tint:Color32,origin:Pos2)->Rect{
    let ppp=ui.ctx().pixels_per_point();let size=mask_size(texture,ppp);
    let aligned=pos2((origin.x*ppp).round()/ppp,(origin.y*ppp).round()/ppp);
    let physical=Rect::from_min_size(aligned,size);
    ui.painter().image(texture.id(),physical,Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),tint);
    physical
}
/// Target a whole physical pixel side, so the logo texture and quad use
/// identical dimensions at fractional as well as integer display scaling.
pub fn logo_pixels(ppp:f32)->u32{crate::about_logo::physical_size(ppp)}
fn ink_rect(mask:&InkMask,quad:Rect,ppp:f32)->Rect{
 Rect::from_min_max(quad.min+mask.ink_px.min.to_vec2()/ppp,quad.min+mask.ink_px.max.to_vec2()/ppp)
}
fn paint_mask_at_ink(ui:&mut Ui,mask:&InkMask,tint:Color32,left_top:Pos2)->(Rect,Rect){
 let ppp=ui.ctx().pixels_per_point();let quad=paint_static_text(ui,&mask.texture,tint,left_top-mask.ink_px.min.to_vec2()/ppp);
 (quad,ink_rect(mask,quad,ppp))
}
/// A natural refresh outline, normalized by its visible stroke bounds,
/// rather than a stock button tile. Its arrow follows the circular tangent.
fn refresh_geometry(height:f32)->(Vec<Pos2>,[Pos2;3],f32,Rect){
 let r=6.2;let points:Vec<Pos2>=(0..=32).map(|n|{let a=0.35+5.05*n as f32/32.;pos2(r*a.cos(),r*a.sin())}).collect();
 let tip=*points.last().unwrap();let d=(tip-points[points.len()-2]).normalized();let normal=vec2(-d.y,d.x);
 let arrow=[tip-d*4.0+normal*2.6,tip,tip-d*4.0-normal*2.6];
 let bounds=points.iter().chain(arrow.iter()).fold(Rect::NOTHING,|r,p|r.union(Rect::from_min_max(*p,*p))).expand(0.8);
 let scale=height/bounds.height();let transform=|p:Pos2|pos2((p.x-bounds.center().x)*scale,(p.y-bounds.center().y)*scale);
 let points=points.into_iter().map(transform).collect();let arrow=arrow.map(transform);
 let rect=Rect::from_center_size(Pos2::ZERO,bounds.size()*scale);
 (points,arrow,1.6*scale,rect)
}
fn paint_refresh(ui:&Ui,center:Pos2,color:Color32,height:f32,rotation:Option<f32>)->Rect{
 let(points,arrow,stroke,rect)=refresh_geometry(height);let shift=center.to_vec2();
 // Fit the rotating outline to one fixed inscribed circle. Scaling is
 // uniform and constant across the revolution, so it neither pulses nor
 // encroaches on YouTube or changes the row's layout as it rotates.
 let (angle,scale)=if let Some(angle)=rotation{
  let radius=points.iter().chain(arrow.iter()).map(|p|p.to_vec2().length()).fold(0.,f32::max)+stroke/2.;
  (angle,(rect.width().min(rect.height())/(2.*radius)).min(1.))
 }else{(0.,1.)};
 let (sin,cos)=angle.sin_cos();
 let rotate=|p:Pos2|center+vec2(p.x*cos-p.y*sin,p.x*sin+p.y*cos)*scale;
 ui.painter().add(Shape::line(points.into_iter().map(rotate).collect(),Stroke::new(stroke*scale,color)));
 ui.painter().add(Shape::line(arrow.into_iter().map(rotate).collect(),Stroke::new(stroke*scale,color)));
 rect.translate(shift)
}
// Original compact vector marks drawn from familiar visual motifs,
// not externally fetched logo files. Keep their natural aspect ratios.
fn paint_github(ui:&Ui,rect:Rect,ink:Color32,cutout:Color32){
 let c=rect.center();let s=rect.height()/20.;let at=|x:f32,y:f32|c+vec2(x*s,y*s);
 let p=ui.painter();
 p.circle_filled(c,rect.height()/2.,ink);
 // Cat ears and rounded face, body and curling tail in negative space.
 p.add(Shape::convex_polygon(vec![at(-4.8,-5.4),at(-5.0,-8.),at(-1.5,-5.9)],cutout,Stroke::NONE));
 p.add(Shape::convex_polygon(vec![at(4.8,-5.4),at(5.0,-8.),at(1.5,-5.9)],cutout,Stroke::NONE));
 p.add(Shape::ellipse_filled(at(0.,-2.8),vec2(5.6*s,4.4*s),cutout));
 p.rect_filled(Rect::from_min_max(at(-2.45,0.),at(2.45,8.3)),1.6*s,cutout);
 p.add(Shape::line(vec![at(-1.8,5.3),at(-3.9,5.7),at(-5.3,5.2),at(-6.1,3.5),at(-7.2,2.9)],Stroke::new(1.5*s,cutout)));
}
fn paint_youtube(ui:&Ui,rect:Rect){
 let p=ui.painter();let c=rect.center();let h=rect.height();
 p.rect_filled(rect,h*0.24,Color32::from_rgb(239,36,36));
 p.add(Shape::convex_polygon(vec![c+vec2(-h*0.14,-h*0.24),c+vec2(h*0.28,0.),c+vec2(-h*0.14,h*0.24)],Color32::WHITE,Stroke::NONE));
}
fn snap(v:f32,ppp:f32)->f32{(v*ppp).round()/ppp}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum InlineUpdate<'a>{
 Idle,Checking,Available{version:&'a str},Downloading,Current,NotFound,Error{detail:&'a str}
}
impl InlineUpdate<'_>{
 fn busy(self)->bool{matches!(self,Self::Checking|Self::Downloading)}
 fn caption(self)->Option<String>{Some(match self{
  Self::Idle=>return None,
  Self::Checking=>"Проверка…".into(),
  Self::Available{version}=>format!("Новая версия {}",bounded_line(version,48)),
  Self::Downloading=>"Загрузка…".into(),
  Self::Current=>"Новых версий нет".into(),
  Self::NotFound=>"Релиз не найден".into(),
  Self::Error{..}=>"Ошибка запроса".into(),
 })}
}
fn bounded_line(text:&str,max:usize)->String{
 let mut chars=text.chars().map(|c|if c.is_control(){' '}else{c});let mut s:String=chars.by_ref().take(max).collect();
 if chars.next().is_some(){s.push('…');}s
}
fn inline_text(ctx:&Context,text:String,font:FontId,color:Color32,width:f32)->std::sync::Arc<Galley>{
 let mut job=egui::text::LayoutJob::simple(text,font,color,width);job.halign=Align::Min;
 ctx.fonts(|f|f.layout_job(job))
}
fn paint_inline(ui:&Ui,galley:std::sync::Arc<Galley>,color:Color32,left:f32,top:f32)->Rect{
 let origin=pos2(left-galley.mesh_bounds.left(),top-galley.mesh_bounds.top());
 let ink=galley.mesh_bounds.translate(origin.to_vec2());ui.painter().galley(origin,galley,color);ink
}
fn inline_button(ui:&Ui,id:&str,caption:&str,rect:Rect,galley:std::sync::Arc<Galley>,fill:Color32,color:Color32)->Response{
 let response=ui.interact(rect,Id::new(id),Sense::click());
 response.widget_info(||WidgetInfo::labeled(WidgetType::Button,true,caption));
 let bg=if response.is_pointer_button_down_on(){fill.gamma_multiply(0.85)}else if response.hovered(){fill.gamma_multiply(0.93)}else{fill};
 ui.painter().rect_filled(rect,8.,bg);
 ui.painter().galley(rect.center()-galley.mesh_bounds.center().to_vec2(),galley,color);
 if response.hovered(){ui.ctx().set_cursor_icon(CursorIcon::PointingHand);}
 response
}
#[allow(dead_code)]
pub struct AboutLayout{
 pub card:Rect,pub logo:Rect,pub title:Rect,pub title_ink:Rect,pub version:Rect,pub version_ink:Rect,pub developer:Rect,pub developer_ink:Rect,
 pub github:Rect,pub github_ink:Rect,pub youtube:Rect,pub youtube_ink:Rect,pub update:Rect,pub update_ink:Rect,
 pub check_update:bool,pub close:Rect,pub close_ink:Rect,pub dismissed:bool,
 pub install_update:bool,pub decline_update:bool,pub status_ink:Rect,pub status_detail_ink:Rect,pub install_rect:Rect,pub decline_rect:Rect
}

pub fn show(ctx:&Context,logo:&TextureHandle,px:u32)->AboutLayout{show_with_update(ctx,logo,px,InlineUpdate::Idle)}
pub fn show_with_update(ctx:&Context,logo:&TextureHandle,px:u32,status:InlineUpdate<'_>)->AboutLayout{
 let text=static_texts(ctx);
 let mut layout=AboutLayout{card:Rect::NOTHING,logo:Rect::NOTHING,title:Rect::NOTHING,title_ink:Rect::NOTHING,version:Rect::NOTHING,version_ink:Rect::NOTHING,developer:Rect::NOTHING,developer_ink:Rect::NOTHING,github:Rect::NOTHING,github_ink:Rect::NOTHING,youtube:Rect::NOTHING,youtube_ink:Rect::NOTHING,update:Rect::NOTHING,update_ink:Rect::NOTHING,check_update:false,close:Rect::NOTHING,close_ink:Rect::NOTHING,dismissed:false,install_update:false,decline_update:false,status_ink:Rect::NOTHING,status_detail_ink:Rect::NOTHING,install_rect:Rect::NOTHING,decline_rect:Rect::NOTHING};
 Area::new(Id::new("about-card")).anchor(Align2::CENTER_CENTER,Vec2::ZERO).order(Order::Foreground).movable(false).show(ctx,|ui|{
  let pal=palette(ctx);let ppp=ctx.pixels_per_point();let side=px as f32/ppp;let pad=snap(CARD_PAD_Y,ppp);let pad_x=snap(CARD_PAD_X,ppp);let gap=snap(INK_GAP,ppp);
  let version_size=text.version.ink_px.size()/ppp;let developer_size=text.developer.ink_px.size()/ppp;
  let labels=["GitHub","YouTube"];let urls=[GITHUB_URL,YOUTUBE_URL];
  let row_h=snap(20.,ppp);let icon_widths=[row_h,snap(row_h*1.45,ppp)];let (_,_,_,refresh_bounds)=refresh_geometry(row_h);
  let row_width=icon_widths[0]+icon_widths[1]+refresh_bounds.width()+2.*gap;
  let column_width=version_size.x.max(developer_size.x).max(row_width);
  let title_w=text.title.ink_px.width()/ppp;
  // Title remains optically centered. Its left ink edge is the shared
  // guide; if a fallback font makes the developer line wider than the
  // title, expand the card symmetrically around that centered title.
  let mut content_w=title_w.max(2.*column_width-title_w).max(side+2.*(13.+CLOSE_INSET-pad_x));
  let available=matches!(status,InlineUpdate::Available{..});
  let button_h=snap(32.,ppp);let button_gap=snap(10.,ppp);
  let buttons=available.then(||{
   let install=ctx.fonts(|f|f.layout_no_wrap("Установить".into(),bottom_font(14.5),Color32::WHITE));
   let decline=ctx.fonts(|f|f.layout_no_wrap("Отмена".into(),bottom_font(14.5),pal.ink));
   let w=install.mesh_bounds.width().max(decline.mesh_bounds.width())+20.;
   content_w=content_w.max(2.*w+button_gap);(install,decline,w)
  });
  let status_color=if status.busy(){pal.soft}else{pal.ink};
  let guide_width=(content_w+title_w)/2.; // actual title guide to right padding
  let status_text=status.caption().map(|caption|inline_text(ctx,caption,bottom_font(15.),status_color,guide_width));
  let detail=match status{InlineUpdate::Error{detail} if !detail.trim().is_empty()=>Some(inline_text(ctx,bounded_line(detail.trim(),72),FontId::proportional(13.),pal.soft,guide_width)),_=>None};
  let extra_height=status_text.as_ref().map(|g|gap+g.mesh_bounds.height()).unwrap_or(0.)
   +detail.as_ref().map(|g|6.+g.mesh_bounds.height()).unwrap_or(0.)
   +if available{gap+button_h}else{0.};
  // Preserve the original logo/title position. Then use actual painted
  // glyph edges (the AA texture has transparent padding) for every gap.
  let title_top=pad+side+8.;let title_bottom=title_top+text.title.ink_px.max.y/ppp;
  let height=title_bottom+gap+version_size.y+gap+developer_size.y+gap+row_h+extra_height+pad;
  let(card,_)=ui.allocate_exact_size(vec2(content_w+2.*pad_x,height),Sense::hover());
  layout.card=card;ui.painter().add(card_for(ctx).paint(card));
  let cx=card.center().x;
  layout.logo=Rect::from_min_size(pos2(snap(cx-side/2.,ppp),snap(card.top()+pad,ppp)),vec2(side,side));
  ui.painter().image(logo.id(),layout.logo,Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),Color32::WHITE);
  layout.title=paint_static_text(ui,&text.title.texture,pal.ink,pos2(cx-title_w/2.-text.title.ink_px.min.x/ppp,card.top()+title_top));
  layout.title_ink=ink_rect(&text.title,layout.title,ppp);
  let column=layout.title_ink.left();
  (layout.version,layout.version_ink)=paint_mask_at_ink(ui,&text.version,pal.soft,pos2(column,layout.title_ink.bottom()+gap));
  (layout.developer,layout.developer_ink)=paint_mask_at_ink(ui,&text.developer,pal.ink,pos2(column,layout.version_ink.bottom()+gap));
  let row_top=layout.developer_ink.bottom()+gap;let row_center=row_top+row_h/2.;
  let mut x=column;
  let mut links=[Rect::NOTHING;2];let mut link_inks=[Rect::NOTHING;2];
  for n in 0..2{
   let ink=Rect::from_min_size(pos2(x,row_top),vec2(icon_widths[n],row_h));
   let r=ink.expand2(vec2(2.,4.));let response=ui.interact(r,Id::new(("about-link",n)),Sense::click()).on_hover_text(labels[n]);
   response.widget_info(||WidgetInfo::labeled(WidgetType::Link,true,labels[n]));
   if n==0{paint_github(ui,ink,pal.icon,pal.panel)}else{paint_youtube(ui,ink)}
   if response.hovered(){ui.ctx().set_cursor_icon(CursorIcon::PointingHand);}
   if response.clicked()||response.middle_clicked(){let modifiers=ui.input(|i|i.modifiers);ui.ctx().open_url(OpenUrl{url:urls[n].into(),new_tab:response.middle_clicked()||modifiers.any()});}
   links[n]=r;link_inks[n]=ink;x=ink.right()+gap;
  }
  layout.github=links[0];layout.github_ink=link_inks[0];layout.youtube=links[1];layout.youtube_ink=link_inks[1];
  let refresh_center=pos2(x+refresh_bounds.width()/2.,row_center);
  let rotation=if status==InlineUpdate::Checking{
   ctx.request_repaint_after(std::time::Duration::from_millis(16));
   Some((ctx.input(|i|i.time).rem_euclid(1.)*std::f64::consts::TAU) as f32)
  }else{None};
  layout.update_ink=paint_refresh(ui,refresh_center,if status.busy(){pal.soft}else{pal.icon},row_h,rotation);
  layout.update=layout.update_ink.expand2(vec2(2.,4.));
  let update=ui.interact(layout.update,Id::new("about-update"),if status.busy(){Sense::hover()}else{Sense::click()}).on_hover_text(if status.busy(){"Обновление проверяется или загружается"}else{"Проверить обновления"});
  update.widget_info(||WidgetInfo::labeled(WidgetType::Button,!status.busy(),"Проверить обновления"));layout.check_update=!status.busy()&&update.clicked();
  if update.hovered()&&!status.busy(){ui.ctx().set_cursor_icon(CursorIcon::PointingHand);}
  if let Some(status_text)=status_text{
   let status_top=row_top+row_h+gap;
   layout.status_ink=paint_inline(ui,status_text,status_color,column,status_top);
   let mut bottom=layout.status_ink.bottom();
   if let Some(detail)=detail{
    layout.status_detail_ink=paint_inline(ui,detail,pal.soft,column,bottom+6.);
    bottom=layout.status_detail_ink.bottom();
   }
   if let InlineUpdate::Error{detail}=status{
    let target=layout.status_ink.union(layout.status_detail_ink);
    ui.interact(target.expand(2.),Id::new("about-update-error"),Sense::hover()).on_hover_text(bounded_line(detail,320));
   }
   if status==InlineUpdate::NotFound{
    ui.interact(layout.status_ink.expand(2.),Id::new("about-update-not-found"),Sense::hover()).on_hover_text("Файл официального обновления update.json не найден (HTTP 404)");
   }
   if let Some((install,decline,w))=buttons{
    let pair_w=2.*w+button_gap;let top=bottom+gap;
    layout.decline_rect=Rect::from_min_size(pos2(cx-pair_w/2.,top),vec2(w,button_h));
    layout.install_rect=Rect::from_min_size(pos2(layout.decline_rect.right()+button_gap,top),vec2(w,button_h));
    layout.decline_update=inline_button(ui,"about-update-decline","Отмена",layout.decline_rect,decline,pal.control,pal.ink).clicked();
    layout.install_update=inline_button(ui,"about-update-install","Установить",layout.install_rect,install,BLUE,Color32::WHITE).clicked();
   }
  }
  // Gray X, symmetric top/right visible margin; no filled button tile.
  let close_side=snap(13.,ppp);let inset=snap(CLOSE_INSET,ppp);
  layout.close_ink=Rect::from_min_size(pos2(card.right()-inset-close_side,card.top()+inset),vec2(close_side,close_side));
  layout.close=layout.close_ink.expand(6.);
  let close=ui.interact(layout.close,Id::new("about-close"),Sense::click()).on_hover_text("Закрыть");
  close.widget_info(||WidgetInfo::labeled(WidgetType::Button,true,"Закрыть"));
  let x_color=if close.hovered()||close.has_focus(){pal.icon}else if ctx.style().visuals.dark_mode{Color32::from_rgb(113,124,140)}else{Color32::from_rgb(148,148,148)};
  let stroke=Stroke::new(1.6,x_color);let x=layout.close_ink.shrink(stroke.width/2.);
  ui.painter().line_segment([x.left_top(),x.right_bottom()],stroke);ui.painter().line_segment([x.right_top(),x.left_bottom()],stroke);
  if close.hovered(){ui.ctx().set_cursor_icon(CursorIcon::PointingHand);}
  layout.dismissed=close.clicked();
 });
 layout
}
