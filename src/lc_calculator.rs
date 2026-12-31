//! Ideal LC math reference, entirely local. The plotted voltage is across
//! an inductor at resonance, not the voltage across the full series LC.
use egui::*;
use crate::ui::{palette,card_for,bottom_font,toolbar_gradient_shape};
use std::f64::consts::{TAU,FRAC_PI_2};

const FREQ:&[(&str,f64)]=&[("Гц",1.),("кГц",1e3),("МГц",1e6),("ГГц",1e9),("ТГц",1e12)];
const INDUCT:&[(&str,f64)]=&[("Гн",1.),("мГн",1e-3),("мкГн",1e-6),("нГн",1e-9),("пГн",1e-12)];
const CAP:&[(&str,f64)]=&[("Ф",1.),("мФ",1e-3),("мкФ",1e-6),("нФ",1e-9),("пФ",1e-12)];
const FIELDS:[&[(&str,f64)];3]=[FREQ,INDUCT,CAP];
const NAMES:[&str;3]=["Частота F","Индуктивность L","Ёмкость C"];
const TARGETS:[&str;3]=["Частоту F","Индуктивность L","Ёмкость C"];
const PHASE_MAX:f64=360.;
fn valid_step(s:&str)->Option<u32>{s.trim().parse::<u32>().ok().filter(|v|(1..=360).contains(v))}

/// UI text is intentionally independent of the full-precision SI value.
 /// When the user changes text, the exact cached value is invalidated;
 /// automatic conversions or committed edits never feed rounded text back
 /// through the numerical model.
#[derive(Clone,Debug)]
struct NumericInput{text:String,exact:Option<(String,f64)>}
impl NumericInput{
 fn new(text:&str)->Self{Self{text:text.into(),exact:None}}
 fn si(&self,scale:f64)->Option<f64>{
  if let Some((shown,exact))=&self.exact{if shown==&self.text{return positive_finite(*exact)}}
  positive(&self.text).and_then(|v|positive_finite(v*scale))
 }
 fn set_si(&mut self,si:f64,scale:f64){
  self.text=compact(si/scale);
  self.exact=positive_finite(si).map(|v|(self.text.clone(),v));
 }
 fn invalidate(&mut self){self.exact=None;}
 fn commit(&mut self,scale:f64){
  if let Some(si)=self.si(scale){self.set_si(si,scale)}else{self.invalidate()}
 }
 fn clear(&mut self){self.text.clear();self.invalidate();}
}
#[derive(Clone,Debug)]
struct Value{number:NumericInput,unit:usize}
impl Value{
 fn new(input:&str,unit:usize)->Self{Self{number:NumericInput::new(input),unit}}
 fn si(&self,units:&[(&str,f64)])->Option<f64>{self.number.si(units[self.unit].1)}
 fn set_si(&mut self,units:&[(&str,f64)],v:f64){self.number.set_si(v,units[self.unit].1)}
 fn change_unit(&mut self,units:&[(&str,f64)],unit:usize){
  let si=self.si(units);self.unit=unit;
  if let Some(v)=si{self.set_si(units,v)}else{self.number.invalidate()}
 }
 fn commit(&mut self,units:&[(&str,f64)]){self.number.commit(units[self.unit].1)}
}
fn positive(v:&str)->Option<f64>{positive_finite(v.trim().replace(',',".").parse::<f64>().ok()?)}
fn positive_finite(v:f64)->Option<f64>{(v.is_finite()&&v>0.).then_some(v)}
/// Every rendered numeric readout uses a decimal point and no more than
 /// two fractional digits; scientific notation preserves tiny/huge values.
fn compact(v:f64)->String{
 if !v.is_finite(){return "—".into()}
 let abs=v.abs();
 if abs>=1e9||abs>0.&&abs<0.01{return format!("{v:.2e}")}
 let mut s=format!("{v:.2}");
 if s.contains('.') {while s.ends_with('0'){s.pop();}if s.ends_with('.') {s.pop();}}
 if s=="-0"{s="0".into()}s
}
fn si(v:f64,scales:&[(&str,f64)])->String{
 if !v.is_finite(){return "—".into()}
 let i=scales.iter().rposition(|(_,s)|v.abs()>=*s).unwrap_or(0);
 format!("{} {}",compact(v/scales[i].1),scales[i].0)
}
const TIME:&[(&str,f64)]=&[("пс",1e-12),("нс",1e-9),("мкс",1e-6),("мс",1e-3),("с",1.)];
const OHM:&[(&str,f64)]=&[("мкОм",1e-6),("мОм",1e-3),("Ом",1.),("кОм",1e3),("МОм",1e6),("ГОм",1e9)];
const AMP:&[(&str,f64)]=&[("нА",1e-9),("мкА",1e-6),("мА",1e-3),("А",1.),("кА",1e3)];
const VAR:&[(&str,f64)]=&[("мквар",1e-6),("мвар",1e-3),("вар",1.),("квар",1e3),("Мвар",1e6)];
const ENERGY:&[(&str,f64)]=&[("пДж",1e-12),("нДж",1e-9),("мкДж",1e-6),("мДж",1e-3),("Дж",1.),("кДж",1e3),("МДж",1e6)];
fn frequency(v:f64)->String{si(v,FREQ)}
fn actual(v:f64,unit:&str)->String{format!("{} {unit}",compact(v))}
/// Keep the familiar microsecond readout for normal LC values; unusually
/// small or large times use a compact physical unit instead of overflow.
fn cursor_time(t:f64)->String{
 let micros=t*1e6;
 if t==0.||(micros.is_finite()&&(0.01..1e9).contains(&micros)){format!("{} мкс",compact(micros))}else{si(t,TIME)}
}
fn cursor_time_phase(t:f64,deg:f64)->String{format!("{} / {}°",cursor_time(t),compact(deg))}


#[derive(Clone,Copy,Debug)]
struct ResultData{f:f64,l:f64,c:f64,period:f64,xl:f64,xc:f64,urms:f64,upeak:f64,irms:f64,ipeak:f64,q:f64,energy:f64,ratio:f64}
impl ResultData{
 fn values(self)->[f64;3]{[self.f,self.l,self.c]}
 fn at(self,degrees:f64)->(f64,f64,f64,f64){
  let theta=degrees.to_radians();let t=degrees/360.*self.period;
  let clean=|v:f64|if v.abs()<1e-14{0.}else{v};
  let u=self.upeak*clean(theta.sin());let i=self.ipeak*clean((theta-FRAC_PI_2).sin());
  (t,u,i,u*i)
 }
}
fn solve(target:usize,values:[Option<f64>;3],voltage:f64,is_rms:bool,real_power:f64)->Option<ResultData>{
 if target>2{return None}
 let mut v=[0.;3];for k in 0..3{if k!=target{v[k]=positive_finite(values[k]?)?}}
 // Log-domain computation avoids intermediate under/overflow for valid
 // combinations of entered units. All outputs still must be finite.
 v[target]=match target{
  0=>(-TAU.ln()-0.5*(v[1].ln()+v[2].ln())).exp(),
  1=>(-2.*(TAU.ln()+v[0].ln())-v[2].ln()).exp(),
  2=>(-2.*(TAU.ln()+v[0].ln())-v[1].ln()).exp(),_=>unreachable!()
 };
 let [f,l,c]=v;let omega=TAU*f;let period=1./f;
 let (upeak,urms)=if is_rms{(voltage*std::f64::consts::SQRT_2,voltage)}else{(voltage,voltage/std::f64::consts::SQRT_2)};
 let xl=omega*l;let xc=1./(omega*c);let irms=urms/xl;let ipeak=irms*std::f64::consts::SQRT_2;
 let q=urms*irms;let energy=0.5*c*upeak*upeak;let ratio=q/real_power;
 // Require representable positive values, including the plotted peak
 // power. Reject numeric overflow/underflow instead of showing stale data.
 if [f,l,c,omega,period,upeak,urms,xl,xc,irms,ipeak,q,energy,real_power,ratio,upeak*ipeak].iter().any(|&n|positive_finite(n).is_none()){return None}
 Some(ResultData{f,l,c,period,xl,xc,urms,upeak,irms,ipeak,q,energy,ratio})
}

