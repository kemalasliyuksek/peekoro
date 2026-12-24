/// Default height of the pet on the edge: halfway between the top corner and the middle.
pub const DEFAULT_ANCHOR: f64 = 0.25;

/// Top margin that centres a window of `window_height` on `anchor` (0 = top, 1 = bottom),
/// kept fully on screen together with `below` more pixels under it. For that the lower half of the
/// range is squeezed, so that no part of it does nothing.
pub fn top_margin(screen_height: i32, window_height: i32, below: i32, anchor: f64) -> i32 {
    let anchor = anchor.clamp(0.0, 1.0);
    let lowest = f64::from((screen_height - window_height - below).max(0));
    let at = |anchor| f64::from(screen_height) * anchor - f64::from(window_height) / 2.0;
    let middle = at(0.5).min(lowest);
    let top = if anchor <= 0.5 {
        at(anchor)
    } else {
        middle + (lowest - middle) * (anchor - 0.5) * 2.0
    };
    top.clamp(0.0, lowest).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_sits_between_the_top_corner_and_the_middle() {
        assert_eq!(top_margin(1000, 100, 200, DEFAULT_ANCHOR) + 50, 250);
    }

    #[test]
    fn never_leaves_the_screen() {
        assert_eq!(top_margin(1000, 100, 0, 0.0), 0);
        assert_eq!(top_margin(1000, 100, 0, 1.0), 900);
        assert_eq!(top_margin(80, 100, 0, 0.5), 0);
        assert_eq!(top_margin(250, 100, 200, 1.0), 0);
    }

    #[test]
    fn leaves_room_below_and_every_step_moves_it() {
        assert_eq!(top_margin(1000, 100, 200, 0.5), 450);
        assert_eq!(top_margin(1000, 100, 200, 1.0), 700);
        let steps: Vec<_> = (2..=20)
            .map(|step| top_margin(1000, 100, 200, f64::from(step) / 20.0))
            .collect();
        assert!(steps.windows(2).all(|two| two[0] < two[1]), "{steps:?}");
    }
}
