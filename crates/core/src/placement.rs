/// Default height of the pet on the edge: near the top, with room for the panel below.
pub const DEFAULT_ANCHOR: f64 = 0.2;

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

/// The anchor that leads to this top margin: `top_margin` the other way round.
pub fn anchor_at(screen_height: i32, window_height: i32, below: i32, top: f64) -> f64 {
    let screen = f64::from(screen_height.max(1));
    let lowest = f64::from((screen_height - window_height - below).max(0));
    let half = f64::from(window_height) / 2.0;
    let middle = (screen / 2.0 - half).min(lowest);
    let anchor = if top <= middle {
        (top + half) / screen
    } else if lowest > middle {
        0.5 + (top - middle) / (lowest - middle) / 2.0
    } else {
        1.0
    };
    anchor.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_sits_near_the_top() {
        assert_eq!(top_margin(1000, 100, 200, DEFAULT_ANCHOR) + 50, 200);
    }

    #[test]
    fn the_way_back_leads_to_the_same_place() {
        for (screen, window, below) in [(1280, 149, 144), (800, 124, 120), (1000, 100, 0)] {
            for top in 0..=screen - window - below {
                let anchor = anchor_at(screen, window, below, f64::from(top));
                assert_eq!(top_margin(screen, window, below, anchor), top, "{screen}");
            }
        }
        // A screen without any room to move
        let anchor = anchor_at(200, 150, 100, 20.0);
        assert_eq!(top_margin(200, 150, 100, anchor), 0);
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
