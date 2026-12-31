use serde::{Serialize,Deserialize};
pub const DEFAULT_PROJECT_FILENAME:&str="MG-Whiteboard.mgwb";
use base64::Engine;
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize,PartialEq)]
#[serde(rename_all="PascalCase")]
pub struct P {pub x:f32,pub y:f32}
impl P {pub fn new(x:f32,y:f32)->Self{Self{x,y}} pub fn add(self,p:P)->Self{Self::new(self.x+p.x,self.y+p.y)} pub fn sub(self,p:P)->Self{Self::new(self.x-p.x,self.y-p.y)} pub fn len(self)->f32{self.x.hypot(self.y)}pub fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}}
// Shape creation uses a canonical aspect ratio while the lock is active.
pub fn creation_delta(tool:&str,d:P,locked:bool)->P{
 if tool=="LineHorizontal"{return P::new(d.x,0.)}if tool=="LineVertical"{return P::new(0.,d.y)}if !locked{return d}
 let ratio=match tool{"Square"|"Circle"|"Sectors"|"Diamond"=>1.,"Rectangle"|"Ellipse"=>if d.x.abs()>=d.y.abs(){1.5}else{2./3.},"Triangle"=>2./3_f32.sqrt(),_=>return d};
 let height=(d.x.abs()/ratio).max(d.y.abs());P::new((height*ratio).copysign(d.x),height.copysign(d.y))
}
#[derive(Clone,Copy,Debug)]
pub struct Cubic {pub a:P,pub c1:P,pub c2:P,pub b:P}
pub fn smooth_segments(points:&[P])->Vec<Cubic>{
 let mut q:Vec<P>=Vec::with_capacity(points.len());
 for &p in points{if p.x.is_finite()&&p.y.is_finite()&&q.last().is_none_or(|prev|p.sub(*prev).len()>0.00001){q.push(p)}}
 let mut out=Vec::with_capacity(q.len().saturating_sub(1));
 for k in 0..q.len().saturating_sub(1){
  let a=q[k];let b=q[k+1];let p0=if k>0{q[k-1]}else{a.add(a.sub(b))};let p3=if k+2<q.len(){q[k+2]}else{b.add(b.sub(a))};
  let dt0=a.sub(p0).len().sqrt().max(0.0001);let dt1=b.sub(a).len().sqrt().max(0.0001);let dt2=p3.sub(b).len().sqrt().max(0.0001);
  let limit=b.sub(a).len()*0.5;let cap=|p:P|{let l=p.len();if l>limit&&l>0.{p.mul(limit/l)}else{p}};
  let m1=a.sub(p0).mul(1./dt0).sub(b.sub(p0).mul(1./(dt0+dt1))).add(b.sub(a).mul(1./dt1)).mul(dt1/3.);
  let m2=b.sub(a).mul(1./dt1).sub(p3.sub(a).mul(1./(dt1+dt2))).add(p3.sub(b).mul(1./dt2)).mul(dt1/3.);
  out.push(Cubic{a,c1:a.add(cap(m1)),c2:b.sub(cap(m2)),b});
 }out
}
pub fn smooth_polyline(points:&[P],tolerance:f32)->Vec<P>{
 fn divide(c:Cubic,tol:f32,depth:u8,out:&mut Vec<P>){
  if depth>=12||(segment_dist(c.c1,c.a,c.b)<=tol&&segment_dist(c.c2,c.a,c.b)<=tol){out.push(c.b);return}
  let ab=c.a.add(c.c1).mul(0.5);let bc=c.c1.add(c.c2).mul(0.5);let cd=c.c2.add(c.b).mul(0.5);
  let abc=ab.add(bc).mul(0.5);let bcd=bc.add(cd).mul(0.5);let mid=abc.add(bcd).mul(0.5);
  divide(Cubic{a:c.a,c1:ab,c2:abc,b:mid},tol,depth+1,out);divide(Cubic{a:mid,c1:bcd,c2:cd,b:c.b},tol,depth+1,out);
 }
 let mut out=Vec::new();if let Some(&p)=points.first(){out.push(p)}
 for segment in smooth_segments(points){divide(segment,tolerance.max(0.0001),0,&mut out)}out
}
// Capture-scale filter: uniform arc-length sampling reduces mouse event jitter,
// a Gaussian average removes stair-step noise, and the endpoints are preserved.
pub fn filtered_points(input:&[P],radius:f32)->Vec<P>{
 if input.len()<3||radius==0.{return input.to_vec()}let radius=radius.clamp(0.05,1000.);
 let mut original:Vec<P>=Vec::new();for &q in input{if original.last().is_none_or(|p|q.sub(*p).len()>0.0001){original.push(q)}}
 if original.len()<3{return original}
 let length: f32=original.windows(2).map(|p|p[1].sub(p[0]).len()).sum();if length<0.0001{return original}
 let spacing=(radius/6.).max(0.02).max(length/20000.);let mut samples=vec![original[0]];let mut next=spacing;let mut run=0.;
 for segment in original.windows(2){let a=segment[0];let b=segment[1];let seg=b.sub(a).len();if seg<0.0001{continue}while next<run+seg{let t=(next-run)/seg;samples.push(a.add(b.sub(a).mul(t)));next+=spacing;}run+=seg;}
 let last=*original.last().unwrap();if samples.last().unwrap().sub(last).len()>0.0001{samples.push(last)}
 if samples.len()<3{return samples}
 let win=(radius/spacing).round().clamp(2.,12.) as usize;let weights:Vec<f32>=(-(win as isize)..=win as isize).map(|j|{let z=j as f32/(win as f32*0.52);(-0.5*z*z).exp()}).collect();let mut smooth=samples.clone();
 for i in 1..samples.len()-1{let mut q=P::default();let mut total=0.;for(j,&w)in weights.iter().enumerate(){let k=(i as isize+j as isize-win as isize).clamp(0,samples.len() as isize-1) as usize;q=q.add(samples[k].mul(w));total+=w;}let t=(i.min(samples.len()-1-i) as f32/win as f32).min(1.);smooth[i]=samples[i].add(q.mul(1./total).sub(samples[i]).mul(t));}
 let stride=(win/2).clamp(1,6);let mut knots=vec![smooth[0]];for i in (stride..smooth.len()-1).step_by(stride){knots.push(smooth[i]);}knots.push(*smooth.last().unwrap());knots
}
/// Radius zero is reserved for explicitly straightened Pen polylines. The
/// project format and older positive-radius freehand smoothing stay intact.
pub fn stroke_segments(points:&[P],radius:f32)->Vec<Cubic>{
 if radius==0.{return points.windows(2).filter_map(|q|{let a=q[0];let b=q[1];let d=b.sub(a);(d.len()>0.00001).then_some(Cubic{a,c1:a.add(d.mul(1./3.)),c2:a.add(d.mul(2./3.)),b})}).collect()}
 smooth_segments(&filtered_points(points,radius))
}
pub fn stroke_polyline(points:&[P],radius:f32,tolerance:f32)->Vec<P>{
 if radius==0.{return points.to_vec()}
 smooth_polyline(&filtered_points(points,radius),tolerance)
}
fn cross(a:P,b:P)->f32{a.x*b.y-a.y*b.x}
fn dot(a:P,b:P)->f32{a.x*b.x+a.y*b.y}
fn turn(a:P,b:P)->f32{
 let d=a.len()*b.len();if d<=0.00001{return 0.}
 (dot(a,b)/d).clamp(-1.,1.).acos()
}
/// Uniform arc-length samples avoid mouse-event density bias. The sample
/// budget bounds the subsequent RDP/line fitting even for huge projects.
fn straighten_samples(points:&[P],spacing:f32)->(Vec<P>,Vec<f32>){
 let mut samples=vec![points[0]];let mut distances=vec![0.];let mut run=0.;let mut next=spacing;
 for leg in points.windows(2){let d=leg[1].sub(leg[0]);let length=d.len();if length<=0.00001{continue}
  while next<run+length&&samples.len()<4096{
   samples.push(leg[0].add(d.mul(((next-run)/length).clamp(0.,1.))));distances.push(next);next+=spacing;
  }run+=length;
 }
 let last=*points.last().unwrap();if samples.last()!=Some(&last){samples.push(last);distances.push(run);}else if let Some(last)=distances.last_mut(){*last=run;}
 (samples,distances)
}
fn sample_at(points:&[P],arc:&[f32],at:f32)->P{
 let at=at.clamp(0.,*arc.last().unwrap());let i=arc.partition_point(|x|*x<at);
 if i==0{return points[0]}if i>=points.len(){return *points.last().unwrap()}
 let t=(at-arc[i-1])/(arc[i]-arc[i-1]).max(0.00001);points[i-1].add(points[i].sub(points[i-1]).mul(t))
}
fn follows_segment(points:&[P],a:P,b:P,error:f32)->bool{
 let d=b.sub(a);let length=d.len();if length<=0.00001{return false}let dir=d.mul(1./length);let mut furthest=0_f32;
 for p in points{
  if segment_dist(*p,a,b)>error{return false}
  let run=dot(p.sub(a),dir);
  if run+error*1.5<furthest{return false}
  furthest=furthest.max(run);
 }true
}
fn fit_line(points:&[P],anchor:Option<P>)->(P,P){
 // Total least squares: works equally well on near-vertical/horizontal legs.
 let mean=anchor.unwrap_or_else(||points.iter().copied().fold(P::default(),P::add).mul(1./points.len().max(1) as f32));
 let(mut xx,mut xy,mut yy)=(0.,0.,0.);
 for p in points{let d=p.sub(mean);xx+=d.x*d.x;xy+=d.x*d.y;yy+=d.y*d.y;}
 let theta=0.5*(2.*xy).atan2(xx-yy);(mean,P::new(theta.cos(),theta.sin()))
}
/// Conservative piecewise-linear recognition, not generic curve flattening.
/// Each retained corner must show a concentrated turn in the captured stroke;
/// smooth arcs/circles or loops are deliberately not polygonized.
fn straightened_points(raw:&[P],radius:f32)->Option<Vec<P>>{
 if raw.len()<3||raw.len()>100_000||!radius.is_finite()||radius<=0.||raw.iter().any(|p|!p.x.is_finite()||!p.y.is_finite()){return None}
 let mut points=Vec::with_capacity(raw.len());
 for &p in raw{if points.last().is_none_or(|prev|p.sub(*prev).len()>0.00001){points.push(p)}}
 if points.len()<3{return None}
 let first=points[0];let last=*points.last()?;
 let bb=points.iter().fold(B::new(first,first),|b,p|b.union(B::new(*p,*p)));
 let span=bb.w().hypot(bb.h());let length: f32=points.windows(2).map(|q|q[1].sub(q[0]).len()).sum();
 if !span.is_finite()||!length.is_finite()||span<0.2||length<0.2{return None}
 let tolerance=(radius*0.70).max(span*0.003).min(span*0.045).max(0.001);
 // Closed/near-closed paths preserve their loop/fill and circular geometry.
 if first.sub(last).len()<(span*0.08).max(tolerance*2.){return None}
 // A clearly line-like freehand stroke may carry occasional jitter; bound
 // the peak error, RMS and retracing, and keep exact original endpoints.
 let rms=(points.iter().map(|p|segment_dist(*p,first,last).powi(2)).sum::<f32>()/points.len() as f32).sqrt();
 if rms<=tolerance*0.8&&follows_segment(&points,first,last,tolerance*1.45){return Some(vec![first,last])}
 let(samples,arc)=straighten_samples(&points,(tolerance*0.5).max(length/4090.).max(0.001));
 if samples.len()<3{return None}
 let n=samples.len();let mut knots=vec![0,n-1];let mut stack=vec![(0,n-1)];
 while let Some((a,b))=stack.pop(){
  let (mut far,mut best)=(0.,a);
  for j in a+1..b{let d=segment_dist(samples[j],samples[a],samples[b]);if d>far{far=d;best=j}}
  if far>tolerance{knots.push(best);if knots.len()>64{return None}stack.push((a,best));stack.push((best,b));}
 }
 knots.sort_unstable();
 if knots.len()<3{return None}
 // RDP alone approximates any arc with many little chords. Reject unless
 // the direction change is large AND localized near each actual corner.
 for w in knots.windows(3){
  let(a,k,b)=(w[0],w[1],w[2]);let incoming=samples[k].sub(samples[a]);let outgoing=samples[b].sub(samples[k]);
  let leg=incoming.len().min(outgoing.len());if leg<tolerance*3.0{return None}
  let angle=turn(incoming,outgoing);if angle<30_f32.to_radians()||angle>170_f32.to_radians(){return None}
  let probe=(leg*0.22).max(tolerance*1.3).min(leg*0.35);
  let before=sample_at(&samples,&arc,arc[k]-probe);let after=sample_at(&samples,&arc,arc[k]+probe);
  let local=turn(samples[k].sub(before),after.sub(samples[k]));
  if local<(angle*0.55).max(16_f32.to_radians()){return None}
 }
 let mut lines=Vec::with_capacity(knots.len()-1);
 for (j,w) in knots.windows(2).enumerate(){
  let(a,b)=(w[0],w[1]);let trim=((b-a)/10).min(12);
  let anchor=if j==0{Some(first)}else if j+2==knots.len(){Some(last)}else{None};
  lines.push(fit_line(&samples[a+trim..=b-trim],anchor));
 }
 let mut out=vec![first];
 for j in 1..knots.len()-1{
  let(a,da)=lines[j-1];let(b,db)=lines[j];let denom=cross(da,db);let raw=samples[knots[j]];
  let fitted=if denom.abs()>0.05{a.add(da.mul(cross(b.sub(a),db)/denom))}else{raw};
  out.push(if fitted.x.is_finite()&&fitted.y.is_finite()&&fitted.sub(raw).len()<=tolerance*2.{fitted}else{raw});
 }
 out.push(last);
 for (j,w) in knots.windows(2).enumerate(){
  if !follows_segment(&samples[w[0]..=w[1]],out[j],out[j+1],tolerance*1.6){return None}
 }
 Some(out)
}

