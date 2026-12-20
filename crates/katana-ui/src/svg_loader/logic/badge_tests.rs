use super::*;
#[cfg(target_os = "macos")]
use egui::load::SizeHint;

#[cfg(target_os = "macos")]
const SPONSOR_LOGO_DATA_URI: &str = "data:image/svg+xml;base64,PHN2ZyBmaWxsPSIjRUE0QUFBIiByb2xlPSJpbWciIHZpZXdCb3g9IjAgMCAyNCAyNCIgeG1sbnM9Imh0dHA6Ly93d3cudzMub3JnLzIwMDAvc3ZnIj48dGl0bGU+R2l0SHViIFNwb25zb3JzPC90aXRsZT48cGF0aCBkPSJNMTcuNjI1IDEuNDk5Yy0yLjMyIDAtNC4zNTQgMS4yMDMtNS42MjUgMy4wMy0xLjI3MS0xLjgyNy0zLjMwNS0zLjAzLTUuNjI1LTMuMDNDMy4xMjkgMS40OTkgMCA0LjI1MyAwIDguMjQ5YzAgNC4yNzUgMy4wNjggNy44NDcgNS44MjggMTAuMjI3YTMzLjE0IDMzLjE0IDAgMCAwIDUuNjE2IDMuODc2bC4wMjguMDE3LjAwOC4wMDMtLjAwMS4wMDNjLjE2My4wODUuMzQyLjEyNi41MjEuMTI1LjE3OS4wMDEuMzU4LS4wNDEuNTIxLS4xMjVsLS4wMDEtLjAwMy4wMDgtLjAwMy4wMjgtLjAxN2EzMy4xNCAzMy4xNCAwIDAgMCA1LjYxNi0zLjg3NkMyMC45MzIgMTYuMDk2IDI0IDEyLjUyNCAyNCA4LjI0OWMwLTMuOTk2LTMuMTI5LTYuNzUtNi4zNzUtNi43NXptLS45MTkgMTUuMjc1YTMwLjc2NiAzMC43NjYgMCAwIDEtNC43MDMgMy4zMTZsLS4wMDQtLjAwMi0uMDA0LjAwMmEzMC45NTUgMzAuOTU1IDAgMCAxLTQuNzAzLTMuMzE2Yy0yLjY3Ny0yLjMwNy01LjA0Ny01LjI5OC01LjA0Ny04LjUyMyAwLTIuNzU0IDIuMTIxLTQuNSA0LjEyNS00LjUgMi4wNiAwIDMuOTE0IDEuNDc5IDQuNTQ0IDMuNjg0LjE0My40OTUuNTk2Ljc5NyAxLjA4Ni43OTYuNDkuMDAxLjk0My0uMzAyIDEuMDg1LS43OTYuNjMtMi4yMDUgMi40ODQtMy42ODQgNC41NDQtMy42ODQgMi4wMCQgMCA0LjEyNSAxLjc0NiA0LjEyNSA0LjUgMCAzLjIyNS0yLjM3IDYuMjE2LTUuMDQ4IDguNTIzeiIvPjwvc3ZnPg==";

#[test]
fn install_image_loaders_registers_katana_svg_loader() {
    let ctx = Context::default();

    KatanaSvgLoader::install(&ctx);

    assert!(ctx.is_loader_installed(KatanaSvgLoader::ID));
    assert!(ctx.is_loader_installed(crate::http_cache_loader::PersistentHttpLoader::ID));
}

#[test]
fn preprocess_svg_bytes_leaves_plain_badges_unchanged() {
    let svg = br#"<svg><text x="10" font-family="Verdana">Sponsor</text></svg>"#;

    let processed = KatanaSvgLoader::preprocess_svg_bytes(svg).expect("svg text");

    assert_eq!(
        processed,
        r#"<svg><text x="10" font-family="Verdana">Sponsor</text></svg>"#
    );
}

