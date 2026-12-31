use egui::*;
pub const INK:Color32=Color32::from_rgb(32,42,60);
// Neutral unselected toolbar/caption strokes only; drawing and text ink remain independent.
pub const ICON_INK:Color32=Color32::from_rgb(89,89,89);
pub const ACTIVE:Color32=Color32::from_rgb(226,235,255);
pub const BLUE:Color32=Color32::from_rgb(18,101,237);
pub const OUTLINE:Color32=Color32::from_rgb(232,236,242);
pub const BG:Color32=Color32::from_rgb(253,253,253);
const ZOOM_OPTICAL_GAP:f32=9.;
const ZOOM_INK_SIZE:f32=16.5;
pub const ZOOM_BUTTON_W:f32=24.; // retains positive hitbox separation at 9pt optical gaps
pub const ZOOM_FIELD_H:f32=32.;
pub const ZOOM_FONT_SIZE:f32=BOTTOM_LABEL_SIZE;
pub const BOTTOM_LABEL_SIZE:f32=16.5;
pub const BOTTOM_COMBO_SIZE:f32=14.5;
pub const BOTTOM_PENCIL_PAD_X:f32=18.; // outer optical clearance
pub const BOTTOM_SLIDER_W:f32=104.5; // 90.5-point visible track, half the former 181.
pub const BOTTOM_STYLE_W:f32=88.;
pub const BOTTOM_MARKER_GAP:f32=18.;
pub const BOTTOM_DIVIDER_GAP:f32=18.; // optical clearance on each side of divider
pub const BOTTOM_LABEL_INSET:f32=4.;
const BOTTOM_CONTROL_GAP:f32=18.; // unchanged rail-to-second-divider clearance
const BOTTOM_LABEL_GAP:f32=9.; // compact separator→number and px→rail reference
const SLIDER_THUMB_RADIUS:f32=7.;
const SLIDER_TRACK_STROKE:f32=4.;
const SLIDER_TRACK_INSET:f32=SLIDER_THUMB_RADIUS-SLIDER_TRACK_STROKE/2.;
const BOTTOM_ITEM_SPACING:f32=3.;
const BOTTOM_DIVIDER_STROKE:f32=0.7;
const MARKER_BODY_HALF_W:f32=5.5+0.55/2.;
// Full marker's ink spans tip at 5+1pt and body base at 5+38pt
// plus half its 0.55pt outline in a 48pt hitbox. Its visible center is
// slightly below the hitbox center; align the controls to the ink only.
const MARKER_OPTICAL_Y:f32=((5.+1.)+(5.+38.+0.55/2.))/2.-48./2.;

