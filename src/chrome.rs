//! Integrated top-bar branding and familiar Windows caption controls. The
//! ordinary window remains resizable/maximizable and stays on the taskbar.
use egui::*;
use crate::{about,ui::palette};

#[derive(Clone,Copy,Debug)]
pub struct HeaderMetrics{pub brand_limit:f32,pub tool:f32,pub caption:f32,pub spacing:f32,pub title_size:f32}
pub fn metrics(screen_width:f32)->HeaderMetrics{
    if screen_width<1120.{
        HeaderMetrics{brand_limit:(screen_width-32.-13.*32.-15.*3.-248.).max(138.),tool:32.,caption:32.,spacing:3.,title_size:14.5}
    }else{
        HeaderMetrics{brand_limit:(screen_width-32.-13.*40.-15.*4.-248.).max(184.),tool:40.,caption:40.,spacing:4.,title_size:17.5}
    }
}

const HEADER_HEIGHT:f32=44.;const TOOL_ICON_SIZE:f32=23.;const SEPARATOR_STROKE:f32=0.7;
/// Measure the actual painter output (including cap/stroke extents) once for
/// each glyph and physical DPI. The private probe layer is reset before the
/// frame can be painted, so it never appears on the user's screen.
fn measured_span(ctx:&Context,key:&str,draw:impl FnOnce(&Painter))->Rect{
    let id=Id::new(("header-optical-span",key,ctx.pixels_per_point().to_bits()));
    if let Some(bounds)=ctx.data(|d|d.get_temp::<Rect>(id)){return bounds}
    let layer=LayerId::new(Order::Debug,Id::new("header-optical-probe"));
    let first=ctx.graphics_mut(|g|g.entry(layer).next_idx().0);
    let p=Painter::new(ctx.clone(),layer,Rect::EVERYTHING);draw(&p);
    let bounds=ctx.graphics_mut(|g|{
        let list=g.entry(layer);let end=list.next_idx().0;
        let bounds=list.all_entries().skip(first).fold(Rect::NOTHING,|r,s|r.union(s.shape.visual_bounding_rect()));
        for n in first..end{list.reset_shape(egui::layers::ShapeIdx(n));}bounds
    });
    debug_assert!(bounds.is_finite()&&bounds.width()>0.);ctx.data_mut(|d|d.insert_temp(id,bounds));bounds
}
fn tool_span(ctx:&Context,name:&str)->Rect{measured_span(ctx,name,|p|crate::ui::draw_icon(p,name,Pos2::ZERO,TOOL_ICON_SIZE,Color32::WHITE))}
/// Preserve the reference blue-marked gap: the old regular 40pt floppy
/// well's actual right ink to its adjacent 0.7pt separator stroke.
pub fn optical_gap(ctx:&Context)->f32{20.+1.5-SEPARATOR_STROKE/2.-tool_span(ctx,"File").right()}
fn tool_envelope(ctx:&Context,name:&str,m:HeaderMetrics)->Rect{
    if matches!(name,"Grid"|"LC"){Rect::from_center_size(Pos2::ZERO,vec2(m.tool-2.,HEADER_HEIGHT-2.))}else{tool_span(ctx,name)}
}
pub fn optical_tool_rect(ctx:&Context,name:&str,m:HeaderMetrics,hit:Rect)->Rect{
    let span=tool_envelope(ctx,name,m);span.translate(hit.center().to_vec2()-span.center().to_vec2())
}
/// Exactly gap/2 on both sides of each measured visible envelope. With
/// zero inter-slot spacing, adjacent natural hit targets touch but do not
/// overlap; 44pt hit height and all existing action semantics are retained.
pub fn tool_button(ui:&mut Ui,name:&str,tip:&str,active:bool,enabled:bool,m:HeaderMetrics)->Response{
    let gap=optical_gap(ui.ctx());let span=tool_envelope(ui.ctx(),name,m);let pal=palette(ui.ctx());
    let(hit,response)=ui.allocate_exact_size(vec2(span.width()+gap,HEADER_HEIGHT),if enabled{Sense::click()}else{Sense::hover()});
    let optical=optical_tool_rect(ui.ctx(),name,m,hit);
    if active||enabled&&response.hovered(){let bg=if matches!(name,"Grid"|"LC"){optical}else{hit.shrink(1.)};ui.painter().rect_filled(bg,12.,pal.active);}
    let ink=if active{pal.blue}else if enabled{pal.icon}else{pal.soft.gamma_multiply(0.6)};
    let offset=if matches!(name,"Grid"|"LC"){0.}else{tool_span(ui.ctx(),name).center().x};
    crate::ui::draw_icon(ui.painter(),name,hit.center()-vec2(offset,0.),TOOL_ICON_SIZE,ink);
    if matches!(name,"LC"|"Calculator"){response.widget_info(||WidgetInfo::labeled(WidgetType::Button,enabled&&ui.is_enabled(),tip));}
    response.on_hover_text(tip)
}
pub fn optical_separator(ui:&mut Ui)->Rect{
    let width=optical_gap(ui.ctx())+SEPARATOR_STROKE;let(r,_)=ui.allocate_exact_size(vec2(width,HEADER_HEIGHT),Sense::hover());let x=r.center().x;
    ui.painter().line_segment([pos2(x,r.top()+6.),pos2(x,r.bottom()-6.)],Stroke::new(SEPARATOR_STROKE,palette(ui.ctx()).outline));r
}
/// Radio has a real painted outline around its allocation rather than a
/// glyph centered in a half-gap hit well. Supply its missing half-gap.
pub fn radio_optical_space(ui:&mut Ui){ui.add_space(optical_gap(ui.ctx())/2.+0.35);}

