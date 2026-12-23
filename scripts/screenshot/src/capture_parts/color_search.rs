fn color_search_bounds(
    image: &image::RgbaImage,
    requested: Option<PngBounds>,
) -> Result<ColorSearchBounds> {
    let (image_width, image_height) = image.dimensions();
    let requested = requested.unwrap_or(PngBounds {
        x: 0,
        y: 0,
        width: image_width,
        height: image_height,
    });
    let max_x = requested
        .x
        .checked_add(requested.width)
        .context("color search bounds overflow horizontally")?;
    let max_y = requested
        .y
        .checked_add(requested.height)
        .context("color search bounds overflow vertically")?;
    anyhow::ensure!(
        requested.width > 0
            && requested.height > 0
            && max_x <= image_width
            && max_y <= image_height,
        "color search bounds ({}, {}, {}, {}) are outside {}x{} image",
        requested.x,
        requested.y,
        requested.width,
        requested.height,
        image_width,
        image_height,
    );
    Ok(ColorSearchBounds {
        min_x: requested.x,
        max_x,
        min_y: requested.y,
        max_y,
    })
}

fn pixel_index(width: u32, x: u32, y: u32) -> usize {
    (y * width + x) as usize
}

struct MatchingColorSearch<'a> {
    image: &'a image::RgbaImage,
    expected: [u8; 3],
    tolerance: u8,
    width: u32,
    bounds: ColorSearchBounds,
}

impl MatchingColorSearch<'_> {
    fn enqueue_neighbor(
        &self,
        x: u32,
        y: u32,
        visited: &mut [bool],
        pending: &mut Vec<(u32, u32)>,
    ) {
        let index = pixel_index(self.width, x, y);
        if x < self.bounds.min_x
            || x >= self.bounds.max_x
            || y < self.bounds.min_y
            || y >= self.bounds.max_y
            || visited[index]
            || !matches_rgb(self.image.get_pixel(x, y), self.expected, self.tolerance)
        {
            return;
        }
        visited[index] = true;
        pending.push((x, y));
    }
}

fn matches_rgb(pixel: &image::Rgba<u8>, expected: [u8; 3], tolerance: u8) -> bool {
    pixel[3] > 0
        && pixel[0].abs_diff(expected[0]) <= tolerance
        && pixel[1].abs_diff(expected[1]) <= tolerance
        && pixel[2].abs_diff(expected[2]) <= tolerance
}
