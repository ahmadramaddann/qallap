//! The button that copies the message for friends: blue to teal, with a heart
//! and a speech bubble holding a telephone on either side of its words.

use windows::Win32::Foundation::{COLORREF, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, CreatePen, CreateRoundRectRgn, CreateSolidBrush, DT_CENTER, DT_NOPREFIX,
    DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawFocusRect, DrawTextW, Ellipse, FillRect,
    GetStockObject, GetSysColorBrush, HDC, InflateRect, NULL_BRUSH, NULL_PEN, PS_SOLID, Polygon,
    Polyline, SelectClipRgn, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_FOCUS, ODS_NOFOCUSRECT, ODS_SELECTED};

use super::scale;
use crate::util;

const WHITE: COLORREF = COLORREF(0x00FF_FFFF);

/// The program's blue to teal, `along` of a hundred of the way.
fn blue_to_teal(along: i32) -> [u8; 3] {
    let mix = f64::from(along.clamp(0, 99)) / 99.0;
    [(40.0, 10.0), (97.0, 165.0), (236.0, 149.0)]
        .map(|(from, to): (f64, f64)| (from + (to - from) * mix).round() as u8)
}

/// Draws the button of `item` with `label` on it. `rtl` for a mirrored window.
pub fn draw(item: &DRAWITEMSTRUCT, label: &str, rtl: bool, dpi: u32) {
    let px = |size| scale(size, dpi);
    let dc = item.hDC;
    let state = item.itemState.0;
    let at = item.rcItem;
    let (width, height) = (at.right - at.left, at.bottom - at.top);
    // SAFETY: the device context is the message's; every object made here is
    // selected out and deleted.
    unsafe {
        FillRect(dc, &at, GetSysColorBrush(COLOR_BTNFACE));
        let shape = CreateRoundRectRgn(at.left, at.top, at.right, at.bottom, px(20), px(20));
        SelectClipRgn(dc, Some(shape));
        // The program's blue to teal, a strip at a time; darker while pressed.
        for x in 0..width {
            let along = x * 100 / width.max(1);
            // A mirrored window draws from the right: blue stays on the left.
            let along = if rtl { 99 - along } else { along };
            let [mut red, mut green, mut blue] = blue_to_teal(along);
            if state & ODS_SELECTED.0 != 0 {
                [red, green, blue] = [red, green, blue].map(|c| c - c / 5);
            }
            let brush = CreateSolidBrush(COLORREF(u32::from_le_bytes([red, green, blue, 0])));
            let strip = RECT {
                left: at.left + x,
                right: at.left + x + 1,
                ..at
            };
            FillRect(dc, &strip, brush);
            let _ = DeleteObject(brush.into());
        }
        SelectClipRgn(dc, None);
        let _ = DeleteObject(shape.into());

        let icon = px(20);
        let top = at.top + (height - icon) / 2;
        heart(dc, at.left + px(18), top, icon);
        bubble(dc, at.right - px(18) - icon, top, icon, rtl, dpi);

        let mut text = util::wide(label);
        let end = text.len() - 1;
        let mut words = at;
        // No DT_RTLREADING: in a mirrored window it turns the line back around.
        let format = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, WHITE);
        DrawTextW(dc, &mut text[..end], &mut words, format);
        if state & ODS_FOCUS.0 != 0 && state & ODS_NOFOCUSRECT.0 == 0 {
            let _ = InflateRect(&mut words, -px(5), -px(5));
            SetTextColor(dc, COLORREF(0));
            let _ = DrawFocusRect(dc, &words);
        }
    }
}

/// Points given in twentieths of `size`, from the corner at `left`, `top`.
fn points(left: i32, top: i32, size: i32, at: &[(i32, i32)]) -> Vec<POINT> {
    at.iter()
        .map(|&(x, y)| POINT {
            x: left + x * size / 20,
            y: top + y * size / 20,
        })
        .collect()
}

fn heart(dc: HDC, left: i32, top: i32, size: i32) {
    let outline = [
        (10, 18),
        (2, 10),
        (1, 7),
        (2, 4),
        (5, 2),
        (8, 3),
        (10, 5),
        (12, 3),
        (15, 2),
        (18, 4),
        (19, 7),
        (18, 10),
    ];
    // SAFETY: the device context is the caller's; the brush is deleted here.
    unsafe {
        let brush = CreateSolidBrush(WHITE);
        let old_brush = SelectObject(dc, brush.into());
        let old_pen = SelectObject(dc, GetStockObject(NULL_PEN));
        let _ = Polygon(dc, &points(left, top, size, &outline));
        SelectObject(dc, old_pen);
        SelectObject(dc, old_brush);
        let _ = DeleteObject(brush.into());
    }
}

/// A mirrored window would turn the telephone back to front, so there it is
/// drawn mirrored to begin with.
fn bubble(dc: HDC, left: i32, top: i32, size: i32, rtl: bool, dpi: u32) {
    let way = |at: &[(i32, i32)]| {
        let across = |x| if rtl { 20 - x } else { x };
        let at: Vec<(i32, i32)> = at.iter().map(|&(x, y)| (across(x), y)).collect();
        points(left, top, size, &at)
    };
    let tail = [(3, 14), (1, 19), (7, 17)];
    let telephone = [
        (6, 6),
        (8, 6),
        (9, 9),
        (8, 10),
        (11, 13),
        (12, 12),
        (14, 13),
        (14, 15),
    ];
    let [from, to] = [(1, 0), (20, 19)];
    let round = way(&[from, to]);
    // SAFETY: the device context is the caller's; the pen is deleted here.
    unsafe {
        let pen = CreatePen(PS_SOLID, scale(2, dpi), WHITE);
        let old_pen = SelectObject(dc, pen.into());
        let old_brush = SelectObject(dc, GetStockObject(NULL_BRUSH));
        let _ = Ellipse(
            dc,
            round[0].x.min(round[1].x),
            round[0].y,
            round[0].x.max(round[1].x),
            round[1].y,
        );
        let _ = Polyline(dc, &way(&tail));
        let _ = Polyline(dc, &way(&telephone));
        SelectObject(dc, old_brush);
        SelectObject(dc, old_pen);
        let _ = DeleteObject(pen.into());
    }
}
