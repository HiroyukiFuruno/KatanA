use super::*;
use egui::load::SizeHint;

fn sample_svg() -> &'static [u8] {
    br#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><rect width="100" height="50" fill="red"/></svg>"#
}

fn sample_options() -> resvg::usvg::Options {
    resvg::usvg::Options::default()
}

#[test]
fn rasterize_with_width_hint_scales_proportionally() {
    let image = KatanaSvgLoader::rasterize_svg_bytes_with_size(
        sample_svg(),
        SizeHint::Width(200),
        &sample_options(),
    )
    .expect("rasterize with Width hint");
    assert_eq!(image.size()[0], 200);
    assert_eq!(image.size()[1], 100);
}

#[test]
fn rasterize_with_height_hint_scales_proportionally() {
    let image = KatanaSvgLoader::rasterize_svg_bytes_with_size(
        sample_svg(),
        SizeHint::Height(100),
        &sample_options(),
    )
    .expect("rasterize with Height hint");
    assert_eq!(image.size()[0], 200);
    assert_eq!(image.size()[1], 100);
}

#[test]
fn rasterize_with_size_hint_maintains_aspect_ratio() {
    let image = KatanaSvgLoader::rasterize_svg_bytes_with_size(
        sample_svg(),
        SizeHint::Size {
            width: 200,
            height: 200,
            maintain_aspect_ratio: true,
        },
        &sample_options(),
    )
    .expect("rasterize with Size hint (maintain AR)");
    assert_eq!(image.size()[0], 200);
    assert_eq!(image.size()[1], 100);
}

#[test]
fn rasterize_with_size_hint_maintains_aspect_ratio_height_constrained() {
    let image = KatanaSvgLoader::rasterize_svg_bytes_with_size(
        sample_svg(),
        SizeHint::Size {
            width: 400,
            height: 50,
            maintain_aspect_ratio: true,
        },
        &sample_options(),
    )
    .expect("rasterize with Size hint (height constrained)");
    assert_eq!(image.size()[0], 100);
    assert_eq!(image.size()[1], 50);
}

#[test]
fn rasterize_with_size_hint_no_aspect_ratio() {
    let image = KatanaSvgLoader::rasterize_svg_bytes_with_size(
        sample_svg(),
        SizeHint::Size {
            width: 300,
            height: 150,
            maintain_aspect_ratio: false,
        },
        &sample_options(),
    )
    .expect("rasterize with Size hint (no AR)");
    assert_eq!(image.size()[0], 300);
    assert_eq!(image.size()[1], 150);
}

#[test]
fn test_svg_rasterize_fallback_size() {
    let svg_data = r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"></svg>"#;
    let result = super::KatanaSvgLoader::rasterize_svg_bytes_with_size(
        svg_data.as_bytes(),
        egui::load::SizeHint::Width(0),
        &resvg::usvg::Options::default(),
    );
    assert!(result.is_ok());
    let image = result.unwrap();
    assert_eq!(image.width(), 20);
    assert_eq!(image.height(), 20);
}
