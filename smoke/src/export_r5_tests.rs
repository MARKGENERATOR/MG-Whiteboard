use crate::{model::*,render::Renderer,export::{Export,DPI_VALUES,PRESETS}};
fn rect()->Item{Item{kind:"Rectangle".into(),w:180.,h:80.,color:"#ef4144".into(),..Default::default()}}
#[test]fn r5_presets_respect_frame_and_print_orientation(){
 let b=Export::rect(&[rect()]).unwrap();let mut e=Export::default();assert_eq!(e.dpi,600);assert_eq!(e.quality,100);assert_eq!(DPI_VALUES,[600,900,1200,1800,2400]);assert_eq!(PRESETS.len(),12);
 assert_eq!(e.dimensions(b),(1920,1080));e.orient=1;assert_eq!(e.dimensions(b),(1080,1920));e.preset=10;e.dpi=600;assert_eq!(e.dimensions(b),(4961,7016));e.orient=2;assert_eq!(e.dimensions(b),(7016,4961));
}
#[test]fn r5_vector_pdf_a0_2400_preserves_grid_and_dpi_independence(){
 let mut r=Renderer::new();let i=rect();let e=Export{fmt:5,dpi:2400,sheet:0,..Default::default()};let bytes=e.generate(&mut r,&[i],Some(20.)).unwrap();let s=String::from_utf8_lossy(&bytes);assert!(s.contains("/MediaBox [0 0 3370.394 2383.937]"));assert!(s.contains("0.867 0.898 0.929 RG"));assert!(s.contains("2383.937 l"));assert!(!s.contains("/Subtype /Image"));assert!(s.contains("1 J 1 j"));assert!(s.contains("startxref"));
 std::fs::write(std::env::temp_dir().join("whiteboard-r5-vector.pdf"),bytes).unwrap();
}
#[test]fn r5_rejects_oversized_raster_without_allocation(){
 let mut r=Renderer::new();let e=Export{preset:6,dpi:2400,fmt:2,..Default::default()};let err=e.generate(&mut r,&[rect()],None).unwrap_err();assert!(err.contains("16383"));let e=Export{preset:6,dpi:2400,fmt:0,..Default::default()};assert!(e.generate(&mut r,&[rect()],None).unwrap_err().contains("400 Мп"));
}
#[test]fn r5_raster_grid_full_frame_and_webp_exif(){
 let mut r=Renderer::new();let e=Export{fmt:2,preset:0,dpi:900,..Default::default()};let bytes=e.generate(&mut r,&[rect()],Some(20.)).unwrap();assert!(bytes.windows(4).any(|v|v==b"EXIF"));let image=image::load_from_memory(&bytes).unwrap().to_rgba8();assert_eq!(image.dimensions(),(1280,720));let edge=(0..1280).any(|x|image.get_pixel(x,0).0[0]<250);assert!(edge,"grid must reach outer frame");
}
#[test]fn r5_pdf_complex_layer_embeds_alpha(){
 let mut r=Renderer::new();let mut i=rect();i.erasures.push(Erasure{width:8.,points:vec![P::new(30.,0.),P::new(40.,0.)]});let e=Export{fmt:5,sheet:5,dpi:600,..Default::default()};let bytes=e.generate(&mut r,&[i],Some(20.)).unwrap();let s=String::from_utf8_lossy(&bytes);assert!(s.contains("/SMask"));assert!(s.contains("/DCTDecode"));
}

#[test]fn r5_streamed_a3_png_600_exact_dimensions(){let mut r=Renderer::new();let e=Export{preset:9,dpi:600,fmt:0,..Default::default()};let b=Export::rect(&[rect()]).unwrap();let (w,h)=e.dimensions(b);assert!(w as u64*h as u64>48_000_000);let bytes=e.generate(&mut r,&[rect()],Some(20.)).unwrap();assert_eq!(u32::from_be_bytes(bytes[16..20].try_into().unwrap()),w);assert_eq!(u32::from_be_bytes(bytes[20..24].try_into().unwrap()),h);assert!(bytes.len()<256*1024*1024);}
