/// Default height of the pet on the edge: halfway between the top corner and the middle.
pub const DEFAULT_ANCHOR: f64 = 0.25;

/// Top margin that centres a window of `window_height` on `anchor` (0 = top, 1 = bottom),
/// kept fully on screen.
pub fn top_margin(screen_height: i32, window_height: i32, anchor: f64) -> i32 {
    let centre = f64::from(screen_height) * anchor.clamp(0.0, 1.0);
    let top = (centre - f64::from(window_height) / 2.0).round() as i32;
    top.clamp(0, (screen_height - window_height).max(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_sits_between_the_top_corner_and_the_middle() {
        assert_eq!(top_margin(1000, 100, DEFAULT_ANCHOR) + 50, 250);
    }

    #[test]
    fn never_leaves_the_screen() {
        assert_eq!(top_margin(1000, 100, 0.0), 0);
        assert_eq!(top_margin(1000, 100, 1.0), 900);
        assert_eq!(top_margin(80, 100, 0.5), 0);
    }
}
