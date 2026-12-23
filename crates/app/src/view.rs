//! Exposes the pet to QML.

use std::pin::Pin;
use std::time::{Duration, Instant};

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use peekoro_core::pet::{Pet, STAGE_HEIGHT, STAGE_WIDTH, Sheet};
use peekoro_core::placement::{DEFAULT_ANCHOR, top_margin};

/// Size of one sprite pixel, before rounding it to whole screen pixels.
const SPRITE_SCALE: f64 = 3.0;
/// After a stall, continue from where it was instead of leaping ahead.
const LONGEST_TICK: Duration = Duration::from_millis(100);
/// Frames to wait until the window has surely taken over the pointer. The first one may have
/// been on its way already.
const HANDOVER_FRAMES: u8 = 2;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    unsafe extern "C++" {
        include!("window.h");
        type QQuickWindow;

        #[namespace = "peekoro"]
        #[cxx_name = "configureQt"]
        fn configure_qt();

        #[namespace = "peekoro"]
        #[cxx_name = "devicePixelRatio"]
        fn device_pixel_ratio(window: &QQuickWindow) -> f64;

        #[namespace = "peekoro"]
        #[cxx_name = "setInputShape"]
        fn set_input_shape(window: Pin<&mut QQuickWindow>, rects: &[i32], pixel: f64);

        #[namespace = "peekoro"]
        #[cxx_name = "requestFrame"]
        fn request_frame(window: Pin<&mut QQuickWindow>);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, trigger_shown, READ, NOTIFY)]
        #[qproperty(bool, pet_shown, READ, NOTIFY)]
        #[qproperty(bool, ticking, READ, NOTIFY)]
        #[qproperty(f64, pixel, READ, NOTIFY)]
        #[qproperty(i32, stage_width, READ, CONSTANT)]
        #[qproperty(i32, stage_height, READ, CONSTANT)]
        #[qproperty(QString, sheet, READ, NOTIFY)]
        #[qproperty(i32, sheet_frames, READ, NOTIFY)]
        #[qproperty(i32, frame, READ, NOTIFY)]
        #[qproperty(i32, sprite_x, READ, NOTIFY)]
        #[qproperty(i32, sprite_y, READ, NOTIFY)]
        #[qproperty(i32, sprite_width, READ, NOTIFY)]
        #[qproperty(i32, sprite_height, READ, NOTIFY)]
        #[qproperty(bool, mirrored, READ, NOTIFY)]
        type PetView = super::PetViewRust;

        #[qinvokable]
        unsafe fn touch_edge(self: Pin<&mut Self>, window: *mut QQuickWindow);

        #[qinvokable]
        fn set_hovered(self: Pin<&mut Self>, hovered: bool);

        #[qinvokable]
        fn click(self: Pin<&mut Self>);

        #[qinvokable]
        fn tap(self: Pin<&mut Self>);

        /// The window has put a frame on the screen.
        #[qinvokable]
        unsafe fn painted(self: Pin<&mut Self>, window: *mut QQuickWindow);

        /// Advances the pet and updates the window that shows it.
        #[qinvokable]
        unsafe fn tick(self: Pin<&mut Self>, window: *mut QQuickWindow);

        #[qinvokable]
        fn top_margin(&self, screen_height: i32, window_height: i32) -> i32;
    }
}

pub struct PetViewRust {
    trigger_shown: bool,
    pet_shown: bool,
    ticking: bool,
    pixel: f64,
    stage_width: i32,
    stage_height: i32,
    sheet: QString,
    sheet_frames: i32,
    frame: i32,
    sprite_x: i32,
    sprite_y: i32,
    sprite_width: i32,
    sprite_height: i32,
    mirrored: bool,

    pet: Pet,
    last_tick: Option<Instant>,
    /// While above zero, the trigger still holds the pointer for the window.
    handover: u8,
    /// What the window's input shape was last built from.
    shape: (Vec<i32>, f64),
}

impl Default for PetViewRust {
    fn default() -> Self {
        Self {
            trigger_shown: true,
            pet_shown: false,
            ticking: false,
            pixel: SPRITE_SCALE,
            stage_width: STAGE_WIDTH,
            stage_height: STAGE_HEIGHT,
            sheet: QString::from("peek"),
            sheet_frames: Sheet::Peek.frame_count() as i32,
            frame: 0,
            sprite_x: 0,
            sprite_y: 0,
            sprite_width: Sheet::Peek.size().0,
            sprite_height: Sheet::Peek.size().1,
            mirrored: false,
            pet: Pet::default(),
            last_tick: None,
            handover: 0,
            shape: (Vec::new(), 0.0),
        }
    }
}

