use super::browser_assertions::assert_html_browser_frame_contains_rgb;
use super::browser_assertions::assert_html_browser_origin;
use super::browser_assertions::assert_html_browser_viewport_matches_display_rect;
use super::browser_assertions::assert_http_requests;
use super::diff_review::assert_diff_review;
use super::viewport::physical_png_bounds;
use super::*;

impl Execution<'_> {
    pub(super) fn assert_html_browser_origin(
        &mut self,
        s: &crate::request::AssertHtmlBrowserOriginStep,
    ) -> Result<()> {
        assert_html_browser_origin(&mut self.harness, self.recording.as_mut(), s)?;

        Ok(())
    }
    pub(super) fn assert_html_browser_frame_contains_rgb(
        &mut self,
        s: &crate::request::AssertHtmlBrowserFrameContainsRgbStep,
    ) -> Result<()> {
        assert_html_browser_frame_contains_rgb(&mut self.harness, self.recording.as_mut(), s)?;

        Ok(())
    }
    pub(super) fn assert_html_browser_viewport_matches_display_rect(&mut self) -> Result<()> {
        assert_html_browser_viewport_matches_display_rect(&mut self.harness)?;

        Ok(())
    }
    pub(super) fn assert_html_browser_display_corners_rgb(
        &mut self,
        s: &crate::request::AssertHtmlBrowserDisplayCornersRgbStep,
    ) -> Result<()> {
        let image = self
            .harness
            .render()
            .map_err(|error| anyhow::anyhow!("render failed before corner assertion: {error}"))?;
        let display = self
            .harness
            .state_mut()
            .html_browser_display_rect_for_test()
            .context("expected an active HTML display rect")?;
        let bounds = physical_png_bounds(
            display,
            image.width(),
            image.height(),
            HARNESS_PIXELS_PER_POINT,
        )
        .context("HTML display rect is outside the composed screenshot")?;
        let corners = [
            (bounds.x, bounds.y),
            (bounds.x + bounds.width - 1, bounds.y),
            (bounds.x, bounds.y + bounds.height - 1),
            (bounds.x + bounds.width - 1, bounds.y + bounds.height - 1),
        ];
        for (x, y) in corners {
            let pixel = image.get_pixel(x, y).0;
            ensure!(
                pixel[..3]
                    .iter()
                    .zip(s.rgb)
                    .all(|(actual, expected)| actual.abs_diff(expected) <= s.tolerance),
                "HTML display corner ({x}, {y}) is rgb({},{},{}), expected {:?} +/- {}",
                pixel[0],
                pixel[1],
                pixel[2],
                s.rgb,
                s.tolerance
            );
        }
        println!("  HTML display corners matched page RGB: {:?}", s.rgb);

        Ok(())
    }
    pub(super) fn assert_http_requests(
        &mut self,
        s: &crate::request::AssertHttpRequestsStep,
    ) -> Result<()> {
        let server = self
            .http_server
            .as_ref()
            .context("assert_http_requests requires fixture.http_server")?;
        assert_http_requests(&mut self.harness, self.recording.as_mut(), server, s)?;

        Ok(())
    }
    pub(super) fn assert_url_history(
        &mut self,
        s: &crate::request::AssertUrlHistoryStep,
    ) -> Result<()> {
        let history = self
            .harness
            .state_mut()
            .app_state_for_test()
            .url_tab
            .history
            .iter()
            .cloned()
            .collect::<Vec<_>>();
        for suffix in &s.origin_suffixes {
            ensure!(
                history.iter().any(|url| url.ends_with(suffix)),
                "URL history is missing suffix {suffix:?}; recorded {history:?}"
            );
        }
        println!("  URL history matched: {:?}", s.origin_suffixes);

        Ok(())
    }
    pub(super) fn assert_diff_review(
        &mut self,
        s: &crate::request::AssertDiffReviewStep,
    ) -> Result<()> {
        assert_diff_review(&mut self.harness, s)?;

        Ok(())
    }
}
