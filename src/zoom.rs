use crate::model::P;
pub fn step_percent(current:f32,direction:i32,step:u32)->f32{(current+(direction.signum() as f32)*step.max(1) as f32).clamp(10.,1000.)}
pub fn parse_percent(s:&str)->Option<f32>{let v=s.trim().trim_end_matches('%').trim().replace(',',".").parse::<f32>().ok()?;if v.is_finite(){Some(v.clamp(10.,1000.))}else{None}}
pub fn anchored_offset(offset:P,anchor:P,old_zoom:f32,new_zoom:f32)->P{let world=anchor.sub(offset).mul(1./old_zoom.max(0.0001));anchor.sub(world.mul(new_zoom))}
pub fn wheel_factor(current:f32,notches:f32)->f32{(current*1.10_f32.powf(notches.clamp(-4.,4.))).clamp(10.,1000.)}
const ANIMATION_SECONDS:f64=0.18;
#[derive(Clone,Copy)]struct Transition{start:f32,target:f32,started:f64,anchor:P}
#[derive(Default)]pub struct WheelZoom{motion:Option<Transition>}
impl WheelZoom{
 pub fn reset(&mut self){self.motion=None;}
 fn set(&mut self,time:f64,current:f32,target:f32,anchor:P){if (current-target).abs()<0.000001{self.motion=None;return}self.motion=Some(Transition{start:current,target,started:time,anchor});}
 pub fn wheel(&mut self,time:f64,current:f32,notches:f32,anchor:P){let base=self.motion.map_or(current,|m|m.target);self.set(time,current,wheel_factor(base,notches),anchor);}
 pub fn step(&mut self,time:f64,current:f32,direction:i32,step:u32,anchor:P){let base=self.motion.map_or(current,|m|m.target);self.set(time,current,step_percent(base,direction,step),anchor);}
 // Log-space interpolation is proportional, monotone and exact at the
 // endpoint. Retargeting begins from current rendered zoom, never jumps.
 pub fn sample(&mut self,time:f64)->Option<(f32,P)>{let m=self.motion?;let progress=((time-m.started)/ANIMATION_SECONDS).clamp(0.,1.) as f32;if progress>=1.{self.motion=None;return Some((m.target,m.anchor));}let eased=1.-(1.-progress).powi(3);let z=(m.start.ln()+(m.target.ln()-m.start.ln())*eased).exp().clamp(10.,1000.);Some((z,m.anchor))}
 pub fn reset_to_100(&mut self,time:f64,current:f32,anchor:P){self.set(time,current,100.,anchor);}
 pub fn pending(&self)->bool{self.motion.is_some()}
}