// Delay only the live text paint until the two lower frame bottoms have
// been equalized. The actual glyph bounds then define the optical center.
struct ReadoutColumn{x:f32,title:std::sync::Arc<Galley>,value:std::sync::Arc<Galley>,color:Color32}
struct ReadoutCard{card:egui::containers::frame::Prepared,columns:Vec<ReadoutColumn>}
const READOUT_VALUE_SIZE:f32=19.;
const READOUT_ROW_GAP:f32=6.;
/// LC-only, quieter gradient sampled from the user's unmarked screenshot
/// neighborhoods: upper (252,252,253), lower (246,248,250).
fn lc_gradient_at(ctx:&Context,t:f32)->Color32{
 let (top,bottom)=if ctx.style().visuals.dark_mode{([37u8,45,56],[35u8,42,53])}else{([252u8,252,253],[246u8,248,250])};
 let t=t.clamp(0.,1.);let mix=|i:usize|(top[i] as f32+(bottom[i] as f32-top[i] as f32)*t).round() as u8;
 Color32::from_rgb(mix(0),mix(1),mix(2))
}
fn lc_gradient_shape(ctx:&Context,rect:Rect,rounding:Rounding)->Shape{
 let mut shape=toolbar_gradient_shape(ctx,rect,rounding,false);
 if let Shape::Mesh(mesh)=&mut shape{
  for v in &mut mesh.vertices{if v.color.a()==255{v.color=lc_gradient_at(ctx,(v.pos.y-rect.top())/rect.height());}}
 }
 shape
}


