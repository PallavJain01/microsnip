use std::mem::zeroed;
use std::ptr::null_mut;

use anyhow::{Result, anyhow};
use windows_sys::Win32::{
  Foundation::{HWND, LPARAM, LRESULT, WPARAM},
  Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, CreatePen, DIB_RGB_COLORS, DeleteObject,
    EndPaint, GetStockObject, InvalidateRect, NULL_BRUSH, PAINTSTRUCT, PS_SOLID, Rectangle,
    SRCCOPY, SelectObject, StretchDIBits, UpdateWindow,
  },
  System::LibraryLoader::GetModuleHandleW,
  UI::{
    Input::KeyboardAndMouse::{ReleaseCapture, SetActiveWindow, SetCapture, SetFocus, VK_ESCAPE},
    WindowsAndMessaging::{
      CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DestroyWindow,
      DispatchMessageW, GWLP_USERDATA, GetMessageW, GetWindowLongPtrW, IDC_CROSS, LoadCursorW, MSG,
      PostQuitMessage, RegisterClassW, SW_SHOW, SetForegroundWindow, SetWindowLongPtrW, ShowWindow,
      TranslateMessage, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP,
      WM_MOUSEMOVE, WM_NCCREATE, WM_PAINT, WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    },
  },
};

use crate::capture::Screenshot;

#[derive(Debug)]
pub struct Selection {
  pub left: i32,
  pub top: i32,
  pub right: i32,
  pub bottom: i32,
}

struct AppState {
  width: u32,
  height: u32,
  display_pixels: Vec<u8>,
  selection: Option<Selection>,
  dragging: bool,
  start_x: i32,
  start_y: i32,
  current_x: i32,
  current_y: i32,
}

const fn mouse_x(lparam: LPARAM) -> i32 {
  (lparam as u32 as i16) as i32
}

const fn mouse_y(lparam: LPARAM) -> i32 {
  ((lparam as u32 >> 16) as i16) as i32
}

#[inline]
fn clamp(value: i32, max: u32) -> i32 {
  value.clamp(0, max.cast_signed())
}

#[inline]
fn get_selection(state: &AppState) -> Selection {
  Selection {
    left: state.start_x.min(state.current_x),
    top: state.start_y.min(state.current_y),
    right: state.start_x.max(state.current_x),
    bottom: state.start_y.max(state.current_y),
  }
}

unsafe extern "system" fn window_proc(
  hwnd: HWND,
  msg: u32,
  wparam: WPARAM,
  lparam: LPARAM,
) -> LRESULT {
  unsafe {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;

    match msg {
      WM_NCCREATE => {
        let create = &*(lparam as *const CREATESTRUCTW);

        SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);

        1
      }

      WM_PAINT => {
        let mut ps: PAINTSTRUCT = zeroed();
        let hdc = BeginPaint(hwnd, &raw mut ps);

        if !ptr.is_null() {
          let state = &*ptr;

          let mut bmi: BITMAPINFO = zeroed();

          bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;

          bmi.bmiHeader.biWidth = state.width.cast_signed();
          bmi.bmiHeader.biHeight = -(state.height.cast_signed());
          bmi.bmiHeader.biPlanes = 1;
          bmi.bmiHeader.biBitCount = 32;
          bmi.bmiHeader.biCompression = BI_RGB;

          StretchDIBits(
            hdc,
            0,
            0,
            state.width.cast_signed(),
            state.height.cast_signed(),
            0,
            0,
            state.width.cast_signed(),
            state.height.cast_signed(),
            state.display_pixels.as_ptr().cast(),
            &raw const bmi,
            DIB_RGB_COLORS,
            SRCCOPY,
          );

          if state.dragging {
            let rect = get_selection(state);

            let pen = CreatePen(PS_SOLID, 2, 0x00FF_FFFF);

            let old_pen = SelectObject(hdc, pen);

            let old_brush = SelectObject(hdc, GetStockObject(NULL_BRUSH));

            Rectangle(hdc, rect.left, rect.top, rect.right, rect.bottom);

            SelectObject(hdc, old_brush);
            SelectObject(hdc, old_pen);
            DeleteObject(pen);
          }
        }

        EndPaint(hwnd, &raw const ps);
        0
      }

      WM_LBUTTONDOWN => {
        if !ptr.is_null() {
          let state = &mut *ptr;

          state.start_x = clamp(mouse_x(lparam), state.width);

          state.start_y = clamp(mouse_y(lparam), state.height);

          state.current_x = state.start_x;
          state.current_y = state.start_y;
          state.dragging = true;

          SetCapture(hwnd);
          InvalidateRect(hwnd, null_mut(), 0);
        }

        0
      }

      WM_MOUSEMOVE => {
        if !ptr.is_null() {
          let state = &mut *ptr;

          if state.dragging {
            state.current_x = clamp(mouse_x(lparam), state.width);

            state.current_y = clamp(mouse_y(lparam), state.height);

            InvalidateRect(hwnd, null_mut(), 0);
          }
        }

        0
      }

      WM_LBUTTONUP => {
        if !ptr.is_null() {
          let state = &mut *ptr;

          if state.dragging {
            state.current_x = clamp(mouse_x(lparam), state.width);

            state.current_y = clamp(mouse_y(lparam), state.height);

            state.dragging = false;
            ReleaseCapture();

            let rect = get_selection(state);

            if rect.right > rect.left && rect.bottom > rect.top {
              state.selection = Some(rect);
              DestroyWindow(hwnd);
            }

            InvalidateRect(hwnd, null_mut(), 0);
          }
        }

        0
      }

      WM_KEYDOWN => {
        if wparam == VK_ESCAPE as usize {
          DestroyWindow(hwnd);
        }

        0
      }

      WM_ERASEBKGND => 1,

      WM_DESTROY => {
        PostQuitMessage(0);
        0
      }

      _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
  }
}

