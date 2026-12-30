use crate::model::P;
pub fn step_percent(current:f32,direction:i32,step:u32)->f32{
 let step=step.max(1) as f32;let next=if direction>0{((current+0.001)/step).floor()*step+step}else{((current-0.001)/step).ceil()*step-step};
 next.clamp(10.,1000.)
}
pub fn parse_percent(s:&str)->Option<f32>{let v=s.trim().trim_end_matches('%').trim().replace(',',".").parse::<f32>().ok()?;if v.is_finite(){Some(v.clamp(10.,1000.))}else{None}}
pub fn anchored_offset(offset:P,anchor:P,old_zoom:f32,new_zoom:f32)->P{let world=anchor.sub(offset).mul(1./old_zoom.max(0.0001));anchor.sub(world.mul(new_zoom))}
pub fn wheel_factor(current:f32,notches:f32)->f32{(current*1.16_f32.powf(notches.clamp(-4.,4.))).clamp(10.,1000.)}
pub fn snap_percent(current:f32)->f32{((current/5.).round()*5.).clamp(10.,1000.)}
#[derive(Default)]
pub struct WheelZoom{last:Option<(f64,P)>}
impl WheelZoom{
 pub fn reset(&mut self){self.last=None;}
 pub fn record(&mut self,time:f64,anchor:P){self.last=Some((time,anchor));}
 pub fn settle(&mut self,time:f64)->Option<P>{if self.last.is_some_and(|(t,_)|time-t>=0.15){self.last.take().map(|(_,p)|p)}else{None}}
 pub fn pending(&self)->bool{self.last.is_some()}
}