const BOTTOM_FAMILY:&str="whiteboard-bottom-medium";
/// Named UI family only for bottom control text. Load an actual Segoe UI
/// semibold/medium face at runtime on Windows; never distribute system fonts.
pub fn add_bottom_fonts(defs:&mut FontDefinitions){
 let mut names=Vec::new();
 #[cfg(windows)]{
  let mut db=fontdb::Database::new();db.load_system_fonts();
  let candidate=db.faces().filter(|f|f.style==fontdb::Style::Normal&&matches!(f.weight.0,500|600)&&f.families.iter().any(|(name,_)|name.eq_ignore_ascii_case("Segoe UI")||name.eq_ignore_ascii_case("Segoe UI Semibold")||name.eq_ignore_ascii_case("Segoe UI Medium"))).max_by_key(|f|f.weight.0).map(|f|f.id);
  if let Some(id)=candidate{
   if let Some((bytes,index))=db.with_face_data(id,|bytes,index|(bytes.to_vec(),index)){
    if ab_glyph::FontVec::try_from_vec_and_index(bytes.clone(),index).is_ok(){
     let mut font=FontData::from_owned(bytes);font.index=index;defs.font_data.insert("bottom-system-medium".into(),font);names.push("bottom-system-medium".into());
    }
   }
  }
 }
 defs.font_data.insert("bottom-embedded-bold".into(),FontData::from_static(include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf")));
 names.push("bottom-embedded-bold".into());defs.families.insert(FontFamily::Name(BOTTOM_FAMILY.into()),names);
}
pub fn bottom_font(size:f32)->FontId{FontId::new(size,FontFamily::Name(BOTTOM_FAMILY.into()))}
pub fn zoom_control_font()->FontId{bottom_font(ZOOM_FONT_SIZE)}

pub const SOFT:Color32=Color32::from_rgb(105,116,136);
/// Colors are selected for the active UI theme. Stored drawing colors do not
/// depend on this palette; themed exports adapt a temporary copy.
#[derive(Clone, Copy)]
pub struct Palette {
 pub ink:Color32,pub drawing_ink:Color32,pub icon:Color32,pub active:Color32,pub blue:Color32,
 pub outline:Color32,pub bg:Color32,pub panel:Color32,pub soft:Color32,
 pub control:Color32,pub grid:Color32,
}
impl Palette {
 fn for_dark(dark:bool)->Self{if dark{Self{
 ink:Color32::from_rgb(232,237,244),drawing_ink:Color32::from_rgb(232,237,244),icon:Color32::from_rgb(197,207,220),
 active:Color32::from_rgb(47,67,103),blue:Color32::from_rgb(104,164,255),
 outline:Color32::from_rgb(49,58,70),bg:Color32::from_rgb(24,29,38),
 panel:Color32::from_rgb(34,41,52),soft:Color32::from_rgb(162,177,194),
 control:Color32::from_rgb(45,53,65),grid:Color32::from_rgb(42,50,63),
 }}else{Self{ink:ICON_INK,drawing_ink:INK,icon:ICON_INK,active:ACTIVE,blue:BLUE,outline:OUTLINE,bg:BG,panel:Color32::WHITE,soft:SOFT,control:Color32::from_rgb(243,245,248),grid:Color32::from_rgb(221,229,237)}}}
}
pub fn palette(ctx:&Context)->Palette{Palette::for_dark(ctx.style().visuals.dark_mode)}
fn themed_card(t:Palette,dark:bool)->Frame{Frame::none().fill(t.panel).stroke(Stroke::new(0.8_f32,t.outline)).rounding(20.).inner_margin(Margin::same(7.)).shadow(egui::epaint::Shadow{offset:vec2(0.,3.),blur:18.,spread:0.,color:Color32::from_black_alpha(if dark{100}else{33})})}
pub fn card()->Frame{themed_card(Palette::for_dark(false),false)}
pub fn card_for(ctx:&Context)->Frame{themed_card(palette(ctx),ctx.style().visuals.dark_mode)}
// Only the three floating tool strips and header use this fill. Dialogs,
// menus, canvas, and the movable text-format card retain their palette.
pub const TOOL_PANEL_THICKNESS:f32=64.;
pub const TOOL_CONTENT_SIZE:f32=48.;
pub const TOOL_PANEL_MARGIN:f32=8.;
pub const TOOL_PANEL_BOTTOM:f32=15.;
pub const TOOL_PANEL_SIDE:f32=16.;
pub const TOOL_COUNT:f32=19.;
pub const LOCK_TOOLTIP:&str="Сохранять пропорции фигур";
pub fn toolbar_fill(ctx:&Context)->Color32{if ctx.style().visuals.dark_mode{palette(ctx).panel}else{Color32::from_rgb(252,252,252)}}
/// The neutral silver toolbar surface has a restrained vertical gradient.
 /// The full-width header uses a shallower version of the same palette.
pub fn toolbar_gradient_at(ctx:&Context,t:f32,header:bool)->Color32{
 let (top,bottom)=if ctx.style().visuals.dark_mode{
  ([37u8,45,56],if header{[34u8,42,53]}else{[32u8,39,51]})
 }else{([252u8,252,253],if header{[242u8,245,248]}else{[234u8,240,245]})};
 let t=t.clamp(0.,1.);let mix=|i:usize|(top[i] as f32+(bottom[i] as f32-top[i] as f32)*t).round() as u8;
 Color32::from_rgb(mix(0),mix(1),mix(2))
}
/// Actual GPU vertex gradient on the rounded surface. A one-physical-pixel
/// transparent fringe anti-aliases curved corners without a square fill,
/// while the original frame stroke and shadow remain independent.
pub fn toolbar_gradient_shape(ctx:&Context,rect:Rect,rounding:Rounding,header:bool)->Shape{
 if !rect.is_finite()||rect.width()<=0.||rect.height()<=0.{return Shape::Noop}
 let color=|y:f32|toolbar_gradient_at(ctx,(y-rect.top())/rect.height(),header);
 let mut mesh=egui::epaint::Mesh::default();
 if rounding==Rounding::ZERO{
  for p in [rect.left_top(),rect.right_top(),rect.right_bottom(),rect.left_bottom()]{mesh.colored_vertex(p,color(p.y));}
  mesh.add_triangle(0,1,2);mesh.add_triangle(0,2,3);return Shape::mesh(mesh)
 }
 let ppp=ctx.pixels_per_point();let aa=0.5/ppp;
 let max_radius=rect.width().min(rect.height())/2.;
 let radii=[rounding.nw,rounding.ne,rounding.se,rounding.sw].map(|r|r.clamp(0.,max_radius));
 let centers=[rect.left_top()+Vec2::splat(radii[0]),rect.right_top()+vec2(-radii[1],radii[1]),rect.right_bottom()-Vec2::splat(radii[2]),rect.left_bottom()+vec2(radii[3],-radii[3])];
 let starts=[std::f32::consts::PI,std::f32::consts::PI*1.5,0.,std::f32::consts::FRAC_PI_2];
 let mut perimeter=Vec::new();
 for i in 0..4{
  let segments=((radii[i]*ppp*std::f32::consts::FRAC_PI_2/2.5).ceil() as usize).clamp(3,96);
  for n in 0..=segments{
   let angle=starts[i]+std::f32::consts::FRAC_PI_2*n as f32/segments as f32;
   let normal=vec2(angle.cos(),angle.sin());
   perimeter.push((centers[i]+normal*(radii[i]-aa).max(0.),centers[i]+normal*(radii[i]+aa)));
  }
 }
 mesh.colored_vertex(rect.center(),color(rect.center().y));
 for (inside,_) in &perimeter{mesh.colored_vertex(*inside,color(inside.y));}
 for (_,outside) in &perimeter{mesh.colored_vertex(*outside,Color32::TRANSPARENT);}
 let n=perimeter.len() as u32;
 for i in 0..n{let a=i+1;let b=(i+1)%n+1;
  mesh.add_triangle(0,a,b);mesh.add_triangle(a,n+a,n+b);mesh.add_triangle(a,n+b,b);
 }
 Shape::mesh(mesh)
}
/// Same layout contract as egui Frame, but paint the real gradient behind
/// the contents, then retain the original thin border and soft shadow.
#[derive(Clone,Copy)]
pub struct ToolbarFrame{frame:Frame}
impl std::ops::Deref for ToolbarFrame{type Target=Frame;fn deref(&self)->&Frame{&self.frame}}
impl ToolbarFrame{
 pub fn inner_margin(self,margin:impl Into<Margin>)->Self{Self{frame:self.frame.inner_margin(margin)}}
 pub fn show<R>(self,ui:&mut Ui,add:impl FnOnce(&mut Ui)->R)->InnerResponse<R>{
  let index=ui.painter().add(Shape::Noop);
  let frame=self.frame;
  let mut prepared=frame.fill(Color32::TRANSPARENT).stroke(Stroke::NONE).shadow(Default::default()).begin(ui);
  let value=add(&mut prepared.content_ui);
  let painted=prepared.content_ui.min_rect()+frame.inner_margin;
  let response=prepared.allocate_space(ui);
  if ui.is_rect_visible(painted){
   let background=Shape::Vec(vec![Shape::from(frame.shadow.as_shape(painted,frame.rounding)),toolbar_gradient_shape(ui.ctx(),painted,frame.rounding,false),Shape::rect_stroke(painted,frame.rounding,frame.stroke)]);
   ui.painter().set(index,background);
  }
  InnerResponse::new(value,response)
 }
}
pub fn toolbar_card(ctx:&Context)->ToolbarFrame{ToolbarFrame{frame:card_for(ctx).fill(toolbar_fill(ctx)).inner_margin(Margin::same(TOOL_PANEL_MARGIN))}}
fn zoom_target_height(ctx:&Context)->f32{let p=ctx.pixels_per_point();(ZOOM_INK_SIZE*p).round()/p}
fn zoom_inset(ctx:&Context)->f32{(ZOOM_BUTTON_W-zoom_target_height(ctx))/2.}
fn zoom_pad_x(ctx:&Context)->f32{BOTTOM_PENCIL_PAD_X-zoom_inset(ctx)}
pub fn zoom_item_spacing(ctx:&Context)->f32{ZOOM_OPTICAL_GAP-2.*zoom_inset(ctx)}
pub fn zoom_card(ctx:&Context)->ToolbarFrame{toolbar_card(ctx).inner_margin(Margin::symmetric(zoom_pad_x(ctx),TOOL_PANEL_MARGIN))}
/// Percentage readout and 1:1 use exactly the marker thickness font's
/// real medium face and point size. Their ink is aligned optically, not
/// independently enlarged to match symbol heights.
pub fn zoom_readout_font(_ctx:&Context)->FontId{zoom_control_font()}
fn zoom_text_width(ctx:&Context,sample:&str,font:FontId)->f32{
 ctx.fonts(|f|f.layout_no_wrap(sample.to_owned(),font,Color32::WHITE).mesh_bounds.width())
}
/// The percentage field has one measured maximum slot for every value and
/// edit state. The width is computed once per font/physical DPI: proportional
/// digits may have different ink extents, so do not assume 1000 is widest.
pub fn zoom_field_width(ctx:&Context)->f32{
 let font=zoom_readout_font(ctx);let key=Id::new(("zoom-max-ink-width",ctx.pixels_per_point().to_bits(),font.size.to_bits()));
 let cached:Option<f32>=ctx.data(|d|d.get_temp(key));
 let text_width=if let Some(w)=cached{w}else{
  let max=ctx.fonts(|f|{
   let width=|text:String|f.layout_no_wrap(text,font.clone(),Color32::WHITE).mesh_bounds.width();
   let widest=(10..=1000).map(|n|width(n.to_string())).fold(0.,f32::max);
   let suffix=width("%".to_owned());let natural_gap=(width("1000%".to_owned())-width("1000".to_owned())-suffix).max(1.0);
   widest+suffix+natural_gap
  });ctx.data_mut(|d|d.insert_temp(key,max));max
 };
 text_width+2.*zoom_inset(ctx)
}
pub fn zoom_field_width_for(ctx:&Context,_value:&str,_editing:bool)->f32{zoom_field_width(ctx)}
fn zoom_reset_width(ctx:&Context)->f32{zoom_text_width(ctx,"1:1",zoom_readout_font(ctx))+2.*zoom_inset(ctx)}
fn zoom_strip_width_for(ctx:&Context,value:&str,editing:bool)->f32{
 3.*ZOOM_BUTTON_W+zoom_reset_width(ctx)+zoom_field_width_for(ctx,value,editing)+4.*zoom_item_spacing(ctx)+2.*zoom_pad_x(ctx)
}
fn zoom_strip_width(ctx:&Context)->f32{zoom_strip_width_for(ctx,"1000%",true)+2.}
/// The fixed measured content width anchors the toolbar before rendering;
/// no wheel or edit-state value can move its controls.
pub fn zoom_strip_position(ctx:&Context,value:&str,editing:bool)->Pos2{
 let s=ctx.screen_rect();let p=ctx.pixels_per_point();let w=zoom_strip_width_for(ctx,value,editing);
 pos2(((s.right()-TOOL_PANEL_SIDE-w)*p).round()/p,((s.bottom()-TOOL_PANEL_BOTTOM-TOOL_PANEL_THICKNESS)*p).round()/p)
}
fn snapped_ink_center(ctx:&Context,center:Pos2,w:f32,_h:f32)->Pos2{
 let p=ctx.pixels_per_point();
 // Preserve the shared marker silhouette's precise optical midline; only
 // horizontal ink anchoring is snapped to the physical screen pixel.
 pos2(((center.x-w/2.)*p).round()/p+w/2.,center.y+MARKER_OPTICAL_Y)
}
/// Genuine fixed-width editable field. While idle, paint number and suffix
/// from their real visible ink bounds, anchoring each outside edge.
pub fn zoom_text_edit(ui:&mut Ui,value:&mut String,editing:bool)->Response{
 let id=ui.make_persistent_id("zoom-readout");
 let focused=ui.memory(|m|m.has_focus(id));
 let ink=palette(ui.ctx()).ink;
 let font=zoom_readout_font(ui.ctx());
 let width=zoom_field_width_for(ui.ctx(),value,editing);
 let response=ui.add_sized([width,ZOOM_FIELD_H],TextEdit::singleline(value)
  .id(id).horizontal_align(Align::Center).vertical_align(Align::Center).font(font.clone())
  .text_color(if focused{ink}else{Color32::TRANSPARENT}).desired_width(width).clip_text(true).margin(Margin::ZERO).frame(false));
 if !focused{
  let p=ui.painter();
  let left=response.rect.left()+zoom_inset(ui.ctx());let right=response.rect.right()-zoom_inset(ui.ctx());
  let digits=p.layout_no_wrap(value.strip_suffix('%').unwrap_or(value.as_str()).to_owned(),font.clone(),ink);
  let suffix=value.ends_with('%').then(||p.layout_no_wrap("%".into(),font,ink));
  let combined=suffix.as_ref().map_or(digits.mesh_bounds,|g|digits.mesh_bounds.union(g.mesh_bounds));
  let baseline=response.rect.center().y+MARKER_OPTICAL_Y-combined.center().y;
  p.galley(pos2(left-digits.mesh_bounds.left(),baseline),digits,ink);
  if let Some(suffix)=suffix{p.galley(pos2(right-suffix.mesh_bounds.right(),baseline),suffix,ink);}
 }
 if response.has_focus()!=focused{ui.ctx().request_repaint();}
 response
}
pub fn zoom_icon_button(ui:&mut Ui,name:&str,tip:&str,active:bool)->Response{
 let t=palette(ui.ctx());let width=if name=="ZoomReset"{zoom_reset_width(ui.ctx())}else{ZOOM_BUTTON_W};
 let(r,resp)=ui.allocate_exact_size(vec2(width,TOOL_CONTENT_SIZE),Sense::click());
 if active||resp.hovered(){ui.painter().rect_filled(r.shrink(1.),12.,t.active);}
 let ink=if active{t.blue}else{t.icon};
 if name=="ZoomReset"{
  let g=ui.painter().layout_no_wrap("1:1".into(),zoom_readout_font(ui.ctx()),ink);
  let center=snapped_ink_center(ui.ctx(),r.center(),g.mesh_bounds.width(),g.mesh_bounds.height());
  ui.painter().galley(center-g.mesh_bounds.center().to_vec2(),g,ink);
 }else{
  let target=zoom_target_height(ui.ctx());
  let center=snapped_ink_center(ui.ctx(),r.center(),target,target);
  let (extent,offset)=match name{"ZoomIn"|"ZoomOut"=>(19.,vec2(0.5,0.5)),_=>(18.,Vec2::ZERO)};
  let scale=(target-1.6)/extent;
  draw_icon(ui.painter(),name,center-offset*scale,24.*scale,ink);
 }
 resp.on_hover_text(tip)
}
/// Only the pencil strip receives wider horizontal padding; other strips
/// retain their original square margin and shared height.
pub fn pencil_card(ctx:&Context,layout:BottomLayout)->ToolbarFrame{
 toolbar_card(ctx).inner_margin(Margin{left:BOTTOM_PENCIL_PAD_X-layout.marker_body_inset(),right:BOTTOM_PENCIL_PAD_X,top:TOOL_PANEL_MARGIN,bottom:TOOL_PANEL_MARGIN})
}
/// Preserve full-size typography and the centered strips. For narrow
/// windows only marker spacing and slider length compress; reserve measured
/// space for the longest thickness label and icon-only stroke dropdown.
#[derive(Clone,Copy,Debug)]
pub struct BottomLayout{pub marker:f32,pub marker_spacing:f32,pub label:f32,pub slider:f32,pub combo:f32,pub center:f32}
impl BottomLayout{
 /// The drawn body includes the outline; the wider clickable hit well
 /// must not be mistaken for visible pencil geometry.
 pub fn marker_body_inset(self)->f32{(self.marker/2.-MARKER_BODY_HALF_W).max(0.)}
}
fn divider_padding(inset:f32,spacing:f32,gap:f32)->f32{(gap-inset-spacing).max(0.)}
fn divider_width(before:f32,after:f32,spacing:f32,before_gap:f32,after_gap:f32)->f32{
 divider_padding(before,spacing,before_gap)+BOTTOM_DIVIDER_STROKE+divider_padding(after,spacing,after_gap)
}
/// Match real visible edges on the relevant side of each divider.
fn bottom_divider(ui:&mut Ui,before_inset:f32,after_inset:f32,before_gap:f32,after_gap:f32)->Rect{
 let spacing=ui.spacing().item_spacing.x;
 let (r,_)=ui.allocate_exact_size(vec2(divider_width(before_inset,after_inset,spacing,before_gap,after_gap),30.),Sense::hover());
 let x=r.left()+divider_padding(before_inset,spacing,before_gap)+BOTTOM_DIVIDER_STROKE/2.;
 ui.painter().line_segment([pos2(x,r.top()),pos2(x,r.bottom())],Stroke::new(BOTTOM_DIVIDER_STROKE,palette(ui.ctx()).outline));
 r
}
pub fn bottom_marker_divider(ui:&mut Ui,layout:BottomLayout)->Rect{
 bottom_divider(ui,layout.marker_body_inset(),BOTTOM_LABEL_INSET,BOTTOM_DIVIDER_GAP,BOTTOM_LABEL_GAP)
}
pub fn bottom_slider_divider(ui:&mut Ui)->Rect{
 bottom_divider(ui,SLIDER_TRACK_INSET,0.,BOTTOM_CONTROL_GAP,BOTTOM_DIVIDER_GAP)
}
fn bottom_strip_width(layout:BottomLayout)->f32{
 // Six markers, two dividers, label, rail, and combo: eleven widgets
 // with ten fixed inter-widget gaps. Include card stroke/rounding budget.
 6.*layout.marker+layout.label+layout.slider+layout.combo
 +divider_width(layout.marker_body_inset(),BOTTOM_LABEL_INSET,BOTTOM_ITEM_SPACING,BOTTOM_DIVIDER_GAP,BOTTOM_LABEL_GAP)
 +divider_width(SLIDER_TRACK_INSET,0.,BOTTOM_ITEM_SPACING,BOTTOM_CONTROL_GAP,BOTTOM_DIVIDER_GAP)
 +5.*layout.marker_spacing+5.*BOTTOM_ITEM_SPACING+2.*BOTTOM_PENCIL_PAD_X-layout.marker_body_inset()+2.
}
pub fn bottom_layout(ctx:&Context,width:f32)->BottomLayout{bottom_layout_for(ctx,width,120.)}
pub fn bottom_layout_for(ctx:&Context,width:f32,_value:f32)->BottomLayout{
 // Fixed actual maximum among every supported value, computed once for
 // the current physical DPI. Real fonts can have unequal digit ink widths.
 let id=Id::new("bottom-label-max-ink-width");let dpi=ctx.pixels_per_point().to_bits();
 let cached=ctx.data(|d|d.get_temp::<(u32,f32)>(id));
 let max_ink=if let Some((_,width))=cached.filter(|(scale,_)|*scale==dpi){width}else{
  let width=ctx.fonts(|f|(6..=120).map(|n|f.layout_no_wrap(format!("{n} px"),bottom_font(BOTTOM_LABEL_SIZE),Color32::WHITE).mesh_bounds.width()).fold(0.,f32::max));
  ctx.data_mut(|d|d.insert_temp(id,(dpi,width)));width
 };
 let label=max_ink+BOTTOM_LABEL_INSET+BOTTOM_LABEL_GAP-BOTTOM_ITEM_SPACING-SLIDER_TRACK_INSET;
 let combo=BOTTOM_STYLE_W;
 let zoom_reserve=zoom_strip_width(ctx).max(256.);let gap=16.;let right_limit=width-TOOL_PANEL_SIDE-zoom_reserve-gap;
 let available=(right_limit-TOOL_PANEL_SIDE).max(0.);
 let marker=2.*MARKER_BODY_HALF_W+BOTTOM_DIVIDER_GAP-BOTTOM_ITEM_SPACING;
 let marker_spacing=BOTTOM_ITEM_SPACING+BOTTOM_MARKER_GAP-BOTTOM_DIVIDER_GAP;
 let mut layout=BottomLayout{marker,marker_spacing,label,slider:BOTTOM_SLIDER_W,combo,center:width/2.};
 // Maximize the available pencil hit area and rail proportionally only
 // for narrow windows; keep the optical divider gaps fixed.
 if bottom_strip_width(layout)>available{
  let (mut lo,mut hi)=(0.,1.);
  for _ in 0..20{let mid=(lo+hi)/2.;let trial=BottomLayout{marker:19.+(marker-19.)*mid,marker_spacing:BOTTOM_ITEM_SPACING+(marker_spacing-BOTTOM_ITEM_SPACING)*mid,slider:42.+(BOTTOM_SLIDER_W-42.)*mid,..layout};if bottom_strip_width(trial)<=available{lo=mid}else{hi=mid}}
  layout.marker=19.+(marker-19.)*lo;layout.marker_spacing=BOTTOM_ITEM_SPACING+(marker_spacing-BOTTOM_ITEM_SPACING)*lo;layout.slider=42.+(BOTTOM_SLIDER_W-42.)*lo;
 }
 let strip_w=bottom_strip_width(layout);
 layout.center=(width/2.).min(right_limit-strip_w/2.).max(TOOL_PANEL_SIDE+strip_w/2.);
 layout
}
pub fn pencil_strip_position(ctx:&Context,layout:BottomLayout)->Pos2{
 let s=ctx.screen_rect();let width=bottom_strip_width(layout)-2.;
 // Retain the exact current-frame right edge rather than Area's remembered
 // previous-frame width, which would otherwise make the slider jump.
 pos2(layout.center-width/2.,s.bottom()-TOOL_PANEL_BOTTOM-TOOL_PANEL_THICKNESS)
}

pub fn bottom_width_label(ui:&mut Ui,_erase:bool,value:f32,width:f32)->Rect{
 let (r,_)=ui.allocate_exact_size(vec2(width,34.),Sense::hover());
 let p=ui.painter();let ink=palette(ui.ctx()).ink;
 let font=bottom_font(BOTTOM_LABEL_SIZE);
 let reference_number=p.layout_no_wrap("120".to_owned(),font.clone(),ink);
 let number=p.layout_no_wrap(format!("{:.0}",value),font.clone(),ink);
 let suffix=p.layout_no_wrap("px".to_owned(),font,ink);
 // The allocated slot, slider and other neighboring controls never move.
 // Keep the 120px reference's compact 9pt optical edge clearances exact. For shorter
 // values halve the available numeral→px whitespace, retaining at least the
 // natural 120px spacing. Split the freed space evenly between the outsides:
 // changing an internal gap while both outside paint edges are fixed is
 // impossible, so this is the minimal balanced deviation from the 9pt reference.
 let left=r.left()+BOTTOM_LABEL_INSET;
 let right=r.right()-(BOTTOM_LABEL_GAP-BOTTOM_ITEM_SPACING-SLIDER_TRACK_INSET);
 let old_gap=(right-left-number.mesh_bounds.width()-suffix.mesh_bounds.width()).max(0.);
 let minimum_gap=(right-left-reference_number.mesh_bounds.width()-suffix.mesh_bounds.width()).max(1.);
 let divisor=if value.round()<10.{4.}else{2.}; // halve one-digit gap once more
 let inward=(old_gap-(old_gap/divisor).max(minimum_gap)).max(0.)/2.;
 let combined=number.mesh_bounds.union(suffix.mesh_bounds);
 let y=r.center().y+MARKER_OPTICAL_Y-combined.center().y;
 p.galley(pos2(left+inward-number.mesh_bounds.left(),y),number,ink);
 p.galley(pos2(right-inward-suffix.mesh_bounds.right(),y),suffix,ink);r
}
/// Render the three stroke styles as actual neutral line samples, never text.
/// Geometry stays inside the icon well at all supported widths and DPIs.
fn stroke_sample(p:&Painter,center:Pos2,width:f32,style:usize,color:Color32){
 let length=width.min(54.).max(14.);let left=center.x-length/2.;let y=center.y;
 let st=Stroke::new(2.2_f32,color);
 match style{
  1=>{let d=length/7.;for n in 0..4{let x=left+n as f32*2.*d;p.line_segment([pos2(x,y),pos2(x+d,y)],st);}},
  2=>{for n in 0..7{let x=left+n as f32*length/6.;p.circle_filled(pos2(x,y),1.55,color);}},
  _=>{p.line_segment([pos2(left,y),pos2(left+length,y)],st);}
 }
}
/// Popup rows have no arrow well. Center all three styles by their complete
/// visible span, including round caps/dot radii, on the full clickable row.
fn popup_stroke_sample(p:&Painter,row:Rect,width:f32,style:usize,color:Color32){
 let length=width.min(54.).max(14.);let left=row.center().x-length/2.;let y=row.center().y;
 let h=2.2_f32;let radius=h/2.;
 let capsule=|a:f32,b:f32|p.rect_filled(Rect::from_min_max(pos2(a,y-radius),pos2(b,y+radius)),radius,color);
 match style{
  1=>{let d=length/7.;for n in 0..4{let x=left+n as f32*2.*d;capsule(x,x+d);}},
  2=>{let radius=1.55_f32;let usable=length-2.*radius;for n in 0..7{let x=left+radius+n as f32*usable/6.;p.circle_filled(pos2(x,y),radius,color);}},
  _=>{capsule(left,left+length);}
 }
}
/// Bottom stroke style only; other dropdowns retain their text and typography.
/// The labels are accessibility metadata, not painted text or popup rows.
pub fn bottom_style_combo(ui:&mut Ui,selected:&mut usize,labels:&[&str],width:f32)->Response{
 let pal=palette(ui.ctx());let popup=ui.make_persistent_id("line-style");
 let(r,res)=ui.allocate_exact_size(vec2(width,30.),Sense::click());let p=ui.painter();
 let visual=r.translate(vec2(0.,MARKER_OPTICAL_Y));
 p.rect_filled(visual,7.,if res.hovered(){pal.active}else{pal.control});p.rect_stroke(visual,7.,Stroke::new(0.8_f32,pal.outline));
 stroke_sample(p,visual.center()-vec2(7.,0.),width-28.,*selected,pal.icon);
 let ar=pos2(visual.right()-12.,visual.center().y);p.add(Shape::convex_polygon(vec![ar+vec2(-3.,-1.75),ar+vec2(3.,-1.75),ar+vec2(0.,1.75)],pal.icon,Stroke::NONE));
 res.widget_info(||WidgetInfo::labeled(WidgetType::ComboBox,ui.is_enabled(),labels.get(*selected).copied().unwrap_or("Тип линии")));
 if res.clicked(){ui.memory_mut(|m|m.toggle_popup(popup))}
 let direction=if ui.ctx().screen_rect().bottom()-r.bottom()<(labels.len() as f32*34.+18.){egui::AboveOrBelow::Above}else{egui::AboveOrBelow::Below};
 egui::popup_above_or_below_widget(ui,popup,&res,direction,egui::PopupCloseBehavior::CloseOnClickOutside,|ui|{
  ui.set_width(width);
  #[cfg(test)] let mut popup_rows=Vec::new();
  for(n,label)in labels.iter().enumerate(){
   let (r,rs)=ui.allocate_exact_size(vec2(width,30.),Sense::click());
   if *selected==n||rs.hovered(){ui.painter().rect_filled(r,6.,pal.active);}
   popup_stroke_sample(ui.painter(),r,width-28.,n,pal.icon);
   #[cfg(test)] popup_rows.push(r);
   rs.widget_info(||WidgetInfo::selected(WidgetType::SelectableLabel,ui.is_enabled(),*selected==n,*label));
   if rs.clicked(){*selected=n;ui.memory_mut(|m|m.close_popup());}
  }
  #[cfg(test)] ui.ctx().data_mut(|d|d.insert_temp(Id::new("test-bottom-style-popup-rows"),popup_rows));
 });
 res
}
/// In narrow windows the left strip must end above the shared bottom-strip
/// baseline rather than overlap a compressed pencil strip.
pub fn left_layout_for(width:f32,height:f32)->(f32,f32){
 let usable_bottom=if width<1220.{height-TOOL_PANEL_THICKNESS-TOOL_PANEL_BOTTOM-6.}else{height-10.};
 let span=(usable_bottom-64.-12.-2.*TOOL_PANEL_MARGIN).max(TOOL_COUNT*16.);
 let row=(span/TOOL_COUNT).clamp(16.,38.);
 let card=TOOL_COUNT*row+2.*TOOL_PANEL_MARGIN;
 let top=64.+((usable_bottom-64.-card)/2.).max(6.);
 (top,row)
}

pub fn init_style(ctx:&Context){set_theme(ctx,false)}
pub fn set_theme(ctx:&Context,dark:bool){let mut style=(*ctx.style()).clone();let t=Palette::for_dark(dark);style.visuals=if dark{Visuals::dark()}else{Visuals::light()};style.visuals.panel_fill=t.bg;style.visuals.window_fill=t.panel;style.visuals.extreme_bg_color=if dark{t.bg}else{Color32::WHITE};style.visuals.faint_bg_color=t.control;style.visuals.override_text_color=Some(t.ink);style.visuals.selection.bg_fill=t.active;style.visuals.selection.stroke=Stroke::new(1_f32,t.blue);style.visuals.widgets.inactive.bg_fill=if dark{t.control}else{Color32::from_rgb(245,247,250)};style.visuals.widgets.hovered.bg_fill=t.active;style.visuals.widgets.active.bg_fill=t.active;style.visuals.widgets.noninteractive.bg_stroke=Stroke::new(0.7_f32,t.outline);style.visuals.widgets.inactive.rounding=Rounding::same(8.);style.visuals.window_rounding=Rounding::same(18.);style.visuals.window_shadow=egui::epaint::Shadow{offset:vec2(0.,3.),blur:18.,spread:0.,color:Color32::from_black_alpha(if dark{88}else{28})};style.spacing.item_spacing=vec2(5.,4.);style.spacing.button_padding=vec2(8.,5.);ctx.set_style(style);}
/// Adapt only low-luminance ink for the dark canvas. Preserve hue by mixing
/// with light neutral rather than inverting the RGB channels. Alpha unchanged.
pub fn canvas_color(ctx:&Context,c:Color32)->Color32{
 if !ctx.style().visuals.dark_mode{return c}
 let [r,g,b,a]=c.to_srgba_unmultiplied();
 let luminance=0.2126*r as f32+0.7152*g as f32+0.0722*b as f32;
 if luminance>=145.{return c}
 let mix=((165.-luminance)/(255.-luminance)).clamp(0.,1.);
 let lighten=|v:u8|(v as f32+(255.-v as f32)*mix).round().min(255.) as u8;
 Color32::from_rgba_unmultiplied(lighten(r),lighten(g),lighten(b),a)
}
pub fn icon_button(ui:&mut Ui,name:&str,tip:&str,active:bool,size:Vec2)->Response{let t=palette(ui.ctx());let (r,resp)=ui.allocate_exact_size(size,Sense::click());if active||resp.hovered(){ui.painter().rect_filled(r.shrink(1.),12.,t.active);}draw_icon(ui.painter(),name,r.center(),23f32.min(size.y-6.),if active{t.blue}else{t.icon});if matches!(name,"LC"|"Calculator"){resp.widget_info(||WidgetInfo::labeled(WidgetType::Button,ui.is_enabled(),tip));}resp.on_hover_text(tip)}
fn selection_action_button(ui:&mut Ui,name:&str,tip:&str,enabled:bool,size:Vec2)->Response{let t=palette(ui.ctx());let(r,resp)=ui.allocate_exact_size(size,if enabled{Sense::click()}else{Sense::hover()});if enabled&&resp.hovered(){ui.painter().rect_filled(r.shrink(1.),12.,t.active);}draw_icon(ui.painter(),name,r.center(),23f32.min(size.y-6.),if enabled{t.icon}else{t.soft.gamma_multiply(0.6)});resp.on_hover_text(tip)}
pub fn straighten_button(ui:&mut Ui,enabled:bool,size:Vec2)->Response{selection_action_button(ui,"Straighten","Выпрямить линии",enabled,size)}
pub fn draw_icon(p:&Painter,name:&str,center:Pos2,size:f32,col:Color32){
 let s=size/24.;let at=|x:f32,y:f32|pos2(center.x+(x-12.)*s,center.y+(y-12.)*s);let st=Stroke::new(1.6_f32,col);
 let line=|a:(f32,f32),b:(f32,f32)|{p.line_segment([at(a.0,a.1),at(b.0,b.1)],st);};
 let path=|pts:&[(f32,f32)],close:bool|{let mut v:Vec<_>=pts.iter().map(|q|at(q.0,q.1)).collect();if close{v.push(v[0]);}p.add(Shape::line(v,st));};
 let rect=|x:f32,y:f32,w:f32,h:f32|{p.rect_stroke(Rect::from_min_max(at(x,y),at(x+w,y+h)),1.5,st);};
 let circle=|r:f32|{p.circle_stroke(center,r*s,st);};
 match name{
  "File"=>{path(&[(19.,21.),(5.,21.),(3.9,20.7),(3.3,20.1),(3.,19.),(3.,5.),(3.3,3.9),(3.9,3.3),(5.,3.),(17.,3.),(21.,7.),(21.,19.),(20.7,20.1),(20.1,20.7),(19.,21.)],false);path(&[(7.,3.),(7.,9.),(16.,9.),(16.,3.)],false);path(&[(7.,21.),(7.,15.),(7.3,14.3),(8.,14.),(16.,14.),(16.7,14.3),(17.,15.),(17.,21.)],false);},
  "Select"=>path(&[(5.,3.),(21.,11.),(13.,13.),(10.,21.),(5.,3.)],false),
  "Pen"=>{path(&[(3.,21.),(5.,14.),(17.,2.),(22.,7.),(10.,19.),(3.,21.)],false);line((14.,5.),(19.,10.));},
  "Hand"=>path(&[(10.,21.5),(7.8,19.9),(5.8,17.1),(3.2,13.8),(3.,12.7),(3.6,11.8),(4.8,11.6),(6.1,12.3),(7.4,13.6),(7.4,5.8),(7.8,4.8),(8.9,4.4),(10.,4.8),(10.4,5.8),(10.4,8.8),(11.,3.8),(11.5,2.8),(12.5,2.5),(13.5,2.9),(13.9,4.),(13.9,8.5),(14.9,5.4),(15.4,4.6),(16.4,4.5),(17.3,5.1),(17.6,6.2),(17.6,10.),(18.7,7.7),(19.5,7.2),(20.5,7.5),(21.,8.6),(21.,15.5),(20.5,18.1),(19.,20.2),(16.6,21.5)],true),
  "Sun"=>{circle(5.);for n in 0..8{let a=std::f32::consts::TAU*n as f32/8.;line((12.+a.cos()*8.,12.+a.sin()*8.),(12.+a.cos()*10.5,12.+a.sin()*10.5));}},
  "Moon"=>path(&[(18.6,18.8),(16.4,20.3),(13.2,21.),(10.,20.5),(7.1,18.8),(5.,16.2),(4.,13.),(4.2,9.6),(5.7,6.7),(8.1,4.4),(10.9,3.1),(10.,6.1),(10.3,9.2),(11.7,12.1),(14.,14.5),(17.,15.9),(20.4,16.1),(18.6,18.8)],false),
  "Erase"=>{path(&[(3.5,15.2),(13.,4.2),(14.2,3.5),(15.4,4.2),(21.,10.),(21.5,11.1),(20.8,12.2),(12.,22.),(8.,22.),(3.5,17.),(3.,16.1),(3.5,15.2)],false);},
  "Fill"=>{path(&[(5.,11.),(12.5,3.5),(20.,11.),(12.5,18.5),(11.,19.1),(9.5,18.5),(5.,14.),(4.4,12.5),(5.,11.)],false);path(&[(9.,2.),(15.,8.)],false);path(&[(20.,15.),(22.,18.1),(22.,19.4),(21.3,20.5),(20.,21.),(18.7,20.5),(18.,19.4),(18.,18.1),(20.,15.)],false);},
  "Text"=>{line((4.,4.),(20.,4.));line((4.,4.),(4.,7.));line((20.,4.),(20.,7.));line((12.,4.),(12.,21.));line((7.,21.),(17.,21.));},
  "Image"=>{rect(3.,3.,18.,18.);path(&[(4.,18.),(10.,11.),(14.,15.),(18.,10.),(21.,14.)],false);p.circle_stroke(at(9.,7.),2.*s,st);},
  "Rectangle"=>rect(2.,5.,20.,14.),"Square"=>rect(3.,3.,18.,18.),"Ellipse"=>{p.add(Shape::ellipse_stroke(center,vec2(10.*s,7.*s),st));},
  "Circle"=>circle(9.),"Triangle"=>path(&[(12.,3.),(22.,21.),(2.,21.)],true),"Diamond"=>path(&[(12.,2.),(22.,12.),(12.,22.),(2.,12.)],true),
  "Sectors"=>{circle(9.);for n in 0..8{let a=std::f32::consts::TAU*n as f32/8.;p.line_segment([center,center+vec2(a.cos(),a.sin())*9.*s],st);}},
  "Line"=>line((4.,20.),(20.,4.)),"LineHorizontal"=>line((3.,12.),(21.,12.)),"LineVertical"=>line((12.,3.),(12.,21.)),"Arrow"=>{line((3.,12.),(21.,12.));path(&[(14.,5.),(21.,12.),(14.,19.)],false)},
  "Lock"=>{rect(6.,11.,12.,11.);path(&[(8.,11.),(8.,6.),(10.,3.),(14.,3.),(16.,6.),(16.,11.)],false);line((12.,15.),(12.,18.));},
  "Undo"|"Redo"=>{let m=|x:f32|if name=="Redo"{24.-x}else{x};path(&[(m(9.),4.),(m(3.),10.),(m(9.),16.)],false);path(&[(m(3.),10.),(m(14.),10.),(m(19.),12.),(m(20.),16.),(m(17.),20.),(m(12.),21.)],false)},
  "Straighten"=>{path(&[(3.,8.),(7.,4.),(12.,8.),(17.,4.),(21.,8.)],false);line((3.,17.),(21.,17.));p.circle_filled(at(3.,17.),1.5*s,col);p.circle_filled(at(21.,17.),1.5*s,col);},
  "LC"=>{
   // Real medium/bold font face, uniformly sized to the compact
   // icon well and centered by the actual visible glyph bounds.
   let nominal=size*0.85;
   let initial=p.layout_no_wrap("LC".to_owned(),bottom_font(nominal),col);
   let bounds=initial.mesh_bounds.size();
   let scale=(size*0.92/bounds.x.max(1.)).min(size*0.80/bounds.y.max(1.)).min(1.);
   let glyph=p.layout_no_wrap("LC".to_owned(),bottom_font(nominal*scale),col);
   p.galley(center-glyph.mesh_bounds.center().to_vec2(),glyph,col);
  },
  "Calculator"=>{
   // Same thin neutral stroke as File/Grid, rounded housing, separate
   // recessed display and six clear keypad dots.
   p.rect_stroke(Rect::from_min_max(at(5.,2.),at(19.,22.)),2.*s,st);
   p.rect_stroke(Rect::from_min_max(at(8.,5.),at(16.,9.)),0.8*s,st);
   for y in [13.,17.]{for x in [8.5,12.,15.5]{p.circle_filled(at(x,y),0.9*s,col);}}
  },
  "Grid"=>{rect(3.,3.,18.,18.);for x in [9.,15.]{line((x,3.),(x,21.));line((3.,x),(21.,x));}},
  "Info"=>{circle(9.);p.circle_filled(at(12.,7.),1.*s,col);line((12.,10.),(12.,17.));},
  "ZoomOut"|"ZoomIn"=>{p.circle_stroke(at(10.,10.),7.*s,st);line((15.,15.),(22.,22.));line((6.,10.),(14.,10.));if name=="ZoomIn"{line((10.,6.),(10.,14.));}},
  "ZoomReset"=>{path(&[(3.,7.),(7.,3.),(7.,21.)],false);line((3.,21.),(10.,21.));p.circle_filled(at(12.,9.),1.*s,col);p.circle_filled(at(12.,15.),1.*s,col);path(&[(15.,7.),(19.,3.),(19.,21.)],false);line((15.,21.),(22.,21.));},
  "Full"=>{for (a,b,c) in [((3.,9.),(3.,3.),(9.,3.)),((15.,3.),(21.,3.),(21.,9.)),((21.,15.),(21.,21.),(15.,21.)),((9.,21.),(3.,21.),(3.,15.))]{path(&[a,b,c],false)}},
  "Trash"=>{line((4.,6.),(20.,6.));path(&[(8.,6.),(8.,3.),(16.,3.),(16.,6.)],false);path(&[(6.,6.),(7.,22.),(17.,22.),(18.,6.)],false);line((10.,9.),(10.,19.));line((14.,9.),(14.,19.));},_=>{}
 }
}
fn checker(p:&Painter,r:Rect,cell:f32){p.rect_filled(r,0.,Color32::WHITE);let n=(r.width()/cell).ceil() as i32;let m=(r.height()/cell).ceil() as i32;for x in 0..n{for y in 0..m{if (x+y)%2==0{let a=r.min+vec2(x as f32*cell,y as f32*cell);p.rect_filled(Rect::from_min_size(a,vec2(cell,cell)).intersect(r),0.,Color32::from_rgb(176,186,197));}}}}
fn marker_silhouette(x:f32,y:f32)->[Pos2;9]{[pos2(x,y+1.),pos2(x+5.5,y+10.),pos2(x+5.5,y+36.4),pos2(x+4.8,y+37.6),pos2(x+3.9,y+38.),pos2(x-3.9,y+38.),pos2(x-4.8,y+37.6),pos2(x-5.5,y+36.4),pos2(x-5.5,y+10.)]}
/// Minkowski offset of the convex marker silhouette. Sample each rounded
/// exterior join and connect parallel straight sides at constant distance.
fn rounded_marker_offset(points:&[Pos2],distance:f32)->Vec<Pos2>{
 let n=points.len();let mut out=Vec::with_capacity(n*9);
 for i in 0..n{
  let p=points[i];let before=(p-points[(i+n-1)%n]).normalized();let after=(points[(i+1)%n]-p).normalized();
  let a=vec2(before.y,-before.x);let b=vec2(after.y,-after.x);
  let angle=a.y.atan2(a.x);let turn=(b.y.atan2(b.x)-angle).rem_euclid(std::f32::consts::TAU).min(std::f32::consts::PI);
  let steps=(turn/0.18).ceil().max(1.) as usize;
  for step in 0..=steps{let t=angle+turn*step as f32/steps as f32;out.push(p+vec2(t.cos(),t.sin())*distance);}
 }
 out
}
pub fn marker(ui:&mut Ui,col:Color32,custom:bool,active:bool,width:f32)->Response{let t=palette(ui.ctx());let(r,resp)=ui.allocate_exact_size(vec2(width,48.),Sense::click());let p=ui.painter();let x=r.center().x;let y=r.top()+5.;let body=Rect::from_min_max(pos2(x-5.5,y+10.),pos2(x+5.5,y+38.));let edge=col.gamma_multiply(0.66);if custom{checker(p,body,4.)}else{p.rect_filled(body,1.6,col);p.rect_filled(Rect::from_min_max(pos2(x+2.5,y+10.),pos2(x+5.5,y+38.)),1.,edge);}
 p.rect_stroke(body,1.6,Stroke::new(0.55_f32,t.drawing_ink));p.add(Shape::convex_polygon(vec![pos2(x-5.5,y+10.),pos2(x,y+1.),pos2(x+5.5,y+10.)],t.drawing_ink,Stroke::NONE));
 // Keep the color visible: hover/selection trace the pencil itself,
 // rather than filling its larger clickable rectangular well.
 if active||resp.hovered(){
  let outline=if active{Stroke::new(1.4,t.blue)}else{Stroke::new(0.85,t.blue.gamma_multiply(0.72))};
  // 1.75pt of visible clearance, plus the original body edge and
  // half the new stroke. The silhouette itself remains untouched.
  let distance=1.75+0.55/2.+outline.width/2.;
  p.add(Shape::closed_line(rounded_marker_offset(&marker_silhouette(x,y),distance),outline));
 }if custom{resp.on_hover_text("Свой цвет")}else{resp}}
pub fn dot(ui:&mut Ui,col:Color32,custom:bool,active:bool)->Response{let t=palette(ui.ctx());let(r,resp)=ui.allocate_exact_size(vec2(32.,32.),Sense::click());let p=ui.painter();let ctr=r.center();if active{p.circle_stroke(ctr,13.5,Stroke::new(1.4_f32,t.blue));}if custom{p.circle_filled(ctr,11.,Color32::WHITE);let cell=4.4;for row in 0..5{for colu in 0..5{let a=ctr+vec2((colu as f32-2.5)*cell,(row as f32-2.5)*cell);let r=Rect::from_min_size(a,vec2(cell,cell));if r.center().distance(ctr)<9.5&&(row+colu)%2==0{p.rect_filled(r,0.,Color32::from_rgb(176,186,197));}}}p.circle_stroke(ctr,11.,Stroke::new(0.8_f32,t.outline));}else{p.circle_filled(ctr,11.,col);p.circle_stroke(ctr,11.,Stroke::new(0.7_f32,t.outline));}resp.on_hover_text(if custom{"Выбрать цвет"}else{"Цвет текста"})}
pub fn draw_cursor(p:&Painter,start:Pos2,color:Color32,erase:bool,radius:f32){let t=palette(p.ctx());let at=|x:f32,y:f32|start+vec2((x+y)*0.707107,(-x+y)*0.707107);let draw=|pts:&[(f32,f32)],fill|{p.add(Shape::convex_polygon(pts.iter().map(|q|at(q.0,q.1)).collect(),fill,Stroke::new(0.9_f32,t.drawing_ink)));};if erase{p.circle_stroke(start,radius.max(2.),Stroke::new(1_f32,t.drawing_ink));draw(&[(-1.,-6.),(11.,-6.),(11.,6.),(-1.,6.)],Color32::from_rgb(244,139,157));draw(&[(11.,-6.),(25.,-6.),(25.,6.),(11.,6.)],Color32::from_rgb(75,138,234));}else{draw(&[(0.,0.),(9.,-5.),(9.,5.)],Color32::from_rgb(233,198,139));draw(&[(0.,0.),(3.,-1.5),(3.,1.5)],t.drawing_ink);draw(&[(9.,-5.),(30.,-5.),(30.,5.),(9.,5.)],canvas_color(p.ctx(),color));draw(&[(30.,-5.),(33.,-5.),(33.,5.),(30.,5.)],Color32::LIGHT_GRAY);draw(&[(33.,-5.),(38.,-5.),(38.,5.),(33.,5.)],Color32::from_rgb(241,138,156));}}
pub const FILE_MENU_W:f32=232.;
pub const FILE_MENU_ROW:f32=30.;
pub fn menu_row(ui:&mut Ui,title:&str,shortcut:&str)->bool{let t=palette(ui.ctx());let(r,rs)=ui.allocate_exact_size(vec2(FILE_MENU_W,FILE_MENU_ROW),Sense::click());let p=ui.painter();if rs.hovered(){p.rect_filled(r,8.,t.active);}p.text(pos2(r.left()+12.,r.center().y),Align2::LEFT_CENTER,title,FontId::proportional(14.),t.ink);if !shortcut.is_empty(){p.text(pos2(r.right()-12.,r.center().y),Align2::RIGHT_CENTER,shortcut,FontId::proportional(13.),t.soft);}rs.clicked()}
pub fn file_menu_heading(ui:&mut Ui,title:&str){let(r,_)=ui.allocate_exact_size(vec2(FILE_MENU_W,21.),Sense::hover());ui.painter().text(pos2(r.left()+12.,r.center().y),Align2::LEFT_CENTER,title,FontId::proportional(12.),palette(ui.ctx()).soft);}

pub fn slider(ui:&mut Ui,value:&mut f32,max:f32,width:f32){let t=palette(ui.ctx());let(r,rs)=ui.allocate_exact_size(vec2(width,34.),Sense::click_and_drag());let left=r.left()+SLIDER_THUMB_RADIUS;let right=r.right()-SLIDER_THUMB_RADIUS;let y=r.center().y+MARKER_OPTICAL_Y;if (rs.dragged()||rs.clicked()||rs.drag_started())&&rs.interact_pointer_pos().is_some(){let x=rs.interact_pointer_pos().unwrap().x;*value=(6.+(max-6.)*((x-left)/(right-left)).clamp(0.,1.)).round();}let x=left+(right-left)*((*value-6.)/(max-6.)).clamp(0.,1.);let p=ui.painter();let half=SLIDER_TRACK_STROKE/2.;let rail=|end:f32|Rect::from_min_max(pos2(left-half,y-half),pos2(end+half,y+half));p.rect_filled(rail(right),half,t.outline);p.rect_filled(rail(x),half,Color32::from_rgb(98,102,247));p.circle_filled(pos2(x,y),SLIDER_THUMB_RADIUS,Color32::from_rgb(98,102,247));if rs.hovered(){ui.ctx().set_cursor_icon(CursorIcon::PointingHand)}}
pub fn left_layout(height:f32)->(f32,f32){let available=(height-64.-22.).max(170.);let row=((available-20.)/19.).clamp(16.,38.);let card=19.*row+20.;let top=64.+((height-64.-card)/2.).max(6.);(top,row)}

/// The exact toolbar bucket outline and a filled swatch centered on the click hotspot.
/// The same blue selection box and handles for every movable/resizable
/// selected object, including text newly committed from its near halo.
pub fn selection_box(p:&Painter,r:Rect){p.rect_stroke(r,0.,Stroke::new(1.2_f32,BLUE));for pos in [r.left_top(),r.right_top(),r.right_bottom(),r.left_bottom()]{let handle=Rect::from_center_size(pos,vec2(7.,7.));p.rect_filled(handle,1.,palette(p.ctx()).panel);p.rect_stroke(handle,1.,Stroke::new(1.2_f32,BLUE));}}
pub fn draw_fill_cursor(p:&Painter,at:Pos2,col:Color32){let t=palette(p.ctx());p.circle_filled(at,8.5,col);p.circle_stroke(at,8.5,Stroke::new(1.15_f32,t.drawing_ink));draw_icon(p,"Fill",at+vec2(17.,-17.),24.,if p.ctx().style().visuals.dark_mode{t.icon}else{Color32::from_rgb(73,73,73)});}

#[cfg(test)]mod r9_layout_tests{
 use super::*;
 #[test]fn toolbar_palette_is_scoped_to_day_only(){
  let ctx=Context::default();set_theme(&ctx,false);
  assert_eq!(toolbar_fill(&ctx),Color32::from_rgb(252,252,252));
  assert_eq!(palette(&ctx).icon,Color32::from_rgb(89,89,89));
  assert_eq!(palette(&ctx).ink,Color32::from_rgb(89,89,89));
  assert_eq!(palette(&ctx).drawing_ink,Color32::from_rgb(32,42,60));
  assert_eq!(ctx.style().visuals.override_text_color,Some(Color32::from_rgb(89,89,89)));
  assert_eq!(palette(&ctx).soft,Color32::from_rgb(105,116,136));
  assert_eq!(palette(&ctx).blue,Color32::from_rgb(18,101,237));
  assert_eq!(palette(&ctx).active,Color32::from_rgb(226,235,255));
  assert_eq!(palette(&ctx).panel,Color32::WHITE);
  assert_eq!(palette(&ctx).bg,BG);
  set_theme(&ctx,true);
  assert_eq!(toolbar_fill(&ctx),palette(&ctx).panel);
  assert_eq!(palette(&ctx).icon,Color32::from_rgb(197,207,220));
  assert_eq!(palette(&ctx).ink,Color32::from_rgb(232,237,244));
  assert_eq!(palette(&ctx).drawing_ink,palette(&ctx).ink);
 }
 // Inspect actual paint commands, not just palette constants: all
 // ordinary tool outlines are exact opaque #595959 at light-theme input,
 // while active strokes/background and the existing dark palette are intact.
 #[test]fn actual_toolbar_gradients_are_rounded_and_theme_scoped(){
  for dark in [false,true]{for ppp in [1.,1.25,2.]{
   let ctx=Context::default();set_theme(&ctx,dark);ctx.set_pixels_per_point(ppp);ctx.style_mut(|s|s.animation_time=0.);
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(900.,420.));let mut card=Rect::NOTHING;let mut header=Rect::NOTHING;
   let mut run=||ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|ctx|{
    CentralPanel::default().show(ctx,|ui|{
     header=Rect::from_min_size(pos2(100.,20.),vec2(480.,64.));ui.painter().add(toolbar_gradient_shape(ctx,header,Rounding::ZERO,true));
     card=Area::new(Id::new("real-gradient-card")).fixed_pos(pos2(100.,120.)).show(ctx,|ui|{
      toolbar_card(ctx).show(ui,|ui|{ui.allocate_exact_size(vec2(240.,48.),Sense::hover());}).response.rect
     }).inner;
    });
   });
   let _=run();let out=run();drop(run);
   assert!((card.height()-TOOL_PANEL_THICKNESS).abs()<0.1,"gradient must not change panel layout");
   let mut rounded=None;let mut rectangular=None;let mut border=false;
   for clipped in &out.shapes{
    match &clipped.shape{
     Shape::Mesh(mesh) if mesh.vertices.len()==4&&mesh.vertices.iter().all(|v|header.contains(v.pos))=>rectangular=Some(mesh),
     Shape::Vec(shapes)=>for shape in shapes{match shape{
      Shape::Mesh(mesh) if mesh.vertices.len()>20&&mesh.vertices.iter().all(|v|card.expand(1.).contains(v.pos))=>rounded=Some(mesh),
      Shape::Rect(r) if r.rect==card&&r.fill==Color32::TRANSPARENT&&r.stroke==Stroke::new(0.8,palette(&ctx).outline)=>border=true,
      _=>{}
     }},
     _=>{}
    }
   }
   let mesh=rounded.expect("actual rounded card gradient mesh in UI output");assert!(border,"existing thin border painted separately above gradient");
   assert!(mesh.vertices.iter().any(|v|v.color==Color32::TRANSPARENT),"actual antialias fringe");
   let opaque:Vec<_>=mesh.vertices.iter().filter(|v|v.color.a()==255).collect();
   assert!(opaque.len()>12&&mesh.indices.len()>60);
   for v in &opaque{
    assert_eq!(v.color,toolbar_gradient_at(&ctx,(v.pos.y-card.top())/card.height(),false));
    assert!(v.pos.distance(card.left_top())>5.&&v.pos.distance(card.right_top())>5.&&v.pos.distance(card.left_bottom())>5.&&v.pos.distance(card.right_bottom())>5.,"opaque square corner instead of round clipping");
   }
   let top=toolbar_gradient_at(&ctx,0.,false);let bottom=toolbar_gradient_at(&ctx,1.,false);
   assert_ne!(top,bottom);assert!(opaque.iter().any(|v|v.pos.y<card.top()+1.));assert!(opaque.iter().any(|v|v.pos.y>card.bottom()-1.));
   let header_mesh=rectangular.expect("actual header gradient mesh");
   assert_eq!(header_mesh.vertices[0].color,toolbar_gradient_at(&ctx,0.,true));assert_eq!(header_mesh.vertices[2].color,toolbar_gradient_at(&ctx,1.,true));
   assert!(top.r().abs_diff(bottom.r())>=toolbar_gradient_at(&ctx,0.,true).r().abs_diff(toolbar_gradient_at(&ctx,1.,true).r()),"header gradient is shallower");
   assert_eq!(card_for(&ctx).fill,palette(&ctx).panel,"ordinary dialog/menu cards unaffected");
  }}
 }
 #[test]fn neutral_tool_paint_and_selected_indicators_are_exact(){
  let names=["File","Undo","Redo","Grid","Info","Moon","Sun","Select","Pen","Hand","Erase","Fill","Text","Image","Rectangle","Square","Ellipse","Circle","Triangle","Diamond","Sectors","Line","LineHorizontal","LineVertical","Arrow","Lock","ZoomOut","ZoomIn","Full","LC","Calculator"];
  for dark in [false,true]{for selected in [false,true]{
   let ctx=Context::default();set_theme(&ctx,dark);let mut defs=FontDefinitions::default();add_bottom_fonts(&mut defs);ctx.set_fonts(defs);
   let t=palette(&ctx);let screen=Rect::from_min_size(Pos2::ZERO,vec2(1600.,180.));
   let mut buttons=Vec::new();
   let out=ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|ctx|{
    CentralPanel::default().show(ctx,|u|{u.horizontal(|u|{
     for n in names{buttons.push((n,icon_button(u,n,"",selected,vec2(44.,44.)).rect));}
    });});
   });
   let expected=if selected{t.blue}else if dark{Color32::from_rgb(197,207,220)}else{Color32::from_rgb(89,89,89)};
   // Inspect actual tessellated vertices sent to the GPU. Antialias
   // edge vertices may be translucent, so sample the opaque interiors.
   let mesh=ctx.tessellate(out.shapes,out.pixels_per_point);
   for (name,rect) in buttons{
    let mut colors=Vec::new();
    for clipped in &mesh{
     if let egui::epaint::Primitive::Mesh(m)=&clipped.primitive{
      colors.extend(m.vertices.iter().filter(|v|rect.contains(v.pos)&&v.color.a()==255).map(|v|v.color));
     }
    }
    assert!(colors.contains(&expected),"{name} painted {colors:?}, expected {expected:?}, dark {dark}, selected {selected}");
    assert!(colors.iter().all(|c|*c==expected||*c==t.active||*c==t.bg||*c==t.panel||*c==t.outline),"{name} unexpected opaque icon colors {colors:?}");
    assert_eq!(colors.contains(&t.active),selected,"{name} selection background");
   }
  }}
 }
 #[test]fn calculator_icons_have_real_geometry_tooltips_and_clicks(){
  for dark in [false,true]{for dpi in [1.,1.25,2.]{for index in 0..2{
   let ctx=Context::default();set_theme(&ctx,dark);ctx.set_pixels_per_point(dpi);
   ctx.style_mut(|style|{style.animation_time=0.;style.interaction.tooltip_delay=0.;style.interaction.show_tooltips_only_when_still=false;});
   let mut defs=FontDefinitions::default();add_bottom_fonts(&mut defs);defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));defs.families.entry(FontFamily::Proportional).or_default().push("embedded-cyrillic".into());ctx.set_fonts(defs);
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(640.,260.));let mut rects=[Rect::NOTHING;2];let mut clicked=[false;2];
   let tips=["Калькулятор LC","Калькулятор Windows"];let mut time=1.;
   let mut frame=|events:Vec<Event>,rects:&mut [Rect;2],clicked:&mut [bool;2]|{
    time+=0.2;ctx.run(RawInput{screen_rect:Some(screen),time:Some(time),events,..Default::default()},|ctx|{
     CentralPanel::default().show(ctx,|u|{u.horizontal(|u|{for(n,name)in ["LC","Calculator"].iter().enumerate(){let r=icon_button(u,name,tips[n],false,vec2(44.,44.));rects[n]=r.rect;clicked[n]=r.clicked();}});});
    })
   };
   let _=frame(vec![],&mut rects,&mut clicked);let out=frame(vec![],&mut rects,&mut clicked);
   let neutral=palette(&ctx).icon;
   let lc=out.shapes.iter().find_map(|s|match &s.shape{Shape::Text(t) if t.galley.text()=="LC"=>{
     assert!(t.galley.job.sections.iter().all(|s|matches!(&s.format.font_id.family,FontFamily::Name(name) if name.as_ref()==BOTTOM_FAMILY)));
     Some(t.galley.mesh_bounds.translate(t.pos.to_vec2()))
    },_=>None}).expect("actual LC monogram glyph");
   assert!(rects[0].contains_rect(lc));assert!((lc.center()-rects[0].center()).length()<0.1);assert!(lc.width()>=14.&&lc.width()<=23.&&lc.height()>=10.);
   let outlines:Vec<_>=out.shapes.iter().filter_map(|s|match &s.shape{Shape::Rect(r) if r.stroke.color==neutral&&r.stroke.width>1.5&&rects[1].contains_rect(r.rect)=>Some(r.rect),_=>None}).collect();
   assert_eq!(outlines.len(),2,"calculator housing and display");
   assert!(outlines.iter().any(|r|r.height()>18.&&r.height()<21.));
   assert_eq!(out.shapes.iter().filter(|s|matches!(&s.shape,Shape::Circle(c) if c.fill==neutral&&rects[1].contains(c.center)&&(c.radius-0.9*23./24.).abs()<0.01)).count(),6);
   // Separate fresh interaction contexts for each icon: egui has one
   // tooltip per layer and intentionally suppresses tooltips after clicks.
    let pos=rects[index].center();
    let _=frame(vec![Event::PointerMoved(pos)],&mut rects,&mut clicked);
    let _=frame(vec![],&mut rects,&mut clicked);
    let hover=frame(vec![],&mut rects,&mut clicked);
    assert!(hover.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text().replace('\n'," ")==tips[index])),"missing actual tooltip {}: {:?}",tips[index],hover.shapes.iter().filter_map(|s|match &s.shape{Shape::Text(t)=>Some(t.galley.text()),_=>None}).collect::<Vec<_>>());
    let click=|pressed|Event::PointerButton{pos,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
    let _=frame(vec![click(true)],&mut rects,&mut clicked);let _=frame(vec![click(false)],&mut rects,&mut clicked);
    assert!(clicked[index]&&!clicked[1-index]);
  }}}
 }
 #[test]fn ordinary_ui_labels_change_but_marker_and_canvas_ink_do_not(){
  let ctx=Context::default();set_theme(&ctx,false);
  let board_color=Color32::from_rgb(19,31,47);
  let marker_color=Color32::from_rgb(239,44,92);
  let out=ctx.run(RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(600.,240.))),..Default::default()},|ctx|{
   CentralPanel::default().show(ctx,|u|{
    u.label("Толщина: 6 px");
    menu_row(u,"Открыть проект","Ctrl+O");
    marker(u,marker_color,false,false,40.);
   });
  });
  for label in ["Толщина: 6 px","Открыть проект"]{
   assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()==label&&t.galley.job.sections.iter().all(|section|t.override_text_color.unwrap_or(if section.format.color==Color32::PLACEHOLDER{t.fallback_color}else{section.format.color})==ICON_INK))),"ordinary label {label} must use #595959");
  }
  assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Rect(r) if r.fill==marker_color)),"marker body hue changed");
  assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Path(p) if p.fill==INK)),"marker tip ink changed");
  assert_eq!(canvas_color(&ctx,board_color),board_color);
 }
 #[test]fn bottom_stroke_icons_no_text_and_real_popup_selection(){
  let labels=["Сплошная","Пунктир","Точки"];
  for dark in [false,true]{for dpi in [1.,1.25,2.]{
   let ctx=Context::default();set_theme(&ctx,dark);ctx.style_mut(|s|s.animation_time=0.);ctx.set_pixels_per_point(dpi);let mut defs=FontDefinitions::default();add_bottom_fonts(&mut defs);
   assert!(defs.families[&FontFamily::Name(BOTTOM_FAMILY.into())].iter().any(|name|name=="bottom-embedded-bold"));
   ctx.set_fonts(defs);
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(1280.,720.));let mut selected=0;
   let frame=|selected:&mut usize,events:Vec<Event>|{
    let mut combo=Rect::NOTHING;let mut thickness=Rect::NOTHING;
    let out=ctx.run(RawInput{screen_rect:Some(screen),events,..Default::default()},|ctx|{
     let bottom=bottom_layout(ctx,screen.width());
     assert!((bottom.slider-14.-90.5).abs()<0.01);
     Area::new(Id::new("bottom-font-test")).fixed_pos(pos2(20.,screen.bottom()-70.)).movable(false).show(ctx,|ui|{
      ui.horizontal(|ui|{thickness=bottom_width_label(ui,true,120.,bottom.label);combo=bottom_style_combo(ui,selected,&labels,bottom.combo).rect;});
     });
    });(out,combo,thickness)
   };
   let _=frame(&mut selected,vec![]);
   let(out,combo,thickness)=frame(&mut selected,vec![]);
   let neutral=palette(&ctx).icon;
   let neutral_matches=|color:Color32|{let a=color.to_srgba_unmultiplied();let b=neutral.to_srgba_unmultiplied();a[3]>0&&(0..3).all(|i|a[i].abs_diff(b[i])<=3)};
   let no_words=|out:&FullOutput|assert!(!out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if labels.contains(&t.galley.text()))));
   no_words(&out);
   let actual_font=|t:&egui::epaint::TextShape,font:FontId|t.galley.job.sections.iter().all(|s|s.format.font_id==font);
   for label in ["120","px"]{assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()==label&&actual_font(t,bottom_font(BOTTOM_LABEL_SIZE))&&thickness.contains_rect(t.galley.mesh_bounds.translate(t.pos.to_vec2())))));}
   assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::LineSegment{points,stroke} if matches!(stroke.color,egui::epaint::ColorMode::Solid(c) if neutral_matches(c))&&combo.contains(points[0])&&combo.contains(points[1])&&(points[1].x-points[0].x-54.).abs()<0.1)),"combo {combo:?} neutral {neutral:?} line shapes {:?}",out.shapes.iter().filter_map(|s|if matches!(s.shape,Shape::LineSegment{..}){Some(&s.shape)}else{None}).collect::<Vec<_>>());
   let click=|p:Pos2,pressed:bool|Event::PointerButton{pos:p,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
   let p=combo.center();frame(&mut selected,vec![Event::PointerMoved(p),click(p,true)]);frame(&mut selected,vec![click(p,false)]);
   let(out,combo,_)=frame(&mut selected,vec![]);no_words(&out);
   let dots:Vec<_>=out.shapes.iter().filter_map(|s|match &s.shape{Shape::Circle(c) if neutral_matches(c.fill)&&(c.radius-1.55).abs()<0.01&&c.center.y<combo.top()=>Some(c.center),_=>None}).collect();
   assert_eq!(dots.len(),7,"popup must render seven actual dot samples");
   assert!(dots.iter().all(|p|screen.contains(*p)));
   let min_x=dots.iter().map(|p|p.x).fold(f32::INFINITY,f32::min);let max_x=dots.iter().map(|p|p.x).fold(f32::NEG_INFINITY,f32::max);
   assert!((max_x-min_x+2.*1.55-54.).abs()<0.1&&min_x>=combo.left()&&max_x<=combo.right());
   let rows:Vec<Rect>=ctx.data(|d|d.get_temp(Id::new("test-bottom-style-popup-rows"))).expect("actual popup row rectangles");assert_eq!(rows.len(),3);
   for(n,row)in rows.iter().enumerate(){
    let mut painted=Rect::NOTHING;let mut count=0;
    for s in &out.shapes{if let Some(b)=match &s.shape{
      Shape::Rect(r) if neutral_matches(r.fill)&&r.rect.height()<4.&&row.contains_rect(r.rect)=>Some(r.rect),
      Shape::Circle(c) if neutral_matches(c.fill)&&(c.radius-1.55).abs()<0.01&&row.contains(c.center)=>Some(Rect::from_center_size(c.center,Vec2::splat(c.radius*2.))),
      _=>None}{painted=painted.union(b);count+=1;}}
    assert_eq!(count,[1,4,7][n],"sample shapes in actual popup row");assert!(row.contains_rect(painted));assert!((painted.width()-54.).abs()<0.01,"including all caps/radii {:?}",painted);assert!(painted.center().distance(row.center())<0.01,"popup row center {row:?} vs {painted:?}");
    // Tessellated visible opaque ink (AA feather is symmetric) has the same
    // span and center to one physical pixel at the requested DPI.
    let mut mesh_bounds=Rect::NOTHING;
    for clipped in ctx.tessellate(out.shapes.clone(),out.pixels_per_point){if let egui::epaint::Primitive::Mesh(mesh)=clipped.primitive{for v in mesh.vertices{if row.contains(v.pos)&&v.color.a()==255&&neutral_matches(v.color){mesh_bounds.extend_with(v.pos);}}}}
    let tol=1.6/dpi;assert!((mesh_bounds.width()-54.).abs()<=tol*2.,"opaque tessellated bounds {mesh_bounds:?}");assert!(mesh_bounds.center().distance(row.center())<=tol,"opaque center {mesh_bounds:?} vs {row:?}");
   }
   let p=pos2((min_x+max_x)/2.,dots[0].y);frame(&mut selected,vec![Event::PointerMoved(p),click(p,true)]);frame(&mut selected,vec![click(p,false)]);
   assert_eq!(selected,2,"actual icon popup selection must work");
   let(out,combo,_)=frame(&mut selected,vec![]);no_words(&out);
   assert_eq!(out.shapes.iter().filter(|s|matches!(&s.shape,Shape::Circle(c) if neutral_matches(c.fill)&&(c.radius-1.55).abs()<0.01&&combo.contains(c.center))).count(),7);
  }}
 }
 #[test]fn marker_highlight_traces_only_silhouette_and_preserves_color(){
  for dark in [false,true]{for active in [false,true]{for width in [19.,34.]{
   let ctx=Context::default();set_theme(&ctx,dark);let t=palette(&ctx);
   let color=Color32::from_rgb(220,60,90);let mut rect=Rect::NOTHING;
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(500.,200.));
   let mut run=|events|ctx.run(RawInput{screen_rect:Some(screen),events,..Default::default()},|ctx|{
    CentralPanel::default().show(ctx,|u|{rect=marker(u,color,false,active,width).rect;});
   });
   let _=run(vec![]);
   // Center is predictable in a fixed CentralPanel. Read it independently
   // from the first paint call before requesting the actual hover.
   drop(run);
   let position=rect.center();
   let out=ctx.run(RawInput{screen_rect:Some(screen),events:vec![Event::PointerMoved(position)],..Default::default()},|ctx|{
    CentralPanel::default().show(ctx,|u|{rect=marker(u,color,false,active,width).rect;});
   });
   assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Rect(r) if r.fill==color&&rect.contains_rect(r.rect))));
   assert!(!out.shapes.iter().any(|s|matches!(&s.shape,Shape::Rect(r) if r.fill==t.active&&r.rect.intersects(rect))));
   let expected=if active{1.4}else{0.85};
   let contour=out.shapes.iter().find_map(|s|match &s.shape{Shape::Path(p) if p.closed&&p.fill==Color32::TRANSPARENT&&(p.stroke.width-expected).abs()<0.01=>Some(p),_=>None}).expect("actual marker silhouette highlight");
   let base=marker_silhouette(rect.center().x,rect.top()+5.);
   let distance=1.75+0.55/2.+expected/2.;
   assert!(contour.points.len()>base.len());
   for p in &contour.points{
    let nearest=(0..base.len()).map(|i|{let a=base[i];let d=base[(i+1)%base.len()]-a;let t=((*p-a).dot(d)/d.length_sq()).clamp(0.,1.);p.distance(a+d*t)}).fold(f32::INFINITY,f32::min);
    assert!((nearest-distance).abs()<0.04,"external offset {nearest} != {distance}");
    assert!(rect.shrink(expected/2.).contains(*p),"highlight clipped at width {width}: {p:?}");
   }
  }}}
 }
 #[test]fn marker_gap_and_outer_margins_share_optical_rhythm(){
  let ctx=Context::default();set_theme(&ctx,false);let mut defs=FontDefinitions::default();add_bottom_fonts(&mut defs);ctx.set_fonts(defs);
  for width in [780.,1280.,1920.]{
   let _=ctx.run(RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(width,720.))),..Default::default()},|ctx|{
    let layout=bottom_layout(ctx,width);
    let gap=layout.marker+layout.marker_spacing-2.*MARKER_BODY_HALF_W;
    if width>=1280.{assert!((gap-18.).abs()<0.001);}
    assert!(gap>0.&&gap<=18.001);
    let frame=pencil_card(ctx,layout);
    assert!((frame.inner_margin.left+layout.marker_body_inset()-18.).abs()<0.001);
    assert_eq!(frame.inner_margin.right,18.);
    assert_eq!(frame.inner_margin.top,TOOL_PANEL_MARGIN);
   });
  }
 }
 #[test]fn bottom_divider_optical_clearance_and_marker_spacing(){
  for dark in [false,true]{for dpi in [1.,1.25,2.]{for width in [780.,1280.,1920.]{
   let ctx=Context::default();set_theme(&ctx,dark);ctx.style_mut(|s|s.animation_time=0.);ctx.set_pixels_per_point(dpi);let mut defs=FontDefinitions::default();add_bottom_fonts(&mut defs);ctx.set_fonts(defs);
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(width,720.));let color=Color32::from_rgb(33,79,196);
   let mut stable_rail=Rect::NOTHING;
   for value in [6.,40.,120.]{
    let mut marks=[Rect::NOTHING;6];let mut div=[Rect::NOTHING;2];let mut combo=Rect::NOTHING;let mut card_rect=Rect::NOTHING;
    let mut run=|ctx:&Context,marks:&mut [Rect;6],div:&mut [Rect;2],combo:&mut Rect|ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|ctx|{
     let bottom=bottom_layout_for(ctx,width,value);card_rect=Area::new(Id::new("divider-paint-test")).fixed_pos(pencil_strip_position(ctx,bottom)).movable(false).show(ctx,|ui|{
      pencil_card(ctx,bottom).show(ui,|ui|{ui.spacing_mut().item_spacing=vec2(BOTTOM_ITEM_SPACING,0.);ui.horizontal_centered(|ui|{
       for (i,mark) in marks.iter_mut().enumerate(){ui.spacing_mut().item_spacing.x=if i<5{bottom.marker_spacing}else{BOTTOM_ITEM_SPACING};*mark=marker(ui,color,i==5,false,bottom.marker).rect}
       div[0]=bottom_marker_divider(ui,bottom);bottom_width_label(ui,true,value,bottom.label);let mut v=value;slider(ui,&mut v,120.,bottom.slider);div[1]=bottom_slider_divider(ui);let mut style=0;*combo=bottom_style_combo(ui,&mut style,&["Сплошная","Пунктир","Точки"],bottom.combo).rect;
      });});
     }).response.rect;
    });
    let _=run(&ctx,&mut marks,&mut div,&mut combo);
    let out=run(&ctx,&mut marks,&mut div,&mut combo);drop(run);
    let check_gap=|g:f32|assert!((g-18.).abs()<0.6,"width={width}, dpi={dpi}, value={value}: gap={g}");
    let marker_centers=marks.map(|r|r.center().x);
    let every=marker_centers[1]-marker_centers[0];assert!(marker_centers.windows(2).all(|w|(w[1]-w[0]-every).abs()<0.1));
    let bodies:Vec<_>=out.shapes.iter().filter_map(|shape|match &shape.shape{Shape::Rect(r) if (r.fill==color||r.fill==Color32::WHITE)&&(r.rect.width()-11.).abs()<0.01&&(r.rect.height()-28.).abs()<0.01&&marks.iter().any(|m|m.contains_rect(r.rect))=>Some(r.rect),_=>None}).collect();
    assert_eq!(bodies.len(),6);
    let optical=every-2.*MARKER_BODY_HALF_W;
    assert!(optical>0.);
    if width>=1280.{assert!((optical-18.).abs()<0.6);}
    assert!(bodies.windows(2).all(|w|(w[1].left()-w[0].right()-0.55-optical).abs()<0.1));
    let lines:Vec<_>=out.shapes.iter().filter_map(|shape|match &shape.shape{Shape::LineSegment{points,stroke} if (points[0].x-points[1].x).abs()<0.01&&(stroke.width-BOTTOM_DIVIDER_STROKE).abs()<0.01&&div.iter().any(|r|r.contains(points[0])&&r.contains(points[1]))=>Some(points[0].x),_=>None}).collect();
    assert_eq!(lines.len(),2);
    let number=format!("{value:.0}");let mut glyph=Rect::NOTHING;
    for text in [number.as_str(),"px"]{
     let part=out.shapes.iter().find_map(|shape|match &shape.shape{Shape::Text(t) if t.galley.text()==text=>{
      assert!(t.galley.job.sections.iter().all(|s|s.format.font_id==bottom_font(16.5)),"actual thickness caption must use 16.5pt genuine medium face");
      Some(t.galley.mesh_bounds.translate(t.pos.to_vec2()))
     },_=>None}).unwrap();
     glyph=glyph.union(part);
    }
    let last_body=out.shapes.iter().find_map(|shape|match &shape.shape{Shape::Rect(r) if r.fill==Color32::WHITE&&marks[5].contains_rect(r.rect)&&(r.rect.width()-11.).abs()<0.01&&(r.rect.height()-28.).abs()<0.01=>Some(r.rect),_=>None}).unwrap();
    check_gap(lines[0]-BOTTOM_DIVIDER_STROKE/2.-last_body.right()-0.55/2.);
    let left_gap=glyph.left()-lines[0]-BOTTOM_DIVIDER_STROKE/2.;
    // Inspect the whole painted rail, not a moving thumb position.
    let rail=out.shapes.iter().filter_map(|shape|match &shape.shape{Shape::Rect(r) if r.fill==palette(&ctx).outline&&(r.rect.height()-SLIDER_TRACK_STROKE).abs()<0.01&&r.rect.width()>20.&&r.rect.left()>glyph.right()&&r.rect.right()<lines[1]=>Some(r.rect),_=>None}).next().expect("painted full rail");
    let right_gap=rail.left()-glyph.right();
    let rail_end_gap=lines[1]-BOTTOM_DIVIDER_STROKE/2.-rail.right();
    let control_gap=|g:f32|assert!((g-18.).abs()<0.6,"width={width} dpi={dpi} value={value}: control gap {g}");
    assert!((left_gap-right_gap).abs()<0.6,"label shrink must be distributed evenly: {left_gap} {right_gap}");assert!(left_gap>=BOTTOM_LABEL_GAP-0.6&&right_gap>=BOTTOM_LABEL_GAP-0.6);if value==120.{assert!((left_gap-BOTTOM_LABEL_GAP).abs()<0.6&&(right_gap-BOTTOM_LABEL_GAP).abs()<0.6);}control_gap(rail_end_gap);
    if stable_rail!=Rect::NOTHING{assert!((stable_rail.left()-rail.left()).abs()<0.1&&(stable_rail.right()-rail.right()).abs()<0.1,"slider shifted when label changed: {stable_rail:?} {rail:?}");}stable_rail=rail;
    let thumb=out.shapes.iter().find_map(|shape|match &shape.shape{Shape::Circle(c) if c.fill==Color32::from_rgb(98,102,247)&&(c.radius-SLIDER_THUMB_RADIUS).abs()<0.01=>Some(c),_=>None}).unwrap();
    let mut marker_ink=Rect::NOTHING;
    for cs in &out.shapes{match &cs.shape{
      Shape::Rect(body) if (body.stroke.width-0.55).abs()<0.001&&marks[0].contains_rect(body.rect)=>marker_ink=marker_ink.union(body.rect.expand(body.stroke.width/2.)),
      Shape::Path(tip) if tip.fill==palette(&ctx).drawing_ink&&tip.points.len()==3&&tip.points.iter().all(|p|marks[0].contains(*p))=>{for p in &tip.points{marker_ink.extend_with(*p);}},
      _=>{}
    }}
    let visual_combo=out.shapes.iter().find_map(|s|match &s.shape{Shape::Rect(r) if r.fill==palette(&ctx).control&&r.rect.width()==combo.width()&&r.rect.height()==combo.height()&&(r.rect.center().x-combo.center().x).abs()<0.01=>Some(r.rect),_=>None}).expect("painted style selector background");
    assert!(marker_ink.is_finite()&&marker_ink.height()>36.);
    for y in [glyph.center().y,rail.center().y,thumb.center.y,visual_combo.center().y]{assert!((y-marker_ink.center().y)*dpi<0.12&&(y-marker_ink.center().y)*dpi> -0.12,"actual optical center mismatch {y} vs {:?} at {value} dpi {dpi}",marker_ink);}
    // The thumb intentionally projects 5pt beyond the line at either
    // endpoint; its changing clearance must not resize the toolbar.
    if value==6.{assert!((rail.left()-thumb.center.x+thumb.radius-SLIDER_TRACK_INSET).abs()<0.1);}
    if value==120.{assert!((thumb.center.x+thumb.radius-rail.right()-SLIDER_TRACK_INSET).abs()<0.1);}
    assert!((bodies[0].left()-0.275-card_rect.left()-18.).abs()<1.6);
    assert!((card_rect.right()-combo.right()-18.).abs()<1.6);
    check_gap(combo.left()-lines[1]-BOTTOM_DIVIDER_STROKE/2.);
   }
  }}}
 }
 #[test]fn thickness_number_and_suffix_keep_fixed_slot_and_balanced_reduced_gap(){
  for dark in [false,true]{for dpi in [1.,1.25,2.]{
   let ctx=Context::default();set_theme(&ctx,dark);ctx.set_pixels_per_point(dpi);
   let mut defs=FontDefinitions::default();add_bottom_fonts(&mut defs);ctx.set_fonts(defs);
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(1280.,720.));let mut reference:Option<[f32;4]>=None;
   let _=ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|_|{}); // settle current physical viewport scale
   for value in 6..=120{
    let mut slot=Rect::NOTHING;let mut strip=Pos2::ZERO;
    let out=ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|ctx|{
     let layout=bottom_layout_for(ctx,screen.width(),value as f32);
     strip=pencil_strip_position(ctx,layout);
     CentralPanel::default().show(ctx,|ui|slot=bottom_width_label(ui,true,value as f32,layout.label));
    });
    let number=value.to_string();
    let ink=|label:&str|out.shapes.iter().find_map(|s|match &s.shape{Shape::Text(t) if t.galley.text()==label=>{
     assert!(t.galley.job.sections.iter().all(|s|s.format.font_id==bottom_font(16.5)));
     Some((t.galley.mesh_bounds.translate(t.pos.to_vec2()),t.pos.y))
    },_=>None}).expect("actual numeric/px paint");
    let (digits,baseline)=ink(&number);let (suffix,suffix_baseline)=ink("px");
    let current=[slot.left(),slot.right(),strip.x,strip.y];
    if let Some(old)=reference{assert!(old.iter().zip(current).all(|(a,b)|(*a-b).abs()<0.001),"thickness layout/ink jumped at {value} dpi={dpi}: {old:?} {current:?}");}else{reference=Some(current);}
    let old_left=slot.left()+BOTTOM_LABEL_INSET;let old_right=slot.right()-(BOTTOM_LABEL_GAP-BOTTOM_ITEM_SPACING-SLIDER_TRACK_INSET);
    let old_gap=old_right-old_left-digits.width()-suffix.width();let reference_width=ctx.fonts(|f|f.layout_no_wrap("120".to_owned(),bottom_font(BOTTOM_LABEL_SIZE),Color32::WHITE).mesh_bounds.width());
    let minimum_gap=(old_right-old_left-reference_width-suffix.width()).max(1.);
    let divisor=if value<10{4.}else{2.};let expected=(old_gap/divisor).max(minimum_gap).min(old_gap);
    let actual=suffix.left()-digits.right();let left=digits.left()-old_left;let right=old_right-suffix.right();
    assert!((actual-expected).abs()<0.01&&actual>0.,"unexpected gap {actual} vs {expected} at {value}");assert!((left-right).abs()<0.01&&left>=-0.01&&right>=-0.01);
    if value==40{assert!((actual/old_gap-0.5).abs()<0.02,"40px inner space not halved {actual} vs {old_gap}");}
    if value==6{assert!((actual/old_gap-0.25).abs()<0.02,"6px inner space not halved again {actual} vs {old_gap}");}
    if value==120{assert!(left.abs()<0.01&&right.abs()<0.01);}
    assert!((digits.union(suffix).center().y-slot.center().y-MARKER_OPTICAL_Y).abs()<0.01);
    assert!((baseline-suffix_baseline).abs()<0.01,"number and suffix baseline differ");
   }
  }}
 }
 #[test]fn zoom_strip_actual_ink_spacing_and_stable_readout(){
  for dark in [false,true]{for dpi in [1.,1.25,2.]{
   let ctx=Context::default();set_theme(&ctx,dark);ctx.set_pixels_per_point(dpi);
   let mut defs=FontDefinitions::default();add_bottom_fonts(&mut defs);ctx.set_fonts(defs);
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(1280.,720.));let mut prior:Option<(Rect,[Rect;5],[Rect;5])>=None;
   let _=ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|ctx|{let width=zoom_field_width_for(ctx,"10%",false);let pos=zoom_strip_position(ctx,"10%",false);for value in 10..=1000{let text=format!("{value}%");for edit in [false,true]{assert_eq!(zoom_field_width_for(ctx,&text,edit),width);assert_eq!(zoom_strip_position(ctx,&text,edit),pos);}}});
   for value in ["10%","31%","99%","100%","149%","999%","1000%"]{
    let mut text=value.to_owned();let mut rects=[Rect::NOTHING;5];let mut card=Rect::NOTHING;
    let mut run=||ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|ctx|{
     card=Area::new(Id::new("zoom-ink-test")).fixed_pos(zoom_strip_position(ctx,&text,false)).movable(false).show(ctx,|ui|{
      zoom_card(ctx).show(ui,|ui|{ui.spacing_mut().item_spacing=vec2(zoom_item_spacing(ctx),0.);ui.horizontal_centered(|ui|{
       rects[0]=zoom_icon_button(ui,"ZoomOut","",false).rect;
       rects[1]=zoom_text_edit(ui,&mut text,false).rect;
       rects[2]=zoom_icon_button(ui,"ZoomIn","",false).rect;rects[3]=zoom_icon_button(ui,"ZoomReset","",false).rect;rects[4]=zoom_icon_button(ui,"Full","",false).rect;
      });});
     }).response.rect;
    });
    let _=run();let out=run();drop(run);
    assert!((card.right()-(screen.right()-TOOL_PANEL_SIDE)).abs()<1.5/dpi,"right edge must remain anchored: {card:?}");
    let mut ink=[Rect::NOTHING;5];let mut numeric=Rect::NOTHING;let mut suffix=Rect::NOTHING;let mut baselines=[0.;2];
    for s in &out.shapes{
     let b=match &s.shape{
      Shape::Text(t) if (t.galley.text()==value.trim_end_matches('%')||t.galley.text()=="%"||t.galley.text()=="1:1")&&t.override_text_color.unwrap_or(t.fallback_color).a()>0=>{
        assert!(t.galley.job.sections.iter().all(|s|s.format.font_id==bottom_font(BOTTOM_LABEL_SIZE)),"zoom font must exactly match thickness");let b=t.galley.mesh_bounds.translate(t.pos.to_vec2());if t.galley.text()=="%"{suffix=b;baselines[1]=t.pos.y;}else if t.galley.text()==value.trim_end_matches('%'){numeric=b;baselines[0]=t.pos.y;}b
      },
      Shape::LineSegment{..}|Shape::Circle(_)|Shape::Path(_)=>s.shape.visual_bounding_rect(),
      _=>continue
     };
     if let Some(n)=rects.iter().position(|r|r.contains_rect(b)){ink[n]=ink[n].union(b);}
    }
    assert!(ink.iter().all(|r|r.is_finite()&&r.width()>0.&&r.height()>0.),"{ink:?}");
    assert!(numeric.right()<suffix.left(),"digits overlap percent at {value}, dpi {dpi}");assert!((baselines[0]-baselines[1]).abs()<0.01);
    if let Some((old_card,old_rects,old_ink))=prior{assert!(old_card.min.distance(card.min)<0.01&&old_card.max.distance(card.max)<0.01,"card moved at {value}");for n in 0..5{assert!(old_rects[n].min.distance(rects[n].min)<0.01&&old_rects[n].max.distance(rects[n].max)<0.01,"control moved at {value}");assert!((old_ink[n].left()-ink[n].left()).abs()<0.01&&(old_ink[n].right()-ink[n].right()).abs()<0.01,"outside ink edges moved at {value}");}}prior=Some((card,rects,ink));
    let target=(16.5*dpi).round()/dpi;
    let midpoint=rects[0].center().y+MARKER_OPTICAL_Y;
    for n in 0..5{assert!((ink[n].center().y-midpoint).abs()*dpi<=0.65,"visible center mismatch {:?} midpoint={midpoint} dpi={dpi}",ink[n]);}
    for n in [0,2,4]{assert!((ink[n].height()-target).abs()*dpi<=1.1,"icon heights must stay unchanged {:?}",ink[n]);}
    for n in 0..4{let gap=ink[n+1].left()-ink[n].right();assert!((gap-ZOOM_OPTICAL_GAP).abs()*dpi<=1.5,"ink gap {n}={gap} at {value} dpi={dpi} {ink:?}");assert!(rects[n].right()<=rects[n+1].left(),"overlapping hit rectangles");}
    assert!((ink[0].left()-card.left()-BOTTOM_PENCIL_PAD_X).abs()<1.6&&(card.right()-ink[4].right()-BOTTOM_PENCIL_PAD_X).abs()<1.6);
   }
  }}
 }
 #[test]fn zoom_optical_readout_remains_a_real_editable_control(){
  let ctx=Context::default();set_theme(&ctx,false);let mut defs=FontDefinitions::default();add_bottom_fonts(&mut defs);ctx.set_fonts(defs);
  let screen=Rect::from_min_size(Pos2::ZERO,vec2(640.,240.));
  let mut text="100%".to_owned();
  fn frame(ctx:&Context,screen:Rect,text:&mut String,editing:bool,events:Vec<Event>)->Response{
   let mut response=None;
   let _=ctx.run(RawInput{screen_rect:Some(screen),events,..Default::default()},|ctx|{
    CentralPanel::default().show(ctx,|u|{response=Some(zoom_text_edit(u,text,editing));});
   });
   response.unwrap()
  }
  let first=frame(&ctx,screen,&mut text,false,vec![]);
  let pos=first.rect.center();
  let _=frame(&ctx,screen,&mut text,false,vec![Event::PointerMoved(pos),Event::PointerButton{pos,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
  let focused=frame(&ctx,screen,&mut text,true,vec![Event::PointerButton{pos,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
  assert!(focused.has_focus());assert_eq!(first.rect,focused.rect);
  let select_all=Modifiers{ctrl:true,command:true,..Modifiers::NONE};
  let edited=frame(&ctx,screen,&mut text,true,vec![Event::Key{key:Key::A,physical_key:None,pressed:true,repeat:false,modifiers:select_all},Event::Text("500%".to_owned())]);
  assert_eq!(text,"500%");assert!(edited.changed());assert_eq!(edited.rect,focused.rect);
 }
 #[test]fn shared_strip_thickness_and_narrow_layout(){
  let ctx=Context::default();set_theme(&ctx,false);let mut defs=FontDefinitions::default();add_bottom_fonts(&mut defs);ctx.set_fonts(defs);
  for (width,height) in [(780.,520.),(1000.,768.),(1280.,720.),(1366.,768.),(1920.,1080.)]{
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(width,height));let mut extent=[Rect::NOTHING;3];let (top,row)=left_layout_for(width,height);
   // egui anchors an Area using its remembered extent from the sizing pass.
   // Test the subsequent visible, settled layout (the initial sizing pass
   // is intentionally invisible in egui).
   for _ in 0..3{let _=ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|ctx|{
    let bottom=bottom_layout(ctx,width);
    extent[0]=Area::new(Id::new(("r9-left",width as i32))).fixed_pos(pos2(TOOL_PANEL_SIDE,top)).movable(false).show(ctx,|ui|{toolbar_card(ctx).show(ui,|ui|{ui.spacing_mut().item_spacing=Vec2::ZERO;ui.set_width(TOOL_CONTENT_SIZE);for _ in 0..19{icon_button(ui,"Pen","",false,vec2(TOOL_CONTENT_SIZE,row));}});}).response.rect;
    extent[1]=Area::new(Id::new(("r9-pencil",width as i32))).anchor(Align2::CENTER_BOTTOM,vec2(bottom.center-width/2.,-TOOL_PANEL_BOTTOM)).show(ctx,|ui|{pencil_card(ctx,bottom).show(ui,|ui|{ui.spacing_mut().item_spacing=vec2(3.,0.);ui.horizontal_centered(|ui|{for i in 0..6{ui.spacing_mut().item_spacing.x=if i<5{bottom.marker_spacing}else{BOTTOM_ITEM_SPACING};marker(ui,Color32::BLACK,false,false,bottom.marker);}bottom_marker_divider(ui,bottom);bottom_width_label(ui,true,120.,bottom.label);let mut v=120.;slider(ui,&mut v,120.,bottom.slider);bottom_slider_divider(ui);let mut style=0;bottom_style_combo(ui,&mut style,&["Сплошная","Пунктир","Точки"],bottom.combo);});});}).response.rect;
    extent[2]=Area::new(Id::new(("r9-zoom",width as i32))).anchor(Align2::RIGHT_BOTTOM,vec2(-TOOL_PANEL_SIDE,-TOOL_PANEL_BOTTOM)).show(ctx,|ui|{zoom_card(ctx).show(ui,|ui|{ui.spacing_mut().item_spacing=vec2(zoom_item_spacing(ctx),0.);ui.horizontal_centered(|ui|{zoom_icon_button(ui,"ZoomOut","",false);ui.allocate_exact_size(vec2(zoom_field_width(ctx),ZOOM_FIELD_H),Sense::hover());zoom_icon_button(ui,"ZoomIn","",false);zoom_icon_button(ui,"ZoomReset","",false);zoom_icon_button(ui,"Full","",false);});});}).response.rect;
   });}
   for (n,r) in extent.iter().enumerate(){assert!(r.width()>0.&&r.height()>0.&&r.max.y<=height+1.&&r.max.x<=width+1.,"{width} panel {n} outside: {r:?}");}
   assert!((extent[0].width()-extent[1].height()).abs()<0.1,"{width}: {extent:?}");
   assert!((extent[1].height()-extent[2].height()).abs()<0.1,"{width}: {extent:?}");
   assert!((extent[1].max.y-extent[2].max.y).abs()<0.1,"{width}: {extent:?}");
   assert!(extent[1].right()<=extent[2].left(),"bottom strips overlap at {width}: {extent:?}");
   assert!(!extent[0].intersects(extent[1]),"left/pencil strips overlap at {width}: {extent:?}");
  }
 }
}
