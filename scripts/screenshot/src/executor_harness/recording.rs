use super::video::encode_video;
use super::*;

impl Execution<'_> {
    pub(super) fn record_start(&mut self, s: &crate::request::RecordStartStep) -> Result<()> {
        if self.recording.is_some() {
            bail!("record_start called while another recording is active");
        }
        let format = s.format.unwrap_or(VideoFormat::Webm);
        let fps = s.fps.unwrap_or(24);
        let mut recorder = ActiveRecording::new(s.output_name.clone(), format, fps)?;
        recorder.capture_frame(&mut self.harness)?;
        println!(
            "  recording started: {}.{} (fps={})",
            recorder.output_name,
            recorder.extension(),
            recorder.fps
        );
        self.recording = Some(recorder);

        Ok(())
    }
    pub(super) fn record_stop(&mut self) -> Result<()> {
        let mut recorder = self
            .recording
            .take()
            .context("record_stop called without a matching record_start")?;
        if recorder.next_frame_index == 0 {
            recorder.capture_frame(&mut self.harness)?;
        }
        let out =
            self.output_dir
                .join(format!("{}.{}", recorder.output_name, recorder.extension()));
        encode_video(&recorder, &out)?;
        println!("  recorded: {}", out.display());

        Ok(())
    }
}
