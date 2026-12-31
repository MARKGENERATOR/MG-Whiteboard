// Geometry-only regression coverage for selection-level beautification.
use crate::model::*;

fn p(x:f32,y:f32)->P{P::new(x,y)}
fn pen(points:&[(f32,f32)])->Item{Item{kind:"Pen".into(),points:points.iter().map(|&(x,y)|p(x,y)).collect(),smooth_radius:6.,width:0.5,..Default::default()}}
fn poly(i:&Item)->Vec<P>{match i.kind.as_str(){
 "Pen"=>stroke_polyline(&i.points,i.smooth_radius,0.02),
 "Line"|"Arrow"=>vec![p(i.x,i.y),p(i.x+i.w,i.y+i.h)],
 _=>i.poly(),
}}
fn dist(q:P,pts:&[P])->f32{pts.windows(2).map(|s|segment_dist(q,s[0],s[1])).fold(f32::INFINITY,f32::min)}
fn cross(a:P,b:P)->f32{a.x*b.y-a.y*b.x}
fn intersection(a:P,b:P,c:P,d:P)->Option<P>{
 let ab=b.sub(a);let cd=d.sub(c);let det=cross(ab,cd);
 if det.abs()<1e-6{return None}
 let t=cross(c.sub(a),cd)/det;let u=cross(c.sub(a),ab)/det;
 if (-1e-4..=1.0001).contains(&t)&&(-1e-4..=1.0001).contains(&u){Some(a.add(ab.mul(t.clamp(0.,1.))))}else{None}
}
// Deduplicate inclusive intersections: beautifier may insert a vertex at a
// junction, which gives several segment pairs representing the same crossing.
fn crossings(a:&[P],b:&[P])->Vec<P>{
 let mut out=Vec::new();
 for x in a.windows(2){for y in b.windows(2){
  if let Some(q)=intersection(x[0],x[1],y[0],y[1]){
   if !out.iter().any(|v:&P|v.sub(q).len()<0.1){out.push(q);}
  }
 }}out
}
fn json(i:&Item)->serde_json::Value{serde_json::to_value(i).unwrap()}

#[test]
fn sparse_segment_interior_t_junction_remains_connected(){
 // The attached stroke starts strictly between the two middle raw samples
 // of the host. Matching endpoints or nearest captured vertices alone will
 // miss this attachment.
 let host=pen(&[(0.,0.),(20.,2.),(80.,4.),(100.,0.)]);
 let branch=pen(&[(50.,3.),(49.,26.),(51.,70.),(50.,90.)]);
 let join=branch.points[0];
 assert!(dist(join,&host.points)<0.001);
 assert!(host.points.iter().all(|q|q.sub(join).len()>20.));
 assert!(dist(join,&poly(&host))<0.8);
 let original=vec![host,branch];
 let output=straighten_selected(&original,&[0,1]).expect("line-like connected geometry should be made neater");
 let line=poly(&output[0]);let start=output[1].points[0];
 assert!(dist(start,&line)<0.8,"branch endpoint detached from host interior: {:?}",start);
 assert!(start.sub(line[0]).len()>20.&&start.sub(*line.last().unwrap()).len()>20.,"branch must not snap to a remote host endpoint");
 assert!(start.sub(join).len()<8.,"junction moved implausibly far");
 assert!(output[0].smooth_radius==0.||output[1].smooth_radius==0.,"conservative topology rule must still allow useful beautification");
}

#[test]
fn sparse_segment_crossing_remains_one_crossing(){
 // Both strokes intersect well inside sparsely sampled raw segments; no
 // captured vertex is near the intersection.
 let a=pen(&[(0.,0.),(20.,15.),(80.,83.),(100.,100.)]);
 let b=pen(&[(0.,100.),(25.,72.),(75.,28.),(100.,0.)]);
 let before=crossings(&poly(&a),&poly(&b));assert_eq!(before.len(),1);
 let at=before[0];assert!(a.points.iter().chain(&b.points).all(|q|q.sub(at).len()>20.));
 let original=vec![a,b];
 let output=straighten_selected(&original,&[0,1]).expect("clear crossing line-like selection should be editable");
 let after=crossings(&poly(&output[0]),&poly(&output[1]));
 assert_eq!(after.len(),1,"must neither lose crossing nor introduce multiple crossings: {after:?}");
 assert!(after[0].sub(at).len()<8.,"crossing moved implausibly far");
}

#[test]
fn straighten_may_not_create_crossing_with_fixed_unselected_segment(){
 // A shallow bow has an actual gap over a fixed short line. The naive
 // endpoint-to-endpoint chord crosses the line; a safe implementation may
 // keep a local detour or refuse beautification for this stroke.
 let a=pen(&[(0.,0.),(30.,3.),(70.,3.),(100.,0.)]);
 let fixed=Item{kind:"Line".into(),x:50.,y:-10.,w:0.,h:11.,width:0.5,..Default::default()};
 assert!(crossings(&poly(&a),&poly(&fixed)).is_empty());
 assert_eq!(crossings(&[a.points[0],*a.points.last().unwrap()],&poly(&fixed)).len(),1,"fixture naive chord must be unsafe");
 let original=vec![a,fixed];
 let output=straighten_selected(&original,&[0]).unwrap_or_else(||original.clone());
 assert_eq!(json(&output[1]),json(&original[1]),"unselected ordinary segment must remain byte-for-byte equivalent");
 assert!(crossings(&poly(&output[0]),&poly(&output[1])).is_empty(),"new crossing through fixed unselected segment");
}

#[test]
fn mixed_selection_does_not_rewrite_ordinary_items_or_nonselected_pen(){
 let a=pen(&[(0.,0.),(25.,1.),(50.,-1.),(75.,1.),(100.,0.)]);
 let mut original=vec![a];
 for (n,kind) in ["Rectangle","Ellipse","Text","Image","Line","Arrow","Sectors","Triangle"].iter().enumerate(){
  original.push(Item{kind:(*kind).into(),x:300.+n as f32*130.,y:50.,w:65.,h:35.,text:"Обычный объект".into(),image:if *kind=="Image"{Some(vec![1,2,3,4])}else{None},..Default::default()});
 }
 original.push(pen(&[(0.,200.),(30.,202.),(70.,198.),(100.,200.)]));
 let selected=(0..original.len()-1).collect::<Vec<_>>();
 let output=straighten_selected(&original,&selected).expect("eligible isolated freehand line should change");
 assert_eq!(output.len(),original.len());
 assert_ne!(json(&output[0]),json(&original[0]));
 for n in 1..original.len(){assert_eq!(json(&output[n]),json(&original[n]),"changed ordinary or nonselected item {n}");}
}

#[test]
fn attachment_to_fixed_diagonal_segment_is_not_detached(){
 // The branch touches the *interior* of an ordinary diagonal Line. Vertical
 // axis alignment can shift its terminal sideways, so preserve that exact
 // attachment or retain the original path.
 let branch=pen(&[(50.,50.),(51.,65.),(53.,82.),(55.,100.)]);
 let fixed=Item{kind:"Line".into(),x:0.,y:0.,w:100.,h:100.,width:0.5,..Default::default()};
 let original=vec![branch,fixed];
 assert!(dist(original[0].points[0],&poly(&original[1]))<0.001);
 let output=straighten_selected(&original,&[0]).unwrap_or_else(||original.clone());
 assert_eq!(json(&output[1]),json(&original[1]));
 assert!(dist(output[0].points[0],&poly(&output[1]))<0.8,"axis alignment detached fixed interior junction");
 assert_eq!(crossings(&poly(&output[0]),&poly(&output[1])).len(),1);
}
