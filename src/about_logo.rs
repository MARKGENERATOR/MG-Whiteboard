//! About-only SVG: rasterize vector artwork at 4x the window's physical
//! pixel target and area-average premultiplied coverage once. No DPI metadata,
//! interpolated PNG, or second GPU filter determines screen sharpness.
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use resvg::{tiny_skia::{Pixmap, Transform}, usvg};

const LIGHT: &[u8] = include_bytes!("../assets/app.svg");
const DARK: &[u8] = include_bytes!("../assets/about-dark.svg");
pub const LOGO_POINTS: f32 = 144.0;

/// Keep the nominal 144-point logo at arbitrary fractional DPI.
/// A defensive 2048-pixel upper bound avoids an accidental huge allocation;
/// even 400% Windows DPI uses only 576 physical pixels.
pub fn physical_size(pixels_per_point: f32) -> u32 {
    let ppp = if pixels_per_point.is_finite() && pixels_per_point > 0.0 { pixels_per_point } else { 1.0 };
    (LOGO_POINTS * ppp).round().clamp(1.0, 2048.0) as u32
}

/// Single exact area filter, averaging premultiplied RGBA together. This
/// retains smooth subpixel coverage of diagonal edges, without transparent
/// halos or Lanczos ringing. The output is always exactly px × px.
fn average_native(high:&Pixmap,px:u32,ss:u32)->ColorImage{
    debug_assert_eq!(high.width(),px*ss);debug_assert_eq!(high.height(),px*ss);
    let px=px as usize;let ss=ss as usize;let stride=px*ss*4;
    let count=(ss*ss) as u32;let bytes=high.data();let mut out=vec![0u8;px*px*4];
    for y in 0..px{for x in 0..px{
        let mut sum=[0u32;4];
        for dy in 0..ss{for dx in 0..ss{
            let i=(y*ss+dy)*stride+(x*ss+dx)*4;
            for c in 0..4{sum[c]+=bytes[i+c] as u32;}
        }}
        let i=(y*px+x)*4;for c in 0..4{out[i+c]=((sum[c]+count/2)/count) as u8;}
    }}
    ColorImage::from_rgba_premultiplied([px,px],&out)
}

/// Rasterize vector artwork at four samples per axis at normal Windows DPI.
/// The defensive high-raster cap limits memory for extreme/custom scaling;
/// even 400% DPI uses 2304×2304 internally and 576×576 at upload.
pub fn render_logo_image(px: u32, dark: bool) -> ColorImage {
    assert!((1..=2048).contains(&px), "About logo size out of bounds");
    let svg = if dark { DARK } else { LIGHT };
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default())
        .expect("bundled About SVG must be valid");
    let ss=(4096/px).clamp(1,4);
    let high=px*ss;
    let mut pixels = Pixmap::new(high, high).expect("bounded About logo allocation");
    let scale_x = high as f32 / tree.size().width();
    let scale_y = high as f32 / tree.size().height();
    resvg::render(&tree, Transform::from_scale(scale_x, scale_y), &mut pixels.as_mut());
    average_native(&pixels,px,ss)
}

