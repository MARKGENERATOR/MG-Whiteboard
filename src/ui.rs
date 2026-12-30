use egui::*;
pub const INK:Color32=Color32::from_rgb(32,42,60);
pub const ICON_INK:Color32=Color32::from_rgb(73,73,73);
pub const ACTIVE:Color32=Color32::from_rgb(226,235,255);
pub const BLUE:Color32=Color32::from_rgb(18,101,237);
pub const OUTLINE:Color32=Color32::from_rgb(232,236,242);
pub const BG:Color32=Color32::from_rgb(253,253,253);
pub const ZOOM_FIELD_W:f32=76.;
pub const ZOOM_FIELD_H:f32=32.;
pub const ZOOM_FONT_SIZE:f32=17.;
pub const SOFT:Color32=Color32::from_rgb(105,116,136);
/// Colors are selected for the active UI theme. Stored drawing colors do not
/// depend on this palette; themed exports adapt a temporary copy.
#[derive(Clone, Copy)]
pub struct Palette {
 pub ink:Color32,pub icon:Color32,pub active:Color32,pub blue:Color32,
 pub outline:Color32,pub bg:Color32,pub panel:Color32,pub soft:Color32,
 pub control:Color32,pub grid:Color32,
}
impl Palette {
 fn for_dark(dark:bool)->Self{if dark{Self{
 ink:Color32::from_rgb(232,237,244),icon:Color32::from_rgb(197,207,220),
 active:Color32::from_rgb(47,67,103),blue:Color32::from_rgb(104,164,255),
 outline:Color32::from_rgb(49,58,70),bg:Color32::from_rgb(24,29,38),
 panel:Color32::from_rgb(34,41,52),soft:Color32::from_rgb(162,177,194),
 control:Color32::from_rgb(45,53,65),grid:Color32::from_rgb(42,50,63),
 }}else{Self{ink:INK,icon:ICON_INK,active:ACTIVE,blue:BLUE,outline:OUTLINE,bg:BG,panel:Color32::WHITE,soft:SOFT,control:Color32::from_rgb(243,245,248),grid:Color32::from_rgb(221,229,237)}}}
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
pub fn toolbar_fill(ctx:&Context)->Color32{if ctx.style().visuals.dark_mode{palette(ctx).panel}else{Color32::from_rgb(252,252,252)}}
pub fn toolbar_card(ctx:&Context)->Frame{card_for(ctx).fill(toolbar_fill(ctx)).inner_margin(Margin::same(TOOL_PANEL_MARGIN))}
/// Pencil strip remains horizontally centered whenever room allows; at
/// smaller window widths it gets proportionally compact and shifts only
/// enough to keep a gap from the right-hand zoom strip, on the same baseline.
pub fn bottom_layout(width:f32)->(f32,f32){
 let zoom_reserve=248.;let gap=16.;let pencil_controls=670.;let margin_spacing=64.;
 let right_limit=width-TOOL_PANEL_SIDE-zoom_reserve-gap;
 let ratio=((right_limit-TOOL_PANEL_SIDE-margin_spacing)/pencil_controls).clamp(0.56,1.);
 let strip_w=pencil_controls*ratio+margin_spacing;
 let center=(width/2.).min(right_limit-strip_w/2.).max(TOOL_PANEL_SIDE+strip_w/2.);
 (ratio,center)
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
pub fn icon_button(ui:&mut Ui,name:&str,tip:&str,active:bool,size:Vec2)->Response{let t=palette(ui.ctx());let (r,resp)=ui.allocate_exact_size(size,Sense::click());if active||resp.hovered(){ui.painter().rect_filled(r.shrink(1.),12.,t.active);}draw_icon(ui.painter(),name,r.center(),23f32.min(size.y-6.),if active{t.blue}else{t.icon});resp.on_hover_text(tip)}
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
  "Grid"=>{rect(3.,3.,18.,18.);for x in [9.,15.]{line((x,3.),(x,21.));line((3.,x),(21.,x));}},
  "Info"=>{circle(9.);p.circle_filled(at(12.,7.),1.*s,col);line((12.,10.),(12.,17.));},
  "ZoomOut"|"ZoomIn"=>{p.circle_stroke(at(10.,10.),7.*s,st);line((15.,15.),(22.,22.));line((6.,10.),(14.,10.));if name=="ZoomIn"{line((10.,6.),(10.,14.));}},
  "Full"=>{for (a,b,c) in [((3.,9.),(3.,3.),(9.,3.)),((15.,3.),(21.,3.),(21.,9.)),((21.,15.),(21.,21.),(15.,21.)),((9.,21.),(3.,21.),(3.,15.))]{path(&[a,b,c],false)}},
  "Trash"=>{line((4.,6.),(20.,6.));path(&[(8.,6.),(8.,3.),(16.,3.),(16.,6.)],false);path(&[(6.,6.),(7.,22.),(17.,22.),(18.,6.)],false);line((10.,9.),(10.,19.));line((14.,9.),(14.,19.));},_=>{}
 }
}
fn checker(p:&Painter,r:Rect,cell:f32){p.rect_filled(r,0.,Color32::WHITE);let n=(r.width()/cell).ceil() as i32;let m=(r.height()/cell).ceil() as i32;for x in 0..n{for y in 0..m{if (x+y)%2==0{let a=r.min+vec2(x as f32*cell,y as f32*cell);p.rect_filled(Rect::from_min_size(a,vec2(cell,cell)).intersect(r),0.,Color32::from_rgb(176,186,197));}}}}
pub fn marker(ui:&mut Ui,col:Color32,custom:bool,active:bool,width:f32)->Response{let t=palette(ui.ctx());let(r,resp)=ui.allocate_exact_size(vec2(width,48.),Sense::click());let p=ui.painter();if active||resp.hovered(){p.rect_filled(r.shrink(1.),12.,t.active);}let x=r.center().x;let y=r.top()+5.;let body=Rect::from_min_max(pos2(x-5.5,y+10.),pos2(x+5.5,y+38.));let edge=col.gamma_multiply(0.66);if custom{checker(p,body,4.)}else{p.rect_filled(body,1.6,col);p.rect_filled(Rect::from_min_max(pos2(x+2.5,y+10.),pos2(x+5.5,y+38.)),1.,edge);}
 p.rect_stroke(body,1.6,Stroke::new(0.55_f32,t.ink));p.add(Shape::convex_polygon(vec![pos2(x-5.5,y+10.),pos2(x,y+1.),pos2(x+5.5,y+10.)],t.ink,Stroke::NONE));if custom{resp.on_hover_text("Свой цвет")}else{resp}}