#[test]
fn preprocess_svg_bytes_makes_drawio_svg_rasterizer_compatible() {
    let svg = concat!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10">"##,
        r##"<switch><foreignObject>"##,
        r##"<div xmlns="http://www.w3.org/1999/xhtml">Label</div>"##,
        r##"</foreignObject><text x="0" y="8" fill="light-dark(#000000, #ffffff)">"##,
        r##"Label</text></switch></svg>"##
    )
    .as_bytes();

    let processed = KatanaSvgLoader::preprocess_svg_bytes(svg).expect("svg text");

    assert!(!processed.contains("<foreignObject"));
    assert!(!processed.contains("light-dark("));
    assert!(processed.contains(r##"fill="#000000""##));
}

#[test]
fn is_supported_accepts_svg_with_query_string() {
    assert!(KatanaSvgLoader::is_supported(
        "https://img.shields.io/badge/License-MIT-blue.svg?style=flat"
    ));
}

#[test]
fn is_supported_accepts_known_badge_host_without_svg_suffix() {
    assert!(KatanaSvgLoader::is_supported(
        "https://img.shields.io/badge/Sponsor-❤️-ea4aaa?style=for-the-badge&logo=github-sponsors"
    ));
}

#[test]
#[cfg(target_os = "macos")]
fn preprocess_svg_bytes_prefers_apple_color_emoji_for_badges() {
    let svg = r#"<svg><text x="10" font-family="Verdana">❤️ Sponsor</text></svg>"#;

    let processed = KatanaSvgLoader::preprocess_svg_bytes(svg.as_bytes()).expect("svg text");

    assert!(processed.contains(r#"font-family="Apple Color Emoji, Verdana""#));
}

#[test]
fn test_svg_loader_invalid_base64() {
    use egui::load::ImageLoader;
    let loader = KatanaSvgLoader::default();
    let ctx = egui::Context::default();
    let res = loader.load(
        &ctx,
        "data:image/svg+xml;base64,!!!",
        egui::load::SizeHint::default(),
    );
    let Err(egui::load::LoadError::Loading(s)) = res else {
        panic!("expected loading error");
    };
    assert!(s.contains("Base64 decode error"));
}

#[test]
fn test_svg_loader_utf8_fallback() {
    use egui::load::ImageLoader;
    let loader = KatanaSvgLoader::default();
    let ctx = egui::Context::default();
    let res = loader.load(
        &ctx,
        "data:image/svg+xml;utf8,<svg width=\"100\" height=\"100\"></svg>",
        egui::load::SizeHint::default(),
    );
    assert!(res.is_ok());
}

#[test]
fn test_svg_loader_invalid_data_uri() {
    use egui::load::ImageLoader;
    let loader = KatanaSvgLoader::default();
    let ctx = egui::Context::default();
    let res = loader.load(&ctx, "data:image/svg+xml", egui::load::SizeHint::default());
    let Err(egui::load::LoadError::Loading(s)) = res else {
        panic!("expected loading error");
    };
    assert!(s.contains("Invalid data URI format"));
}

#[cfg(target_os = "macos")]
fn sponsor_badge_svg() -> String {
    format!(
        concat!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="144.25" height="28" role="img" aria-label="SPONSOR: ❤️">"##,
            r##"<g shape-rendering="crispEdges"><rect width="98.75" height="28" fill="#555"/><rect x="98.75" width="45.5" height="28" fill="#ea4aaa"/></g>"##,
            r##"<g fill="#fff" text-anchor="middle" font-family="Verdana,Geneva,DejaVu Sans,sans-serif" text-rendering="geometricPrecision" font-size="100">"##,
            r##"<image x="9" y="7" width="14" height="14" href="{logo}"/>"##,
            r##"<text transform="scale(.1)" x="578.75" y="175" textLength="577.5" fill="#fff">SPONSOR</text>"##,
            r##"<text transform="scale(.1)" x="1215" y="175" textLength="215" fill="#fff" font-weight="bold">❤️</text>"##,
            r##"</g></svg>"##
        ),
        logo = SPONSOR_LOGO_DATA_URI,
    )
}

#[test]
#[cfg(target_os = "macos")]
fn rasterize_svg_bytes_renders_sponsor_badge_logo_and_emoji() {
    let svg = sponsor_badge_svg();
    let processed =
        KatanaSvgLoader::preprocess_svg_bytes(svg.as_bytes()).expect("processed badge svg");
    let options = resvg::usvg::Options::default();
    let image = KatanaSvgLoader::rasterize_svg_bytes_with_size(
        processed.as_bytes(),
        SizeHint::Scale(1.0.into()),
        &options,
    )
    .expect("rasterized sponsor badge");

    let logo_pixels = pixels_in_region(&image, 9, 7, 23, 21);
    let message_pixels = pixels_in_region(&image, 100, 4, 140, 24);

    assert!(
        logo_pixels
            .iter()
            .any(|pixel| pixel.r() > pixel.g() && pixel.r() > pixel.b()),
        "embedded GitHub Sponsors logo should contribute colored pixels"
    );
    assert!(
        message_pixels
            .iter()
            .any(|pixel| pixel.r() > pixel.g() && pixel.r() > pixel.b()),
        "emoji text in the right badge segment should contribute colored pixels"
    );
}

#[cfg(target_os = "macos")]
fn pixels_in_region(
    image: &ColorImage,
    x_min: usize,
    y_min: usize,
    x_max: usize,
    y_max: usize,
) -> Vec<egui::Color32> {
    let width = image.size()[0];
    let mut pixels = Vec::new();
    for y in y_min..=y_max {
        for x in x_min..=x_max {
            pixels.push(image.pixels()[y * width + x]);
        }
    }
    pixels
}
