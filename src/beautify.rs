//! Generic graphic cleanup for selected hand-drawn paths. Geometry only:
//! no symbol recognition, circuit interpretation, or semantic inference.
use super::*;
use std::collections::HashSet;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Axis{Horizontal,Vertical}
fn near_axis(a:P,b:P)->Option<Axis>{
 let d=b.sub(a);if d.len()<0.01{return None}
 // Recognize clearly intended horizontal/vertical segments, not diagonals.
 if d.y.abs()<=d.x.abs()*0.18{Some(Axis::Horizontal)}
 else if d.x.abs()<=d.y.abs()*0.18{Some(Axis::Vertical)}else{None}
}
#[derive(Clone,Copy,Debug)]
struct Lobes{count:usize,side:f32,height_ratio:f32}
/// Strongly repeated arches on one baseline are fitted as a geometrical
/// pattern only. Require similar widths/heights and good semicircle fit;
/// a random wavy line, smooth single arc or complex curve stays unchanged.
fn recognize_lobes(points:&[P],capture:f32)->Option<Lobes>{
 if points.len()<12||points.len()>100_000||!capture.is_finite()||capture<=0.||points.iter().any(|p|!p.x.is_finite()||!p.y.is_finite()){return None}
 let first=points[0];let chord=points.last()?.sub(first);let length=chord.len();
 if !length.is_finite()||length<1.{return None}
 let dir=chord.mul(1./length);let noise=(capture*0.65).min(length*0.035).max(0.001);
 let mut coordinates=Vec::with_capacity(points.len());let(mut most_pos,mut most_neg)=(0_f32,0_f32);
 for point in points{let q=point.sub(first);let x=dot(q,dir);let y=cross(dir,q);
  if x< -(noise*2.5+length*0.025)||x>length+noise*2.5+length*0.025{return None}
  most_pos=most_pos.max(y);most_neg=most_neg.max(-y);coordinates.push((x,y));
 }
 let (side,height,opposite)=if most_pos>=most_neg{(1.,most_pos,most_neg)}else{(-1.,most_neg,most_pos)};
 if height<noise*1.6||opposite>(noise*1.25).max(height*0.30){return None}
 // Hysteresis separates the trough of each arch from noisy baseline
 // retraces. Only local backward movement close to that baseline is valid.
 let threshold=(height*0.22).max(noise).min(height*0.38);
 let mut valleys=vec![(0usize,0_f32)];let mut peaked=false;let mut low:Option<(usize,f32,f32)>=None;
 for (index,&(x,y)) in coordinates.iter().enumerate(){let y=y*side;
  if y<=threshold{if peaked&&low.is_none_or(|(_,_,best)|y<best){low=Some((index,x,y));}}
  else if y>=height*0.45{
   if let Some((index,x,_))=low.take(){if x>valleys.last().unwrap().1+noise*0.65&&x<length-noise*0.65{valleys.push((index,x));}}
   peaked=true;
  }
 }
 valleys.push((coordinates.len()-1,length));
 let count=valleys.len()-1;if !(2..=24).contains(&count){return None}
 let actual_width=length/count as f32;let ideal_radius=actual_width/2.;
 if ideal_radius<noise*1.35{return None}
 let retrace=(actual_width*0.32).min(noise*3.0+actual_width*0.12);
 let mut furthest=0_f32;let mut backwards=0_f32;let mut prev=0_f32;
 for &(x,_) in &coordinates{
  if x+retrace<furthest{return None}
  backwards+=(prev-x).max(0.);prev=x;furthest=furthest.max(x);
 }
 if backwards>length*0.23+noise{return None}
 let mut minimum=f32::INFINITY;let mut maximum=0_f32;let mut ratios=Vec::with_capacity(count);
 for w in valleys.windows(2){
  let ((a,left),(b,right))=(w[0],w[1]);let width=right-left;
  if width<actual_width*0.62||width>actual_width*1.40||b<=a+2{return None}
  let r=width/2.;let center=(left+right)/2.;
  let local=&coordinates[a..=b];
  let peak=local.iter().map(|(_,y)|y*side).fold(0_f32,f32::max);
  let ratio=peak/r;
  if !(0.40..=2.8).contains(&ratio){return None}
  let(mut sum,mut n,mut mid)=(0_f32,0usize,0usize);
  for &(x,y) in local{let y=y*side;
   let q=((x-center)/r).clamp(-1.,1.);let expected=peak*(1.-q*q).max(0.).sqrt();
   sum+=(y-expected).powi(2);n+=1;if q.abs()<0.48{mid+=1;}
  }
  if n<4||mid==0||(sum/n as f32).sqrt()>peak*0.22+noise*0.90{return None}
  minimum=minimum.min(peak);maximum=maximum.max(peak);ratios.push(ratio);
 }
 if maximum>minimum*1.8{return None}
 ratios.sort_by(f32::total_cmp);let height_ratio=ratios[ratios.len()/2];
 // Preserve the repeated figure's measured aspect instead of converting
 // visibly tall or shallow arches to a different shape.
 Some(Lobes{count,side,height_ratio})

}
fn build_lobes(a:P,b:P,fit:Lobes)->Vec<P>{
 let span=b.sub(a);let length=span.len();if length<=0.001||!length.is_finite(){return vec![a,b]}
 let direction=span.mul(1./length);let normal=P::new(-direction.y,direction.x).mul(fit.side);
 let radius=length/(2.*fit.count as f32);
 // Bound sagitta to a tiny fraction of a physical pixel at normal zoom
 // and 1000%; retain exact cusp vertices between lobes.
 let steps=(std::f32::consts::PI*(radius/(8.*0.004)).sqrt()).ceil().clamp(32.,512.) as usize;
 let mut out=Vec::with_capacity(fit.count*steps+1);out.push(a);
 for j in 0..fit.count{for k in 1..=steps{
  let theta=std::f32::consts::PI*k as f32/steps as f32;
  let x=2.*radius*j as f32+radius*(1.-theta.cos());
  let y=if k==steps{0.}else{radius*fit.height_ratio*theta.sin()};
  out.push(a.add(direction.mul(x)).add(normal.mul(y)));
 }}
 if let Some(last)=out.last_mut(){*last=b}out
}