pub fn dot(ui:&mut Ui,col:Color32,custom:bool,active:bool)->Response{let t=palette(ui.ctx());let(r,resp)=ui.allocate_exact_size(vec2(32.,32.),Sense::click());let p=ui.painter();let ctr=r.center();if active{p.circle_stroke(ctr,13.5,Stroke::new(1.4_f32,t.blue));}if custom{p.circle_filled(ctr,11.,Color32::WHITE);let cell=4.4;for row in 0..5{for colu in 0..5{let a=ctr+vec2((colu as f32-2.5)*cell,(row as f32-2.5)*cell);let r=Rect::from_min_size(a,vec2(cell,cell));if r.center().distance(ctr)<9.5&&(row+colu)%2==0{p.rect_filled(r,0.,Color32::from_rgb(176,186,197));}}}p.circle_stroke(ctr,11.,Stroke::new(0.8_f32,t.outline));}else{p.circle_filled(ctr,11.,col);p.circle_stroke(ctr,11.,Stroke::new(0.7_f32,t.outline));}resp.on_hover_text(if custom{"Выбрать цвет"}else{"Цвет текста"})}
pub fn draw_cursor(p:&Painter,start:Pos2,color:Color32,erase:bool,radius:f32){let t=palette(p.ctx());let at=|x:f32,y:f32|start+vec2((x+y)*0.707107,(-x+y)*0.707107);let draw=|pts:&[(f32,f32)],fill|{p.add(Shape::convex_polygon(pts.iter().map(|q|at(q.0,q.1)).collect(),fill,Stroke::new(0.9_f32,t.ink)));};if erase{p.circle_stroke(start,radius.max(2.),Stroke::new(1_f32,t.ink));draw(&[(-1.,-6.),(11.,-6.),(11.,6.),(-1.,6.)],Color32::from_rgb(244,139,157));draw(&[(11.,-6.),(25.,-6.),(25.,6.),(11.,6.)],Color32::from_rgb(75,138,234));}else{draw(&[(0.,0.),(9.,-5.),(9.,5.)],Color32::from_rgb(233,198,139));draw(&[(0.,0.),(3.,-1.5),(3.,1.5)],t.ink);draw(&[(9.,-5.),(30.,-5.),(30.,5.),(9.,5.)],canvas_color(p.ctx(),color));draw(&[(30.,-5.),(33.,-5.),(33.,5.),(30.,5.)],Color32::LIGHT_GRAY);draw(&[(33.,-5.),(38.,-5.),(38.,5.),(33.,5.)],Color32::from_rgb(241,138,156));}}
pub const FILE_MENU_W:f32=218.;
pub const FILE_MENU_ROW:f32=30.;
pub fn menu_row(ui:&mut Ui,title:&str,shortcut:&str)->bool{let t=palette(ui.ctx());let(r,rs)=ui.allocate_exact_size(vec2(FILE_MENU_W,FILE_MENU_ROW),Sense::click());let p=ui.painter();if rs.hovered(){p.rect_filled(r,8.,t.active);}p.text(pos2(r.left()+12.,r.center().y),Align2::LEFT_CENTER,title,FontId::proportional(14.),t.ink);if !shortcut.is_empty(){p.text(pos2(r.right()-12.,r.center().y),Align2::RIGHT_CENTER,shortcut,FontId::proportional(13.),t.soft);}rs.clicked()}
pub fn file_menu_heading(ui:&mut Ui,title:&str){let(r,_)=ui.allocate_exact_size(vec2(FILE_MENU_W,21.),Sense::hover());ui.painter().text(pos2(r.left()+12.,r.center().y),Align2::LEFT_CENTER,title,FontId::proportional(12.),palette(ui.ctx()).soft);}

