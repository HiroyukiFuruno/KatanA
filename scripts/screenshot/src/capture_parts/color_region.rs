use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorRegion {
    pub min_x: u32,
    pub max_x: u32,
    pub min_y: u32,
    pub max_y: u32,
    pub center_x: u32,
    pub center_y: u32,
    pub pixels: u64,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
pub struct PngBounds {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub fn assert_png_changed(baseline: &Path, current: &Path, minimum: u64) -> Result<u64> {
    let baseline_image = image::open(baseline)?.to_rgba8();
    let current_image = image::open(current)?.to_rgba8();
    anyhow::ensure!(
        baseline_image.dimensions() == current_image.dimensions(),
        "screenshot dimensions differ: {} is {:?}, {} is {:?}",
        baseline.display(),
        baseline_image.dimensions(),
        current.display(),
        current_image.dimensions()
    );
    let changed = baseline_image
        .pixels()
        .zip(current_image.pixels())
        .filter(|(before, after)| before != after)
        .count() as u64;
    anyhow::ensure!(
        changed >= minimum,
        "screenshot change was too small: {changed} changed pixels, expected at least {minimum}"
    );
    Ok(changed)
}

pub fn assert_png_contains_rgb(
    screenshot: &Path,
    expected: [u8; 3],
    tolerance: u8,
    minimum: u64,
) -> Result<u64> {
    let image = image::open(screenshot)?.to_rgba8();
    let matching = image
        .pixels()
        .filter(|pixel| {
            pixel[3] > 0
                && pixel[0].abs_diff(expected[0]) <= tolerance
                && pixel[1].abs_diff(expected[1]) <= tolerance
                && pixel[2].abs_diff(expected[2]) <= tolerance
        })
        .count() as u64;
    anyhow::ensure!(
        matching >= minimum,
        "screenshot {} contains {matching} pixels near rgb({},{},{}), expected at least {minimum}",
        screenshot.display(),
        expected[0],
        expected[1],
        expected[2]
    );
    Ok(matching)
}

pub fn locate_largest_color_region_in_image(
    image: &image::RgbaImage,
    expected: [u8; 3],
    tolerance: u8,
    minimum: u64,
    search_bounds: Option<PngBounds>,
) -> Result<ColorRegion> {
    anyhow::ensure!(minimum > 0, "color region minimum must be positive");
    let bounds = color_search_bounds(image, search_bounds)?;
    let width = image.width();
    let height = image.height();
    let mut visited = vec![false; width as usize * height as usize];
    let mut largest = None;
    let search = MatchingColorSearch {
        image,
        expected,
        tolerance,
        width,
        bounds,
    };

    for start_y in bounds.min_y..bounds.max_y {
        for start_x in bounds.min_x..bounds.max_x {
            let start = pixel_index(width, start_x, start_y);
            if visited[start]
                || !matches_rgb(image.get_pixel(start_x, start_y), expected, tolerance)
            {
                continue;
            }
            let mut pending = vec![(start_x, start_y)];
            visited[start] = true;
            let mut pixels = 0_u64;
            let mut min_x = start_x;
            let mut max_x = start_x;
            let mut min_y = start_y;
            let mut max_y = start_y;

            while let Some((x, y)) = pending.pop() {
                pixels += 1;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                if x > bounds.min_x {
                    search.enqueue_neighbor(x - 1, y, &mut visited, &mut pending);
                }
                if x + 1 < bounds.max_x {
                    search.enqueue_neighbor(x + 1, y, &mut visited, &mut pending);
                }
                if y > bounds.min_y {
                    search.enqueue_neighbor(x, y - 1, &mut visited, &mut pending);
                }
                if y + 1 < bounds.max_y {
                    search.enqueue_neighbor(x, y + 1, &mut visited, &mut pending);
                }
            }

            if pixels >= minimum
                && largest
                    .as_ref()
                    .is_none_or(|current: &ColorRegion| pixels > current.pixels)
            {
                largest = Some(ColorRegion {
                    min_x,
                    max_x,
                    min_y,
                    max_y,
                    center_x: min_x + (max_x - min_x) / 2,
                    center_y: min_y + (max_y - min_y) / 2,
                    pixels,
                });
            }
        }
    }

    largest.context("rendered image has no matching RGB region")
}

#[derive(Debug, Clone, Copy)]
struct ColorSearchBounds {
    min_x: u32,
    max_x: u32,
    min_y: u32,
    max_y: u32,
}