/// Paint this handle over a rect of exactly px / pixels_per_point points,
/// whose minimum is snapped to the physical-pixel grid. A nearest sampler
/// prevents a second filtering pass after the SVG renderer's own coverage AA.
pub fn render_logo(ctx: &Context, px: u32, dark: bool) -> TextureHandle {
    ctx.load_texture(if dark {"about-logo-dark-svg-native"} else {"about-logo-light-svg-native"}, render_logo_image(px, dark), TextureOptions::NEAREST)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Color32;
    #[test]
    fn physical_dpi_dimensions_are_exact() {
        for (dpi, expected) in [(0.75, 108), (1.0, 144), (1.25, 180), (1.5, 216), (1.75, 252), (2.0, 288), (2.375, 342), (2.5, 360), (3.0, 432), (3.5, 504), (4.0, 576), (5.0, 720)] {
            assert_eq!(physical_size(dpi), expected);
        }
        // Representative integer/fractional DPI, including a high-density
        // target, while avoiding dozens of costly 4x SVG renders in debug CI.
        for expected in [108,180,342,720] {
            for dark in [false, true] {
                let img = render_logo_image(expected, dark);
                assert_eq!(img.size, [expected as usize; 2]);
                assert_eq!(img.pixels.len(), expected as usize * expected as usize);
            }
        }
    }
    #[test]
    fn transparent_outline_coverage_and_theme_are_preserved() {
        for px in [126, 157, 299, 504] {
            let light = render_logo_image(px, false);
            let dark = render_logo_image(px, true);
            let at = |img: &ColorImage, x: u32, y: u32| img.pixels[(y*px+x) as usize];
            assert_eq!(at(&light,0,0), Color32::TRANSPARENT);
            assert_eq!(at(&dark,0,0), Color32::TRANSPARENT);
            for img in [&light, &dark] {
                assert!(img.pixels.iter().any(|c| c.a()>0 && c.a()<255), "SVG outline must retain antialias coverage");
                assert!(img.pixels.iter().all(|c| c.r()<=c.a() && c.g()<=c.a() && c.b()<=c.a()), "premultiplied pixels must respect alpha");
                assert!(img.pixels.iter().any(|c| c.a()==255 && c.b()>220 && c.r()<100), "existing blue lightning must survive");
            }
            // Upper tile away from the lightning; artwork differs by theme.
            let daylight = at(&light, px/4, px/4);
            let night = at(&dark, px/4, px/4);
            assert!(daylight.a()==255 && night.a()==255);
            assert!(daylight.r()>night.r()+80);
        }
    }
    #[test]
    fn area_average_preserves_exact_premultiplied_coverage(){
        let mut p=Pixmap::new(4,4).unwrap();
        for i in 0..4{p.data_mut()[i*4..i*4+4].copy_from_slice(&[40,80,200,255]);}
        let out=average_native(&p,1,4);
        assert_eq!(out.size,[1,1]);
        assert_eq!(out.pixels[0].to_array(),[10,20,50,64]);
    }
    #[test]
    fn about_only_art_keeps_gradient_and_contrasting_light_boundary(){
        let light=std::str::from_utf8(LIGHT).unwrap();let dark=std::str::from_utf8(DARK).unwrap();
        for svg in [light,dark]{assert!(svg.contains("id=\"bolt\""));assert!(svg.contains("#51c0ff")&&svg.contains("#075ad2"));assert!(!svg.contains("feGaussianBlur")&&!svg.contains("filter=\""));}
        // Horizontal scan crosses the actual left diagonal of the lightning,
        // away from the tile rim. A distinct blue edge remains adjacent to
        // the pale background even after physical-pixel coverage AA.
        for px in [144,180,342,576]{
            let img=render_logo_image(px,false);let y=px/2;
            let blue=|x:u32|{let c=img.pixels[(y*px+x) as usize];c.b() as i32-c.r() as i32};
            let a=(px as f32*0.23) as u32;let b=(px as f32*0.34) as u32;
            assert!(blue(a)<60);assert!((a..b).map(blue).max().unwrap()>100);
            assert!((a..b).map(|x|(blue(x+1)-blue(x)).abs()).max().unwrap()>30,"light bolt boundary should retain a crisp contrast transition at {px}px");
        }
    }
    #[test]
    fn dark_about_shares_exact_light_bolt_and_keeps_crisp_boundary(){
        let light=std::str::from_utf8(LIGHT).unwrap();let dark=std::str::from_utf8(DARK).unwrap();
        for token in ["id=\"bolt\"","fill=\"url(#bolt)\"","fill=\"url(#facet)\"","fill=\"#073baf\""]{
            let l=light.lines().find(|line|line.contains(token)).unwrap();
            let d=dark.lines().find(|line|line.contains(token)).unwrap();
            assert_eq!(l,d,"dark must use exact approved geometry/fill: {token}");
        }
        assert!(!dark.contains("radialGradient")&&!dark.contains("filter=\""),"no old dark glow");
        for px in [144,342]{
            let img=render_logo_image(px,true);let y=px/2;
            let at=|x:u32|img.pixels[(y*px+x) as usize];
            let blue=|x:u32|{let c=at(x);c.b() as i32-c.r() as i32};
            let a=(px as f32*0.23) as u32;let b=(px as f32*0.34) as u32;
            assert!(at(a).r()<50&&at(a).b()<70,"dark tile not washed out by glow");
            assert!((a..b).map(blue).max().unwrap()>100,"dark blue boundary contrast");
            assert!((a..b).map(|x|(blue(x+1)-blue(x)).abs()).max().unwrap()>30,"sharp dark bolt transition at {px}px");
        }
    }
    #[test]
    fn theme_switch_uploads_distinct_exact_native_texture_at_same_dpi(){
        let ctx=Context::default();let px=180;
        let mut light=None;let mut dark=None;
        let first=ctx.run(Default::default(),|ctx|light=Some(render_logo(ctx,px,false)));
        let second=ctx.run(Default::default(),|ctx|dark=Some(render_logo(ctx,px,true)));
        let light=light.unwrap();let dark=dark.unwrap();assert_ne!(light.id(),dark.id());
        let a=&first.textures_delta.set.iter().find(|(id,_)|*id==light.id()).unwrap().1;
        let b=&second.textures_delta.set.iter().find(|(id,_)|*id==dark.id()).unwrap().1;
        assert_eq!(a.options,TextureOptions::NEAREST);assert_eq!(b.options,TextureOptions::NEAREST);
        assert_eq!(a.image.size(),[px as usize;2]);assert_eq!(b.image.size(),[px as usize;2]);
        match (&a.image,&b.image){(egui::ImageData::Color(a),egui::ImageData::Color(b))=>{
            assert_ne!(a.pixels,b.pixels);assert!(a.pixels[45*180+45].r()>b.pixels[45*180+45].r()+80);
        },_=>panic!("expected color textures")}
    }
    #[test]
    fn exact_upload_uses_nearest_sampling_without_rescale() {
        let ctx = Context::default();
        for (px,dark) in [(157,false),(299,true),(504,false)] {
            let mut handle = None;
            let result = ctx.run(Default::default(), |ctx| handle=Some(render_logo(ctx,px,dark)));
            let texture = handle.unwrap();
            assert_eq!(texture.size(), [px as usize;2]);
            let uploaded = result.textures_delta.set.iter().find(|(id,_)| *id==texture.id()).expect("logo upload");
            assert_eq!(uploaded.1.options, TextureOptions::NEAREST);
            assert_eq!(uploaded.1.image.size(), [px as usize;2]);
        }
    }
}
