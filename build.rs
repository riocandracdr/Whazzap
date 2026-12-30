use std::{env, fs, path::PathBuf};
use tiny_skia::*;

fn logo(size: u32) -> Pixmap {
    let mut pixels = Pixmap::new(size, size).unwrap();
    let transform = Transform::from_scale(size as f32 / 256., size as f32 / 256.);
    let mut shape = PathBuilder::new();
    shape.move_to(70., 10.);
    shape.line_to(186., 10.);
    shape.quad_to(246., 10., 246., 70.);
    shape.line_to(246., 160.);
    shape.quad_to(246., 218., 186., 218.);
    shape.line_to(106., 218.);
    shape.line_to(52., 247.);
    shape.quad_to(40., 252., 43., 239.);
    shape.line_to(50., 215.);
    shape.quad_to(10., 204., 10., 160.);
    shape.line_to(10., 70.);
    shape.quad_to(10., 10., 70., 10.);
    shape.close();
    let mut paint = Paint::default();
    paint.shader = LinearGradient::new(
        Point::from_xy(30., 10.),
        Point::from_xy(210., 232.),
        vec![
            GradientStop::new(0., Color::from_rgba8(0, 158, 108, 255)),
            GradientStop::new(1., Color::from_rgba8(0, 78, 63, 255)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap();
    pixels.fill_path(
        &shape.finish().unwrap(),
        &paint,
        FillRule::Winding,
        transform,
        None,
    );
    let mut mark = PathBuilder::new();
    mark.move_to(54., 77.);
    mark.line_to(86., 158.);
    mark.line_to(127., 94.);
    mark.line_to(157., 158.);
    mark.line_to(203., 62.);
    paint.set_color_rgba8(255, 255, 255, 255);
    pixels.stroke_path(
        &mark.finish().unwrap(),
        &paint,
        &Stroke {
            width: 26.,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        },
        transform,
        None,
    );
    pixels
}

fn main() {
    println!("cargo:rerun-if-env-changed=WHAZZAP_VERSION");
    let version =
        env::var("WHAZZAP_VERSION").unwrap_or_else(|_| env::var("CARGO_PKG_VERSION").unwrap());
    println!("cargo:rustc-env=WHAZZAP_DISPLAY_VERSION={version}");
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut icon = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut images = Vec::new();
    for size in sizes {
        let png = logo(size).encode_png().unwrap();
        if size == 256 {
            fs::write(out.join("whazzap.png"), &png).unwrap();
        }
        icon.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        icon.extend((png.len() as u32).to_le_bytes());
        icon.extend(((6 + 16 * sizes.len() + images.len()) as u32).to_le_bytes());
        images.extend(png);
    }
    icon.extend(images);
    let path = out.join("whazzap.ico");
    fs::write(&path, icon).unwrap();
    let rc = out.join("whazzap.rc");
    fs::write(
        &rc,
        format!(
            "1 ICON \"{}\"\n",
            path.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    embed_resource::compile(&rc, embed_resource::NONE)
        .manifest_required()
        .unwrap();
}
