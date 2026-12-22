use super::{
    PngBounds, assert_png_changed, assert_png_contains_rgb, locate_largest_color_region_in_image,
};
use image::{Rgba, RgbaImage};

#[test]
fn screenshot_change_assertion_counts_changed_pixels() {
    let root = tempfile::tempdir().unwrap();
    let baseline = root.path().join("baseline.png");
    let current = root.path().join("current.png");
    RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 255]))
        .save(&baseline)
        .unwrap();
    let mut changed = RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 255]));
    changed.put_pixel(1, 1, Rgba([255, 255, 255, 255]));
    changed.save(&current).unwrap();

    assert_eq!(assert_png_changed(&baseline, &current, 1).unwrap(), 1);
    assert!(assert_png_changed(&baseline, &current, 2).is_err());
}

#[test]
fn screenshot_rgb_assertion_counts_only_pixels_within_tolerance() {
    let root = tempfile::tempdir().unwrap();
    let screenshot = root.path().join("state.png");
    let mut image = RgbaImage::from_pixel(2, 2, Rgba([10, 20, 30, 255]));
    image.put_pixel(1, 1, Rgba([12, 18, 31, 255]));
    image.save(&screenshot).unwrap();

    assert_eq!(
        assert_png_contains_rgb(&screenshot, [10, 20, 30], 2, 4).unwrap(),
        4
    );
    assert!(assert_png_contains_rgb(&screenshot, [10, 20, 30], 0, 4).is_err());
}

#[test]
fn in_memory_color_region_locator_matches_the_png_locator() {
    let mut image = RgbaImage::from_pixel(8, 6, Rgba([0, 0, 0, 255]));
    for y in 1..4 {
        for x in 2..6 {
            image.put_pixel(x, y, Rgba([31, 95, 139, 255]));
        }
    }

    assert_eq!(
        locate_largest_color_region_in_image(&image, [31, 95, 139], 0, 4, None).unwrap(),
        super::ColorRegion {
            min_x: 2,
            max_x: 5,
            min_y: 1,
            max_y: 3,
            center_x: 3,
            center_y: 2,
            pixels: 12,
        }
    );
}

#[test]
fn color_region_locator_limits_search_to_requested_bounds() {
    let mut image = RgbaImage::from_pixel(10, 8, Rgba([0, 0, 0, 255]));
    for y in 0..5 {
        for x in 0..5 {
            image.put_pixel(x, y, Rgba([31, 95, 139, 255]));
        }
    }
    for y in 5..8 {
        for x in 7..10 {
            image.put_pixel(x, y, Rgba([31, 95, 139, 255]));
        }
    }

    assert_eq!(
        locate_largest_color_region_in_image(
            &image,
            [31, 95, 139],
            0,
            4,
            Some(PngBounds {
                x: 6,
                y: 4,
                width: 4,
                height: 4,
            }),
        )
        .unwrap(),
        super::ColorRegion {
            min_x: 7,
            max_x: 9,
            min_y: 5,
            max_y: 7,
            center_x: 8,
            center_y: 6,
            pixels: 9,
        }
    );
}

#[test]
fn color_region_locator_rejects_invalid_search_bounds() {
    let image = RgbaImage::from_pixel(8, 6, Rgba([31, 95, 139, 255]));

    for bounds in [
        PngBounds {
            x: 0,
            y: 0,
            width: 0,
            height: 1,
        },
        PngBounds {
            x: 7,
            y: 5,
            width: 2,
            height: 1,
        },
        PngBounds {
            x: u32::MAX,
            y: 0,
            width: 1,
            height: 1,
        },
    ] {
        assert!(
            locate_largest_color_region_in_image(&image, [31, 95, 139], 0, 1, Some(bounds))
                .is_err()
        );
    }
}