pub fn slider(ui:&mut Ui,value:&mut f32,max:f32,width:f32){let t=palette(ui.ctx());let(r,rs)=ui.allocate_exact_size(vec2(width,34.),Sense::click_and_drag());let left=r.left()+7.;let right=r.right()-7.;let y=r.center().y;if (rs.dragged()||rs.clicked()||rs.drag_started())&&rs.interact_pointer_pos().is_some(){let x=rs.interact_pointer_pos().unwrap().x;*value=(6.+(max-6.)*((x-left)/(right-left)).clamp(0.,1.)).round();}let x=left+(right-left)*((*value-6.)/(max-6.)).clamp(0.,1.);let p=ui.painter();p.line_segment([pos2(left,y),pos2(right,y)],Stroke::new(4_f32,t.outline));p.line_segment([pos2(left,y),pos2(x,y)],Stroke::new(4_f32,Color32::from_rgb(98,102,247)));p.circle_filled(pos2(x,y),7.,Color32::from_rgb(98,102,247));if rs.hovered(){ui.ctx().set_cursor_icon(CursorIcon::PointingHand)}}
pub fn left_layout(height:f32)->(f32,f32){let available=(height-64.-22.).max(170.);let row=((available-20.)/19.).clamp(16.,38.);let card=19.*row+20.;let top=64.+((height-64.-card)/2.).max(6.);(top,row)}