#[derive(Clone)]
struct Node{p:P,limit:f32,width:f32,owner:usize,terminal:bool}
#[derive(Clone)]
struct Candidate{index:usize,nodes:Vec<usize>,arcs:Vec<(usize,Lobes)>}
/// Bounded equality constraints on one coordinate. Every union preserves
/// the intersection of each point's allowable displacement intervals.
/// A long chain cannot pull a drawing's geometry across the board.
#[derive(Clone)]
struct Groups{parent:Vec<usize>,lo:Vec<f32>,hi:Vec<f32>,sum:Vec<f32>,count:Vec<f32>}
impl Groups{
 fn new(nodes:&[Node],axis:Axis)->Self{
  let coords:Vec<_>=nodes.iter().map(|n|if axis==Axis::Horizontal{n.p.x}else{n.p.y}).collect();
  Self{parent:(0..nodes.len()).collect(),lo:coords.iter().zip(nodes).map(|(p,n)|p-n.limit).collect(),hi:coords.iter().zip(nodes).map(|(p,n)|p+n.limit).collect(),sum:coords,count:vec![1.;nodes.len()]}
 }
 fn root(&mut self,n:usize)->usize{let mut r=n;while self.parent[r]!=r{r=self.parent[r]}let(mut k,next)=(n,r);while self.parent[k]!=k{let old=self.parent[k];self.parent[k]=next;k=old}r}
 fn can_union(&mut self,a:usize,b:usize)->bool{let(a,b)=(self.root(a),self.root(b));self.lo[a].max(self.lo[b])<=self.hi[a].min(self.hi[b])}
 fn union(&mut self,a:usize,b:usize)->bool{
  let(mut a,mut b)=(self.root(a),self.root(b));if a==b{return true}
  if self.lo[a].max(self.lo[b])>self.hi[a].min(self.hi[b]){return false}
  if self.count[a]<self.count[b]{std::mem::swap(&mut a,&mut b)}
  self.parent[b]=a;self.lo[a]=self.lo[a].max(self.lo[b]);self.hi[a]=self.hi[a].min(self.hi[b]);self.sum[a]+=self.sum[b];self.count[a]+=self.count[b];true
 }
 fn can_pin(&mut self,n:usize,value:f32)->bool{let i=self.root(n);value>=self.lo[i]&&value<=self.hi[i]}
 fn pin(&mut self,n:usize,value:f32)->bool{let i=self.root(n);if value<self.lo[i]||value>self.hi[i]{return false}self.lo[i]=value;self.hi[i]=value;true}
 fn value(&mut self,n:usize)->f32{let i=self.root(n);(self.sum[i]/self.count[i]).clamp(self.lo[i],self.hi[i])}
}
fn join_xy(x:&mut Groups,y:&mut Groups,a:usize,b:usize)->bool{
 if x.can_union(a,b)&&y.can_union(a,b){x.union(a,b);y.union(a,b);true}else{false}
}
fn pin_xy(x:&mut Groups,y:&mut Groups,a:usize,p:P)->bool{
 if x.can_pin(a,p.x)&&y.can_pin(a,p.y){x.pin(a,p.x);y.pin(a,p.y);true}else{false}
}
fn contact_distance(a:&Node,b:&Node)->f32{
 // Only already touching or almost touching centerlines; don't bridge
 // ordinary intentionally separated nearby parallel strokes.
 (a.width.min(b.width)*0.50).min(a.limit.min(b.limit)*0.75).max(0.001)
}
fn endpoint_points(i:&Item)->Vec<P>{
 if i.kind=="Pen"{match(i.points.first(),i.points.last()){(Some(a),Some(b))=>vec![*a,*b],_=>vec![]}}
 else if matches!(i.kind.as_str(),"Line"|"Arrow"){vec![P::new(i.x,i.y),P::new(i.x+i.w,i.y+i.h)]}else{vec![]}
}
fn linear_zero_points(points:&[P])->bool{
 if points.len()<2||points.len()>64{return false}
 points.windows(3).all(|q|{let a=turn(q[1].sub(q[0]),q[2].sub(q[1]));a<2_f32.to_radians()||a>=30_f32.to_radians()})
}
/// Search bounded candidate subsequences whose baseline is nearly horizontal
/// or vertical. Lead-in/out must themselves be confidently linear, so we
/// don't invent geometry for the rest of a complex stroke.
/// Fallback for rough but clearly orthogonal leads. RDP only proposes
/// landmarks; each leg must have a dominant axis, bounded deviation and no
/// substantial reversal. Smooth isolated curves must not become polygons.
fn straight_lead(raw:&[P],capture:f32)->Option<Vec<P>>{
 if raw.len()<3{return Some(raw.to_vec())}
 if let Some(p)=straightened_points(raw,capture){return Some(p)}
 let first=raw[0];let last=*raw.last()?;let span=raw.iter().map(|p|p.sub(first).len()).fold(0_f32,f32::max);
 let tolerance=(capture*0.90).max(span*0.004).min(span*0.065);
 if tolerance<=0.001||first.sub(last).len()<tolerance*2.{return None}
 let mut knots=vec![0,raw.len()-1];let mut todo=vec![(0,raw.len()-1)];
 while let Some((a,b))=todo.pop(){
  if b<=a+1{continue}
  let (k,far)=(a+1..b).map(|j|(j,segment_dist(raw[j],raw[a],raw[b]))).max_by(|a,b|a.1.total_cmp(&b.1))?;
  if far>tolerance{knots.push(k);if knots.len()>64{return None}todo.extend([(a,k),(k,b)]);}
 }
 knots.sort_unstable();
 let mut axes=Vec::new();let mut points=Vec::new();
 for w in knots.windows(2){
  let(a,b)=(w[0],w[1]);let axis=near_axis(raw[a],raw[b])?;
  let len=raw[a].sub(raw[b]).len();
  // Every leg must have independent axis evidence, not a tiny chord on a
  // smooth arc. Adjacent same-axis legs should have been one straight leg.
  if len<tolerance*3.0||axes.last()==Some(&axis)||!follows_segment(&raw[a..=b],raw[a],raw[b],tolerance*1.35){return None}
  axes.push(axis);points.push(raw[a]);
 }
 points.push(last);Some(points)
}
fn arch_spans(raw:&[P],capture:f32)->Option<(Vec<P>,Vec<f32>,Vec<(usize,usize,Lobes,f32)>)>{
 if raw.len()<12||raw.len()>100_000||capture<=0.||raw.iter().any(|p|!p.x.is_finite()||!p.y.is_finite()){return None}
 let length: f32=raw.windows(2).map(|w|w[1].sub(w[0]).len()).sum();if !length.is_finite(){return None}
 // Sample densely enough not to throw away small repeated curves on a
 // long path; keep a strict total search budget.
 let(samples,distances)=straighten_samples(raw,(capture*0.30).max(length/1500.).max(0.01));
 if samples.len()<12||samples.len()>1520{return None}
 let noise=capture*0.65;let mut found=Vec::new();let mut budget=12_000_000usize;
 for axis in [Axis::Horizontal,Axis::Vertical]{
  let along=|p:P|if axis==Axis::Horizontal{p.x}else{p.y};
  let across=|p:P|if axis==Axis::Horizontal{p.y}else{p.x};
  let mut endpoints=vec![0];let window=2;
  for i in window..samples.len()-window{
   let v=across(samples[i]);let local=&samples[i-window..=i+window];
   let lo=local.iter().map(|p|across(*p)).fold(f32::INFINITY,f32::min);
   let hi=local.iter().map(|p|across(*p)).fold(f32::NEG_INFINITY,f32::max);
   let corner=turn(samples[i].sub(samples[i-window]),samples[i+window].sub(samples[i]))>50_f32.to_radians();
   if corner||hi-lo>noise*0.40&&((v-lo).abs()<noise*0.12||(hi-v).abs()<noise*0.12){
    // Keep nearby distinct cusp candidates rather than always selecting
    // the first sample shortly before a cusp.
    if endpoints.last().is_none_or(|k|i.abs_diff(*k)>1){endpoints.push(i)}
   }
  }
  endpoints.push(samples.len()-1);
  if endpoints.len()>220{continue}
  'pairs:for (k,&a) in endpoints.iter().enumerate(){for &b in &endpoints[k+1..]{
   if b-a<8{continue}let start=samples[a];let end=samples[b];let chord=(along(end)-along(start)).abs();
   if chord<capture*3.5|| (across(end)-across(start)).abs()>noise*2.1+chord*0.045{continue}
   let cost=b-a+1;if cost>budget{break 'pairs}budget-=cost;
   if let Some(fit)=recognize_lobes(&samples[a..=b],capture){found.push((a,b,fit,chord));}
  }}
 }
 // Pick longest independent well-fitted repeated subsequences. This
 // supports several runs, but refuses a stroke with an ambiguous remainder.
 found.sort_by(|a,b|b.3.total_cmp(&a.3));
 let mut spans=Vec::new();
 for c in found{if spans.iter().all(|(a,b,_,_)|c.1<=*a||c.0>=*b){spans.push(c);if spans.len()>=12{break}}}
 if spans.is_empty(){return None}
 spans.sort_by_key(|c|c.0);
 Some((samples,distances,spans))
}
fn mixed_lobes(raw:&[P],capture:f32)->Option<(Vec<P>,Vec<(usize,Lobes)>)>{
 let(samples,_,spans)=arch_spans(raw,capture)?;
 let mut points=vec![samples[0]];let mut arcs=Vec::new();let mut head=0;
 for (a,b,fit,_) in spans{
  if a>head{
   let part=&samples[head..=a];
   let lead=if part[0].sub(*part.last()?).len()<capture*0.20{part.to_vec()}else{straight_lead(part,capture)?};
   for p in lead.into_iter().skip(1){if p.sub(*points.last()?).len()>0.001{points.push(p);}}
  }
  if samples[a].sub(*points.last()?).len()>0.001{points.push(samples[a]);}
  arcs.push((points.len()-1,fit));points.push(samples[b]);head=b;
 }
 if head+1<samples.len(){for p in straight_lead(&samples[head..],capture)?.into_iter().skip(1){if p.sub(*points.last()?).len()>0.001{points.push(p);}}}
 Some((points,arcs))
}
fn eligible_poly(i:&Item)->Option<(Vec<P>,Vec<(usize,Lobes)>)>{
 if i.kind!="Pen"||i.fill_color.is_some()||i.points.iter().any(|p|!p.x.is_finite()||!p.y.is_finite()){return None}
 if i.points.len()==2{return Some((i.points.clone(),vec![]))}
 if i.smooth_radius==0.{return linear_zero_points(&i.points).then(||(i.points.clone(),vec![]))}
 // Test repeated arcs before the polygon fallback, so an unusually
 // sparse captured arch is not flattened into short straight chords.
 if let Some(fit)=recognize_lobes(&i.points,i.smooth_radius){return Some((vec![*i.points.first()?,*i.points.last()?],vec![(0,fit)]))}
 if let Some(points)=straightened_points(&i.points,i.smooth_radius){return Some((points,vec![]))}
 if let Some(result)=mixed_lobes(&i.points,i.smooth_radius){return Some(result)}
 straight_lead(&i.points,i.smooth_radius).map(|p|(p,vec![]))
}
/// Local cleanup for a mixed continuous stroke that cannot safely be
/// redrawn as an entire fitted polyline. Keep all untouched portions as
/// their exact visible flattened path. Explicit boundaries retain their
/// original location, including at joins to curves or retraces.
fn local_cleanup(item:&Item)->Option<Item>{
 if item.kind!="Pen"||item.fill_color.is_some()||item.smooth_radius<=0.||item.points.len()<12||item.points.len()>20_000{return None}
 let radius=item.smooth_radius;
 let raw=stroke_polyline(&item.points,radius,0.04);
 if raw.len()<12||raw.len()>20_000{return None}
 let mut distances=vec![0_f32];for w in raw.windows(2){distances.push(*distances.last()?+w[0].sub(w[1]).len());}
 let length=*distances.last()?;if !length.is_finite()||length<radius*5.{return None}
 let(samples,arc)=straighten_samples(&raw,(radius*0.32).max(length/1800.).max(0.01));
 let mut spans:Vec<(usize,usize,Option<Lobes>)>=Vec::new();
 if let Some((_,d,fit))=arch_spans(&raw,radius){
  for (a,b,lobe,_) in fit{
   let start=arc.partition_point(|x|*x<d[a]).min(arc.len()-1);
   let end=arc.partition_point(|x|*x<d[b]).min(arc.len()-1);
   if end>start+5{spans.push((start,end,Some(lobe)));}
  }
 }
 // Search for long, consistent near-axis runs with bounded jitter.
 // A short diagonal, curve tangent, or corner is not a line candidate.
 let tolerance=(radius*0.8+item.width*0.10).max(0.03);
 let min_length=(radius*5.).max(item.width*4.).max(tolerance*7.);
 // Do not flatten a smooth isolated curve simply because its tangent
 // passes the horizontal or vertical. Sample long-window directions:
 // steady cumulative curvature with no independently straight stretch
 // is a deliberate curve, not a sequence of hand-drawn straight legs.
 if spans.is_empty(){
  let probes:Vec<_>=(0..=16).map(|n|sample_at(&samples,&arc,length*n as f32/16.)).collect();
  let angles:Vec<_>=probes.windows(3).filter_map(|p|{
   let a=p[1].sub(p[0]);let b=p[2].sub(p[1]);
   (a.len()>0.01&&b.len()>0.01).then(||cross(a,b).atan2(dot(a,b)))
  }).collect();
  if angles.len()>=12{
   let abs=angles.iter().map(|a|a.abs()).sum::<f32>();let signed=angles.iter().sum::<f32>().abs();
   let bending=angles.iter().filter(|a|a.abs()>3_f32.to_radians()).count();
   if bending>=angles.len()*3/4&&signed>0.80*abs&&signed>35_f32.to_radians()&&angles.iter().all(|a|a.abs()<27_f32.to_radians()){return None}
  }
 }
 let mut a=0usize;
 while a+3<samples.len(){
  if let Some((_,b,_))=spans.iter().find(|(lo,hi,_)|a>=*lo&&a<*hi){a=*b;continue}
  let Some(b0)=(a+2..samples.len()).find(|b|arc[*b]-arc[a]>=min_length)else{break};
  let start=samples[a];let end=samples[b0];let Some(axis)=near_axis(start,end)else{a+=1;continue};
  if spans.iter().any(|(lo,hi,_)|*lo<b0&&*hi>a){a+=1;continue}
  let unit=if axis==Axis::Horizontal{P::new(1.,0.)}else{P::new(0.,1.)};
  let cross_axis=|p:P|cross(unit,p);
  let reliable=|b:usize|->bool{
   let end=samples[b];let chord=end.sub(start);let parallel=dot(chord,unit).abs();
   if near_axis(start,end)!=Some(axis)||parallel<min_length*0.73||arc[b]-arc[a]>parallel*1.16{return false}
   let err=(tolerance*1.15).min(parallel*0.045);
   let slice=&samples[a..=b];
   if !follows_segment(slice,start,end,err){return false}
   // Require a low transverse RMS and confined across-axis drift. A
   // smooth arc's tangent alone shouldn't satisfy a long-run fit.
   let n=slice.len() as f32;
   let rms=(slice.iter().map(|p|segment_dist(*p,start,end).powi(2)).sum::<f32>()/n).sqrt();
   let first=slice[slice.len()/3].sub(slice[0]);let last=slice[slice.len()-1].sub(slice[slice.len()*2/3]);
   rms<=err*0.70&&turn(first,last)<9_f32.to_radians()&& (cross_axis(end)-cross_axis(start)).abs()<=tolerance*1.6+parallel*0.055
  };
  if !reliable(b0){a+=1;continue}
  let mut b=b0;while b+1<samples.len()&& !spans.iter().any(|(lo,hi,_)|*lo<b+1&&*hi>a)&&reliable(b+1){b+=1;}
  spans.push((a,b,None));a=b;
  if spans.len()>=96{break}
 }
 if spans.is_empty(){return None}
 spans.sort_by_key(|p|p.0);
 let mut out=Vec::with_capacity(raw.len());let mut from=0usize;let mut count=0;
 for(a,b,fit) in spans{
  // Locate actual visible vertices near the sampled locations, retaining
  // the exact endpoints of edited subpaths. Never overlap previous edits.
  let start=distances.partition_point(|x|*x<arc[a]).min(raw.len()-1);
  let end=distances.partition_point(|x|*x<arc[b]).min(raw.len()-1);
  if start<from||end<start+2{continue}
  let p=raw[start];let q=raw[end];
  let replacement=if let Some(lobe)=fit{
   build_lobes(p,q,lobe)
  }else{
   let axis=near_axis(p,q)?;let transverse=if axis==Axis::Horizontal{(p.y+q.y)*0.5}else{(p.x+q.x)*0.5};
   let flatten=|u:P|if axis==Axis::Horizontal{P::new(u.x,transverse)}else{P::new(transverse,u.y)};
   // Short join transitions keep precise attachment locations at either
   // end; the interior itself is perfectly straight on its dominant axis.
   let trim=(tolerance*1.2).min(p.sub(q).len()*0.12);
   let d=q.sub(p).mul(1./p.sub(q).len().max(0.001));
   vec![p,flatten(p.add(d.mul(trim))),flatten(q.sub(d.mul(trim))),q]
  };
  if replacement.len()<2||replacement.iter().any(|p|!p.x.is_finite()||!p.y.is_finite()){continue}
  out.extend_from_slice(&raw[from..start]);out.extend(replacement);from=end+1;count+=1;
 }
 if count==0{return None}out.extend_from_slice(&raw[from..]);
 // Preserve both original pen endpoints and the visual shape of all
 // unrecognized intervals. Bounded operations; compare self crossings
 // and external topology before committing.
 let mut result=item.clone();result.points=out;result.smooth_radius=0.;Some(result)
}
fn point_path_dist(p:P,points:&[P])->f32{
 points.windows(2).map(|w|segment_dist(p,w[0],w[1])).fold(f32::INFINITY,f32::min)
}
fn visible_path(i:&Item)->Option<Vec<P>>{
 let mut p=match i.kind.as_str(){
  "Pen"=>{if i.points.len()>100_000{return None}stroke_polyline(&i.points,i.smooth_radius,0.08)},
  "Line"|"Arrow"=>endpoint_points(i),
  "Rectangle"|"Square"|"Triangle"|"Diamond"=>{let mut p=i.poly();if let Some(a)=p.first(){p.push(*a)}p},
  "Circle"|"Ellipse"|"Sectors"=>{let b=i.base();let c=b.center();(0..=96).map(|n|{let a=std::f32::consts::TAU*n as f32/96.;P::new(c.x+b.w()/2.*a.cos(),c.y+b.h()/2.*a.sin())}).collect()},
  _=>return None
 };
 if p.len()<2||p.iter().any(|p|!p.x.is_finite()||!p.y.is_finite()){return None}
 if p.len()>2048{let last=*p.last()?;let stride=(p.len()+2046)/2047;p=p.into_iter().step_by(stride).collect();if p.last()!=Some(&last){p.push(last)}}
 Some(p)
}
fn rough_bounds(i:&Item)->B{
 if i.kind=="Pen"{if let Some(&first)=i.points.first(){
  return i.points.iter().fold(B::new(first,first),|b,p|b.union(B::new(*p,*p))).grow(i.width.max(0.1)+i.smooth_radius.max(0.)*2.)
 }}
 i.bounds()
}
fn raw_or_visible_dist(p:P,i:&Item,visible:&[P])->f32{
 let d=point_path_dist(p,visible);
 if i.kind=="Pen"{d.min(point_path_dist(p,&i.points))}else{d}
}
fn proper_crossing(a:P,b:P,c:P,d:P)->Option<P>{
 let ab=b.sub(a);let cd=d.sub(c);let det=cross(ab,cd);
 if det.abs()<1e-7{return None}
 let t=cross(c.sub(a),cd)/det;let u=cross(c.sub(a),ab)/det;
 if (-0.00001..=1.00001).contains(&t)&&(-0.00001..=1.00001).contains(&u){Some(a.add(ab.mul(t.clamp(0.,1.))))}else{None}
}
/// Count segment intersections, not vertex coincidences. Endpoint contacts
/// are handled separately so a near-touching T can become exactly attached.
#[derive(Clone)]
struct SegmentTree{bounds:B,children:Option<(Box<SegmentTree>,Box<SegmentTree>)>,indices:Vec<usize>}
impl SegmentTree{
 fn build(path:&[P],mut indices:Vec<usize>)->Option<Self>{
  let &first=indices.first()?;let bounds=indices.iter().fold(B::new(path[first],path[first+1]),|acc,&i|acc.union(B::new(path[i],path[i+1])));
  if indices.len()<=12{return Some(Self{bounds,children:None,indices})}
  let horizontal=bounds.w()>=bounds.h();
  let midpoint=|i:usize|if horizontal{path[i].x+path[i+1].x}else{path[i].y+path[i+1].y};
  indices.sort_unstable_by(|&a,&b|midpoint(a).total_cmp(&midpoint(b)));
  let second=indices.split_off(indices.len()/2);
  let children=Some((Box::new(Self::build(path,indices)?),Box::new(Self::build(path,second)?)));
  Some(Self{bounds,children,indices:Vec::new()})
 }
 fn visit(&self,bounds:B,budget:&mut usize,f:&mut impl FnMut(usize)->bool)->bool{
  if *budget==0{return false}*budget-=1;
  if !self.bounds.intersects(bounds){return true}
  if let Some((a,b))=&self.children{a.visit(bounds,budget,f)&&b.visit(bounds,budget,f)}
  else{for &i in &self.indices{if *budget==0{return false}*budget-=1;if !f(i){return false}}true}
 }
}
fn intersections(a:&[P],b:&[P],terminals:&[P],tol:f32,budget:&mut usize)->Option<Vec<P>>{
 let tree=SegmentTree::build(b,(0..b.len().saturating_sub(1)).collect())?;
 let mut found=Vec::new();
 for aa in a.windows(2){
  let bounds=B::new(aa[0],aa[1]);
  if !tree.visit(bounds,budget,&mut |j|{
   let bb=[b[j],b[j+1]];
   if !bounds.intersects(B::new(bb[0],bb[1])){return true}
   if let Some(p)=proper_crossing(aa[0],aa[1],bb[0],bb[1]){
    if terminals.iter().any(|q|q.sub(p).len()<=tol){return true}
    if !found.iter().any(|q:&P|q.sub(p).len()<=0.20){found.push(p);if found.len()>64{return false}}
   }
   true
  }){return None}
 }
 Some(found)
}
fn self_intersections(path:&[P],near:f32,loop_size:f32,budget:&mut usize)->Option<Vec<P>>{
 let tree=SegmentTree::build(path,(0..path.len().saturating_sub(1)).collect())?;
 let mut found=Vec::new();let mut arc=vec![0_f32];
 for w in path.windows(2){arc.push(arc.last().copied()?+w[0].sub(w[1]).len());}
 for (i,a) in path.windows(2).enumerate(){
  let bounds=B::new(a[0],a[1]);
  if !tree.visit(bounds,budget,&mut |j|{
   if j<=i+1||arc[j]-arc[i+1]<near{return true}
   let b=[path[j],path[j+1]];
   if !bounds.intersects(B::new(b[0],b[1])){return true}
   if let Some(p)=proper_crossing(a[0],a[1],b[0],b[1]){
    // A tiny retraced cusp hidden entirely within the brush footprint is
    // not a distinct visible hole/crossing. Larger loops are protected.
    if arc[j]-arc[i+1]<near*3.0{
     let mut bb=B::new(p,p);
     for q in &path[i+1..=j]{bb=bb.union(B::new(*q,*q));if bb.w().hypot(bb.h())>loop_size{break}}
     if bb.w().hypot(bb.h())<=loop_size{return true}
    }
    if !found.iter().any(|q:&P|q.sub(p).len()<=0.35){found.push(p);if found.len()>64{return false}}
   }true
  }){return None}
 }
 Some(found)
}
fn self_safe(item:&Item,old:&[P],new:&[P],budget:&mut usize)->bool{
 let near=(item.width*2.+item.smooth_radius).max(0.5);
 let loop_size=(item.width*1.15).max(item.smooth_radius*0.8);
 let Some(old)=self_intersections(old,near,loop_size,budget)else{return false};
 let Some(new)=self_intersections(new,near,loop_size,budget)else{return false};
 if old.len()!=new.len(){return false}
 let limit=(item.smooth_radius+item.width).clamp(1.,8.);let mut used=vec![false;new.len()];
 for p in old{
  let Some((j,_))=new.iter().enumerate().filter(|(j,_)|!used[*j]).map(|(j,q)|(j,p.sub(*q).len())).filter(|(_,d)|*d<=limit).min_by(|a,b|a.1.total_cmp(&b.1))else{return false};used[j]=true;
 }true
}
fn pair_safe(a:&Item,b:&Item,na:&Item,nb:&Item,ap:&[P],bp:&[P],nap:&[P],nbp:&[P],budget:&mut usize)->bool{
 let tol=((a.width.max(0.1)+b.width.max(0.1))*0.5).max(0.15);
 let a_ends=endpoint_points(a);let b_ends=endpoint_points(b);let na_ends=endpoint_points(na);let nb_ends=endpoint_points(nb);
 // A terminal already on an original raw segment remains attached, even
 // if freehand smoothing put the visual centerline a fraction farther away.
 for (p,q) in a_ends.iter().zip(&na_ends){
  let before=raw_or_visible_dist(*p,b,bp)<=tol;
  let after=raw_or_visible_dist(*q,nb,nbp)<=tol;
  if before!=after{return false}
 }
 for (p,q) in b_ends.iter().zip(&nb_ends){
  let before=raw_or_visible_dist(*p,a,ap)<=tol;
  let after=raw_or_visible_dist(*q,na,nap)<=tol;
  if before!=after{return false}
 }
 let mut old_ends=a_ends;old_ends.extend(b_ends);let mut new_ends=na_ends;new_ends.extend(nb_ends);
 let Some(old)=intersections(ap,bp,&old_ends,tol.max(0.8),budget)else{return false};
 let Some(new)=intersections(nap,nbp,&new_ends,tol.max(0.8),budget)else{return false};
 if old.len()!=new.len(){return false}
 let limit=(a.smooth_radius.max(0.)+b.smooth_radius.max(0.)+tol).clamp(2.,8.);
 let mut used=vec![false;new.len()];
 for p in old{
  let Some((j,_))=new.iter().enumerate().filter(|(j,_)|!used[*j]).map(|(j,q)|(j,p.sub(*q).len())).filter(|(_,d)|*d<=limit).min_by(|a,b|a.1.total_cmp(&b.1))else{return false};used[j]=true;
 }true
}
/// Final geometric topology veto: compare actual rendered line segments,
/// including sparse interior crossings, with the original and every nearby
/// selected/unselected neighbor. Revert conflicting strokes, not unrelated
/// safe edits. Iterate because a reverted neighbor can invalidate a second.
fn protect_topology(items:&[Item],mut out:Vec<Item>,mut changed:HashSet<usize>)->Option<Vec<Item>>{
 if items.len()>4096{return None}
 let bounds:Vec<_>=items.iter().zip(&out).map(|(a,b)|rough_bounds(a).union(rough_bounds(b))).collect();
 let relevant:Vec<_>=(0..items.len()).map(|j|changed.iter().any(|i|bounds[*i].grow(8.).intersects(bounds[j]))).collect();
 let old_paths:Vec<_>=items.iter().enumerate().map(|(i,p)|if relevant[i]{visible_path(p)}else{None}).collect();
 let mut new_paths:Vec<_>=out.iter().enumerate().map(|(i,p)|if relevant[i]{visible_path(p)}else{None}).collect();
 let mut budget=18_000_000usize;
 loop{
  let mut revert=HashSet::new();let mut seen=HashSet::new();
  for &i in &changed{
   let before=bounds[i].grow(8.);
   for j in 0..items.len(){if i==j{continue}let key=(i.min(j),i.max(j));if !seen.insert(key){continue}
    if !before.intersects(bounds[j]){continue}
    let (Some(a),Some(b),Some(na),Some(nb))=(&old_paths[i],&old_paths[j],&new_paths[i],&new_paths[j])else{
     if matches!(items[j].kind.as_str(),"Pen"|"Line"|"Arrow"|"Rectangle"|"Square"|"Triangle"|"Diamond"|"Circle"|"Ellipse"|"Sectors"){revert.insert(i);if changed.contains(&j){revert.insert(j);}}continue
    };
    if !pair_safe(&items[i],&items[j],&out[i],&out[j],a,b,na,nb,&mut budget){revert.insert(i);if changed.contains(&j){revert.insert(j);}}
   }
  }
  for &i in &changed{
   if items[i].points.len()>12{
    if let (Some(a),Some(b))=(&old_paths[i],&new_paths[i]){if !self_safe(&items[i],a,b,&mut budget){revert.insert(i);}}
   }
  }
  if revert.is_empty(){break}
  for i in revert{out[i]=items[i].clone();new_paths[i]=old_paths[i].clone();changed.remove(&i);}
  if changed.is_empty(){return None}
 }
 Some(out)
}
/// A selection-level independent geometry edit. All actual changes are
/// returned together so the editor uses its single undo checkpoint.
pub(super) fn beautify(items:&[Item],selected:&[usize])->Option<Vec<Item>>{
 let selected:HashSet<usize>=selected.iter().copied().filter(|i|*i<items.len()).collect();
 if selected.is_empty()||items.len()>4096||items.iter().map(|i|i.points.len()).fold(0usize,usize::saturating_add)>300_000{return None}
 // Sort indices for deterministic geometry even if UI selection order varies.
 let mut indices:Vec<_>=selected.iter().copied().collect();indices.sort_unstable();
 let mut nodes=Vec::new();let mut candidates=Vec::new();let mut recognized=HashSet::new();
 for index in indices{
  let item=&items[index];let Some((points,arcs))=eligible_poly(item)else{continue};
  let span=points.iter().fold(B::new(points[0],points[0]),|b,p|b.union(B::new(*p,*p)));let diagonal=span.w().hypot(span.h());
  if diagonal<0.05||!diagonal.is_finite(){continue}
  let capture=if item.smooth_radius>0.{item.smooth_radius}else{item.width.max(0.1)*0.75};
  let limit=(capture*0.85+item.width.max(0.)*0.15).max(0.02).min(diagonal*0.08);
  if nodes.len()+points.len()>2048||candidates.len()>=256{break}
  let len=points.len();let mut ids=Vec::new();
  for (n,p) in points.into_iter().enumerate(){ids.push(nodes.len());nodes.push(Node{p,limit,width:item.width.max(0.1),owner:index,terminal:n==0||n+1==len});}
  recognized.insert(index);candidates.push(Candidate{index,nodes:ids,arcs});
 }
 let mut x=Groups::new(&nodes,Axis::Horizontal);let mut y=Groups::new(&nodes,Axis::Vertical);
 // Repeated-arch paths retain their external attachment locations. Only
 // the recognized arch section and confidently linear leads are redrawn.
 for c in &candidates{if !c.arcs.is_empty(){
  let first=c.nodes[0];let last=*c.nodes.last().unwrap();
  pin_xy(&mut x,&mut y,first,nodes[first].p);pin_xy(&mut x,&mut y,last,nodes[last].p);
 }}
 // First lock exact endpoints and pre-existing visual contact groups.
 for a in 0..nodes.len(){if !nodes[a].terminal{continue}
  for b in 0..nodes.len(){if a==b||nodes[a].owner==nodes[b].owner||nodes[b].terminal&&b<a{continue}
   let dist=nodes[a].p.sub(nodes[b].p).len();
   if dist<=contact_distance(&nodes[a],&nodes[b]){join_xy(&mut x,&mut y,a,b);}
  }
 }
 // Keep attached endpoints on unmodified paths/objects fixed. Only a
 // single close endpoint is allowed to create a fixed anchor; ambiguous
 // groups are left alone rather than guessing which geometry is connected.
 if items.len()<=4096{
  let anchors:Vec<(P,f32)>=items.iter().enumerate().filter(|(i,_)|!recognized.contains(i)).flat_map(|(_,i)|endpoint_points(i).into_iter().map(move|p|(p,i.width.max(0.1)))).filter(|(p,_)|p.x.is_finite()&&p.y.is_finite()).take(4096).collect();
  for (n,node) in nodes.iter().enumerate(){if !node.terminal{continue}
   let mut close:Vec<_>=anchors.iter().filter_map(|(p,w)|{let d=node.p.sub(*p).len();(d<=(node.width.min(*w)*0.5).min(node.limit*0.75)).then_some((*p,d))}).collect();
   close.sort_by(|a,b|a.1.total_cmp(&b.1));
   if let Some((p,d))=close.first(){if close.get(1).is_none_or(|(q,e)|q.sub(*p).len()<0.001||*e>*d*1.5+0.1){pin_xy(&mut x,&mut y,n,*p);}else{pin_xy(&mut x,&mut y,n,node.p);}}
  }
 }
 // Existing endpoint-to-interior contacts on near-axis segments: attach
 // transverse coordinate to that segment BEFORE straightening. This keeps
 // T junctions on their pre-existing line, without extending the line or
 // inferring a connection across a gap. Diagonal joints are held in place.
 let mut segments=Vec::new();
 for c in &candidates{for (k,w) in c.nodes.windows(2).enumerate(){if !c.arcs.iter().any(|(at,_)|*at==k){segments.push((w[0],w[1]));}}}
 let input_bounds:Vec<_>=items.iter().map(rough_bounds).collect();
 let relevant:Vec<_>=(0..items.len()).map(|i|nodes.iter().filter(|n|n.terminal).any(|n|input_bounds[i].grow(n.limit).contains(n.p))).collect();
 let original_paths:Vec<_>=items.iter().enumerate().map(|(i,p)|if relevant[i]{visible_path(p)}else{None}).collect();
 for (n,node) in nodes.iter().enumerate(){if !node.terminal{continue}
  let mut touching=Vec::new();
  // Unmodified paths, including interior of an ordinary sparse line:
  // pin to actual nearest point only when already touching.
  if items.len()<=4096{
   let mut anchors=Vec::new();
   for(index,i)in items.iter().enumerate(){if recognized.contains(&index){continue}let Some(path)=&original_paths[index]else{continue};
    if !input_bounds[index].grow(node.limit+i.width).contains(node.p){continue}
    let mut nearest=None;for w in path.windows(2){let d=w[1].sub(w[0]);let sq=dot(d,d);if sq<=0.00001{continue}
     let t=(dot(node.p.sub(w[0]),d)/sq).clamp(0.,1.);let q=w[0].add(d.mul(t));let e=q.sub(node.p).len();
     if nearest.is_none_or(|(_,prior)|e<prior){nearest=Some((q,e));}
    }
    if let Some((q,e))=nearest{if e<=(node.width+i.width.max(0.1))*0.5&&e<=node.limit*0.9{anchors.push((q,e));}}
   }
   anchors.sort_by(|a,b|a.1.total_cmp(&b.1));
   if let Some((q,e))=anchors.first(){if anchors.get(1).is_none_or(|(p,d)|p.sub(*q).len()<0.2||*d>*e+0.8){pin_xy(&mut x,&mut y,n,*q);}else{pin_xy(&mut x,&mut y,n,node.p);}}
  }
  let mut distances=std::collections::HashMap::new();
  for &(a,b) in &segments{if nodes[a].owner==node.owner||nodes[b].owner==node.owner{continue}
   let owner=nodes[a].owner;let Some(original)=original_paths[owner].as_ref()else{continue};
   if !input_bounds[owner].grow(node.limit).contains(node.p){continue}
   let original_distance=*distances.entry(owner).or_insert_with(||raw_or_visible_dist(node.p,&items[owner],original));
   if original_distance>(node.width+nodes[a].width)*0.5{continue}
   let ab=nodes[b].p.sub(nodes[a].p);let sq=dot(ab,ab);if sq<=0.01{continue}let t=dot(node.p.sub(nodes[a].p),ab)/sq;
   if t<0.08||t>0.92{continue}let point=nodes[a].p.add(ab.mul(t));let dist=point.sub(node.p).len();
   // Candidate chord may differ from the original bowed path. Preserve
   // the original contact, then map it onto the nearest fitted leg.
   if dist<=node.limit+nodes[a].limit{touching.push((dist,a,b,point));}
  }
  touching.sort_by(|a,b|a.0.total_cmp(&b.0));
  let Some(&(d,a,b,point))=touching.first()else{continue};
  // At ambiguous crossings do not guess which stroke owns a junction.
  if touching.get(1).is_some_and(|(e,_,_,p)|*e<=d+0.8&&point.sub(*p).len()>0.2){pin_xy(&mut x,&mut y,n,node.p);continue}
  match near_axis(nodes[a].p,nodes[b].p){
   Some(Axis::Horizontal)=>{
    if y.can_union(a,b)&&y.can_union(n,a)&&y.can_union(n,b){y.union(a,b);y.union(n,a);}
    else{pin_xy(&mut x,&mut y,n,node.p);}
   }
   Some(Axis::Vertical)=>{
    if x.can_union(a,b)&&x.can_union(n,a)&&x.can_union(n,b){x.union(a,b);x.union(n,a);}
    else{pin_xy(&mut x,&mut y,n,node.p);}
   }
   None=>{pin_xy(&mut x,&mut y,a,nodes[a].p);pin_xy(&mut x,&mut y,b,nodes[b].p);pin_xy(&mut x,&mut y,n,point);}
  }
 }
 // Axis constraints are applied after topology, with bounded movement.
 for c in &candidates{for w in c.nodes.windows(2){
  let(a,b)=(w[0],w[1]);match near_axis(nodes[a].p,nodes[b].p){
   Some(Axis::Horizontal)=>{y.union(a,b);}
   Some(Axis::Vertical)=>{x.union(a,b);}
   None=>{}
  }
 }}
 // Similar short parallel strokes get common longitudinal extents, while
 // transverse separation and their existing attachments remain distinct.
 let singles:Vec<_>=candidates.iter().filter(|c|c.arcs.is_empty()&&c.nodes.len()==2).filter_map(|c|{
  let(a,b)=(c.nodes[0],c.nodes[1]);let axis=near_axis(nodes[a].p,nodes[b].p)?;let coord=|p:P|if axis==Axis::Horizontal{p.x}else{p.y};
  let(lo,hi)=if coord(nodes[a].p)<=coord(nodes[b].p){(a,b)}else{(b,a)};
  Some((axis,lo,hi,coord(nodes[hi].p)-coord(nodes[lo].p)))
 }).collect();
 for i in 0..singles.len(){for j in i+1..singles.len(){
  let(axis,a,b,la)=singles[i];let(other,c,d,lb)=singles[j];if axis!=other{continue}
  let min=la.min(lb);let max=la.max(lb);if min<12.||max>min*1.24||max>240.{continue}
  let coord=|p:P|if axis==Axis::Horizontal{p.x}else{p.y};let across=|p:P|if axis==Axis::Horizontal{p.y}else{p.x};
  if (coord(nodes[a].p)-coord(nodes[c].p)).abs()>min*0.17||(coord(nodes[b].p)-coord(nodes[d].p)).abs()>min*0.17{continue}
  let gap=((across(nodes[a].p)+across(nodes[b].p))-(across(nodes[c].p)+across(nodes[d].p))).abs()/2.;
  if gap<nodes[a].width.max(nodes[c].width)*1.15||gap>min*0.75{continue}
  let g=if axis==Axis::Horizontal{&mut x}else{&mut y};if g.can_union(a,c)&&g.can_union(b,d){g.union(a,c);g.union(b,d);}
 }}
 let final_points:Vec<P>=(0..nodes.len()).map(|n|P::new(x.value(n),y.value(n))).collect();
 let mut revised=None;let mut changed=HashSet::new();
 for c in candidates{
  let points:Vec<_>=c.nodes.iter().map(|n|final_points[*n]).collect();
  // Reject any collapsed segment; don't turn a long stroke into a dot.
  if points.windows(2).any(|p|p[0].sub(p[1]).len()<0.01){continue}
  let points=if !c.arcs.is_empty(){
   let mut result=vec![points[0]];
   for (k,w) in points.windows(2).enumerate(){
    if let Some((_,fit))=c.arcs.iter().find(|(at,_)|*at==k){
     result.extend(build_lobes(w[0],w[1],*fit).into_iter().skip(1));
    }else{result.push(w[1]);}
   }result
  }else{points};
  let old=&items[c.index];if (old.smooth_radius==0.||old.points.len()==2)&&points.len()==old.points.len()&&points.iter().zip(&old.points).all(|(a,b)|a.sub(*b).len()<0.001){continue}
  let list=revised.get_or_insert_with(||items.to_vec());list[c.index].points=points;list[c.index].smooth_radius=0.;changed.insert(c.index);
 }
 // Preserve coordinated whole-object edits first. Complex independent
 // paths are tested one at a time against those retained edits; a failed
 // candidate must not roll back unrelated already-safe objects.
 let mut out=revised.and_then(|r|protect_topology(items,r,changed.clone())).unwrap_or_else(||items.to_vec());
 let mut any=out.iter().zip(items).any(|(a,b)|a.points!=b.points||a.smooth_radius!=b.smooth_radius);
 let mut budget=18_000_000usize;
 let original_paths:Vec<_>=items.iter().map(visible_path).collect();
 let mut paths:Vec<_>=out.iter().map(visible_path).collect();
 let mut remaining:Vec<_>=selected.into_iter().collect();remaining.sort_unstable();
 for index in remaining{
  if recognized.contains(&index)||budget==0{continue}
  let Some(result)=local_cleanup(&items[index])else{continue};
  let(Some(old),Some(new))=(&original_paths[index],visible_path(&result))else{continue};
  if !self_safe(&items[index],old,&new,&mut budget){continue}
  let bounds=rough_bounds(&items[index]).union(rough_bounds(&result)).grow(8.);
  let mut safe=true;
  for j in 0..items.len(){
   if j==index||!bounds.intersects(rough_bounds(&items[j]).union(rough_bounds(&out[j]))){continue}
   if let (Some(bp),Some(nbp))=(&original_paths[j],&paths[j]){
    if !pair_safe(&items[index],&items[j],&result,&out[j],old,bp,&new,nbp,&mut budget){safe=false;break}
   }else if matches!(items[j].kind.as_str(),"Pen"|"Line"|"Arrow"|"Rectangle"|"Square"|"Triangle"|"Diamond"|"Circle"|"Ellipse"|"Sectors"){safe=false;break}
  }
  if safe{out[index]=result;paths[index]=Some(new);any=true;}
 }
 any.then_some(out)
}

