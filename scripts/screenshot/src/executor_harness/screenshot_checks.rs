use super::document_frames::wait_for_document_surface_idle;
use super::*;

impl Execution<'_> {
    pub(super) fn screenshot(&mut self, s: &crate::request::ScreenshotStep) -> Result<()> {
        self.harness.run_steps(120);
        wait_for_document_surface_idle(
            &mut self.harness,
            self.recording.as_mut(),
            DOCUMENT_SCREENSHOT_SETTLE_TIMEOUT_SECONDS,
            "screenshot frame",
        )?;
        // 初回renderで確定する実viewportを非同期gridへ反映してから撮影する。
        self.harness
            .render()
            .map_err(|e| anyhow::anyhow!("preflight render failed: {e}"))?;
        wait_for_document_surface_idle(
            &mut self.harness,
            self.recording.as_mut(),
            DOCUMENT_SCREENSHOT_SETTLE_TIMEOUT_SECONDS,
            "screenshot viewport materialization",
        )?;
        let image = self
            .harness
            .render()
            .map_err(|e| anyhow::anyhow!("render failed: {e}"))?;
        let image = if let Some(crop) = s.crop {
            image::imageops::crop_imm(&image, crop.x, crop.y, crop.width, crop.height).to_image()
        } else {
            image
        };
        let out = self.output_dir.join(format!("{}.png", s.output_name));
        image
            .save(&out)
            .map_err(|e| anyhow::anyhow!("save failed: {e}"))?;
        println!("  saved: {}", out.display());

        Ok(())
    }
    pub(super) fn assert_screenshot_changed(
        &mut self,
        assertion: &crate::request::AssertScreenshotChangedStep,
    ) -> Result<()> {
        let baseline = self.output_dir.join(format!("{}.png", assertion.baseline));
        let current = self.output_dir.join(format!("{}.png", assertion.current));
        let changed =
            crate::capture::assert_png_changed(&baseline, &current, assertion.min_changed_pixels)?;
        println!("  changed pixels: {changed}");

        Ok(())
    }
    pub(super) fn assert_screenshot_contains_rgb(
        &mut self,
        assertion: &crate::request::AssertScreenshotContainsRgbStep,
    ) -> Result<()> {
        let screenshot = self
            .output_dir
            .join(format!("{}.png", assertion.screenshot));
        let matching = crate::capture::assert_png_contains_rgb(
            &screenshot,
            assertion.rgb,
            assertion.tolerance,
            assertion.min_pixels,
        )?;
        println!("  matching RGB pixels: {matching}");

        Ok(())
    }
}
