//! Exposes the pet to QML.

use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::pin::Pin;
use std::time::{Duration, Instant};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QRectF, QString, QStringList};
use peekoro_core::pet::{Mood, Pet, SHEETS, STAGE_HEIGHT, STAGE_WIDTH, Sheet};
use peekoro_core::placement::{DEFAULT_ANCHOR, top_margin};
use peekoro_core::speech::Speech;
use peekoro_core::vitals::{Gpu, Heat, HeatWatch, Vitals};

use crate::readings::{Reading, Readings};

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
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
        include!("cxx-qt-lib/qrectf.h");
        type QRectF = cxx_qt_lib::QRectF;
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
        fn set_input_shape(
            window: Pin<&mut QQuickWindow>,
            rects: &[i32],
            stage_width: f64,
            pixel: f64,
            bubble: &QRectF,
        );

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
        /// Whether it moves faster than it does while standing still.
        #[qproperty(bool, lively, READ, NOTIFY)]
        #[qproperty(f64, pixel, READ, NOTIFY)]
        #[qproperty(i32, stage_width, READ, CONSTANT)]
        #[qproperty(i32, stage_height, READ, CONSTANT)]
        /// Every sheet there is, to load them all before they are needed.
        #[qproperty(QStringList, sheets, READ, CONSTANT)]
        #[qproperty(QString, sheet, READ, NOTIFY)]
        #[qproperty(QString, mood, READ, NOTIFY)]
        #[qproperty(i32, frame, READ, NOTIFY)]
        #[qproperty(i32, sprite_x, READ, NOTIFY)]
        #[qproperty(i32, sprite_y, READ, NOTIFY)]
        #[qproperty(i32, sprite_width, READ, NOTIFY)]
        #[qproperty(i32, sprite_height, READ, NOTIFY)]
        #[qproperty(bool, mirrored, READ, NOTIFY)]
        #[qproperty(bool, talking, READ, NOTIFY)]
        #[qproperty(QString, line, READ, NOTIFY)]
        #[qproperty(i32, cpu, READ, NOTIFY)]
        #[qproperty(i32, cpu_temp, READ, NOTIFY)]
        #[qproperty(bool, cpu_hot, READ, NOTIFY)]
        #[qproperty(i32, gpu, READ, NOTIFY)]
        #[qproperty(i32, gpu_temp, READ, NOTIFY)]
        #[qproperty(bool, gpu_hot, READ, NOTIFY)]
        #[qproperty(bool, gpu_asleep, READ, NOTIFY)]
        #[qproperty(i32, ram, READ, NOTIFY)]
        #[qproperty(i32, battery, READ, NOTIFY)]
        /// Where the bubble is in the window, so that it takes the pointer too.
        #[qproperty(QRectF, bubble)]
        type PetView = super::PetViewRust;

        #[qinvokable]
        unsafe fn touch_edge(self: Pin<&mut Self>, window: *mut QQuickWindow);

        #[qinvokable]
        fn set_hovered(self: Pin<&mut Self>, hovered: bool);

        #[qinvokable]
        fn click(self: Pin<&mut Self>);

        #[qinvokable]
        fn close(self: Pin<&mut Self>);

        #[qinvokable]
        fn tap(self: Pin<&mut Self>);

        /// Milliseconds until the next tap, given a random number from 0 to 1.
        #[qinvokable]
        fn next_tap(&self, random: f32) -> i32;

        /// The window has put a frame on the screen.
        #[qinvokable]
        unsafe fn painted(self: Pin<&mut Self>, window: *mut QQuickWindow);

        /// Advances the pet and updates the window that shows it.
        #[qinvokable]
        unsafe fn tick(self: Pin<&mut Self>, window: *mut QQuickWindow);

        #[qinvokable]
        fn top_margin(&self, screen_height: i32, window_height: i32) -> i32;
    }

    impl cxx_qt::Threading for PetView {}
}

pub struct PetViewRust {
    trigger_shown: bool,
    pet_shown: bool,
    ticking: bool,
    lively: bool,
    pixel: f64,
    stage_width: i32,
    stage_height: i32,
    sheets: QStringList,
    sheet: QString,
    mood: QString,
    frame: i32,
    sprite_x: i32,
    sprite_y: i32,
    sprite_width: i32,
    sprite_height: i32,
    mirrored: bool,

    talking: bool,
    line: QString,
    /// Readings are -1 when unknown.
    cpu: i32,
    cpu_temp: i32,
    cpu_hot: bool,
    gpu: i32,
    gpu_temp: i32,
    gpu_hot: bool,
    gpu_asleep: bool,
    ram: i32,
    battery: i32,
    bubble: QRectF,

    pet: Pet,
    speech: Speech,
    heat: HeatWatch,
    hot: Heat,
    vitals: Vitals,
    readings: Option<Readings>,
    last_tick: Option<Instant>,
    /// While above zero, the trigger still holds the pointer for the window.
    handover: u8,
    /// What the window's input shape was last built from.
    shape: (Vec<i32>, f64, QRectF),
}

fn sheet_name(mood: Mood, sheet: Sheet) -> QString {
    QString::from(&format!("{}-{}", mood.name(), sheet.name()))
}