#[cfg(test)]
mod tests{
 use super::*;
 fn p(x:f32,y:f32)->P{P::new(x,y)}
 fn pen(points:Vec<P>)->Item{Item{points,width:5.,smooth_radius:6.,color:"#1777ff".into(),..Default::default()}}
 fn segment(a:P,b:P,jitter:f32)->Vec<P>{let d=b.sub(a);let n=P::new(-d.y,d.x).mul(1./d.len());(0..=30).map(|i|a.add(d.mul(i as f32/30.)).add(n.mul(if i==0||i==30{0.}else if i%2==0{jitter}else{-jitter}))).collect()}
 #[test]
 fn aligned_connected_graph_and_parallel_strokes(){
  let items=vec![
   pen(segment(p(0.,0.),p(100.,5.),0.8)),
   pen(segment(p(100.,5.),p(103.,90.),0.8)),
   pen(segment(p(50.,2.5),p(51.,-40.),0.6)),
   pen(segment(p(20.,40.),p(60.,40.),0.6)),
   pen(segment(p(22.,50.),p(61.,51.),0.6)),
  ];
  let out=beautify(&items,&[0,1,2,3,4]).unwrap();
  let a=&out[0].points;let b=&out[1].points;let branch=&out[2].points;
  assert_eq!(a.len(),2);assert_eq!(b.len(),2);assert!((a[0].y-a[1].y).abs()<0.001);assert!((b[0].x-b[1].x).abs()<0.001);
  assert_eq!(a[1],b[0],"shared endpoint separated");
  assert!((branch[0].y-a[0].y).abs()<0.001,"existing T-junction lost");
  let p=&out[3].points;let q=&out[4].points;assert_eq!(p[0].x,q[0].x);assert_eq!(p[1].x,q[1].x);assert!((p[0].y-q[0].y).abs()>6.);
 }
 #[test]
 fn repeated_arches_are_equal_but_single_or_ambiguous_curves_unchanged(){
  let mut irregular=vec![];let widths=[35.,42.,38.];let mut x=0.;
  for (j,w) in widths.into_iter().enumerate(){for n in 0..=30{let a=std::f32::consts::PI*n as f32/30.;let dx=w/2.*(1.-a.cos());let h=w/2.*(1.+0.08*(j as f32-1.));irregular.push(p(x+dx, -h*a.sin()));}x+=w;}
  let item=pen(irregular);let out=beautify(&[item.clone()],&[0]).unwrap();let points=&out[0].points;assert_eq!(points.first(),item.points.first());assert_eq!(points.last(),item.points.last());
  let step=(points.len()-1)/3;assert_eq!(points.len(),3*step+1);
  for n in 0..=3{assert!((points[n*step].y).abs()<0.001);assert!((points[n*step].x-x*n as f32/3.).abs()<0.001);}
  let peak=|j:usize|points[j*step..=(j+1)*step].iter().map(|p|-p.y).fold(0.,f32::max);
  assert!((peak(0)-peak(1)).abs()<0.001&&(peak(1)-peak(2)).abs()<0.001);
  let arc=pen((0..=100).map(|n|{let a=std::f32::consts::PI*n as f32/100.;p(60.*a.cos(),60.*a.sin())}).collect());
  assert!(beautify(&[arc],&[0]).is_none());
 }
 #[test]
 fn repeated_arch_subsequence_keeps_clear_lead_in_and_out(){
  let mut points=segment(p(0.,-34.),p(0.,0.),0.4);
  let widths=[35.,42.,38.];let mut x=0.;
  for w in widths{for n in 1..=40{let a=std::f32::consts::PI*n as f32/40.;points.push(p(x+w/2.*(1.-a.cos()),-w/2.*a.sin()));}x+=w;}
  points.extend(segment(p(x,0.),p(x,-28.),0.4));
  let original=pen(points);let out=beautify(&[original.clone()],&[0]).expect("mixed clear leads and repeated arches");
  assert_eq!(out[0].smooth_radius,0.);let points=&out[0].points;
  assert!(points.len()>90,"expected dense smooth equal arches, not polygonized curve");
  assert_eq!(points.first(),original.points.first());assert_eq!(points.last(),original.points.last());
  assert!(points.iter().filter(|p|p.y.abs()<2.).count()>=3,"should retain repeated baseline cusp attachments");
  assert!(points.iter().all(|p|p.x>=-4.&&p.x<=x+4.&&p.y>=-38.&&p.y<=5.));
 }
 #[test]
 fn long_mixed_path_retains_multiple_repeated_arch_runs(){
  let mut points=segment(p(-180.,-2.),p(0.,0.),0.7);
  let arches=|out:&mut Vec<P>,x0:f32,y0:f32,rev:bool|{
   let mut x=x0;for (j,w) in [31.,38.,34.,36.].into_iter().enumerate(){
    for n in 1..=42{let t=std::f32::consts::PI*n as f32/42.;out.push(p(x+w*0.5*(1.-t.cos()),y0+if rev{w*0.5*t.sin()}else{-w*0.5*t.sin()}));}
    x+=w;if j+1<4{out.push(p(x-0.9,y0+0.5));out.push(p(x,y0));}
   }x
  };
  let x=arches(&mut points,0.,0.,false);
  points.extend(segment(p(x,0.),p(x+180.,1.),0.6).into_iter().skip(1));
  let tail=arches(&mut points,x+180.,1.,true);
  points.extend(segment(p(tail,1.),p(tail,88.),0.6).into_iter().skip(1));
  let item=pen(points);let (_,_,spans)=arch_spans(&item.points,item.smooth_radius).expect("repeated spans recognized in mixed path");
  assert!(spans.len()>=2,"should retain each independent repeated motif");
  let out=beautify(&[item.clone()],&[0]).expect("mixed geometry confidently improved");
  assert_eq!(out[0].points.first(),item.points.first());assert_eq!(out[0].points.last(),item.points.last());
  assert_eq!(out[0].smooth_radius,0.);
 }
 #[test]
 fn local_straight_sections_leave_complex_curve_rendering_intact(){
  let mut raw=segment(p(0.,0.),p(120.,4.),0.8);
  for n in 1..=220{let t=n as f32/220.;raw.push(p(120.+130.*t,4.+34.*(std::f32::consts::PI*t).sin()+6.*(std::f32::consts::TAU*t).sin()));}
  raw.extend(segment(p(250.,4.),p(250.,114.),0.6).into_iter().skip(1));
  let item=pen(raw);let old=stroke_polyline(&item.points,item.smooth_radius,0.04);
  let out=beautify(&[item.clone()],&[0]).expect("long near-axis sections should improve");
  assert_eq!(out[0].points.first(),item.points.first());assert_eq!(out[0].points.last(),item.points.last());
  // The center of the ambiguous smooth curve is visually preserved, not
  // replaced by a polygon or forcibly repeated motif.
  for v in old.iter().filter(|p|p.x>170.&&p.x<205.){assert!(point_path_dist(*v,&out[0].points)<0.25,"unrecognized curve was rewritten");}
 }
 #[test]
 fn visible_self_crossing_cannot_be_removed_or_created(){
  let old=[p(0.,0.),p(80.,80.),p(0.,80.),p(80.,0.)];let new=[p(0.,0.),p(80.,0.)];
  let item=pen(old.to_vec());let mut budget=100_000;
  assert!(!self_safe(&item,&old,&new,&mut budget));
  assert!(!self_safe(&item,&new,&old,&mut budget));
 }
 #[test]
 fn isolated_smooth_arc_is_not_given_local_flat_spots(){
  let item=pen((0..=180).map(|n|{let a=std::f32::consts::PI*n as f32/180.;p(130.*a.cos(),130.*a.sin())}).collect());
  assert!(beautify(&[item],&[0]).is_none());
 }
 #[test]
 fn unselected_endpoint_and_color_style_are_preserved(){
  let mut a=pen(segment(p(10.,10.),p(102.,16.),1.));a.style="Точки".into();a.erasures=vec![Erasure{width:4.,points:vec![p(40.,10.)]}];
  let fixed=Item{kind:"Line".into(),x:102.,y:16.,w:0.,h:50.,..Default::default()};
  let items=vec![a,fixed];let out=beautify(&items,&[0]).unwrap();
  assert_eq!(out[0].points[1],p(102.,16.));assert_eq!(out[0].color,items[0].color);assert_eq!(out[0].style,items[0].style);
  assert_eq!(serde_json::to_value(&out[0].erasures).unwrap(),serde_json::to_value(&items[0].erasures).unwrap());
  assert_eq!(serde_json::to_value(&out[1]).unwrap(),serde_json::to_value(&items[1]).unwrap());
 }
}
