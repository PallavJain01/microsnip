#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;
mod clipboard;
mod selection;

use windows_sys::Win32::UI::HiDpi::{
  DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};

fn main() -> anyhow::Result<()> {
  unsafe {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
  }
  let screenshot = capture::capture_primary()?;

  let selected = selection::select_region(&screenshot)?;

  if let Some(rect) = selected {
    clipboard::copy_selection(&screenshot, &rect)?;
  }

  Ok(())
}
