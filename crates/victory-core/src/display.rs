//! Display window sizing, separate from the title's render and back buffer sizes.

use std::sync::OnceLock;

pub fn parse_window_limit(value: &str) -> Option<(i32, i32)> {
    let (width, height) = value.trim().split_once(['x', 'X'])?;
    let (width, height) = (width.trim().parse().ok()?, height.trim().parse().ok()?);
    (width > 0 && height > 0).then_some((width, height))
}

pub fn window_limit() -> Option<(i32, i32)> {
    static LIMIT: OnceLock<Option<(i32, i32)>> = OnceLock::new();
    *LIMIT.get_or_init(|| {
        let value = std::env::var_os("VICTORY_WINDOW_MAX")?;
        let parsed = value.to_str().and_then(parse_window_limit);
        if parsed.is_none() {
            eprintln!("VIctory: ignoring invalid VICTORY_WINDOW_MAX={value:?}; expected positive WIDTHxHEIGHT");
        }
        parsed
    })
}

/// Fits a window to the work area and optional user cap, without upscaling
/// or changing its aspect ratio. Nonpositive window sizes include Win32's
/// default size sentinel and are left to the platform.
pub fn fit_window(
    (width, height): (i32, i32),
    (mut max_width, mut max_height): (i32, i32),
    limit: Option<(i32, i32)>,
) -> (i32, i32) {
    if let Some((w, h)) = limit {
        max_width = max_width.min(w);
        max_height = max_height.min(h);
    }
    if width <= 0
        || height <= 0
        || max_width <= 0
        || max_height <= 0
        || (width <= max_width && height <= max_height)
    {
        return (width, height);
    }
    let (w, h, mw, mh) = (
        i64::from(width),
        i64::from(height),
        i64::from(max_width),
        i64::from(max_height),
    );
    if mw * h <= mh * w {
        (max_width, (h * mw / w).max(1) as i32)
    } else {
        ((w * mh / h).max(1) as i32, max_height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smaller_pc_windows_fit_the_same_4k_frame() {
        let source = (3840, 2160);
        for target in [(2560, 1440), (1920, 1080)] {
            assert_eq!(fit_window(source, source, Some(target)), target);
        }
        assert_eq!(
            fit_window(source, (1920, 1040), Some((2560, 1440))),
            (1848, 1040)
        );
        assert_eq!(
            fit_window((1600, 1200), source, Some((1920, 1080))),
            (1440, 1080)
        );
        assert_eq!(
            fit_window((640, 480), source, Some((1920, 1080))),
            (640, 480)
        );
        assert_eq!(
            fit_window((i32::MIN, 0), source, Some((1920, 1080))),
            (i32::MIN, 0)
        );
    }
}