pub fn select_region(screenshot: &Screenshot) -> Result<Option<Selection>> {
  unsafe {
    let width = screenshot.width;
    let height = screenshot.height;

    let mut display_pixels = screenshot.pixels.clone();

    for pixel in display_pixels.as_chunks_mut::<4>().0 {
      pixel.swap(0, 2);

      // let there be less light
      pixel[0] = (f32::from(pixel[0]) * 0.69) as u8;
      pixel[1] = (f32::from(pixel[1]) * 0.69) as u8;
      pixel[2] = (f32::from(pixel[2]) * 0.69) as u8;
    }

    let mut state = Box::new(AppState {
      width,
      height,
      display_pixels,
      selection: None,
      dragging: false,
      start_x: 0,
      start_y: 0,
      current_x: 0,
      current_y: 0,
    });

    let class_name: Vec<u16> = "MicroSnipOverlay\0".encode_utf16().collect();

    let title: Vec<u16> = "MicroSnip\0".encode_utf16().collect();

    let instance = GetModuleHandleW(null_mut());

    let wc = WNDCLASSW {
      style: CS_HREDRAW | CS_VREDRAW,
      lpfnWndProc: Some(window_proc),
      cbClsExtra: 0,
      cbWndExtra: 0,
      hInstance: instance,
      hIcon: null_mut(),
      hCursor: LoadCursorW(null_mut(), IDC_CROSS),
      hbrBackground: null_mut(),
      lpszMenuName: null_mut(),
      lpszClassName: class_name.as_ptr(),
    };

    if RegisterClassW(&raw const wc) == 0 {
      return Err(anyhow!("Failed to register window class"));
    }

    let state_ptr = Box::into_raw(state);

    let hwnd = CreateWindowExW(
      WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
      class_name.as_ptr(),
      title.as_ptr(),
      WS_POPUP,
      0,
      0,
      width.cast_signed(),
      height.cast_signed(),
      null_mut(),
      null_mut(),
      instance,
      state_ptr.cast(),
    );

    if hwnd.is_null() {
      drop(Box::from_raw(state_ptr));
      return Err(anyhow!("Failed to create selection window"));
    }

    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    SetActiveWindow(hwnd);
    SetFocus(hwnd);
    UpdateWindow(hwnd);

    let mut message: MSG = zeroed();

    loop {
      let result = GetMessageW(&raw mut message, null_mut(), 0, 0);

      if result == -1 {
        break;
      }

      if result == 0 {
        break;
      }

      TranslateMessage(&raw const message);
      DispatchMessageW(&raw const message);
    }

    state = Box::from_raw(state_ptr);

    Ok(state.selection.take())
  }
}
