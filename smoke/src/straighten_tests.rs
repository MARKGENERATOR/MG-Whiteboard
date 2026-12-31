use crate::{model::*,render};
fn p(x:f32,y:f32)->P{P::new(x,y)}
fn stroke(points:Vec<P>)->Item{Item{points,width:6.,smooth_radius:6.,color:"#ef4144".into(),style:"Пунктир".into(),erasures:vec![Erasure{width:8.,points:vec![p(20.,8.),p(20.,18.)]}],..Default::default()}}
fn leg(a:P,b:P,n:usize,jitter:f32)->Vec<P>{
 let d=b.sub(a);let normal=P::new(-d.y/d.len(),d.x/d.len());
 (0..=n).map(|k|{let q=a.add(d.mul(k as f32/n as f32));if k==0||k==n{q}else{q.add(normal.mul(if k%2==0{jitter}else{-jitter}))}}).collect()
}
#[test]
fn straightened_single_leg_preserves_exact_endpoints_and_style(){
 let first=p(3.,9.);let last=p(203.,47.);let mut i=stroke(leg(first,last,50,2.));
 let original=serde_json::to_value(&i).unwrap();
 assert!(i.straighten_freehand());assert_eq!(i.points,vec![first,last]);assert_eq!(i.smooth_radius,0.);
 let after=serde_json::to_value(&i).unwrap();
 for(key,value)in original.as_object().unwrap(){if !matches!(key.as_str(),"Points"|"SmoothRadius"){assert_eq!(&after[key],value,"unexpected field changed: {key}")}}
 assert_eq!(stroke_polyline(&i.points,i.smooth_radius,0.0001),vec![first,last]);
 assert!(!i.straighten_freehand());
 let encoded=serde_json::to_string(&i).unwrap();let restored:Item=serde_json::from_str(&encoded).unwrap();
 assert_eq!(restored.points,i.points);assert_eq!(restored.smooth_radius,0.);
}
#[test]
fn multi_leg_circuit_keeps_sharp_exact_corners(){
 let vertices=[p(3.,10.),p(103.,10.),p(103.,95.),p(198.,95.)];
 let points=vertices.windows(2).flat_map(|pair|leg(pair[0],pair[1],32,1.2)).collect();
 let mut i=stroke(points);assert!(i.straighten_freehand());
 assert_eq!(i.points.len(),4,"recognized lines: {:?}",i.points);
 for (a,b) in i.points.iter().zip(vertices){assert!(a.sub(b).len()<3.,"fitted corner {a:?} moved from {b:?}")}
 assert_eq!(i.points.first(),Some(&vertices[0]));assert_eq!(i.points.last(),Some(&vertices[3]));
 let poly=stroke_polyline(&i.points,0.,0.001);assert_eq!(poly,i.points);
 for c in stroke_segments(&i.points,0.){assert!(segment_dist(c.c1,c.a,c.b)<0.001);assert!(segment_dist(c.c2,c.a,c.b)<0.001);}
 let path=render::pen_path(&i.points,i.smooth_radius,false).unwrap();
 assert_eq!(path.segments().filter(|s|matches!(s,tiny_skia::PathSegment::LineTo(..))).count(),3,"raster/PDF path must preserve three exact straight legs");
 assert_eq!(path.segments().filter(|s|matches!(s,tiny_skia::PathSegment::CubicTo(..))).count(),0);
}
#[test]
fn circles_curves_filled_and_retraced_paths_are_not_polygonized(){
 for count in [32,80,160]{
  let circle=(0..=count).map(|k|{let a=std::f32::consts::TAU*k as f32/count as f32;p(80.*a.cos(),80.*a.sin())}).collect();
  let arc=(0..=count).map(|k|{let a=std::f32::consts::PI*k as f32/count as f32;p(80.*a.cos(),80.*a.sin())}).collect();
  for points in [circle,arc]{let mut i=stroke(points);let original=serde_json::to_value(&i).unwrap();assert!(!i.straighten_freehand());assert_eq!(serde_json::to_value(&i).unwrap(),original);}
 }
 let mut filled=stroke(leg(p(0.,0.),p(100.,4.),40,1.));filled.fill_color=Some("#ffffff".into());assert!(!filled.straighten_freehand());
 let mut back=stroke(vec![p(0.,0.),p(40.,0.),p(15.,0.),p(100.,0.)]);assert!(!back.straighten_freehand());
}
#[test]
fn selection_updates_only_eligible_objects_and_preserves_legacy_projects(){
 let a=stroke(leg(p(0.,0.),p(100.,0.),40,1.));
 // Keep the ordinary shape isolated: this test covers selection scope,
 // not tangent/crossing veto (covered by beautify_topology_tests).
 let b=Item{kind:"Circle".into(),x:200.,y:100.,w:80.,h:80.,..Default::default()};
 let c=stroke(leg(p(0.,20.),p(100.,24.),40,1.));
 let items=vec![a,b,c];assert!(straighten_selected(&items,&[1,99]).is_none());
 let revised=straighten_selected(&items,&[0,0,1,99]).unwrap();assert_eq!(revised.len(),items.len());
 assert_eq!(revised[0].smooth_radius,0.);assert_eq!(revised[0].points.len(),2);
 for n in [1,2]{assert_eq!(serde_json::to_value(&revised[n]).unwrap(),serde_json::to_value(&items[n]).unwrap());}
 assert!(straighten_selected(&revised,&[0,1]).is_none());
 let legacy:Item=serde_json::from_str(r#"{"Kind":"Pen","Points":[{"X":0,"Y":0},{"X":2,"Y":4},{"X":6,"Y":2}]}"#).unwrap();
 assert_eq!(legacy.smooth_radius,6.,"older projects retain positive-radius smoothing");
}
