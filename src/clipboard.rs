use std::mem::size_of;
use std::ptr::{copy_nonoverlapping, null_mut};

use anyhow::{Result, anyhow};

use windows_sys::Win32::{
  Foundation::GlobalFree,
  Graphics::Gdi::{BI_RGB, BITMAPINFOHEADER},
  System::{
    DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
    Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
  },
};

const CF_DIB: u32 = 8;

use crate::capture::Screenshot;
use crate::selection::Selection;

pub fn copy_selection(screenshot: &Screenshot, selection: &Selection) -> Result<()> {
  let left = u32::try_from(selection.left)?;
  let top = u32::try_from(selection.top)?;
  let right = u32::try_from(selection.right)?;
  let bottom = u32::try_from(selection.bottom)?;

  let width = right
    .checked_sub(left)
    .ok_or_else(|| anyhow!("Invalid selection width"))?;

  let height = bottom
    .checked_sub(top)
    .ok_or_else(|| anyhow!("Invalid selection height"))?;

  if width == 0 || height == 0 {
    return Err(anyhow!("Empty selection"));
  }

  if right > screenshot.width || bottom > screenshot.height {
    return Err(anyhow!("Selection outside screenshot"));
  }

  let pixel_bytes = (width as usize)
    .checked_mul(height as usize)
    .and_then(|n| n.checked_mul(4))
    .ok_or_else(|| anyhow!("Image size overflow"))?;

  let header_size = size_of::<BITMAPINFOHEADER>();
  let total_size = header_size
    .checked_add(pixel_bytes)
    .ok_or_else(|| anyhow!("Clipboard size overflow"))?;

  let header = BITMAPINFOHEADER {
    biSize: u32::try_from(header_size)?,
    biWidth: i32::try_from(width)?,
    biHeight: i32::try_from(height)?,
    biSizeImage: u32::try_from(pixel_bytes)?,
    biPlanes: 1,
    biBitCount: 32,
    biCompression: BI_RGB,
    biXPelsPerMeter: 0,
    biYPelsPerMeter: 0,
    biClrUsed: 0,
    biClrImportant: 0,
  };

  let mut dib = vec![0u8; total_size];

  unsafe {
    copy_nonoverlapping(
      (&raw const header).cast::<u8>(),
      dib.as_mut_ptr(),
      header_size,
    );
  }

  let source = &screenshot.pixels;

  for y in 0..height {
    let source_y = top + y;
    let destination_y = height - 1 - y;

    for x in 0..width {
      let source_index = ((source_y * screenshot.width + left + x) * 4) as usize;

      let destination_index = header_size + ((destination_y * width + x) * 4) as usize;

      dib[destination_index] = source[source_index + 2];
      dib[destination_index + 1] = source[source_index + 1];
      dib[destination_index + 2] = source[source_index];
      dib[destination_index + 3] = 255;
    }
  }

  unsafe {
    let memory = GlobalAlloc(GMEM_MOVEABLE, total_size);

    if memory.is_null() {
      return Err(anyhow!("GlobalAlloc failed"));
    }

    let destination = GlobalLock(memory);

    if destination.is_null() {
      GlobalFree(memory);
      return Err(anyhow!("GlobalLock failed"));
    }

    copy_nonoverlapping(dib.as_ptr(), destination.cast::<u8>(), total_size);

    GlobalUnlock(memory);

    if OpenClipboard(null_mut::<std::ffi::c_void>()) == 0 {
      GlobalFree(memory);
      return Err(anyhow!("Could not open clipboard"));
    }

    if EmptyClipboard() == 0 {
      CloseClipboard();
      GlobalFree(memory);
      return Err(anyhow!("Could not empty clipboard"));
    }

    if SetClipboardData(CF_DIB, memory).is_null() {
      CloseClipboard();
      GlobalFree(memory);
      return Err(anyhow!("Could not set clipboard data"));
    }

    CloseClipboard();
  }

  Ok(())
}
