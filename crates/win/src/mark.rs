//! The icon in the bar, which the pictures of "How to use" show too. Its pixels
//! are drawn beforehand by `scripts/icon.py`.

/// The sizes drawn, smallest first.
const SIZES: [usize; 4] = [16, 20, 24, 32];

/// Which of the three: its colour says the language typed, grey that Qallap is
/// paused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Arabic,
    English,
    Paused,
}

impl Mark {
    /// `letter` is that of the layout typed in, Q for the English one.
    pub fn of(letter: char, paused: bool) -> Self {
        match (paused, letter) {
            (true, _) => Self::Paused,
            (false, 'Q') => Self::English,
            _ => Self::Arabic,
        }
    }

    fn all_sizes(self) -> &'static [u8] {
        match self {
            Self::Arabic => include_bytes!("../assets/tray-ar.rgba"),
            Self::English => include_bytes!("../assets/tray-en.rgba"),
            Self::Paused => include_bytes!("../assets/tray-paused.rgba"),
        }
    }

    /// The smallest drawing of at least `wanted` pixels across, or the largest:
    /// its width, and its pixels as Windows takes them, blue first and already
    /// faded by their alpha.
    pub fn pixels(self, wanted: i32) -> (i32, Vec<u32>) {
        let mut rest = self.all_sizes();
        let mut found = (0, Vec::new());
        for size in SIZES {
            let (mine, after) = rest.split_at(size * size * 4);
            rest = after;
            let pixels = mine
                .as_chunks::<4>()
                .0
                .iter()
                .map(|&[red, green, blue, alpha]| {
                    let fade = |colour: u8| u32::from(colour) * u32::from(alpha) / 255;
                    u32::from(alpha) << 24 | fade(red) << 16 | fade(green) << 8 | fade(blue)
                });
            found = (size as i32, pixels.collect());
            if size as i32 >= wanted {
                break;
            }
        }
        found
    }
}

/// An icon of about `wanted` pixels, to be destroyed by whoever asked.
#[cfg(windows)]
pub fn icon(
    mark: Mark,
    wanted: i32,
) -> windows::core::Result<windows::Win32::UI::WindowsAndMessaging::HICON> {
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
        DeleteObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, ICONINFO};

    let (size, pixels) = mark.pixels(wanted);
    // SAFETY: the bitmap is as large as what is copied into it, and every
    // object made here is released here, except the icon.
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let colour = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits.cast::<u32>(), pixels.len());
        // All clear: the alpha channel says what shows.
        let mask_bits = [0u8; 32 * 32 / 8];
        let mask = CreateBitmap(size, size, 1, 1, Some(mask_bits.as_ptr().cast()));
        let icon = CreateIconIndirect(&ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: colour,
        });
        let _ = DeleteObject(mask.into());
        let _ = DeleteObject(colour.into());
        icon
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_drawing_is_used() {
        for (wanted, size) in [(1, 16), (16, 16), (18, 20), (32, 32), (99, 32)] {
            let (got, pixels) = Mark::Arabic.pixels(wanted);
            assert_eq!((got, pixels.len()), (size, (size * size) as usize));
        }
    }

    #[test]
    fn blue_for_arabic_red_for_english_grey_while_paused() {
        assert_eq!(Mark::of('Q', false), Mark::English);
        assert_eq!(Mark::of('ق', false), Mark::Arabic);
        assert_eq!(Mark::of('Q', true), Mark::Paused);
        // How much redder than blue the mark is, over all of it.
        let warmth = |mark: Mark| -> i64 {
            let (_, pixels) = mark.pixels(32);
            let channel = |p: u32, shift: u32| i64::from((p >> shift) & 0xFF);
            pixels.iter().map(|&p| channel(p, 16) - channel(p, 0)).sum()
        };
        assert!(warmth(Mark::English) > 0);
        assert!(warmth(Mark::Arabic) < warmth(Mark::Paused));
        assert!(warmth(Mark::Paused) < warmth(Mark::English));
    }
}