/// Paint the header's shallow neutral gradient before any title/tools,
/// including its outer margins. The frame still owns its exact size.
pub fn paint_header_background(ui:&Ui){
 let ctx=ui.ctx();let screen=ctx.screen_rect();
 let rect=Rect::from_min_size(screen.min,vec2(screen.width(),64.));
 let painter=ui.painter().with_clip_rect(rect);
 painter.add(crate::ui::toolbar_gradient_shape(ctx,rect,Rounding::ZERO,true));
 painter.line_segment([rect.left_bottom()-vec2(0.,0.35),rect.right_bottom()-vec2(0.,0.35)],Stroke::new(0.7_f32,palette(ctx).outline));
}

struct BrandTitle{texture:TextureHandle,dpi:u32,points:u32,dark:bool}
pub struct BrandLogo{texture:TextureHandle,px:u32,title:Option<BrandTitle>}
/// Rasterize the real bold glyph outlines at four times the display sampling
/// through About's coverage renderer, then apply a vertical grayscale gradient
/// to the final physical pixels. No platform font redistribution or RGB fringes.
pub fn title_image(points:f32,ppp:f32,dark:bool)->ColorImage{
    let mut img=about::text_mask("MG Whiteboard",points,ppp,true);
    let [w,h]=img.size;
    let first=(0..h).find(|&y|img.pixels[y*w..(y+1)*w].iter().any(|p|p.a()>0)).unwrap_or(0);
    let last=(0..h).rfind(|&y|img.pixels[y*w..(y+1)*w].iter().any(|p|p.a()>0)).unwrap_or(h.saturating_sub(1));
    let (top,bottom)=if dark{(245.,181.)}else{(0.,89.)};
    for y in 0..h{
        let t=((y as f32-first as f32)/(last.saturating_sub(first).max(1)as f32)).clamp(0.,1.);
        let gray=(top+(bottom-top)*t).round() as u16;
        for p in &mut img.pixels[y*w..(y+1)*w]{
            let a=p.a();let c=((gray*a as u16+127)/255)as u8;
            *p=Color32::from_rgba_premultiplied(c,c,c,a);
        }
    }
    img
}
fn pixels(ctx:&Context)->u32{(24.*ctx.pixels_per_point()).round().clamp(1.,256.) as u32}
fn image(px:u32)->ColorImage{
    let svg=include_bytes!("../assets/header-bolt.svg");
    let tree=resvg::usvg::Tree::from_data(svg,&resvg::usvg::Options::default()).expect("embedded standalone bolt SVG");
    let mut pix=resvg::tiny_skia::Pixmap::new(px,px).expect("bounded header logo");
    resvg::render(&tree,resvg::tiny_skia::Transform::from_scale(px as f32/tree.size().width(),px as f32/tree.size().height()),&mut pix.as_mut());
    ColorImage::from_rgba_premultiplied([px as usize;2],pix.data())
}
fn load(ctx:&Context,px:u32)->TextureHandle{ctx.load_texture("header-blue-vector-bolt",image(px),TextureOptions::NEAREST)}
impl BrandLogo{
    pub fn new(ctx:&Context)->Self{let px=pixels(ctx);Self{texture:load(ctx,px),px,title:None}}
    pub fn ensure(&mut self,ctx:&Context){let px=pixels(ctx);if px!=self.px{self.texture=load(ctx,px);self.px=px;}}
    fn ensure_title(&mut self,ctx:&Context,points:f32,dark:bool){
        let ppp=ctx.pixels_per_point();let dpi=ppp.to_bits();let key=points.to_bits();
        if self.title.as_ref().is_some_and(|t|t.dpi==dpi&&t.points==key&&t.dark==dark){return;}
        self.title=Some(BrandTitle{texture:ctx.load_texture("header-brand-gradient",title_image(points,ppp,dark),TextureOptions::NEAREST),dpi,points:key,dark});
    }
    #[cfg(test)] pub fn title_texture(&self)->TextureId{self.title.as_ref().unwrap().texture.id()}
}
/// The brand itself is a title drag surface. It contains no toolbar actions;
/// caller passes the resulting rectangle to the native drag helper.
pub fn brand(ui:&mut Ui,logo:&mut BrandLogo,m:HeaderMetrics)->Rect{
    logo.ensure(ui.ctx());
    let ppp=ui.ctx().pixels_per_point();
    let side=logo.px as f32/ppp;
    let dark=ui.ctx().style().visuals.dark_mode;
    // Measure the actual installed font; at compact widths only reduce
    // the font if needed, using quarter-point size buckets to bound uploads.
    let pad=1.+side+4.+9.;
    let g=ui.fonts(|f|f.layout_no_wrap("MG Whiteboard".to_owned(),FontId::new(m.title_size,about::title_font().family),Color32::WHITE));
    let size=if g.size().x+pad>m.brand_limit{((m.title_size*((m.brand_limit-pad)/g.size().x).clamp(0.5,1.))*4.).floor()/4.}else{m.title_size};
    logo.ensure_title(ui.ctx(),size,dark);
    let title=&logo.title.as_ref().unwrap().texture;
    let title_size=title.size_vec2()/ppp;
    let width=(title_size.x+pad).ceil();
    let(rect,_)=ui.allocate_exact_size(vec2(width,44.),Sense::hover());
    let at=pos2(((rect.left()+1.)*ppp).round()/ppp,((rect.center().y-side/2.)*ppp).round()/ppp);
    let face=Rect::from_min_size(at,vec2(side,side));
    ui.painter().image(logo.texture.id(),face,Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),Color32::WHITE);
    let title_at=pos2(((face.right()+4.)*ppp).round()/ppp,((rect.center().y-title_size.y*0.5)*ppp).round()/ppp);
    ui.painter().image(title.id(),Rect::from_min_size(title_at,title_size),Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),Color32::WHITE);
    rect
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Caption{Minimize,Maximize,Close}
fn draw_caption(p:&Painter,kind:Caption,center:Pos2,maximized:bool,col:Color32,hover:bool,pal:crate::ui::Palette){
    let stroke=Stroke::new(1.3_f32,col);
    match kind{
      Caption::Minimize=>{p.line_segment([center+vec2(-6.,3.),center+vec2(6.,3.)],stroke);},
      Caption::Maximize if maximized=>{
        let back=Rect::from_center_size(center+vec2(2.,-2.),vec2(10.,9.));
        let front=Rect::from_center_size(center+vec2(-2.,2.),vec2(10.,9.));
        p.rect_stroke(back,0.,stroke);
        p.rect_filled(front,0.,if hover{pal.active}else{crate::ui::toolbar_gradient_at(p.ctx(),0.5,true)});
        p.rect_stroke(front,0.,stroke);
      },
      Caption::Maximize=>{p.rect_stroke(Rect::from_center_size(center,vec2(12.,10.)),0.,stroke);},
      Caption::Close=>{
        p.line_segment([center+vec2(-5.,-5.),center+vec2(5.,5.)],stroke);
        p.line_segment([center+vec2(-5.,5.),center+vec2(5.,-5.)],stroke);
      }
    }
 }
