use std::sync::{Arc, Mutex};

use anyhow::{Result, anyhow};

use windows_capture::{
  capture::{Context, GraphicsCaptureApiHandler},
  frame::Frame,
  graphics_capture_api::InternalCaptureControl,
  monitor::Monitor,
  settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
  },
};

pub struct Screenshot {
  pub width: u32,
  pub height: u32,
  pub pixels: Vec<u8>,
}

struct CaptureHandler {
  result: Arc<Mutex<Option<Screenshot>>>,
}

impl GraphicsCaptureApiHandler for CaptureHandler {
  type Flags = Arc<Mutex<Option<Screenshot>>>;
  type Error = anyhow::Error;

  fn new(ctx: Context<Self::Flags>) -> Result<Self> {
    Ok(Self { result: ctx.flags })
  }

  fn on_frame_arrived(&mut self, frame: &mut Frame, control: InternalCaptureControl) -> Result<()> {
    let buffer = frame.buffer()?;

    let width = buffer.width();
    let height = buffer.height();

    let mut packed = Vec::new();

    let pixels = buffer.as_nopadding_buffer(&mut packed).to_vec();

    *self.result.lock().unwrap() = Some(Screenshot {
      width,
      height,
      pixels,
    });

    control.stop();
    Ok(())
  }
}

pub fn capture_primary() -> Result<Screenshot> {
  let result = Arc::new(Mutex::new(None));

  let monitor = Monitor::primary()?;

  let settings = Settings::new(
    monitor,
    CursorCaptureSettings::WithoutCursor,
    DrawBorderSettings::WithoutBorder,
    SecondaryWindowSettings::Default,
    MinimumUpdateIntervalSettings::Default,
    DirtyRegionSettings::Default,
    ColorFormat::Rgba8,
    result.clone(),
  );

  CaptureHandler::start(settings)?;

  let screenshot = result
    .lock()
    .unwrap()
    .take()
    .ok_or_else(|| anyhow!("No screenshot frame received"))?;

  Ok(screenshot)
}