/// The exact toolbar bucket outline and a filled swatch centered on the click hotspot.
pub fn draw_fill_cursor(p:&Painter,at:Pos2,col:Color32){let t=palette(p.ctx());p.circle_filled(at,8.5,col);p.circle_stroke(at,8.5,Stroke::new(1.15_f32,t.ink));draw_icon(p,"Fill",at+vec2(17.,-17.),24.,t.icon);}

#[cfg(test)]mod r9_layout_tests{
 use super::*;
 #[test]fn toolbar_palette_is_scoped_to_day_only(){
  let ctx=Context::default();set_theme(&ctx,false);
  assert_eq!(toolbar_fill(&ctx),Color32::from_rgb(252,252,252));
  assert_eq!(palette(&ctx).icon,Color32::from_rgb(73,73,73));
  assert_eq!(palette(&ctx).panel,Color32::WHITE);
  assert_eq!(palette(&ctx).bg,BG);
  set_theme(&ctx,true);
  assert_eq!(toolbar_fill(&ctx),palette(&ctx).panel);
  assert_eq!(palette(&ctx).icon,Color32::from_rgb(197,207,220));
 }
 #[test]fn shared_strip_thickness_and_narrow_layout(){
  let ctx=Context::default();set_theme(&ctx,false);
  for (width,height) in [(780.,520.),(1000.,768.),(1366.,768.),(1920.,1080.)]{
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(width,height));let mut extent=[Rect::NOTHING;3];let (top,row)=left_layout_for(width,height);let (ratio,center)=bottom_layout(width);
   // egui anchors an Area using its remembered extent from the sizing pass.
   // Test the subsequent visible, settled layout (the initial sizing pass
   // is intentionally invisible in egui).
   for _ in 0..3{let _=ctx.run(RawInput{screen_rect:Some(screen),..Default::default()},|ctx|{
    extent[0]=Area::new(Id::new(("r9-left",width as i32))).fixed_pos(pos2(TOOL_PANEL_SIDE,top)).movable(false).show(ctx,|ui|{toolbar_card(ctx).show(ui,|ui|{ui.spacing_mut().item_spacing=Vec2::ZERO;ui.set_width(TOOL_CONTENT_SIZE);for _ in 0..19{icon_button(ui,"Pen","",false,vec2(TOOL_CONTENT_SIZE,row));}});}).response.rect;
    extent[1]=Area::new(Id::new(("r9-pencil",width as i32))).anchor(Align2::CENTER_BOTTOM,vec2(center-width/2.,-TOOL_PANEL_BOTTOM)).show(ctx,|ui|{toolbar_card(ctx).show(ui,|ui|{ui.spacing_mut().item_spacing=vec2(3.,0.);ui.horizontal_centered(|ui|{for _ in 0..6{marker(ui,Color32::BLACK,false,false,40.*ratio);}ui.separator();ui.allocate_exact_size(vec2(112.*ratio,34.),Sense::hover());ui.allocate_exact_size(vec2(195.*ratio,34.),Sense::hover());ui.separator();ui.allocate_exact_size(vec2(123.*ratio,30.),Sense::hover());});});}).response.rect;
    extent[2]=Area::new(Id::new(("r9-zoom",width as i32))).anchor(Align2::RIGHT_BOTTOM,vec2(-TOOL_PANEL_SIDE,-TOOL_PANEL_BOTTOM)).show(ctx,|ui|{toolbar_card(ctx).show(ui,|ui|{ui.horizontal_centered(|ui|{icon_button(ui,"ZoomOut","",false,vec2(40.,TOOL_CONTENT_SIZE));ui.allocate_exact_size(vec2(ZOOM_FIELD_W,ZOOM_FIELD_H),Sense::hover());icon_button(ui,"ZoomIn","",false,vec2(40.,TOOL_CONTENT_SIZE));ui.separator();icon_button(ui,"Full","",false,vec2(40.,TOOL_CONTENT_SIZE));});});}).response.rect;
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