#[derive(Clone,Copy,Debug,Default,PartialEq)]pub struct B {pub l:f32,pub t:f32,pub r:f32,pub b:f32}
impl B { pub fn new(a:P,b:P)->Self{Self{l:a.x.min(b.x),r:a.x.max(b.x),t:a.y.min(b.y),b:a.y.max(b.y)}} pub fn w(self)->f32{self.r-self.l} pub fn h(self)->f32{self.b-self.t} pub fn center(self)->P{P::new((self.l+self.r)*0.5,(self.t+self.b)*0.5)} pub fn grow(self,z:f32)->Self{Self{l:self.l-z,t:self.t-z,r:self.r+z,b:self.b+z}} pub fn contains(self,p:P)->bool{p.x>=self.l&&p.x<=self.r&&p.y>=self.t&&p.y<=self.b}pub fn intersects(self,q:Self)->bool{self.l<=q.r&&self.r>=q.l&&self.t<=q.b&&self.b>=q.t}pub fn union(self,q:Self)->Self{Self{l:self.l.min(q.l),r:self.r.max(q.r),t:self.t.min(q.t),b:self.b.max(q.b)}}}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]#[serde(default,rename_all="PascalCase")]
pub struct Erasure{pub width:f32,pub points:Vec<P>}
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(default,rename_all="PascalCase")]
pub struct Item{pub kind:String,pub color:String,pub style:String,pub fill_color:Option<String>,pub smooth_radius:f32,pub width:f32,pub x:f32,pub y:f32,pub w:f32,pub h:f32,pub points:Vec<P>,pub erasures:Vec<Erasure>,pub sectors:u32,pub text:String,pub font:String,pub size:f32,pub bold:bool,pub italic:bool,pub underline:bool,#[serde(with="image_b64")]pub image:Option<Vec<u8>>}
mod image_b64{
 use super::*;use serde::{Serializer,Deserializer};
 pub fn serialize<S:Serializer>(v:&Option<Vec<u8>>,s:S)->Result<S::Ok,S::Error>{v.as_ref().map(|x|base64::engine::general_purpose::STANDARD.encode(x)).serialize(s)}
 pub fn deserialize<'de,D:Deserializer<'de>>(d:D)->Result<Option<Vec<u8>>,D::Error>{let s=Option::<String>::deserialize(d)?;s.map(|x|base64::engine::general_purpose::STANDARD.decode(x).map_err(serde::de::Error::custom)).transpose()}
}
impl Default for Item {fn default()->Self{Self{kind:"Pen".into(),color:"#151b2a".into(),style:"Сплошная".into(),fill_color:None,smooth_radius:6.,width:6.,x:0.,y:0.,w:0.,h:0.,points:vec![],erasures:vec![],sectors:8,text:String::new(),font:"Segoe UI".into(),size:28.,bold:false,italic:false,underline:false,image:None}}}
impl Item{
 /// Straighten only recognized open freehand strokes. Preserve endpoints,
 /// stored drawing style, width, colors, and erasure geometry as-is.
 pub fn straighten_freehand(&mut self)->bool{
  if self.kind!="Pen"||self.fill_color.is_some(){return false}
  let Some(points)=straightened_points(&self.points,self.smooth_radius)else{return false};
  self.points=points;self.smooth_radius=0.;true
 }
 pub fn base(&self)->B{B::new(P::new(self.x,self.y),P::new(self.x+self.w,self.y+self.h))}
 pub fn bounds(&self)->B{
  if self.kind=="Pen"&&!self.points.is_empty(){let mut b=B::new(self.points[0],self.points[0]);for seg in stroke_segments(&self.points,self.smooth_radius){for q in [seg.a,seg.c1,seg.c2,seg.b]{b=b.union(B::new(q,q))}}return b.grow(self.width/2.)}
  if self.kind=="Text"{let width=if self.w>0.{self.w}else{self.text.lines().map(|l|l.chars().count()).max().unwrap_or(1).max(1) as f32*self.size*0.75};let height=if self.h>0.{self.h}else{self.text.lines().count().max(1) as f32*self.size*1.25};return B::new(P::new(self.x,self.y),P::new(self.x+width,self.y+height))}
  self.base().grow(if self.kind=="Image"{0.}else if self.kind=="Arrow"{self.width*3.5}else{self.width/2.})
 }
 pub fn translate(&mut self,d:P){self.x+=d.x;self.y+=d.y;for q in &mut self.points{*q=q.add(d)}for e in &mut self.erasures{for q in &mut e.points{*q=q.add(d)}}}
 pub fn resize(&mut self,from:B,to:B){let sx=if from.w()>0.001{to.w()/from.w()}else{1.};let sy=if from.h()>0.001{to.h()/from.h()}else{1.};let f=|p:P|P::new(to.l+(p.x-from.l)*sx,to.t+(p.y-from.t)*sy);let p=f(P::new(self.x,self.y));self.x=p.x;self.y=p.y;self.w*=sx;self.h*=sy;let s=(sx*sy).abs().sqrt();self.width=(self.width*s).max(0.1);self.smooth_radius*=s;self.size=(self.size*s).max(1.);if self.kind=="Text"{self.w=if sx>0.{self.w/sx*s}else{self.w};self.h=if sy>0.{self.h/sy*s}else{self.h};}for p in &mut self.points{*p=f(*p)}for e in &mut self.erasures{e.width*=s;for q in &mut e.points{*q=f(*q)}}}
 pub fn poly(&self)->Vec<P>{let b=self.base();let c=b.center();match self.kind.as_str(){"Triangle"=>vec![P::new(c.x,b.t),P::new(b.r,b.b),P::new(b.l,b.b)],"Diamond"=>vec![P::new(c.x,b.t),P::new(b.r,c.y),P::new(c.x,b.b),P::new(b.l,c.y)],"Rectangle"|"Square"=>vec![P::new(b.l,b.t),P::new(b.r,b.t),P::new(b.r,b.b),P::new(b.l,b.b)],"Pen"=>self.points.clone(),_=>vec![]}}
 pub fn contains_fill(&self,p:P)->bool{let b=self.base();if self.kind=="Pen"{return self.points.len()>2&&self.points.first().unwrap().sub(*self.points.last().unwrap()).len()<self.width.max(4.)*2.&&in_poly(&stroke_polyline(&self.points,self.smooth_radius,0.05),p)}if !b.contains(p)||b.w()<0.001||b.h()<0.001{return false}let c=b.center();let x=(p.x-c.x)/(b.w()/2.);let y=(p.y-c.y)/(b.h()/2.);match self.kind.as_str(){"Circle"|"Ellipse"|"Sectors"=>x*x+y*y<=1.,"Square"|"Rectangle"=>true,"Diamond"|"Triangle"=>in_poly(&self.poly(),p),_=>false}}
 pub fn hit(&self,p:P,margin:f32)->bool{if !self.bounds().grow(margin).contains(p){return false}if self.kind=="Pen"{stroke_polyline(&self.points,self.smooth_radius,(margin/4.).clamp(0.005,0.25)).windows(2).any(|a|segment_dist(p,a[0],a[1])<=self.width/2.+margin)||self.points.first().is_some_and(|a|a.sub(p).len()<=self.width/2.+margin)||self.fill_color.is_some()&&self.contains_fill(p)}else if self.kind=="Line"||self.kind=="Arrow"{segment_dist(p,P::new(self.x,self.y),P::new(self.x+self.w,self.y+self.h))<=self.width/2.+margin}else{true}}
}
#[path="beautify.rs"] mod beautify;
/// One geometry-level result for a single undo checkpoint. Recognizes
/// line-like paths, strongly repeated arches, and existing graphic
/// junctions; preserves unselected/ambiguous objects and drawing styles.
pub fn straighten_selected(items:&[Item],selected:&[usize])->Option<Vec<Item>>{
 beautify::beautify(items,selected)
}
/// A small screen-space annulus OUTSIDE the text object, not inside its
/// editable/caret-selection area. It gives the Text tool a direct move handle.
/// A nonempty text being edited may be committed by a deliberate click just
/// outside its bounds. A different object at that position wins: never
/// steal a normal click on another object or within the editable text.
pub fn near_text_commit_hit(items:&[Item],editing:Option<usize>,world:P,zoom:f32)->bool{
 let Some(n)=editing else{return false};let Some(item)=items.get(n)else{return false};
 if !text_edge_hit(item,world,zoom){return false}
 !items.iter().enumerate().any(|(i,o)|i!=n&&o.hit(world,0.))
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum TextPlacementPress{Move,Resize(usize),Dismiss}
/// A transient frame remains only while positioning a newly committed text.
pub fn text_placement_press(item:&Item,world:P,zoom:f32)->TextPlacementPress{let b=item.bounds();let z=zoom.max(0.1);let corners=[P::new(b.l,b.t),P::new(b.r,b.t),P::new(b.r,b.b),P::new(b.l,b.b)];for (k,p) in corners.into_iter().enumerate(){if p.sub(world).len()*z<=8.{return TextPlacementPress::Resize(k)}}if b.grow(12./z).contains(world){TextPlacementPress::Move}else{TextPlacementPress::Dismiss}}
pub fn text_grab_drag_started(start:P,current:P)->bool{current.sub(start).len()>2.5}
pub fn text_edge_hit(item:&Item,world:P,zoom:f32)->bool{if item.kind!="Text"||item.text.trim().is_empty(){return false}let b=item.bounds();let z=zoom.max(0.1);b.grow(12./z).contains(world)&&!b.grow(2./z).contains(world)}
pub fn segment_dist(p:P,a:P,b:P)->f32{let d=b.sub(a);let l=d.x*d.x+d.y*d.y;let q=p.sub(a);let t=if l>0.{((q.x*d.x+q.y*d.y)/l).clamp(0.,1.)}else{0.};q.sub(P::new(d.x*t,d.y*t)).len()}
fn in_poly(points:&[P],p:P)->bool{if points.len()<3{return false}let mut inside=false;for i in 0..points.len(){let a=points[i];let b=points[(i+points.len()-1)%points.len()];if (a.y>p.y)!=(b.y>p.y)&&p.x<(b.x-a.x)*(p.y-a.y)/(b.y-a.y)+a.x{inside=!inside}}inside}
pub fn bounds(items:&[Item])->Option<B>{items.iter().map(Item::bounds).reduce(B::union)}
#[derive(Clone,Serialize,Deserialize)]#[serde(default,rename_all="PascalCase")]
pub struct Project {pub format:u32,pub items:Vec<Item>,pub zoom:f32,pub offset:P,pub grid:bool}
impl Default for Project{fn default()->Self{Self{format:1,items:vec![],zoom:1.,offset:P::default(),grid:true}}}
pub fn parse_color(s:&str)->[u8;4]{let h=s.trim_start_matches('#');if h.len()>=6{let rgb=u32::from_str_radix(&h[..6],16).unwrap_or(0x151b2a);[(rgb>>16) as u8,(rgb>>8) as u8,rgb as u8,255]}else{[21,27,42,255]}}
pub fn color_string(c:[u8;4])->String{format!("#{:02x}{:02x}{:02x}",c[0],c[1],c[2])}
/// Write a complete sibling temporary ZIP, flush it, then atomically replace
/// the target. A failed serialization, write or rename cannot truncate the
/// user's previous project. Temporary files are cleaned on every error.
pub fn save_project(path:&std::path::Path,p:&Project)->Result<(),Box<dyn std::error::Error>>{
 use std::{io::Write,sync::atomic::{AtomicU64,Ordering}};
 static SERIAL:AtomicU64=AtomicU64::new(0);
 let json=serde_json::to_vec(p)?;let name=path.file_name().ok_or("Некорректное имя проекта")?;
 let mut attempt=None;
 for _ in 0..32{let mut temporary=name.to_os_string();temporary.push(format!(".{}.{}.tmp",std::process::id(),SERIAL.fetch_add(1,Ordering::Relaxed)));let temp=path.with_file_name(temporary);match std::fs::OpenOptions::new().write(true).create_new(true).open(&temp){Ok(file)=>{attempt=Some((temp,file));break},Err(e)if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,Err(e)=>return Err(e.into())}}
 let (temp,file)=attempt.ok_or("Не удалось создать временный файл проекта")?;
 struct Cleanup(std::path::PathBuf);impl Drop for Cleanup{fn drop(&mut self){let _=std::fs::remove_file(&self.0);}}
 let guard=Cleanup(temp.clone());
 let mut z=zip::ZipWriter::new(file);z.start_file("project.json",zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated))?;z.write_all(&json)?;let file=z.finish()?;file.sync_all()?;drop(file);
 std::fs::rename(&temp,path)?;drop(guard);Ok(())
}
pub fn load_project(path:&std::path::Path)->Result<Project,Box<dyn std::error::Error>>{use std::io::Read;let mut z=zip::ZipArchive::new(std::fs::File::open(path)?)?;let mut json=String::new();z.by_name("project.json")?.read_to_string(&mut json)?;let mut p:Project=serde_json::from_str(&json)?;if p.format!=1{return Err("Неподдерживаемая версия проекта".into())}p.zoom=p.zoom.clamp(0.1,10.);Ok(p)}
#[cfg(test)]mod tests{use super::*;#[test]fn fill_hits(){let i=Item{kind:"Circle".into(),x:0.,y:0.,w:40.,h:40.,..Default::default()};assert!(i.contains_fill(P::new(20.,20.)));assert!(!i.contains_fill(P::new(0.,0.)));}#[test]fn move_and_resize(){let mut i=Item{points:vec![P::new(1.,2.),P::new(3.,4.)],..Default::default()};i.translate(P::new(10.,20.));assert_eq!(i.points[1],P::new(13.,24.));i.resize(B{l:0.,t:0.,r:100.,b:100.},B{l:0.,t:0.,r:200.,b:200.});assert_eq!(i.points[1],P::new(26.,48.));}}
pub fn grid_step(zoom:f32)->f32{let mut step=32.*zoom;while step<18.{step*=2.}while step>64.{step/=2.}step/zoom}
