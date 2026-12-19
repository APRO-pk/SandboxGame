//! Pixel-art pass for the chemistry bench (pixelcore method). Built in version 1.
//!
//! Phase 1 spikes a 320 × 180 target against a pixelcore reference frame.
//! The rules from pixelcore that hold from the first line of code:
//! one art pixel is one target pixel, shown only at whole-number scales;
//! light is computed, never painted; the lit frame is snapped to the palette
//! from the shared tokens; motion moves in whole pixels on the 1/60 s tick.

/// The largest whole-number scale at which an art target of `art` pixels fits
/// inside a window of `window` pixels, or `None` if it does not fit even at 1×.
#[must_use]
pub fn integer_scale(window: (u32, u32), art: (u32, u32)) -> Option<u32> {
    if art.0 == 0 || art.1 == 0 {
        return None;
    }
    let s = (window.0 / art.0).min(window.1 / art.1);
    (s >= 1).then_some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_number_scales_only() {
        assert_eq!(integer_scale((1920, 1080), (320, 180)), Some(6));
        assert_eq!(integer_scale((1366, 768), (320, 180)), Some(4));
        assert_eq!(integer_scale((1280, 720), (320, 180)), Some(4));
        assert_eq!(integer_scale((300, 200), (320, 180)), None);
    }
}