impl ffi::PetView {
    /// # Safety
    /// `window` must be null or a live window.
    unsafe fn touch_edge(mut self: Pin<&mut Self>, window: *mut ffi::QQuickWindow) {
        let was_visible = self.pet.is_visible();
        self.as_mut().rust_mut().pet.touch_edge();
        if !was_visible && self.pet.is_visible() {
            // KWin looks for what is under a resting pointer when a window goes away, not when
            // an input region changes. So the trigger leaves only after the region is in place.
            self.as_mut().rust_mut().handover = HANDOVER_FRAMES;
            // SAFETY: guaranteed by the caller.
            unsafe { self.as_mut().update_shape(window) };
        }
        self.publish();
    }

    fn set_hovered(mut self: Pin<&mut Self>, hovered: bool) {
        self.as_mut().rust_mut().pet.set_hovered(hovered);
        self.publish();
    }

    fn click(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().pet.click();
        self.publish();
    }

    fn tap(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().pet.tap();
        self.publish();
    }

    /// # Safety
    /// `window` must be null or a live window.
    unsafe fn painted(mut self: Pin<&mut Self>, window: *mut ffi::QQuickWindow) {
        // SAFETY: guaranteed by the caller.
        let Some(window) = (unsafe { window.as_mut() }) else {
            return;
        };
        let ratio = ffi::device_pixel_ratio(window);
        if self.handover > 0 {
            self.as_mut().rust_mut().handover -= 1;
            // SAFETY: Qt objects are only used in place, never moved.
            ffi::request_frame(unsafe { Pin::new_unchecked(window) });
            self.as_mut().publish();
        }
        // The exact scale is known only once the window is on a screen, and it can change later.
        // Whole screen pixels keep the art sharp at fractional scales.
        let pixel = (SPRITE_SCALE * ratio).round().max(1.0) / ratio;
        if self.pixel != pixel {
            self.as_mut().rust_mut().pixel = pixel;
            self.pixel_changed();
        }
    }

    /// # Safety
    /// `window` must be null or a live window.
    unsafe fn tick(mut self: Pin<&mut Self>, window: *mut ffi::QQuickWindow) {
        let now = Instant::now();
        let mut rust = self.as_mut().rust_mut();
        let elapsed = rust.last_tick.map_or(Duration::ZERO, |last| now - last);
        rust.last_tick = Some(now);
        rust.pet.tick(elapsed.min(LONGEST_TICK));
        // SAFETY: guaranteed by the caller.
        unsafe { self.as_mut().update_shape(window) };
        self.publish();
    }

    /// # Safety
    /// `window` must be null or a live window.
    unsafe fn update_shape(mut self: Pin<&mut Self>, window: *mut ffi::QQuickWindow) {
        // SAFETY: guaranteed by the caller.
        if let Some(window) = unsafe { window.as_mut() } {
            // SAFETY: Qt objects are only used in place, never moved.
            let window = unsafe { Pin::new_unchecked(window) };
            let pixel = self.pixel;
            let rects: Vec<i32> = self
                .pet
                .shape()
                .into_iter()
                .flat_map(|(x, y, w, h)| [x, y, w, h])
                .collect();
            let shape = (rects, pixel);
            if self.shape != shape {
                ffi::set_input_shape(window, &shape.0, pixel);
                self.as_mut().rust_mut().shape = shape;
            }
        }
    }

    fn top_margin(&self, screen_height: i32, window_height: i32) -> i32 {
        top_margin(screen_height, window_height, DEFAULT_ANCHOR)
    }

    fn publish(mut self: Pin<&mut Self>) {
        macro_rules! update {
            ($field:ident, $changed:ident, $value:expr) => {
                let value = $value;
                if self.$field != value {
                    self.as_mut().rust_mut().$field = value;
                    self.as_mut().$changed();
                }
            };
        }
        let sprite = self.pet.sprite();
        let (width, height) = sprite.sheet.size();
        let name = match sprite.sheet {
            Sheet::Hint => "hint",
            Sheet::Peek => "peek",
            Sheet::Walk => "walk",
            Sheet::Idle => "idle",
        };
        let ticking = self.pet.needs_ticks();
        if ticking && !self.ticking {
            // Time spent asleep must not count towards the first tick.
            self.as_mut().rust_mut().last_tick = None;
        }
        update!(frame, frame_changed, sprite.frame as i32);
        update!(sheet, sheet_changed, QString::from(name));
        update!(
            sheet_frames,
            sheet_frames_changed,
            sprite.sheet.frame_count() as i32
        );
        update!(sprite_width, sprite_width_changed, width);
        update!(sprite_height, sprite_height_changed, height);
        update!(sprite_x, sprite_x_changed, sprite.x);
        update!(sprite_y, sprite_y_changed, sprite.y);
        update!(mirrored, mirrored_changed, sprite.mirrored);
        update!(
            trigger_shown,
            trigger_shown_changed,
            self.pet.is_trigger_shown() || self.handover > 0
        );
        update!(pet_shown, pet_shown_changed, self.pet.is_visible());
        update!(ticking, ticking_changed, ticking);
    }
}