fn caption_span(ctx:&Context,kind:Caption,maximized:bool)->Rect{
    let key=match kind{Caption::Minimize=>"caption-minimize",Caption::Maximize if maximized=>"caption-restore",Caption::Maximize=>"caption-maximize",Caption::Close=>"caption-close"};
    measured_span(ctx,key,|p|draw_caption(p,kind,Pos2::ZERO,maximized,Color32::WHITE,false,palette(ctx)))
}
pub fn caption_button(ui:&mut Ui,kind:Caption,_extent:f32,maximized:bool)->Response{
    let span=caption_span(ui.ctx(),kind,maximized);let gap=optical_gap(ui.ctx());
    let(rect,response)=ui.allocate_exact_size(vec2(span.width()+gap,HEADER_HEIGHT),Sense::click());
    let p=ui.painter();let pal=palette(ui.ctx());let center=rect.center()-vec2(span.center().x,0.);
    let hover=response.hovered();let close=kind==Caption::Close;
    if hover{p.rect_filled(rect,4.,if close{Color32::from_rgb(232,17,35)}else{pal.active});}
    let col=if close&&hover{Color32::WHITE}else{pal.icon};draw_caption(p,kind,center,maximized,col,hover,pal);
    let tip=match kind{Caption::Minimize=>"Свернуть",Caption::Maximize if maximized=>"Восстановить",Caption::Maximize=>"Развернуть",Caption::Close=>"Закрыть"};
    if response.clicked(){match kind{
       Caption::Minimize=>ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true)),
       Caption::Maximize=>ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized)),
       Caption::Close=>ui.ctx().send_viewport_cmd(ViewportCommand::Close),
    }}
    response.on_hover_text(tip)
}
