use crate::{model::*,render::Renderer,export::{Export,PDF_FORMAT},ui::{set_theme,canvas_color,palette}};
use egui::{Context,Color32};

fn drawing()->Item{Item{kind:"Rectangle".into(),x:0.,y:0.,w:180.,h:80.,color:"#151b2a".into(),fill_color:Some("#151b2a".into()),..Default::default()}}

#[test]fn r6_dark_raster_uses_canvas_colors_without_mutating_project(){
 let mut renderer=Renderer::new();let i=drawing();
 let light=Export{fmt:0,preset:0,..Default::default()};
 let dark=Export{dark:true,..light.clone()};
 assert_ne!(light,dark,"export cache key must include theme");
 let ctx=Context::default();set_theme(&ctx,true);
 let expected_bg=palette(&ctx).bg.to_array();
 let expected_ink=canvas_color(&ctx,Color32::from_rgb(21,27,42)).to_array();
 let l=image::load_from_memory(&light.generate(&mut renderer,std::slice::from_ref(&i),None).unwrap()).unwrap().to_rgba8();
 let d=image::load_from_memory(&dark.generate(&mut renderer,std::slice::from_ref(&i),None).unwrap()).unwrap().to_rgba8();
 assert_eq!(l.get_pixel(0,0).0,[255,255,255,255]);
 assert_eq!(d.get_pixel(0,0).0,expected_bg);
 assert_eq!(l.get_pixel(640,360).0,[21,27,42,255]);
 assert_eq!(d.get_pixel(640,360).0,expected_ink);
 let g=image::load_from_memory(&dark.generate(&mut renderer,std::slice::from_ref(&i),Some(20.)).unwrap()).unwrap().to_rgba8();
 let expected_grid=palette(&ctx).grid.to_array();
 assert!((0..1280).any(|x|g.get_pixel(x,0).0==expected_grid),"themed grid reaches the outer frame");
 assert_eq!(i.color,"#151b2a");assert_eq!(i.fill_color.as_deref(),Some("#151b2a"));
}

#[test]fn r6_dark_pdf_draws_full_background_grid_and_adapted_vector_ink(){
 let mut r=Renderer::new();let i=drawing();let ctx=Context::default();set_theme(&ctx,true);
 let dark=Export{fmt:PDF_FORMAT,sheet:4,dpi:600,dark:true,..Default::default()};
 let bytes=dark.generate(&mut r,std::slice::from_ref(&i),Some(20.)).unwrap();
 let s=String::from_utf8_lossy(&bytes);let [red,green,blue,_]=canvas_color(&ctx,Color32::from_rgb(21,27,42)).to_array();
 let fill=format!("{:.6} {:.6} {:.6} rg",red as f32/255.,green as f32/255.,blue as f32/255.);
 assert!(s.contains("0.094 0.114 0.149 rg 0 0 841.890 595.276 re f"));
 assert!(s.contains("0.165 0.196 0.247 RG"));
 assert!(s.contains(&fill));
 let light=Export{dark:false,..dark};let bytes=light.generate(&mut r,&[i],Some(20.)).unwrap();let s=String::from_utf8_lossy(&bytes);
 assert!(s.contains("0.867 0.898 0.929 RG"));assert!(!s.contains("0.094 0.114 0.149 rg"));assert!(!s.contains(&fill));
}

#[test]fn r6_dark_export_keeps_pixels_of_imported_images(){
 use std::io::Cursor;
 let mut r=Renderer::new();
 let img=image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(2,2,image::Rgba([12,16,20,255])));
 let mut bytes=Cursor::new(Vec::new());img.write_to(&mut bytes,image::ImageFormat::Png).unwrap();
 let i=Item{kind:"Image".into(),w:180.,h:80.,image:Some(bytes.into_inner()),..Default::default()};
 let e=Export{fmt:0,preset:0,dark:true,..Default::default()};
 let img=image::load_from_memory(&e.generate(&mut r,&[i],None).unwrap()).unwrap().to_rgba8();
 assert_eq!(img.get_pixel(640,360).0,[12,16,20,255]);
}