pub struct LcCalculator{
 target:usize,values:[Value;3],voltage:NumericInput,rms:bool,power:NumericInput,snap:bool,step:String,cursor_deg:f64,
 panel:Rect,graph:Rect,scroll_needed:bool,#[cfg(test)] input_rects:[Rect;6]
}
impl Default for LcCalculator{fn default()->Self{Self{
 target:1,values:[Value::new("50",1),Value::new("101.321",2),Value::new("100",3)],
 voltage:NumericInput::new("220"),rms:false,power:NumericInput::new("3"),snap:false,step:"5".into(),cursor_deg:90.,panel:Rect::NOTHING,graph:Rect::NOTHING,scroll_needed:false,#[cfg(test)] input_rects:[Rect::NOTHING;6]
}}}
impl LcCalculator{
 /// Last displayed complete floating window, including its title bar.
 pub fn rect(&self)->Rect{self.panel}
 pub fn panel_rect(&self)->Option<Rect>{self.panel.is_positive().then_some(self.panel)}
 /// Prevent board shortcuts only while one of the calculator's real
 /// numeric text fields owns keyboard focus.
 pub fn has_input_focus(&self,ctx:&Context)->bool{
  ctx.memory(|mem|mem.focused().is_some_and(Self::is_input_id))
 }
 fn is_input_id(id:Id)->bool{
  (0usize..3).any(|i|id==Id::new(("lc-value",i)))||["lc-voltage","lc-power","lc-snap-step"].iter().any(|name|id==Id::new(*name))
 }
 fn normalize_inputs(&mut self){for i in 0..3{if i!=self.target{self.values[i].commit(FIELDS[i]);}}self.voltage.commit(1.);self.power.commit(1.);}
 fn clear_input_focus(&self,ctx:&Context){
  ctx.memory_mut(|m|{if let Some(id)=m.focused().filter(|id|Self::is_input_id(*id)){m.surrender_focus(id);}});
 }
 fn compute(&self)->Result<ResultData,&'static str>{
  let values=std::array::from_fn(|i|self.values[i].si(FIELDS[i]));
  for i in 0..3{if i!=self.target&&values[i].is_none(){return Err("Введите положительные конечные F, L или C.")}}
  let voltage=self.voltage.si(1.).ok_or("Введите положительное напряжение.")?;
  let power=self.power.si(1.).ok_or("Введите положительную измеренную мощность P.")?;
  solve(self.target,values,voltage,self.rms,power).ok_or("Числа слишком малы или велики для расчёта.")
 }
 fn change_target(&mut self,next:usize){
  if next==self.target{return}
  let old=self.target;
  if let Ok(r)=self.compute(){self.values[old].set_si(FIELDS[old],r.values()[old]);}else{self.values[old].number.clear();}
  self.target=next;
 }
 fn phase(&self,phase:f64)->f64{
  let limit=PHASE_MAX;
  let p=phase.clamp(0.,limit);
  if self.snap{if let Some(s)=valid_step(&self.step){let s=s as f64;return (p/s).round().mul_add(s,0.).clamp(0.,limit)}}p
 }
 fn section(ui:&mut Ui,label:&str){let pal=palette(ui.ctx());ui.horizontal(|ui|{ui.spacing_mut().item_spacing.x=0.;ui.add_space(5.);ui.label(RichText::new(label).font(bottom_font(12.5)).color(pal.blue));});}
 fn number_edit(ui:&mut Ui,text:&mut String,id:Id,width:f32,size:f32,editable:bool)->Response{
  let pal=palette(ui.ctx());let dark=ui.visuals().dark_mode;
  let border=if dark{Color32::from_rgb(74,85,101)}else{Color32::from_rgb(185,196,208)};
  let fill=if dark{if editable{Color32::from_rgb(30,37,47)}else{Color32::from_rgb(39,49,61)}}else if editable{Color32::WHITE}else{Color32::from_rgb(237,243,250)};
  let ink=if editable{pal.ink}else{pal.blue};
  ui.scope(|ui|{
   let visuals=ui.visuals_mut();
   visuals.extreme_bg_color=fill;
   visuals.selection.stroke=Stroke::new(1.2_f32,pal.blue);
   for w in [&mut visuals.widgets.inactive,&mut visuals.widgets.hovered,&mut visuals.widgets.active,&mut visuals.widgets.noninteractive]{
    w.bg_fill=fill;w.weak_bg_fill=fill;w.bg_stroke=Stroke::new(0.85_f32,border);w.rounding=Rounding::same(6.);w.fg_stroke.color=ink;
   }
   visuals.widgets.hovered.bg_stroke=Stroke::new(1.0_f32,border);
   visuals.widgets.active.bg_stroke=Stroke::new(1.2_f32,pal.blue);
   ui.add(TextEdit::singleline(text).id(id).desired_width(width).font(FontId::proportional(size)).text_color(ink).interactive(editable))
  }).inner
 }
 fn field_row(&mut self,ui:&mut Ui,i:usize){
  let computed=self.target==i;
  let derived=if computed{self.compute().ok().map(|r|compact(r.values()[i]/FIELDS[i][self.values[i].unit].1))}else{None};
  let colors=palette(ui.ctx());ui.label(RichText::new(NAMES[i]).size(12.5).color(colors.soft));
  ui.horizontal(|ui|{
   let width=(ui.available_width()-83.).max(82.);
   if computed{
    // A calculated field never reuses a stale previously valid string.
    let mut value=derived.unwrap_or_else(||"—".into());
    let resp=Self::number_edit(ui,&mut value,Id::new(("lc-derived",i)),width,14.,false);
    resp.on_hover_text("Вычисляемая величина");
   }else{let response=Self::number_edit(ui,&mut self.values[i].number.text,Id::new(("lc-value",i)),width,14.,true).on_hover_text("Положительное число; можно использовать запятую или научную запись");#[cfg(test)]{self.input_rects[i]=response.rect;}if response.changed(){self.values[i].number.invalidate();}if response.lost_focus(){self.values[i].commit(FIELDS[i]);}}
   let old=self.values[i].unit;let mut new=old;
   ComboBox::from_id_salt(("lc-unit",i)).width(69.).selected_text(FIELDS[i][old].0).show_ui(ui,|ui|{
    for (n,(label,_)) in FIELDS[i].iter().enumerate(){ui.selectable_value(&mut new,n,*label);}
   });
   if new!=old{
    if !computed{self.values[i].change_unit(FIELDS[i],new)}else{self.values[i].unit=new;}
   }
  });
 }
 fn small_card_frame(ui:&Ui)->Frame{
  let t=palette(ui.ctx());Frame::none().fill(t.bg).stroke(Stroke::new(0.75_f32,t.outline)).rounding(12.).inner_margin(Margin::same(8.))
 }
 /// Paint two natural cards after both were allocated. The shared row
 /// height equals the taller card, so both outer edges meet exactly
 /// without extra allocation, feedback loops or a delayed frame.
 fn paint_frame_pair(ui:&Ui,left:&mut egui::containers::frame::Prepared,right:&mut egui::containers::frame::Prepared){
  let bottom=left.content_ui.min_rect().bottom().max(right.content_ui.min_rect().bottom());
  for card in [left,right]{
   let mut rect=card.content_ui.min_rect();rect.max.y=bottom;
   card.content_ui.expand_to_include_rect(rect);card.paint(ui);
  }
 }
 fn paint_aligned_cards(ui:&Ui,mut left:egui::containers::frame::Prepared,mut right:ReadoutCard){
  Self::paint_frame_pair(ui,&mut left,&mut right.card);
  // Center the *visible two-row union* in the final aligned card,
  // rather than centering each column's advance box or its old slot.
  // Both rows use a common center; the numeric row remains stable
  // when an individual value is scaled to fit its column.
  let title_h=right.columns.iter().map(|c|c.title.mesh_bounds.height()).fold(0.,f32::max);
  let value_h=right.columns.iter().map(|c|c.value.mesh_bounds.height()).fold(0.,f32::max);
  let center=right.card.content_ui.min_rect().center().y;
  let title_y=center-(READOUT_ROW_GAP+value_h)*0.5;
  let value_y=center+(READOUT_ROW_GAP+title_h)*0.5;
  let p=right.card.content_ui.painter();
  for column in right.columns{
   p.galley(pos2(column.x,title_y)-column.title.mesh_bounds.center().to_vec2(),column.title,column.color);
   p.galley(pos2(column.x,value_y)-column.value.mesh_bounds.center().to_vec2(),column.value,column.color);
  }
 }
 fn inputs(&mut self,ui:&mut Ui)->egui::containers::frame::Prepared{
  let mut card=Self::small_card_frame(ui).begin(ui);{let ui=&mut card.content_ui;
   Self::section(ui,"КОНТУР");
   ui.label(RichText::new("Вычислить").size(12.5).color(palette(ui.ctx()).soft));
   let mut next=self.target;
   ComboBox::from_id_salt("lc-target").width(ui.available_width()-4.).selected_text(TARGETS[self.target]).show_ui(ui,|ui|{
    for (i,label) in TARGETS.iter().enumerate(){ui.selectable_value(&mut next,i,*label);}
   });self.change_target(next);
   for i in 0..3{self.field_row(ui,i);}
   ui.add_space(2.);ui.separator();Self::section(ui,"НАПРЯЖЕНИЕ И МОЩНОСТЬ");
   ui.label(RichText::new("Напряжение на L, В").size(12.5).color(palette(ui.ctx()).soft));
   ui.horizontal(|ui|{
    let width=(ui.available_width()-103.).max(70.);let response=Self::number_edit(ui,&mut self.voltage.text,Id::new("lc-voltage"),width,14.,true);#[cfg(test)]{self.input_rects[3]=response.rect;}if response.changed(){self.voltage.invalidate();}if response.lost_focus(){self.voltage.commit(1.);}
    ComboBox::from_id_salt("lc-rms").width(92.).selected_text(if self.rms{"RMS"}else{"Амплитуда"}).show_ui(ui,|ui|{
     ui.selectable_value(&mut self.rms,false,"Амплитуда");ui.selectable_value(&mut self.rms,true,"RMS");
    });
   });
   ui.label(RichText::new("Измеренная реальная P, Вт").size(12.5).color(palette(ui.ctx()).soft));
   let width=ui.available_width()-4.;let response=Self::number_edit(ui,&mut self.power.text,Id::new("lc-power"),width,14.,true);#[cfg(test)]{self.input_rects[4]=response.rect;}if response.changed(){self.power.invalidate();}if response.lost_focus(){self.power.commit(1.);}
  }
  card.allocate_space(ui);card
 }
 /// Heading and rows share the same measured visible left edge;
 /// values use the matching right inset, not an advance-box edge.
 fn result_row(ui:&mut Ui,name:&str,value:&str,color:Color32){
  const INSET:f32=5.;const LABEL_GAP:f32=6.;
  let p=ui.painter();let width=ui.available_width().max(1.);
  let label=p.layout_no_wrap(name.to_owned(),FontId::proportional(12.2),palette(ui.ctx()).soft);
  let max_value_w=(width-2.*INSET-LABEL_GAP-label.mesh_bounds.width()).max(1.);
  let mut size=13.;let mut g=p.layout_no_wrap(value.to_owned(),bottom_font(size),color);
  for _ in 0..3{if g.mesh_bounds.width()<=max_value_w{break}size*=((max_value_w-0.1).max(0.9)/g.mesh_bounds.width()).min(0.99);g=p.layout_no_wrap(value.to_owned(),bottom_font(size),color);}
  let height=label.size().y.max(g.size().y);let (r,_)=ui.allocate_exact_size(vec2(width,height),Sense::hover());
  ui.painter().galley(pos2(r.left()+INSET-label.mesh_bounds.left(),r.center().y-label.mesh_bounds.center().y),label,palette(ui.ctx()).soft);
  ui.painter().galley(pos2(r.right()-INSET-g.mesh_bounds.right(),r.center().y-g.mesh_bounds.center().y),g,color);
 }
 fn results(&self,ui:&mut Ui,result:Result<ResultData,&'static str>)->egui::containers::frame::Prepared{
  let pal=palette(ui.ctx());
  let mut card=Self::small_card_frame(ui).begin(ui);{let ui=&mut card.content_ui;
   let heading=ui.painter().layout_no_wrap("РЕЗУЛЬТАТЫ".to_owned(),bottom_font(12.5),pal.blue);
   let (r,_)=ui.allocate_exact_size(vec2(ui.available_width(),heading.size().y),Sense::hover());
   ui.painter().galley(pos2(r.left()+5.-heading.mesh_bounds.left(),r.center().y-heading.mesh_bounds.center().y),heading,pal.blue);
   let label=|value:Option<String>|value.unwrap_or_else(||"—".into());
   let r=result.ok();
   for (name,v) in [("Частота F",r.map(|x|frequency(x.f))),("Период T",r.map(|x|si(x.period,TIME))),("Реакт. сопротивление L",r.map(|x|si(x.xl,OHM)))]{
    Self::result_row(ui,name,&label(v),pal.ink);
   }
   if let Err(e)=result{ui.label(RichText::new(e).size(12.).color(if ui.visuals().dark_mode{Color32::LIGHT_RED}else{Color32::from_rgb(182,40,48)}));}
  }
  card.allocate_space(ui);card
 }
 /// A single optical line in the graph header. Use the remaining
 /// actual header width, preserving the result's natural proportions.
 fn ratio_readout(&self,ui:&mut Ui,result:Option<ResultData>,available:f32){
  let pal=palette(ui.ctx());let gap=8.;let inset=5.;
  let caption=Self::readout_galley(ui,"ОТНОШЕНИЕ |Q| / P",12.,pal.soft,(available*0.65-inset).max(1.));
  let value=result.map(|x|format!("{}×",compact(x.ratio))).unwrap_or_else(||"—".into());
  let value=Self::readout_galley(ui,&value,22.,pal.blue,(available-caption.mesh_bounds.width()-gap-inset).max(1.));
  let width=(inset+caption.mesh_bounds.width()+gap+value.mesh_bounds.width()).min(available);
  let height=caption.mesh_bounds.height().max(value.mesh_bounds.height()).max(ui.spacing().interact_size.y)+2.;
  let (r,response)=ui.allocate_exact_size(vec2(width,height),Sense::hover());
  let x=r.left()+inset;
  ui.painter().galley(pos2(x-caption.mesh_bounds.left(),r.center().y-caption.mesh_bounds.center().y),caption.clone(),pal.soft);
  ui.painter().galley(pos2(x+caption.mesh_bounds.width()+gap-value.mesh_bounds.left(),r.center().y-value.mesh_bounds.center().y),value,pal.blue);
  response.on_hover_text("Модуль реактивной мощности одной ветви, делённый на измеренную реальную мощность P. Не КПД.");
 }
 fn snap_controls(&mut self,ui:&mut Ui){
  ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
   ui.label("°");let response=Self::number_edit(ui,&mut self.step,Id::new("lc-snap-step"),43.,13.,true).on_hover_text("Шаг привязки — целое число от 1 до 360 градусов");#[cfg(test)]{self.input_rects[5]=response.rect;}let _=response;
   ui.checkbox(&mut self.snap,"Привязка");
  });
 }
 fn graph_controls(&mut self,ui:&mut Ui){
  let pal=palette(ui.ctx());let width=ui.available_width();
  // Right controls reserve actual caption size, checkbox and edit
  // footprints. Desktop uses one row; very small windows stack instead
  // of hiding, overlapping, or shrinking controls beyond readability.
  let snap_caption=ui.painter().layout_no_wrap("Привязка".into(),FontId::proportional(14.),pal.ink).size().x;
  let snap_width=snap_caption+125.;
  if width>=snap_width+175.{
   ui.horizontal(|ui|{
    self.ratio_readout(ui,self.compute().ok(),(width-snap_width).max(1.));
    self.snap_controls(ui);
   });
  }else{
   self.ratio_readout(ui,self.compute().ok(),width);
   ui.horizontal(|ui|self.snap_controls(ui));
  }
  if self.snap&&valid_step(&self.step).is_none(){ui.label(RichText::new("Шаг 1–360°: привязка временно отключена").size(11.5).color(pal.soft));}self.cursor_deg=self.phase(self.cursor_deg);
 }
 fn plot_colors(dark:bool)->[Color32;3]{
  if dark{[Color32::from_rgb(70,235,151),Color32::from_rgb(255,202,78),Color32::from_rgb(238,243,255)]}else{[Color32::from_rgb(20,150,90),Color32::from_rgb(190,125,0),Color32::from_rgb(57,70,93)]}
 }
 fn graph_panel(&mut self,ui:&mut Ui,result:Option<ResultData>,height:f32){
  let pal=palette(ui.ctx());let dark=ui.visuals().dark_mode;let colors=Self::plot_colors(dark);
  let (outer,response)=ui.allocate_exact_size(vec2(ui.available_width().max(100.),height),Sense::click_and_drag());
  let p=ui.painter().with_clip_rect(outer);
  p.rect_filled(outer,10.,pal.panel);
  let plot=Rect::from_min_max(outer.left_top()+vec2(42.,14.),outer.right_bottom()-vec2(15.,42.));self.graph=plot;
  if plot.width()<10.||plot.height()<10.{return}
  let xmax=PHASE_MAX;
  let coord=|phase:f64,y:f64|pos2(plot.left()+plot.width()*(phase/xmax) as f32,plot.center().y-plot.height()*0.45*y as f32);
  if result.is_some(){
   if response.hovered()||response.dragged(){if let Some(q)=ui.ctx().input(|i|i.pointer.interact_pos().or(i.pointer.hover_pos())){if plot.contains(q)||response.dragged(){self.cursor_deg=self.phase(((q.x-plot.left())/plot.width()) as f64*xmax);}}}
  }
  for y in [-1.,-0.5,0.,0.5,1.]{
   let at=coord(0.,y);p.line_segment([pos2(plot.left(),at.y),pos2(plot.right(),at.y)],Stroke::new(if y==0.{1.1_f32}else{0.7_f32},if y==0.{pal.soft}else{pal.grid}));
   p.text(pos2(plot.left()-8.,at.y),Align2::RIGHT_CENTER,compact(y),FontId::proportional(11.),pal.soft);
  }
  let count=8; // one period at 45-degree grid steps
  let major=2;
  for n in 0..=count{
   let deg=xmax*n as f64/count as f64;let x=coord(deg,0.).x;
   p.line_segment([pos2(x,plot.top()),pos2(x,plot.bottom())],Stroke::new(if n%major==0{1.0_f32}else{0.65_f32},if n%major==0{pal.outline.gamma_multiply(1.4)}else{pal.grid}));
   if n%major==0{
    let align=if n==0{Align2::LEFT_TOP}else if n==count{Align2::RIGHT_TOP}else{Align2::CENTER_TOP};
    p.text(pos2(x,plot.bottom()+5.),align,format!("{deg:.0}°"),FontId::proportional(11.5),pal.soft);
    if let Some(r)=result{p.text(pos2(x,plot.bottom()+21.),align,format!("{} мкс",compact(deg/360.*r.period*1e6)),FontId::proportional(11.),pal.soft);}
   }
  }
  p.rect_stroke(plot,0.,Stroke::new(0.8_f32,pal.outline));
  if result.is_some(){
   let samples=(plot.width()*ui.ctx().pixels_per_point()).ceil().clamp(360.,2048.) as usize;
   // Three normalized traces, each has full-scale amplitude 1. The
   // instantaneous power is p/Q = 2 sin(theta) sin(theta-pi/2).
   let wave=|theta:f64,k:usize|match k{0=>theta.sin(),1=>(theta-FRAC_PI_2).sin(),_=>-(2.*theta).sin()};
   for k in 0..3{
    let pts:Vec<_>=(0..=samples).map(|i|{let x=xmax*i as f64/samples as f64;coord(x,wave(x.to_radians(),k))}).collect();
    p.add(Shape::line(pts,Stroke::new(1.8_f32,colors[k])));
   }
   let x=coord(self.cursor_deg,0.).x;
   p.line_segment([pos2(x,plot.top()),pos2(x,plot.bottom())],Stroke::new(1.2_f32,pal.blue));
   for k in 0..3{p.circle_filled(coord(self.cursor_deg,wave(self.cursor_deg.to_radians(),k)),3.8,colors[k]);}
  } else {
   p.text(plot.center(),Align2::CENTER_CENTER,"Введите корректные параметры",FontId::proportional(15.),pal.soft);
  }
 }
 /// A real single-line galley, fitted only if its visible ink is wider
 /// than the allocated column. Uniform font scaling preserves the actual
 /// font proportions; no truncation, wrap, or stretched digits.
 fn readout_galley(ui:&Ui,text:&str,nominal:f32,color:Color32,width:f32)->std::sync::Arc<Galley>{
  let p=ui.painter();let target=(width-4.).max(1.);
  let mut font_size=nominal;let mut galley=p.layout_no_wrap(text.to_owned(),bottom_font(font_size),color);
  for _ in 0..4{
   if galley.mesh_bounds.width()<=target{break}
   font_size*=((target-0.1).max(0.9)/galley.mesh_bounds.width()).min(0.99);
   galley=p.layout_no_wrap(text.to_owned(),bottom_font(font_size),color);
  }
  galley
 }
 fn cursor_readout(&self,ui:&mut Ui,result:Option<ResultData>)->ReadoutCard{
  let mut columns=Vec::with_capacity(4);
  let p=palette(ui.ctx());let colors=Self::plot_colors(ui.visuals().dark_mode);
  let mut card=Self::small_card_frame(ui).begin(ui);{let ui=&mut card.content_ui;
   let labels=["ВРЕМЯ / ФАЗА","НАПРЯЖЕНИЕ U","ТОК I","МОЩНОСТЬ p(t)"];
   let values=result.map(|r|r.at(self.cursor_deg));
   let v=if let Some((t,u,i,p))=values{[cursor_time_phase(t,self.cursor_deg),actual(u,"В"),actual(i,"А"),actual(p,"Вт")]}else{std::array::from_fn(|_|"—".to_owned())};
   let gap=ui.spacing().item_spacing.x;let usable=(ui.available_width()-3.*gap).max(4.);
   // Reserve the maximum plausible time/phase ink independently of cursor
   // movement. Sample the actual period and formatting boundaries; replace
   // digits with the widest measured digit in this real font. Values that
   // still exceed the reserve (e.g. scientific extremes) fit naturally.
   let period=result.map(|r|r.period).unwrap_or(0.);
   let cache_id=Id::new("lc-time-phase-reserve");let key=(period.to_bits(),ui.ctx().pixels_per_point().to_bits());
   let cached=ui.ctx().data(|d|d.get_temp::<((u64,u32),f32)>(cache_id));
   let reserve=if let Some((_,width))=cached.filter(|(k,_)|*k==key){width}else{
    let nominal=bottom_font(READOUT_VALUE_SIZE);
    let measure=|text:&str|ui.fonts(|f|f.layout_no_wrap(text.to_owned(),nominal.clone(),Color32::WHITE).mesh_bounds.width());
    let widest_digit=(0..=9).map(|n|char::from(b'0'+n)).max_by(|a,b|measure(&a.to_string()).total_cmp(&measure(&b.to_string()))).unwrap_or('8');
    let mut reserve=measure(&format!("{widest_digit}{widest_digit}.{widest_digit}{widest_digit} мкс / {widest_digit}{widest_digit}{widest_digit}.{widest_digit}{widest_digit}°"));
    if let Some(r)=result{
     let mut samples=vec![0.,r.period,r.period*0.99999,r.period*0.5,r.period*0.1,r.period*0.01,r.period*0.001];
     for exp in -18..=18{let boundary=10f64.powi(exp);for t in [boundary,boundary*0.99999]{if t<=r.period{samples.push(t)}}}
     for time in samples{let text=cursor_time_phase(time,359.99).chars().map(|c|if c.is_ascii_digit(){widest_digit}else{c}).collect::<String>();reserve=reserve.max(measure(&text));}
    }
    ui.ctx().data_mut(|d|d.insert_temp(cache_id,(key,reserve)));reserve
   };
   let first=(reserve+8.).max(usable/4.).min(usable*0.43);
   let rest=(usable-first)/3.;
   let widths=[first,rest,rest,rest];
   ui.horizontal_top(|ui|{for (idx,label)in labels.into_iter().enumerate(){
    let color=if idx==0{p.blue}else{colors[idx-1]};let width=widths[idx];
    let (slot,_)=ui.allocate_exact_size(vec2(width,44.),Sense::hover());
    let title=Self::readout_galley(ui,label,11.5,color,width);
    let value=Self::readout_galley(ui,&v[idx],READOUT_VALUE_SIZE,color,width);
    columns.push(ReadoutColumn{x:slot.center().x,title,value,color});
   }});
  }
  card.allocate_space(ui);ReadoutCard{card,columns}
 }
 pub fn show(&mut self,ctx:&Context,open:&mut bool){
  if !*open{self.panel=Rect::NOTHING;self.graph=Rect::NOTHING;self.normalize_inputs();self.clear_input_focus(ctx);return}
  let screen=ctx.screen_rect();let w=(screen.width()-60.).clamp(480.,990.);let h=(screen.height()-100.).max(280.);
  let pos=pos2((screen.center().x-w/2.).max(screen.left()+8.),(screen.center().y-300.).max(screen.top()+64.));
  let frame=card_for(ctx).inner_margin(Margin::same(13.));
  let window_id=Id::new("whiteboard-lc-calculator");
  // Window owns its native egui drag/close/title and frame layout. Reserve
  // a background paint slot on that same layer, then fill it with the
  // actual final window rectangle after layout. On the first sizing
  // frame retain the original solid card so no lone gradient flashes.
  let gradient=self.panel.is_positive().then(||{
   let painter=ctx.layer_painter(LayerId::new(Order::Foreground,window_id));
   let slot=painter.add(Shape::Noop);(painter,slot)
  });
  let window_frame=if gradient.is_some(){frame.fill(Color32::TRANSPARENT).shadow(Default::default())}else{frame};
  let window=Window::new("").id(window_id).order(Order::Foreground).default_pos(pos).default_width(w).default_height(h.min(420.)).max_height(h).constrain_to(screen.shrink(4.)).movable(true).resizable(false).collapsible(false).frame(window_frame).open(open);
  let shown=window.show(ctx,|ui|{
   ui.spacing_mut().item_spacing=vec2(7.,2.);
   // Native egui title bar provides drag and close. Keep the worksheet
   // itself laid out as a compact left column and wide right graph.
   let scrolling=ScrollArea::vertical().max_height(h-24.).auto_shrink([false,true]).show(ui,|ui|{
    ui.set_width(w-26.);
    let left=(w*0.30).clamp(233.,288.);let right=(w-26.-left-10.).max(160.);
    // Lay out the upper row first, matching graph height to the
    // measured input card while retaining a readable plot. The lower
    // row starts at one common y position, with one common row gap.
    let (mut input_card,mut graph_card,left,right)=ui.horizontal_top(|ui|{
     let inputs=ui.allocate_ui_with_layout(vec2(left,0.),Layout::top_down(Align::Min),|ui|{
      ui.set_width(left);self.inputs(ui)
     });
     let input_bottom=inputs.inner.content_ui.min_rect().bottom();
     let graph=ui.allocate_ui_with_layout(vec2(right,0.),Layout::top_down(Align::Min),|ui|{
      ui.set_width(right);let mut card=Self::small_card_frame(ui).begin(ui);{
       let ui=&mut card.content_ui;self.graph_controls(ui);
       let height=(input_bottom-ui.next_widget_position().y).clamp(180.,(h*0.51).clamp(180.,302.));
       self.graph_panel(ui,self.compute().ok(),height);
      }
      card.allocate_space(ui);card
     });
     // Reuse actual occupied column widths for the second row; native
     // font/widget minimums may make one column slightly wider than its
     // requested width.
     (inputs.inner,graph.inner,inputs.response.rect.width(),graph.response.rect.width())
    }).inner;
    Self::paint_frame_pair(ui,&mut input_card,&mut graph_card);
    ui.add_space(4.);
    let (result_card,readout_card)=ui.horizontal_top(|ui|{
     let left_card=ui.allocate_ui_with_layout(vec2(left,0.),Layout::top_down(Align::Min),|ui|{
      ui.set_width(left);self.results(ui,self.compute())
     });
     let right_card=ui.allocate_ui_with_layout(vec2(right,0.),Layout::top_down(Align::Min),|ui|{
      ui.set_width(right);self.cursor_readout(ui,self.compute().ok())
     });
     (left_card.inner,right_card.inner)
    }).inner;
    Self::paint_aligned_cards(ui,result_card,readout_card);
   });self.scroll_needed=scrolling.content_size.y>scrolling.inner_rect.height()+1.;#[cfg(test)] eprintln!("LC content {:?}, viewport {:?}, h {}",scrolling.content_size,scrolling.inner_rect.size(),h);
  });
  if let Some(w)=shown{
   self.panel=w.response.rect;
   if *open&&self.panel.is_positive(){if let Some((painter,slot))=gradient{
    painter.set(slot,Shape::Vec(vec![
     Shape::from(frame.shadow.as_shape(self.panel,frame.rounding)),
     lc_gradient_shape(ctx,self.panel,frame.rounding)
    ]));
   }}
  }
  if !*open{self.panel=Rect::NOTHING;self.graph=Rect::NOTHING;self.normalize_inputs();self.clear_input_focus(ctx);}
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 fn close(a:f64,b:f64,tol:f64){assert!((a-b).abs()<=tol,"{a} != {b} (±{tol})")}
 #[test]fn lc_reference_math_and_any_two(){
  // User-supplied numerical comparison only: not a practical voltage
  // recommendation. It is a numerical reference, not a supply setting.
  let reference=solve(1,[Some(50e3),None,Some(100e-9)],220.,false,3.).unwrap();
  close(reference.l*1e6,101.3211836,0.00001);
  close(reference.period*1e6,20.,1e-8);close(reference.xl,31.8309886,0.00001);close(reference.xc,reference.xl,1e-9);
  close(reference.irms,4.88717,0.0001);close(reference.q,760.2654,0.001);
  close(reference.energy*1e3,2.42,1e-8);close(reference.ratio,253.4218,0.001);
  for target in 0..3{
   let mut values=reference.values().map(Some);values[target]=None;
   let x=solve(target,values,220.,false,3.).unwrap();
   for(a,b)in x.values().into_iter().zip(reference.values()){close(a,b,b.abs()*1e-10);}
  }
  let rms=solve(1,[Some(50e3),None,Some(100e-9)],220./std::f64::consts::SQRT_2,true,3.).unwrap();
  close(rms.q,reference.q,1e-8);close(rms.energy,reference.energy,1e-10);close(rms.urms,reference.urms,1e-10);
 }
 #[test]fn lc_plot_phase_power_and_zero_mean(){
  let c=LcCalculator::default();let r=c.compute().unwrap();
  close(r.f,50e3,1e-8);close(r.upeak,220.,1e-10);
  let(t,u,i,p)=r.at(0.);close(t,0.,1e-10);close(u,0.,1e-10);close(i,-r.ipeak,1e-10);close(p,0.,1e-10);
  let(_,u,i,p)=r.at(45.);close(u,r.urms,1e-10);close(i,-r.irms,1e-10);close(p,-r.q,1e-10);
  let(_,u,i,p)=r.at(135.);close(u,r.urms,1e-10);close(i,r.irms,1e-10);close(p,r.q,1e-10);
  close((0..360).map(|d|r.at(d as f64).3).sum::<f64>()/360.,0.,1e-10);
  close(r.at(PHASE_MAX).0,r.period,1e-12);let(_,u,i,p)=r.at(90.);assert_eq!(actual(u,"В"),"220 В");assert_eq!(actual(i,"А"),"0 А");assert_eq!(actual(p,"Вт"),"0 Вт");let(_,u,_,p)=r.at(360.);assert_eq!(actual(u,"В"),"0 В");assert_eq!(actual(p,"Вт"),"0 Вт");
 }
 #[test]fn lc_units_target_switch_and_invalid_values(){
  let mut c=LcCalculator::default();assert_eq!(c.target,1);
  let f=c.compute().unwrap().f;
  c.change_target(0);assert_ne!(c.values[1].number.text,"101.321");close(c.compute().unwrap().f,f,1e-3);
  let a=Value::new("0,1",2);close(a.si(CAP).unwrap(),1e-7,1e-15);
  for v in ["","abc","0","-1","inf","NaN","1e999"]{c.values[1].number.text=v.into();assert!(c.compute().is_err(),"{v}");}
  c.change_target(1);assert!(c.values[0].number.text.is_empty(),"invalid former target cannot reuse stale result");assert!(c.compute().is_err());
  assert!(solve(1,[Some(1e250),None,Some(1e250)],1e200,false,1.).is_none());
 }
 #[test]fn lc_display_two_fraction_digits_dot_and_full_precision_roundtrips(){
  assert_eq!(compact(101.3211836),"101.32");assert_eq!(compact(0.123456),"0.12");
  assert_eq!(compact(0.000123456),"1.23e-4");assert_eq!(compact(1.234567e12),"1.23e12");
  assert_eq!(compact(-0.0),"0");assert_eq!(actual(12.3456,"А"),"12.35 А");
  let mut input=NumericInput::new("1234,56789012345");let original=input.si(1.).unwrap();
  input.commit(1.);assert_eq!(input.text,"1234.57");assert_eq!(input.si(1.),Some(original));
  input.text="1234.57".into();input.invalidate();assert_eq!(input.si(1.),Some(1234.57));
  input.text="invalid".into();input.commit(1.);assert!(input.si(1.).is_none());
  let mut c=LcCalculator::default();c.values[0].number.text="50.1234567890123".into();c.values[2].number.text="100,1234567890123".into();c.voltage.text="220.1234567890123".into();c.power.text="3.1234567890123".into();
  let first=c.compute().unwrap();let old_f=c.values[0].si(FREQ).unwrap();let old_c=c.values[2].si(CAP).unwrap();let old_u=c.voltage.si(1.).unwrap();let old_p=c.power.si(1.).unwrap();
  c.normalize_inputs();assert_eq!(c.values[0].number.text,"50.12");assert_eq!(c.values[2].number.text,"100.12");assert_eq!(c.voltage.text,"220.12");assert_eq!(c.power.text,"3.12");
  assert_eq!(c.values[0].si(FREQ),Some(old_f));assert_eq!(c.values[2].si(CAP),Some(old_c));assert_eq!(c.voltage.si(1.),Some(old_u));assert_eq!(c.power.si(1.),Some(old_p));
  for _ in 0..10{
   for i in [0,2]{let v=c.values[i].si(FIELDS[i]).unwrap();for u in 0..FIELDS[i].len(){c.values[i].change_unit(FIELDS[i],u);assert_eq!(c.values[i].si(FIELDS[i]),Some(v));}}
   c.change_target(0);c.change_target(2);c.change_target(1);
  }
  let last=c.compute().unwrap();for (a,b) in first.values().into_iter().zip(last.values()){close(a,b,a.abs()*1e-11)}close(first.q,last.q,first.q*1e-11);
  // Manually replacing rounded visible text must not keep the prior value.
  c.values[0].number.text="bad".into();assert!(c.compute().is_err());
 }
 #[test]fn lc_cursor_snap_one_period_only(){
  let mut c=LcCalculator::default();close(c.phase(13.4),13.4,1e-8);
  c.snap=true;for step in [1,5,10,17,359,360]{c.step=step.to_string();close(c.phase(13.4),(13.4/step as f64).round()*step as f64,1e-8);}for bad in ["0","361","-1","2.5","NaN",""]{c.step=bad.into();assert!(valid_step(&c.step).is_none());close(c.phase(13.4),13.4,1e-8);}c.step="5".into();
  for snap in [false,true]{c.snap=snap;close(c.phase(9999.),PHASE_MAX,1e-8);close(c.phase(-1.),0.,1e-8);}
  for step in [1,5,17,359,360]{c.step=step.to_string();assert!((0.0..=PHASE_MAX).contains(&c.phase(9999.)));}
 }
 fn frame(c:&mut LcCalculator,ctx:&Context,open:&mut bool,screen:Rect,events:Vec<Event>)->FullOutput{
  ctx.run(RawInput{screen_rect:Some(screen),events,..Default::default()},|ctx|c.show(ctx,open))
 }
 #[test]fn lc_number_fields_have_local_theme_border_and_focus(){
  for dark in [false,true]{
   let ctx=Context::default();crate::ui::init_style(&ctx);crate::ui::set_theme(&ctx,dark);
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(400.,210.));
   let mut text="1.23".to_owned();let id=Id::new("lc-test-style");let mut rect=Rect::NOTHING;
   let neutral=if dark{Color32::from_rgb(74,85,101)}else{Color32::from_rgb(185,196,208)};
   let fill=if dark{Color32::from_rgb(30,37,47)}else{Color32::WHITE};
   let draw=|ctx:&Context,text:&mut String,rect:&mut Rect,events:Vec<Event>|ctx.run(RawInput{screen_rect:Some(screen),events,..Default::default()},|ctx|{
    CentralPanel::default().show(ctx,|ui|{*rect=LcCalculator::number_edit(ui,text,id,120.,14.,true).rect;});
   });
   let out=draw(&ctx,&mut text,&mut rect,vec![]);
   let center=rect.center();let contains=|out:&FullOutput,stroke:Color32|out.shapes.iter().any(|s|matches!(&s.shape,Shape::Rect(r) if r.rect.contains(center)&&r.stroke.color==stroke&&r.fill==fill&&r.rounding.nw>=5.));
   assert!(contains(&out,neutral),"day/dark input lacks neutral rounded frame");
   let _=draw(&ctx,&mut text,&mut rect,vec![Event::PointerMoved(center),Event::PointerButton{pos:center,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
   let out=draw(&ctx,&mut text,&mut rect,vec![Event::PointerButton{pos:center,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
   assert!(ctx.memory(|m|m.has_focus(id)));assert!(contains(&out,palette(&ctx).blue),"focused field lacks blue frame");
  }
 }
 #[test]fn lc_outer_window_paints_real_rounded_gradient_without_changing_inner_cards(){
  for dark in [false,true]{for dpi in [1.,1.25,2.]{
   let ctx=Context::default();crate::ui::set_theme(&ctx,dark);ctx.set_pixels_per_point(dpi);
   ctx.style_mut(|s|s.animation_time=0.);
   let mut defs=FontDefinitions::default();defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));defs.families.entry(FontFamily::Proportional).or_default().push("embedded-cyrillic".into());crate::ui::add_bottom_fonts(&mut defs);ctx.set_fonts(defs);
   let mut c=LcCalculator::default();let mut open=true;let screen=Rect::from_min_size(Pos2::ZERO,vec2(1280.,720.));
   for _ in 0..3{frame(&mut c,&ctx,&mut open,screen,vec![]);}
   let old=c.rect();let out=frame(&mut c,&ctx,&mut open,screen,vec![]);
   let panel=c.rect();assert_eq!(panel,old);assert!(panel.contains_rect(c.graph));assert!(open);
   let visible:Vec<_>=out.shapes.iter().filter_map(|s|match &s.shape{Shape::Text(t)=>Some(t.galley.text()),_=>None}).collect();
   for label in ["0°","90°","180°","270°","360°","Привязка"]{assert!(visible.contains(&label),"missing one-period grid or snap: {label}");}
   for removed in ["720°","1440°","Периоды","ГРАФИК"]{assert!(!visible.contains(&removed),"removed graph control still painted: {removed}");}

   let expected=|y|lc_gradient_at(&ctx,(y-panel.top())/panel.height());
   assert_eq!(expected(panel.top()),if dark{Color32::from_rgb(37,45,56)}else{Color32::from_rgb(252,252,253)});
   assert_eq!(expected(panel.bottom()),if dark{Color32::from_rgb(35,42,53)}else{Color32::from_rgb(246,248,250)});
   let mesh=out.shapes.iter().find_map(|s|match &s.shape{
    Shape::Vec(shapes)=>shapes.iter().find_map(|shape|match shape{Shape::Mesh(m) if m.vertices.len()>20&&m.vertices.iter().all(|v|panel.expand(1.).contains(v.pos))&&m.vertices.iter().any(|v|v.color.a()==0)=>Some(m),_=>None}),_=>None
   }).expect("actual outer gradient mesh on LC window layer");
   let opaque:Vec<_>=mesh.vertices.iter().filter(|v|v.color.a()==255).collect();
   assert!(opaque.len()>12);assert!(opaque.iter().all(|v|v.color==expected(v.pos.y)));
   assert!(opaque.iter().any(|v|v.pos.y<panel.top()+1.));assert!(opaque.iter().any(|v|v.pos.y>panel.bottom()-1.));
   let pal=palette(&ctx);
   assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Rect(r) if r.fill==pal.panel&&r.rect.contains(c.graph.center())&&panel.contains_rect(r.rect))),"graph must retain its solid contrasting background");
   assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Rect(r) if r.fill==pal.bg&&r.rect.contains(c.graph.center())&&panel.contains_rect(r.rect))),"inner graph card must retain its solid background");
  }}
 }
 #[test]fn lc_cursor_readout_is_one_line_at_all_requested_phases_and_extremes(){
  for dark in [false,true]{for dpi in [1.,1.25,2.]{
   let ctx=Context::default();crate::ui::set_theme(&ctx,dark);ctx.set_pixels_per_point(dpi);ctx.style_mut(|s|s.animation_time=0.);
   let mut defs=FontDefinitions::default();defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));defs.families.entry(FontFamily::Proportional).or_default().push("embedded-cyrillic".into());crate::ui::add_bottom_fonts(&mut defs);ctx.set_fonts(defs);
   let mut c=LcCalculator::default();let mut open=true;let screen=Rect::from_min_size(Pos2::ZERO,vec2(1280.,720.));
   for _ in 0..3{frame(&mut c,&ctx,&mut open,screen,vec![]);}
   for frequency in ["50e3","0.00000001","1e12"]{
    c.values[0]=Value::new(frequency,0);
    let r=c.compute().unwrap();
    let mut previous_centers:Option<[f32;4]>=None;
    for phase in [0.,10.,99.99,271.97,353.32,360.]{
     c.cursor_deg=phase;let out=frame(&mut c,&ctx,&mut open,screen,vec![]);
     let(t,u,i,p)=r.at(phase);
     let expected=[cursor_time_phase(t,phase),actual(u,"В"),actual(i,"А"),actual(p,"Вт")];
     if frequency=="50e3"&&phase==353.32{assert_eq!(expected[0],"19.63 мкс / 353.32°");}
     let mut ink=[Rect::NOTHING;4];
     for (n,label) in expected.iter().enumerate(){
      let shape=out.shapes.iter().find_map(|s|match &s.shape{Shape::Text(t) if t.galley.text()==label&&t.pos.y>c.graph.bottom()+20.=>Some(t),_=>None}).unwrap_or_else(||panic!("missing actual readout {label}"));
      assert_eq!(shape.galley.rows.len(),1,"readout wrapped {label} at {frequency}/{phase}/{dpi}");
      ink[n]=shape.galley.mesh_bounds.translate(shape.pos.to_vec2());
      assert!(c.rect().contains_rect(ink[n]),"readout clipped {label}: {:?}",ink[n]);
     }
     for pair in ink.windows(2){assert!(pair[0].right()<pair[1].left(),"overlapping readouts {expected:?}");}
     for rect in ink{assert!((rect.center().y-ink[0].center().y).abs()<0.1,"readout values not optically aligned");}
     let centers=ink.map(|r|r.center().x);
     if let Some(old)=previous_centers{assert!(old.iter().zip(centers).all(|(a,b)|(*a-b).abs()<0.1),"readout columns jumped with cursor");}previous_centers=Some(centers);
     let titles=["ВРЕМЯ / ФАЗА","НАПРЯЖЕНИЕ U","ТОК I","МОЩНОСТЬ p(t)"].map(|label|{
      out.shapes.iter().find_map(|s|match &s.shape{Shape::Text(t) if t.galley.text()==label&&t.pos.y>c.graph.bottom()=>Some(t.galley.mesh_bounds.translate(t.pos.to_vec2())),_=>None}).unwrap_or_else(||panic!("missing actual heading {label}"))
     });
     for (title,value) in titles.into_iter().zip(ink){assert!((title.center().y-titles[0].center().y).abs()<0.1);assert!((title.center().x-value.center().x).abs()<0.1);assert!(title.bottom()<value.top());}
     let group=titles.iter().chain(ink.iter()).copied().fold(Rect::NOTHING,Rect::union);
     let card=out.shapes.iter().find_map(|s|match &s.shape{Shape::Rect(r) if r.fill==palette(&ctx).bg&&r.rect.contains_rect(group)=>Some(r.rect),_=>None}).unwrap();
     assert!((group.center().y-card.center().y).abs()<0.1,"optical group not centered: {:?} {:?}",group,card);
     assert!(group.top()-card.top()>=8.&&card.bottom()-group.bottom()>=8.);
     let row_gap=ink.iter().map(|r|r.top()).fold(f32::INFINITY,f32::min)-titles.iter().map(|r|r.bottom()).fold(f32::NEG_INFINITY,f32::max);
     assert!((row_gap-READOUT_ROW_GAP).abs()<0.1,"actual row gap {row_gap}");
     if frequency=="50e3"&&phase==353.32{
      let size=out.shapes.iter().find_map(|s|match &s.shape{Shape::Text(t) if t.galley.text()==expected[1]=>Some(t.galley.job.sections[0].format.font_id.size),_=>None}).unwrap();
      assert!((size-READOUT_VALUE_SIZE).abs()<0.1,"ordinary voltage should use genuine larger font");
     }
    }
   }
  }}
 }
 #[test]fn lc_result_ink_aligns_and_ratio_shares_graph_header(){
  for dark in [false,true]{for dpi in [1.,1.25,2.]{
   let ctx=Context::default();crate::ui::set_theme(&ctx,dark);ctx.set_pixels_per_point(dpi);ctx.style_mut(|s|s.animation_time=0.);
   let mut defs=FontDefinitions::default();defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));defs.families.entry(FontFamily::Proportional).or_default().push("embedded-cyrillic".into());crate::ui::add_bottom_fonts(&mut defs);ctx.set_fonts(defs);
   let screen=Rect::from_min_size(Pos2::ZERO,vec2(1280.,720.));let mut c=LcCalculator::default();let mut open=true;
   for _ in 0..3{frame(&mut c,&ctx,&mut open,screen,vec![]);}
   let out=frame(&mut c,&ctx,&mut open,screen,vec![]);
   let ink_after=|label:&str,y:f32|out.shapes.iter().find_map(|s|match &s.shape{Shape::Text(t) if t.galley.text()==label&&t.pos.y>y=>Some(t.galley.mesh_bounds.translate(t.pos.to_vec2())),_=>None}).unwrap_or_else(||panic!("missing actual ink {label}"));
   let heading=ink_after("РЕЗУЛЬТАТЫ",0.);let r=c.compute().unwrap();let label_names=["Частота F","Период T","Реакт. сопротивление L"];let value_names=[frequency(r.f),si(r.period,TIME),si(r.xl,OHM)];
   let labels=label_names.map(|s|ink_after(s,heading.bottom()));let values=value_names.each_ref().map(|v|ink_after(v,heading.bottom()));
   for (label,value) in labels.into_iter().zip(values){assert!((label.left()-heading.left()).abs()<0.1,"result label ink not on heading guide");assert!((value.right()-values[0].right()).abs()<0.1,"result values do not share right guide");assert!(value.left()>label.right());}
   let containing=out.shapes.iter().find_map(|s|match &s.shape{Shape::Rect(r) if r.fill==palette(&ctx).bg&&r.rect.contains_rect(heading)&&r.rect.contains_rect(values[2])=>Some(r.rect),_=>None}).unwrap();
   assert!((heading.left()-containing.left()-13.).abs()<1.0);assert!((containing.right()-values[0].right()-13.).abs()<1.0);
   let ratio_caption=ink_after("ОТНОШЕНИЕ |Q| / P",0.);let ratio_value=ink_after(&format!("{}×",compact(r.ratio)),0.);let readout=ink_after(&cursor_time_phase(r.at(c.cursor_deg).0,c.cursor_deg),c.graph.bottom());
   let snap=ink_after("Привязка",0.);
   let card=|ink:Rect|out.shapes.iter().find_map(|s|match &s.shape{Shape::Rect(r) if r.fill==palette(&ctx).bg&&r.rect.contains_rect(ink)=>Some(r.rect),_=>None}).unwrap();
   let graph_card=card(ratio_caption);let readout_card=card(readout);
   assert!(graph_card.contains_rect(c.graph)&&graph_card.contains_rect(ratio_value)&&graph_card.contains_rect(snap));
   assert!(ratio_caption.bottom()<c.graph.top()&&ratio_value.bottom()<c.graph.top(),"ratio is above plot");
   assert!((ratio_caption.center().y-ratio_value.center().y).abs()<0.1);assert!((ratio_value.center().y-snap.center().y).abs()<3.0,"ratio and snap are on same row");
   assert!(ratio_caption.left()>containing.right()&&ratio_value.right()<snap.left());assert!((containing.bottom()-readout_card.bottom()).abs()<0.1,"bottom edges differ: {:?} vs {:?}",containing,readout_card);
   assert!((containing.top()-readout_card.top()).abs()<0.1,"lower top edges differ: {:?} vs {:?}",containing,readout_card);
   let input_card=card(ink_after("КОНТУР",0.));
   assert!((input_card.bottom()-graph_card.bottom()).abs()<0.1,"upper bottom edges differ");
   assert!((input_card.left()-containing.left()).abs()<0.1&& (graph_card.left()-readout_card.left()).abs()<0.1,"column guides differ");
   assert!((containing.top()-input_card.bottom()-(readout_card.top()-graph_card.bottom())).abs()<0.1);
   assert!(!c.scroll_needed,"normal desktop calculator should remain compact");
  }}
 }
 #[test]fn lc_actual_window_layout_drag_click_close(){
  let ctx=Context::default();crate::ui::init_style(&ctx);let mut defs=FontDefinitions::default();defs.font_data.insert("embedded-cyrillic".into(),FontData::from_static(crate::render::FALLBACK_FONT));defs.families.entry(FontFamily::Proportional).or_default().push("embedded-cyrillic".into());crate::ui::add_bottom_fonts(&mut defs);ctx.set_fonts(defs);let mut c=LcCalculator::default();let mut open=true;
  let screen=Rect::from_min_size(Pos2::ZERO,vec2(1280.,720.));
  let _=frame(&mut c,&ctx,&mut open,screen,vec![]);let _=frame(&mut c,&ctx,&mut open,screen,vec![]);
  let before=c.rect();assert!(screen.contains_rect(before),"window {before:?} outside {screen:?}");assert!(before.contains_rect(c.graph),"graph {:?} outside {before:?}",c.graph);assert!(!c.scroll_needed,"normal desktop calculator must not scroll");
  assert!(LcCalculator::is_input_id(Id::new(("lc-value",0usize))));assert!(LcCalculator::is_input_id(Id::new(("lc-value",2usize))));
  let input=c.input_rects[3].center();
  let _=frame(&mut c,&ctx,&mut open,screen,vec![Event::PointerMoved(input)]);
  let _=frame(&mut c,&ctx,&mut open,screen,vec![Event::PointerButton{pos:input,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
  let _=frame(&mut c,&ctx,&mut open,screen,vec![Event::PointerButton{pos:input,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
  assert!(c.has_input_focus(&ctx),"actual voltage input owns focus");
  let _=frame(&mut c,&ctx,&mut open,screen,vec![Event::Text("1".into())]);
  assert_ne!(c.voltage.text,"220","typed input must reach calculator");
  let point=pos2(c.graph.left()+c.graph.width()*0.375,c.graph.center().y);
  let click=|pressed|Event::PointerButton{pos:point,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
  let _=frame(&mut c,&ctx,&mut open,screen,vec![Event::PointerMoved(point),click(true)]);
  let _=frame(&mut c,&ctx,&mut open,screen,vec![click(false)]);
  close(c.cursor_deg,135.,1.);assert!(c.rect().min.distance(before.min)<1.0,"plot click moved window");
  // Drag the actual egui title interior.
  let drag=before.left_top()+vec2(95.,16.);let moved=drag+vec2(42.,-22.);let _=frame(&mut c,&ctx,&mut open,screen,vec![Event::PointerMoved(drag)]);
  let _=frame(&mut c,&ctx,&mut open,screen,vec![Event::PointerMoved(drag),Event::PointerButton{pos:drag,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
  let _=frame(&mut c,&ctx,&mut open,screen,vec![Event::PointerMoved(moved)]);
  let _=frame(&mut c,&ctx,&mut open,screen,vec![Event::PointerButton{pos:moved,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
  assert!(c.rect().min.distance(before.min)>10.,"drag didn't move {:?} from {before:?}",c.rect());
  assert!(screen.contains_rect(c.rect()));
  // Close button lies at the title's right end.
  let close_at=c.rect().right_top()+vec2(-20.,16.);
  let _=frame(&mut c,&ctx,&mut open,screen,vec![Event::PointerMoved(close_at),Event::PointerButton{pos:close_at,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]);
  let _=frame(&mut c,&ctx,&mut open,screen,vec![Event::PointerButton{pos:close_at,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}]);
  assert!(!open,"actual title X must close");assert!(c.panel_rect().is_none());
 }
}