impl Default for PetViewRust {
    fn default() -> Self {
        Self {
            trigger_shown: true,
            pet_shown: false,
            ticking: false,
            lively: false,
            pixel: SPRITE_SCALE,
            stage_width: STAGE_WIDTH,
            stage_height: STAGE_HEIGHT,
            sheets: SHEETS
                .iter()
                .map(|&(mood, sheet)| sheet_name(mood, sheet))
                .collect::<Vec<_>>()
                .iter()
                .collect(),
            sheet: QString::default(),
            mood: QString::default(),
            frame: 0,
            sprite_x: 0,
            sprite_y: 0,
            sprite_width: Sheet::Peek.size().0,
            sprite_height: Sheet::Peek.size().1,
            mirrored: false,
            talking: false,
            line: QString::default(),
            cpu: -1,
            cpu_temp: -1,
            cpu_hot: false,
            gpu: -1,
            gpu_temp: -1,
            gpu_hot: false,
            gpu_asleep: false,
            ram: -1,
            battery: -1,
            bubble: QRectF::default(),
            // The standard library's own source of a different number on every start
            pet: Pet::new(RandomState::new().hash_one(0)),
            speech: Speech::default(),
            heat: HeatWatch::default(),
            hot: Heat::default(),
            vitals: Vitals::default(),
            readings: None,
            last_tick: None,
            handover: 0,
            shape: (Vec::new(), 0.0, QRectF::default()),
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

    fn close(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().pet.close();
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
            let bubble = if self.pet.is_out() {
                self.bubble.clone()
            } else {
                QRectF::default()
            };
            let shape = (rects, pixel, bubble);
            if self.shape != shape {
                let stage_width = f64::from(STAGE_WIDTH) * pixel;
                ffi::set_input_shape(window, &shape.0, stage_width, pixel, &shape.2);
                self.as_mut().rust_mut().shape = shape;
            }
        }
    }

    fn next_tap(&self, random: f32) -> i32 {
        self.pet.next_tap(random).as_millis() as i32
    }

    fn top_margin(&self, screen_height: i32, window_height: i32) -> i32 {
        top_margin(screen_height, window_height, DEFAULT_ANCHOR)
    }

    /// Peeko starts talking once it stands outside. Until then only the temperatures are read.
    fn converse(mut self: Pin<&mut Self>) {
        if self.readings.is_none() {
            let thread = self.qt_thread();
            let readings = Readings::start(move |reading| {
                // Fails only when the app is closing
                let _ = thread.queue(move |view| view.hear(reading));
            });
            self.as_mut().rust_mut().readings = Some(readings);
        }
        let out = self.pet.is_out();
        if out && !self.talking {
            let mut rust = self.as_mut().rust_mut();
            rust.speech.begin();
            rust.vitals = Vitals::default();
        }
        if let Some(readings) = &self.readings {
            readings.set_talking(out);
        }
    }

    fn hear(mut self: Pin<&mut Self>, reading: Reading) {
        let was_visible = self.pet.is_visible();
        let mut rust = self.as_mut().rust_mut();
        let hot = rust.heat.update(&reading.vitals, reading.elapsed);
        rust.hot = hot;
        rust.pet.feel(Mood::of(hot), reading.elapsed);
        if reading.full {
            rust.speech.update(&reading.vitals, hot);
            rust.vitals = reading.vitals;
            if rust.speech.has_news() {
                rust.pet.rouse();
            }
        }
        if !was_visible && rust.pet.is_visible() {
            // It came out by itself. The trigger leaves once the window is in place.
            rust.handover = HANDOVER_FRAMES;
        }
        self.publish();
    }

    fn publish(mut self: Pin<&mut Self>) {
        self.as_mut().converse();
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
        let ticking = self.pet.needs_ticks();
        if ticking && !self.ticking {
            // Time spent asleep must not count towards the first tick.
            self.as_mut().rust_mut().last_tick = None;
        }
        update!(frame, frame_changed, sprite.frame as i32);
        update!(sheet, sheet_changed, sheet_name(sprite.mood, sprite.sheet));
        update!(mood, mood_changed, QString::from(self.pet.mood().name()));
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
        update!(lively, lively_changed, self.pet.is_lively());

        let vitals = self.vitals;
        let whole = |value: Option<f32>| value.map_or(-1, |v| v.round() as i32);
        let asleep = vitals.gpu == Some(Gpu::Asleep);
        update!(talking, talking_changed, self.pet.is_out());
        if self.talking {
            // While the bubble fades out it keeps what it said last
            update!(
                line,
                line_changed,
                QString::from(self.speech.line(self.pet.aside()))
            );
            update!(cpu, cpu_changed, whole(vitals.cpu));
            update!(cpu_temp, cpu_temp_changed, whole(vitals.cpu_temp));
            update!(cpu_hot, cpu_hot_changed, self.hot.cpu);
            update!(gpu, gpu_changed, whole(vitals.gpu_load()));
            update!(gpu_temp, gpu_temp_changed, whole(vitals.gpu_temp()));
            update!(gpu_hot, gpu_hot_changed, self.hot.gpu);
            update!(gpu_asleep, gpu_asleep_changed, asleep);
            update!(ram, ram_changed, whole(vitals.ram));
            update!(
                battery,
                battery_changed,
                whole(vitals.battery.map(|b| b.level))
            );
        }
    }
}
