use crate::{gpu::{capsule_mesh,visible_interval},model::{P,segment_dist}};
use egui::{pos2,vec2,Color32,Mesh,Pos2,Rect};

// Software sampling of interpolated GPU vertex coverage at a non-edge
// position. Alpha is blended as the Glow pipeline would blend overlapping
// triangles. R8's continuous strip must be invariant to sample density.
fn alpha_at(mesh:&Mesh,p:Pos2)->f32{
 let cross=|a:egui::Vec2,b:egui::Vec2|a.x*b.y-a.y*b.x;
 let mut alpha=0f32;
 for ix in mesh.indices.chunks_exact(3){
  let a=mesh.vertices[ix[0] as usize];let b=mesh.vertices[ix[1] as usize];let c=mesh.vertices[ix[2] as usize];
  let denom=cross(b.pos-a.pos,c.pos-a.pos);if denom.abs()<1e-8{continue}
  let u=cross(b.pos-p,c.pos-p)/denom;let v=cross(c.pos-p,a.pos-p)/denom;let w=1.-u-v;
  // The selected test points are strictly inside triangles. Shared boundaries
  // are excluded to emulate the hardware's single-owner top-left rule.
  if u>1e-6&&v>1e-6&&w>1e-6{
   let a=(u*a.color.a() as f32+v*b.color.a() as f32+w*c.color.a() as f32)/255.;
   alpha=a+alpha*(1.-a);
  }
 }
 alpha
}
#[test]fn r8_density_independent_aa_at_fractional_zoom_for_red_blue_black(){
 let colors=[Color32::from_rgb(239,65,68),Color32::from_rgb(55,127,233),Color32::from_rgb(21,27,42)];
 let start=pos2(30.,30.);let dir=vec2(0.8,0.6);let normal=vec2(-dir.y,dir.x);
 let dense:Vec<_>=(0..101).map(|i|start+dir*i as f32).collect();let sparse=[dense[0],dense[100]];
 for zoom in [0.1,0.45,1.,10.]{
  for ppp in [1.,1.5,2.]{
   let width=6.*zoom;let feather=1.5/ppp;
   for color in colors{
    let a=capsule_mesh(&dense,width,color,feather);let b=capsule_mesh(&sparse,width,color,feather);
    let outer=(width+feather)/2.;
    // A continuous 100-knot stroke uses O(4 vertices per knot) plus just
    // two end caps instead of a round disk at every knot.
    assert!(a.vertices.len()<850,"excess geometry {}",a.vertices.len());
    assert!(a.vertices.iter().any(|v|v.color.a()==0));
    let peak=(width/feather).min(1.);
    assert!(a.vertices.iter().any(|v|((v.color.a() as f32/255.)-peak).abs()<0.01));
    let mut samples=0;
    for distance in [0.13,0.37,0.63,0.89]{
     let p=start+dir*53.271+normal*(outer*distance);
     let x=alpha_at(&a,p);let y=alpha_at(&b,p);
     assert!((x-y).abs()<0.035,"coverage changes with sampling: zoom {zoom}, ppp {ppp}, x {x}, y {y}");
     if x>0.&&x<1.{samples+=1;}
    }
    // Broad strokes have a solid center, but always contain fractional
    // coverage near one physical-pixel of the geometric outer edge.
    if zoom<1.{assert!(samples>0);}
   }
  }
 }
}

#[test]fn r8_thin_line_coverage_plateau_and_feather(){
 let mesh=capsule_mesh(&[pos2(10.,10.),pos2(210.,10.)],0.6,Color32::RED,1.5);
 // Analytic box filter: peak = 0.4, flat until (1.5-0.6)/2 = 0.45.
 for distance in [0.123,0.317]{let alpha=alpha_at(&mesh,pos2(71.337,10.+distance));assert!((alpha-0.4).abs()<0.02,"{alpha}");}
 let edge=alpha_at(&mesh,pos2(71.337,10.75));
 assert!(edge>0.12&&edge<0.28,"edge alpha {edge}");
 assert_eq!(alpha_at(&mesh,pos2(71.337,11.12)),0.);
}

#[test]fn r8_round_join_bounds_no_spikes_even_at_1000_percent(){
 let pt=[pos2(50.,90.),pos2(150.,90.),pos2(50.,90.1),pos2(150.,90.2),pos2(170.,150.)];
 let width=60.;let feather=1.5;let mesh=capsule_mesh(&pt,width,Color32::BLUE,feather);
 for v in mesh.vertices{
  let distance=pt.windows(2).map(|s|segment_dist(P::new(v.pos.x,v.pos.y),P::new(s[0].x,s[0].y),P::new(s[1].x,s[1].y))).fold(f32::INFINITY,f32::min);
  assert!(distance<=width*0.5+feather*0.5+0.01,"unbounded miter spike {distance}")
 }
}

#[test]fn r8_clip_large_offscreen_dash_segments_in_constant_time(){
 let clip=Rect::from_min_max(pos2(0.,0.),pos2(1280.,720.));
 let (lo,hi)=visible_interval(pos2(-1_000_000.,350.),pos2(1_000_000.,350.),clip).unwrap();
 assert!((lo-1_000_000.).abs()<0.01);assert!((hi-lo-1280.).abs()<0.01);
 assert!(visible_interval(pos2(-100.,-5.),pos2(1400.,-5.),clip).is_none());
}
