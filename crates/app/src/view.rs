//! Exposes the pet to QML.

use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use cxx_qt_lib::{QMap, QMapPair_QString_QVariant, QRectF, QString, QStringList, QVariant};
use peekoro_chat::Key;
use peekoro_core::acts::{Act, Outside};
use peekoro_core::agents::{Limit, Service, Session, acts, overview, shown_limits};
use peekoro_core::alarms::{self, Alarms};
use peekoro_core::apps::{App, Card, Desk, Kind, Plan, Press, Row, more, opening};
use peekoro_core::breaks::Breaks;
use peekoro_core::budget::{Month, Purse};
use peekoro_core::chat::{Access, Chat, Offer, Reply, Sight, Trouble};
use peekoro_core::control::{self, Deed, Refusal};
use peekoro_core::dials::{Dial, Dials};
use peekoro_core::disk::Disk;
use peekoro_core::layout::{Page, Piece};
use peekoro_core::memory::{Change, Notes};
use peekoro_core::music::{Music, Player, Press as MusicPress, State};
use peekoro_core::news::{Hold, Reporter};
use peekoro_core::pet::{GROUND, Mood, Pet, STAGE_HEIGHT, STAGE_WIDTH, Sheet, peek_reach};
use peekoro_core::placement::{anchor_at, top_margin};
use peekoro_core::plant::Plant;
use peekoro_core::rates::{self, Rates, written_change};
use peekoro_core::research::Inquiry;
use peekoro_core::settings::{Closing, Restyle, Setting, Settings, Theme, Wear};
use peekoro_core::shells::{SHOP, Shells};
use peekoro_core::speech::Speech;
use peekoro_core::timers::{self, Button, Timers, Wish};
use peekoro_core::tips::{Scene, Tipster};
use peekoro_core::usage::{self, Part, Usage};
use peekoro_core::vitals::{Gpu, Heat, HeatWatch, Trace, Vitals, speed};
use peekoro_core::weather::{BLOCKS, Herald, Place, Sky, Weather, blocks};
use peekoro_core::words::{Language, Text, Words, two_letters};
use peekoro_weather::Found;

use crate::agents::{self, Agents, Silence};
use crate::attendance::{self, Attendance};
use crate::conversation::{self, Conversation};
use crate::exchange::Exchange;
use crate::forecasts::{Forecasts, Report};
use crate::music::Listening;
use crate::readings::{Reading, Readings};
use crate::steward::{Hush, Steward};
use crate::{sound, startup, storage};

/// Size of one sprite pixel, before rounding it to whole screen pixels.
const SPRITE_SCALE: f64 = 3.0;
static ASKING: Text = Text::new("say-asking");
/// What Claude reads instead of an answer that nothing came of. The user was told in our own words.
const NOT_DONE: &str = "(It was not done, and I told the user why.)";
/// The same when the user has to choose, and once that was done.
const ASKED: &str = "(Several apps fit, so I asked the user which one. The rest is done.)";
const CHOSEN: &str = "(The user chose one of the apps, and I opened it.)";
const OUTDATED: &str = "(I showed the user the open apps. One of them is closed by now.)";
/// Of an app on a card.
const ICON: i32 = 18;
static NOT_SAVED: Text = Text::new("say-not_saved");
/// After a stall, continue from where it was instead of leaping ahead.
const LONGEST_TICK: Duration = Duration::from_millis(100);
/// Frames to wait until the window has surely taken over the pointer. The first one may have
/// been on its way already.
const HANDOVER_FRAMES: u8 = 2;

/// Seconds for which it counts whether the user may be disturbed.
const ASK_AGAIN: u64 = 60;
/// How long Peeko is ready to stretch after a focus,
const STRETCHES_FOR: u64 = 5 * 60;
/// and how long the news waits for that at most. In the heat it does not stretch.
const STRETCHES_FIRST: u64 = 30;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
        include!("cxx-qt-lib/qmap.h");
        type QMap_QString_QVariant = cxx_qt_lib::QMap<cxx_qt_lib::QMapPair_QString_QVariant>;
        include!("cxx-qt-lib/qrectf.h");
        type QRectF = cxx_qt_lib::QRectF;
    }

    unsafe extern "C++" {
        include!("window.h");
        type QQuickWindow;

        type QApplication;

        #[namespace = "peekoro"]
        #[cxx_name = "newApplication"]
        fn new_application(id: &QString, version: &QString) -> UniquePtr<QApplication>;

        /// Returns when the application is to end.
        #[namespace = "peekoro"]
        fn run();

        #[namespace = "peekoro"]
        #[cxx_name = "setIcon"]
        fn set_icon();

        #[namespace = "peekoro"]
        #[cxx_name = "hasScreen"]
        fn has_screen() -> bool;

        #[namespace = "peekoro"]
        #[cxx_name = "isOnWayland"]
        fn is_on_wayland() -> bool;

        #[namespace = "peekoro"]
        fn tell(title: &QString, text: &QString, close: &QString);

        #[namespace = "peekoro"]
        #[cxx_name = "giveMemoryBack"]
        fn give_memory_back();

        #[namespace = "peekoro"]
        #[cxx_name = "isRunningAlready"]
        fn is_running_already(quiet: bool) -> bool;

        #[namespace = "peekoro"]
        fn listen(opened: fn());

        #[cfg(windows)]
        #[namespace = "peekoro"]
        #[cxx_name = "startsWithWindows"]
        fn starts_with_windows() -> bool;

        #[cfg(windows)]
        #[namespace = "peekoro"]
        #[cxx_name = "setStartsWithWindows"]
        fn set_starts_with_windows(command: &QString) -> bool;

        #[namespace = "peekoro"]
        #[cxx_name = "hasTray"]
        fn has_tray() -> bool;

        /// The icon of an app as an address with the whole picture in it.
        #[namespace = "peekoro"]
        #[cxx_name = "iconOf"]
        fn icon_of(name: &QString, size: i32) -> QString;

        #[namespace = "peekoro"]
        fn visit(address: &QString) -> bool;

        #[namespace = "peekoro"]
        #[cxx_name = "hourNow"]
        fn hour_now() -> i32;

        #[namespace = "peekoro"]
        #[cxx_name = "clockOffset"]
        fn clock_offset(moment: i64) -> i32;

        #[cfg(windows)]
        #[namespace = "peekoro"]
        #[cxx_name = "playSound"]
        fn play_sound(file: &[u8]);

        #[namespace = "peekoro"]
        #[cxx_name = "systemLanguages"]
        fn system_languages() -> QStringList;

        #[namespace = "peekoro"]
        #[cxx_name = "devicePixelRatio"]
        fn device_pixel_ratio(window: &QQuickWindow) -> f64;

        #[namespace = "peekoro"]
        #[cxx_name = "setInputShape"]
        fn set_input_shape(
            window: Pin<&mut QQuickWindow>,
            rects: &[i32],
            stage_width: f64,
            top: f64,
            pixel: f64,
            boxes: &[QRectF],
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
        /// Outside, or on the way there.
        #[qproperty(bool, called, READ, NOTIFY)]
        /// Whether it starts together with the computer.
        #[qproperty(bool, starts_itself, READ, NOTIFY)]
        #[qproperty(bool, ticking, READ, NOTIFY)]
        /// Whether it moves faster than it does while standing still.
        #[qproperty(bool, lively, READ, NOTIFY)]
        /// Peeko sleeps and nobody points at it or the panel.
        #[qproperty(bool, at_rest, READ, NOTIFY)]
        #[qproperty(f64, pixel, READ, NOTIFY)]
        #[qproperty(i32, stage_width, READ, CONSTANT)]
        #[qproperty(i32, stage_height, READ, CONSTANT)]
        /// Where in the stage the panel begins.
        #[qproperty(i32, ground, READ, CONSTANT)]
        #[qproperty(QString, sheet, READ, NOTIFY)]
        #[qproperty(QString, mood, READ, NOTIFY)]
        #[qproperty(i32, frame, READ, NOTIFY)]
        #[qproperty(i32, sprite_x, READ, NOTIFY)]
        #[qproperty(i32, sprite_y, READ, NOTIFY)]
        #[qproperty(i32, sprite_width, READ, NOTIFY)]
        #[qproperty(i32, sprite_height, READ, NOTIFY)]
        #[qproperty(bool, mirrored, READ, NOTIFY)]
        /// The fixed texts by their names.
        #[qproperty(QMap_QString_QVariant, words, READ, NOTIFY)]
        #[qproperty(bool, talking, READ, NOTIFY)]
        /// The user has Peeko by the head and drags it along the edge.
        #[qproperty(bool, held, READ, NOTIFY)]
        #[qproperty(QString, line, READ, NOTIFY)]
        #[qproperty(i32, cpu, READ, NOTIFY)]
        #[qproperty(i32, cpu_temp, READ, NOTIFY)]
        #[qproperty(bool, cpu_hot, READ, NOTIFY)]
        #[qproperty(i32, gpu, READ, NOTIFY)]
        #[qproperty(i32, gpu_temp, READ, NOTIFY)]
        #[qproperty(bool, gpu_hot, READ, NOTIFY)]
        #[qproperty(bool, gpu_asleep, READ, NOTIFY)]
        #[qproperty(QString, gpu_label, READ, NOTIFY)]
        /// The one in the processor, if there is a graphics card too.
        #[qproperty(i32, integrated, READ, NOTIFY)]
        #[qproperty(i32, integrated_temp, READ, NOTIFY)]
        #[qproperty(i32, ram, READ, NOTIFY)]
        #[qproperty(i32, disk, READ, NOTIFY)]
        /// What is free on it.
        #[qproperty(QString, disk_room, READ, NOTIFY)]
        #[qproperty(bool, disk_short, READ, NOTIFY)]
        #[qproperty(i32, battery, READ, NOTIFY)]
        /// Down and up: the graph of the last seconds, the speed and its unit, with tabs in
        /// between. Empty when unknown.
        #[qproperty(QStringList, network, READ, NOTIFY)]
        /// The speed of each fan.
        #[qproperty(QStringList, fans, READ, NOTIFY)]
        /// What the pages of the panel have, in the user's order. See `Layout::names`.
        #[qproperty(QStringList, pieces, READ, NOTIFY)]
        /// The names of all pages in the user's order, also of those that are off.
        #[qproperty(QStringList, tabs, READ, NOTIFY)]
        /// The page the panel opens with, or nothing for the last one.
        #[qproperty(QString, opens_with, READ, NOTIFY)]
        /// The panel shows the settings instead of the readings.
        #[qproperty(bool, settings_open, READ, NOTIFY)]
        /// What the settings are called in the file. All lists about them are in this order.
        #[qproperty(QStringList, setting_keys, READ, CONSTANT)]
        #[qproperty(QStringList, setting_names, READ, NOTIFY)]
        /// Which of its choices each one is.
        #[qproperty(QStringList, setting_chosen, READ, NOTIFY)]
        #[qproperty(QStringList, setting_values, READ, NOTIFY)]
        /// Empty when there is no weather to show.
        #[qproperty(QString, sky, READ, NOTIFY)]
        #[qproperty(QString, outside, READ, NOTIFY)]
        #[qproperty(i32, outside_temp, READ, NOTIFY)]
        /// What one row or column of the page needs, with tabs in between.
        #[qproperty(QStringList, weather_hours, READ, NOTIFY)]
        #[qproperty(QStringList, weather_facts, READ, NOTIFY)]
        #[qproperty(QStringList, weather_days, READ, NOTIFY)]
        #[qproperty(i32, weather_blocks, READ, CONSTANT)]
        /// Empty until the user has chosen a place.
        #[qproperty(QString, place_name, READ, NOTIFY)]
        /// Places to choose from.
        #[qproperty(QStringList, places, READ, NOTIFY)]
        /// What there is to say about the search, if anything.
        #[qproperty(QString, search_note, READ, NOTIFY)]
        /// Whether there is a page about AI agents.
        #[qproperty(bool, agents_shown, READ, NOTIFY)]
        /// Whether Claude Code is among them.
        #[qproperty(bool, claude_shown, READ, NOTIFY)]
        /// The busy ones: the folder of each, and whether it is waiting for the user.
        #[qproperty(QStringList, agent_folders, READ, NOTIFY)]
        #[qproperty(QStringList, agent_states, READ, NOTIFY)]
        /// What there is to say about the others.
        #[qproperty(QString, agents_note, READ, NOTIFY)]
        #[qproperty(QStringList, limit_names, READ, NOTIFY)]
        /// Percent of each.
        #[qproperty(QStringList, limit_values, READ, NOTIFY)]
        /// Seconds since 1970, or empty.
        #[qproperty(QStringList, limit_resets, READ, NOTIFY)]
        #[qproperty(bool, gemini_shown, READ, NOTIFY)]
        /// Why there are no limits for Gemini.
        #[qproperty(QString, gemini_note, READ, NOTIFY)]
        /// The same about Gemini.
        #[qproperty(QStringList, gemini_names, READ, NOTIFY)]
        #[qproperty(QStringList, gemini_values, READ, NOTIFY)]
        #[qproperty(QStringList, gemini_resets, READ, NOTIFY)]
        /// Whether there is a page about exchange rates.
        #[qproperty(bool, rates_shown, READ, NOTIFY)]
        #[qproperty(QStringList, rate_names, READ, NOTIFY)]
        #[qproperty(QStringList, rate_prices, READ, NOTIFY)]
        /// Percent since the day before, or empty.
        #[qproperty(QStringList, rate_changes, READ, NOTIFY)]
        /// One digit from 0 to 4 for each of the last days.
        #[qproperty(QStringList, rate_graphs, READ, NOTIFY)]
        #[qproperty(QString, rates_note, READ, NOTIFY)]
        #[qproperty(bool, chat_shown, READ, NOTIFY)]
        /// What the user has asked last, until it is forgotten.
        #[qproperty(QString, chat_question, READ, NOTIFY)]
        /// What there is to click on: hints, retry, add_key, new_key, budget or nothing.
        #[qproperty(QString, chat_offer, READ, NOTIFY)]
        #[qproperty(bool, thinking, READ, NOTIFY)]
        /// What the last answer has done to the notes: noted, forgotten or nothing.
        #[qproperty(QString, chat_change, READ, NOTIFY)]
        /// What Peeko remembers about the user.
        #[qproperty(QStringList, notes, READ, NOTIFY)]
        /// Whether this system lets it open apps.
        #[qproperty(bool, apps_known, READ, CONSTANT)]
        /// Whether the computer can be controlled on this system.
        #[qproperty(bool, controls_known, READ, CONSTANT)]
        /// Whether it takes notes and sends them along.
        #[qproperty(bool, notes_used, READ, NOTIFY)]
        /// Says what the chat has cost this month.
        #[qproperty(QString, spent, READ, NOTIFY)]
        /// Whether the answer to what rings can be a break.
        #[qproperty(bool, calling_break, READ, NOTIFY)]
        /// What the button to focus can do: begin, end, or nothing because it is full.
        #[qproperty(QString, focus_button, READ, NOTIFY)]
        /// Whether there is no room for another card.
        #[qproperty(bool, timers_full, READ, NOTIFY)]
        /// What the tools are set to: a focus, a countdown, the hour and the minute of the alarm.
        /// The one after them says on which days: `daily`, `weekdays`, `weekend`, or for one that rings
        /// once `today` or `tomorrow`. Other days are numbers such as `1 4`, with 0 for Sunday. The
        /// last one has the number of each day that is picked, with 0 for Monday.
        #[qproperty(QStringList, dials, READ, NOTIFY)]
        /// The alarms that come again, as `Alarms::rows` tells them.
        #[qproperty(QStringList, alarms, READ, NOTIFY)]
        /// Whether there is no room for another one of them.
        #[qproperty(bool, alarms_full, READ, NOTIFY)]
        /// Whether there is any countdown, alarm or stopwatch, or an alarm that comes again.
        #[qproperty(bool, timing, READ, NOTIFY)]
        /// Their cards. Each line has, with tabs in between: number, kind, state, title, clock, tenths
        /// of a second, tenths of a countdown that are left, and a note.
        #[qproperty(QStringList, timer_cards, READ, NOTIFY)]
        /// The card with apps that belongs to the answer, or the one with who uses the most. First
        /// its number, its kind and how many are missing on it, then a line for each row: name,
        /// picture, whether a click does something, how much it uses, and that in percent of the
        /// first one.
        #[qproperty(QStringList, app_card, READ, NOTIFY)]
        /// Whether this system tells who uses the most.
        #[qproperty(bool, measures, READ, CONSTANT)]
        #[qproperty(bool, music_known, READ, CONSTANT)]
        /// Whether the system says if the user is there.
        #[qproperty(bool, breaks_known, READ, CONSTANT)]
        /// What plays: playing or paused, the two lines of the card, whether it can be paused, and
        /// whether it can go on to the next. Empty if nothing plays.
        #[qproperty(QStringList, music_card, READ, NOTIFY)]
        /// What that card is about: cpu, ram or nothing.
        #[qproperty(QString, watched, READ, NOTIFY)]
        /// Whether there is room for them at the edge, below the paws.
        #[qproperty(bool, tag_shown, READ, NOTIFY)]
        /// The number of the one that Peeko looks around the edge for. Otherwise empty.
        #[qproperty(QString, calling, READ, NOTIFY)]
        /// What is known about the key: asking, stored or missing.
        #[qproperty(QString, key_state, READ, NOTIFY)]
        /// What Peeko has to say about the open section of the window, if anything.
        #[qproperty(QString, notice, READ, NOTIFY)]
        /// system, light or dark
        #[qproperty(QString, theme, READ, NOTIFY)]
        /// The theme it has now, by its name in `Colours.qml`.
        #[qproperty(QString, colour, READ, NOTIFY)]
        /// What it wears around the neck, on the head and on the face, by the names of the folders.
        #[qproperty(QStringList, worn, READ, NOTIFY)]
        /// How many shells Peeko has. Below zero if that cannot be read.
        #[qproperty(i32, shells, READ, NOTIFY)]
        /// What is in the showcase. For each: its folder, its name, its price, and its place in
        /// `worn`.
        #[qproperty(QStringList, wares, READ, NOTIFY)]
        /// The folders of those that nobody has bought yet.
        #[qproperty(QStringList, unsold, READ, NOTIFY)]
        /// Height on the screen edge, 0 = top, 1 = bottom.
        #[qproperty(f64, anchor, READ, NOTIFY)]
        #[qproperty(bool, closes_outside, READ, NOTIFY)]
        /// Looks around the edge and says `whisper`.
        #[qproperty(bool, whispering, READ, NOTIFY)]
        #[qproperty(QString, whisper, READ, NOTIFY)]
        /// Where in the window its tip leads. Empty while it says something else.
        #[qproperty(QString, tip_section, READ, NOTIFY)]
        /// How far it reaches into the screen then, in sprite pixels.
        #[qproperty(i32, peek_reach, READ, CONSTANT)]
        /// Where the bubble is in the window, so that it takes the pointer too.
        #[qproperty(QRectF, bubble)]
        /// The same for the panel it stands on.
        #[qproperty(QRectF, panel)]
        /// And for what the user says, which is empty without a chat.
        #[qproperty(QRectF, asking)]
        /// For the cards of all timers together, and for the one with apps.
        #[qproperty(QRectF, cards)]
        #[qproperty(QRectF, app_place)]
        /// For the time at the edge.
        #[qproperty(QRectF, tag_place)]
        /// Where the pet's stage begins in the window.
        #[qproperty(f64, stage_top)]
        type PetView = super::PetViewRust;

        #[qinvokable]
        unsafe fn touch_edge(self: Pin<&mut Self>, window: *mut QQuickWindow);

        #[qinvokable]
        fn set_hovered(self: Pin<&mut Self>, hovered: bool);

        /// The pointer moves over Peeko or what is around it.
        #[qinvokable]
        fn point(self: Pin<&mut Self>);

        #[qinvokable]
        fn click(self: Pin<&mut Self>);

        /// Takes hold of Peeko. Returns whether it could be caught.
        #[qinvokable]
        fn grab(self: Pin<&mut Self>) -> bool;

        /// Tells it how far the hand has moved, in sprite pixels.
        #[qinvokable]
        fn carry(self: Pin<&mut Self>, pixels: f64);

        /// Lets go of it. It lives here from now on.
        #[qinvokable]
        fn let_go(self: Pin<&mut Self>, anchor: f64);

        #[qinvokable]
        fn close(self: Pin<&mut Self>);

        /// Comes out without anybody at the edge.
        #[qinvokable]
        fn invite(self: Pin<&mut Self>);

        /// The user has started Peekoro once more.
        #[qsignal]
        fn window_wanted(self: Pin<&mut Self>);

        #[qinvokable]
        fn start_itself(self: Pin<&mut Self>, on: bool);

        /// The window with the settings is gone, and what it took is of no more use.
        #[qinvokable]
        fn tidy(&self);

        #[qinvokable]
        fn toggle_settings(self: Pin<&mut Self>);

        /// One step to the next or the previous value of a setting, counted as in `settingNames`.
        #[qinvokable]
        fn step_setting(self: Pin<&mut Self>, index: i32, up: bool);

        /// Everything a setting can be, in the user's language.
        #[qinvokable]
        fn choices(&self, index: i32) -> QStringList;

        /// One of the `wares`, by its folder. Peeko wears it right away.
        #[qinvokable]
        fn buy(self: Pin<&mut Self>, name: &QString);

        #[qinvokable]
        fn choose_setting(self: Pin<&mut Self>, index: i32, choice: i32);

        /// Something on a page of the panel, by its name in `pieces`.
        #[qinvokable]
        fn show_piece(self: Pin<&mut Self>, name: &QString, shown: bool);

        #[qinvokable]
        fn shift_piece(self: Pin<&mut Self>, name: &QString, up: bool);

        /// A page of the panel, by its name in `tabs`.
        #[qinvokable]
        fn shift_tab(self: Pin<&mut Self>, name: &QString, up: bool);

        #[qinvokable]
        fn reset_settings(self: Pin<&mut Self>);

        /// The user has chosen another language. It is not spoken before `speak`, so that the words
        /// can leave first.
        #[qsignal]
        fn language_chosen(self: Pin<&mut Self>);

        #[qinvokable]
        fn speak(self: Pin<&mut Self>);

        /// Fills `places`.
        #[qinvokable]
        fn search_place(self: Pin<&mut Self>, name: &QString);

        #[qinvokable]
        fn choose_place(self: Pin<&mut Self>, index: i32);

        #[qinvokable]
        fn forget_place(self: Pin<&mut Self>);

        /// The page about AI agents has been opened.
        #[qinvokable]
        fn look_at_agents(&self);

        /// Whether the user has the chat open.
        #[qinvokable]
        fn look_at_chat(self: Pin<&mut Self>, open: bool);

        /// The section of the window that is open, or nothing.
        #[qinvokable]
        fn look_at_section(self: Pin<&mut Self>, section: &QString);

        /// Whether the question was taken.
        #[qinvokable]
        fn ask(self: Pin<&mut Self>, text: &QString) -> bool;

        /// Tries again what has just failed.
        #[qinvokable]
        fn ask_again(self: Pin<&mut Self>);

        #[qinvokable]
        fn save_key(self: Pin<&mut Self>, text: &QString);

        #[qinvokable]
        fn forget_key(self: Pin<&mut Self>);

        #[qinvokable]
        fn forget_note(self: Pin<&mut Self>, note: &QString);

        #[qinvokable]
        fn forget_notes(self: Pin<&mut Self>);

        /// A button on a card, by the name it has in `Button`.
        #[qinvokable]
        fn press_timer(self: Pin<&mut Self>, id: &QString, button: &QString);

        /// Goes in and leaves the user alone for so many minutes.
        #[qinvokable]
        fn begin_focus(self: Pin<&mut Self>, minutes: i32);

        /// One step up or down, by the name it has in `Dial`. `held` while the button stays down.
        /// Not called `far`: `windows.h` defines that word away.
        #[qinvokable]
        fn turn_dial(self: Pin<&mut Self>, dial: &QString, up: bool, held: bool);

        /// Takes what was typed for one of them.
        #[qinvokable]
        fn enter_dial(self: Pin<&mut Self>, dial: &QString, text: &QString);

        /// Picks a day for the alarm, 0 for Monday, or takes it away again.
        #[qinvokable]
        fn toggle_day(self: Pin<&mut Self>, day: i32);

        /// What there is to press on an alarm that comes again: switch, remove or undo.
        #[qinvokable]
        fn press_alarm(self: Pin<&mut Self>, id: &QString, press: &QString);

        /// Starts what the tools are set to: focus, countdown, alarm or stopwatch.
        #[qinvokable]
        fn start_tool(self: Pin<&mut Self>, tool: &QString);

        #[qinvokable]
        fn end_focus(self: Pin<&mut Self>);

        /// Shows who uses the most of this, cpu or ram. The same once more takes it away.
        #[qinvokable]
        fn watch(self: Pin<&mut Self>, part: &QString);

        /// What the user does on the card of what plays, by its name in `music::Press`.
        #[qinvokable]
        fn press_music(self: Pin<&mut Self>, name: &QString, value: f64);

        /// Clicks on a row of the card with apps. -1 takes it away.
        #[qinvokable]
        fn press_app(self: Pin<&mut Self>, row: i32);

        /// Looks at the clock. Returns after how many milliseconds to do so again.
        #[qinvokable]
        unsafe fn keep_time(self: Pin<&mut Self>, window: *mut QQuickWindow) -> i32;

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
        fn top_margin(
            &self,
            screen_height: i32,
            window_height: i32,
            below: i32,
            anchor: f64,
        ) -> i32;

        /// The other way round, kept within reach.
        #[qinvokable]
        fn anchor_at(&self, screen_height: i32, window_height: i32, below: i32, top: f64) -> f64;
    }

    impl cxx_qt::Threading for PetView {}
}

/// The sections of the window in which Peeko says something else than usual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Usual,
    Chat,
    Memory,
}

pub struct PetViewRust {
    trigger_shown: bool,
    pet_shown: bool,
    called: bool,
    starts_itself: bool,
    ticking: bool,
    lively: bool,
    at_rest: bool,
    pixel: f64,
    stage_width: i32,
    stage_height: i32,
    ground: i32,
    sheet: QString,
    mood: QString,
    frame: i32,
    sprite_x: i32,
    sprite_y: i32,
    sprite_width: i32,
    sprite_height: i32,
    mirrored: bool,

    /// Peeko is on its way out or there, and everything is being read.
    preparing: bool,
    words: QMap<QMapPair_QString_QVariant>,
    talking: bool,
    held: bool,
    line: QString,
    /// Readings are -1 when unknown.
    cpu: i32,
    cpu_temp: i32,
    cpu_hot: bool,
    gpu: i32,
    gpu_temp: i32,
    gpu_hot: bool,
    gpu_asleep: bool,
    gpu_label: QString,
    integrated: i32,
    integrated_temp: i32,
    ram: i32,
    disk: i32,
    disk_room: QString,
    disk_short: bool,
    battery: i32,
    network: QStringList,
    fans: QStringList,
    pieces: QStringList,
    tabs: QStringList,
    opens_with: QString,
    settings_open: bool,
    setting_keys: QStringList,
    setting_names: QStringList,
    setting_chosen: QStringList,
    setting_values: QStringList,
    sky: QString,
    outside: QString,
    outside_temp: i32,
    weather_hours: QStringList,
    weather_facts: QStringList,
    weather_days: QStringList,
    weather_blocks: i32,
    place_name: QString,
    places: QStringList,
    search_note: QString,
    agents_shown: bool,
    claude_shown: bool,
    agent_folders: QStringList,
    agent_states: QStringList,
    agents_note: QString,
    limit_names: QStringList,
    limit_values: QStringList,
    limit_resets: QStringList,
    gemini_shown: bool,
    gemini_note: QString,
    gemini_names: QStringList,
    gemini_values: QStringList,
    gemini_resets: QStringList,
    rates_shown: bool,
    rate_names: QStringList,
    rate_prices: QStringList,
    rate_changes: QStringList,
    rate_graphs: QStringList,
    rates_note: QString,
    chat_shown: bool,
    chat_question: QString,
    chat_offer: QString,
    thinking: bool,
    chat_change: QString,
    notes: QStringList,
    apps_known: bool,
    controls_known: bool,
    notes_used: bool,
    spent: QString,
    timing: bool,
    calling_break: bool,
    focus_button: QString,
    timers_full: bool,
    alarms: QStringList,
    alarms_full: bool,
    dials: QStringList,
    timer_cards: QStringList,
    app_card: QStringList,
    measures: bool,
    music_known: bool,
    breaks_known: bool,
    music_card: QStringList,
    watched: QString,
    tag_shown: bool,
    calling: QString,
    key_state: QString,
    notice: QString,
    theme: QString,
    colour: QString,
    worn: QStringList,
    shells: i32,
    wares: QStringList,
    unsold: QStringList,
    anchor: f64,
    closes_outside: bool,
    bubble: QRectF,
    panel: QRectF,
    asking: QRectF,
    cards: QRectF,
    app_place: QRectF,
    tag_place: QRectF,
    stage_top: f64,

    /// `app_card` as it was when it came. Finding the pictures takes too long to do it every time.
    hung: QStringList,
    /// The user wants to see who uses the most of it.
    watching: Option<Part>,
    /// Who does. Nothing until it was measured.
    usage: Option<Usage>,
    /// The first one on the card, as Peeko says it.
    leader: Option<String>,
    /// The card about it, for QML.
    using: QStringList,
    /// Pictures of apps by the names of their icons.
    pictures: HashMap<String, QString>,
    language: Words,
    spoken: Language,
    settings: Settings,
    place: Option<Place>,
    weather: Option<Weather>,
    herald: Herald,
    forecasts: Option<Forecasts>,
    /// What there is to say about the search.
    searched: Option<Text>,
    /// What was searched for last. Answers to anything else come too late.
    wanted: String,
    found: Vec<Found>,
    agents: Option<Agents>,
    /// Nothing until they have been asked for.
    sessions: Option<Vec<Session>>,
    limits: Vec<Limit>,
    claude_missing: bool,
    gemini: Option<Agents>,
    gemini_limits: Vec<Limit>,
    /// Why there are none, as far as that is known.
    gemini_silence: Option<Silence>,
    listening: Option<Listening>,
    steward: Option<Steward>,
    hush: Hush,
    /// Whether it is wanted now.
    hushed: bool,
    /// Only while it reminds the user of breaks.
    attendance: Option<Attendance>,
    here: bool,
    breaks: Breaks,
    /// When it was asked last whether the user may be disturbed, and the answer.
    disturbs: Option<(u64, Option<bool>)>,
    /// When the user wanted a break after a focus.
    rested: Option<u64>,
    music: Music,
    exchange: Option<Exchange>,
    rates: Rates,
    /// The last question about them had no answer.
    rates_missing: bool,
    whispering: bool,
    whisper: QString,
    tip_section: QString,
    peek_reach: i32,
    reporter: Reporter,
    /// The user has the chat open.
    chatting: bool,
    section: Section,
    chat: Chat,
    memory: Notes,
    timers: Timers,
    turned: Dials,
    repeats: Alarms,
    purse: Purse,
    conversation: Option<Conversation>,
    /// The last change could not be written down.
    not_saved: bool,

    pet: Pet,
    speech: Speech,
    tips: Tipster,
    /// As it is in the file.
    plant: Plant,
    /// Also as in the file. Nothing if that could not be read, and then it is not written either.
    purchases: Option<Shells>,
    has_battery: bool,
    heat: HeatWatch,
    hot: Heat,
    vitals: Vitals,
    /// Since the panel was opened.
    trace: Trace,
    readings: Option<Readings>,
    last_tick: Option<Instant>,
    /// While above zero, the trigger still holds the pointer for the window.
    handover: u8,
    /// What the window's input shape was last built from.
    shape: (Vec<i32>, f64, f64, [QRectF; 6]),
}

impl PetViewRust {
    fn think_of_tip(&mut self) {
        let settings = self.settings;
        let scene = Scene {
            settings: &settings,
            has_place: self.place.is_some(),
            starts_itself: self.starts_itself,
            has_tray: ffi::has_tray(),
            has_battery: self.has_battery,
            has_plasma: std::env::var("KDE_SESSION_VERSION").is_ok_and(|v| v == "6"),
            has_ctrl: !cfg!(target_os = "macos"),
            hour: ffi::hour_now(),
        };
        self.tips.think(&scene, random());
    }

    /// Reminds the user of a break when it is time. Returns whether it has to be found out first if
    /// they may be disturbed. `usual` is whether the bubble has no other use.
    fn think_of_break(&mut self, usual: bool, held: bool, now: u64) -> bool {
        let rested = |at: u64| now.abs_diff(at) < STRETCHES_FOR;
        let rested = self.rested.is_some_and(rested);
        let Some(every) = self.settings.break_every().filter(|_| self.breaks_known) else {
            self.speech.set_pause(None);
            self.pet.stretch_along(rested);
            return false;
        };
        self.breaks.watch(self.here, now);
        let out = self.pet.is_out();
        let room = out && usual && self.speech.has_room();
        let mut asks = false;
        if held {
            // Until the focus is over
        } else if room && self.breaks.is_back() {
            self.pet.rouse();
            self.breaks.welcome();
        } else if self.breaks.is_due(every) && (room || !out && self.speech.is_told()) {
            let fresh = |&(at, _): &(u64, _)| now.abs_diff(at) < ASK_AGAIN;
            match self.disturbs.filter(fresh) {
                Some((_, Some(true))) if room || self.pet.whisper() => {
                    self.pet.rouse();
                    self.breaks.tell();
                }
                Some(_) => {}
                None => {
                    self.disturbs = Some((now, None));
                    asks = true;
                }
            }
        }
        if self.pet.is_stretching() {
            self.breaks.hush();
        }
        let line = self.breaks.line().filter(|_| usual).cloned();
        self.speech.set_pause(line);
        self.pet.stretch_along(rested || self.breaks.invites());
        asks
    }

    /// What is not told now, because the user focuses or stretches first.
    fn hold(&self, now: u64) -> Hold {
        let rested = |at: u64| now.abs_diff(at) < STRETCHES_FIRST;
        let stretches = self.rested.is_some_and(rested) && self.pet.has_to_stretch();
        if stretches || self.timers.is_focus_over() {
            Hold::All
        } else if !self.timers.is_focused() {
            Hold::Nothing
        } else if self.settings.focus_waiting {
            Hold::News
        } else {
            Hold::All
        }
    }

    /// Peeko comes out and stretches with the user.
    fn take_break(&mut self) {
        self.rested = Some(now());
        // The reminders begin anew, and what the desktop said was about our own quiet
        self.breaks.forget();
        self.disturbs = None;
        self.pet.stop_ringing();
        self.pet.invite();
        self.pet.stretch_along(false);
        self.pet.stretch_along(true);
    }

    fn remember_tips(&self) {
        if let Err(error) = storage::save_tips(&self.tips) {
            eprintln!("peekoro: tips not remembered: {error}");
        }
    }

    fn remember_plant(&mut self) {
        let plant = self.pet.plant();
        if self.plant == plant {
            return;
        }
        // Tried once: it is no trouble if the plant grows the same bit again
        self.plant = plant;
        if let Err(error) = storage::save_plant(&plant) {
            eprintln!("peekoro: plant not remembered: {error}");
        }
    }

    fn remember_shells(&mut self) {
        let shells = self.pet.shells();
        if self.purchases.as_ref() == shells {
            return;
        }
        // Peeko still has them after an error, and the next ones write them down too
        self.purchases = shells.cloned();
        if let Some(shells) = &self.purchases
            && let Err(error) = storage::save_shells(shells)
        {
            eprintln!("peekoro: shells not remembered: {error}");
        }
    }

    fn save_notes(&mut self) {
        if let Err(error) = storage::save_notes(&self.memory) {
            eprintln!("peekoro: notes not saved: {error}");
            self.chat.take_back_change();
        }
    }

    /// Puts who uses the most on the card and into Peeko's mouth.
    fn show_usage(&mut self) {
        let Some(part) = self.watching else {
            self.using = QStringList::default();
            self.leader = None;
            self.speech.set_most(None);
            return;
        };
        let usage = self.usage.as_ref().filter(|usage| usage.covers(part));
        // The card answers the click at once, Peeko only when it knows
        let (card, note) = match usage {
            Some(usage) => (usage.card(part, &self.language), usage.note(part)),
            None => (
                Card::new(Kind::Used(part), Vec::new()),
                Some(Text::new("use-looking")),
            ),
        };
        if let Some(usage) = usage {
            let leader = usage.leader(part, self.leader.as_deref());
            let nobody = || part.is_graphics().then(|| Text::new("say-most-nobody"));
            let line = leader.map(|leader| usage::most(part, leader, &self.language));
            self.speech.set_most(line.or_else(nobody));
            self.leader = leader.map(|leader| leader.name.clone());
        }
        let note = note.map(|text| self.language.say(&text));
        let state = if usage.is_some() { "" } else { "looking" };
        let below = format!("{}\t{state}", note.unwrap_or_default());
        let pictures = &mut self.pictures;
        self.using = lines("app-usage", &card, &below, |icon| {
            let known = pictures.entry(icon.to_owned());
            known.or_insert_with(|| picture(icon)).clone()
        });
    }

    fn watch_part(&mut self, part: Option<Part>) {
        if self.watching != part {
            self.watching = part;
            self.leader = None;
        }
        if part.is_some() {
            // There is only one place for a card
            self.chat.drop_card();
            self.pet.rouse();
        }
        self.show_usage();
        self.measure();
    }

    /// Looks at who uses the most only while somebody wants to know or it is hot.
    fn measure(&mut self) {
        let wanted = self.watching.is_some() || self.speech.wants_reason();
        let wanted = wanted && self.measures;
        if !wanted {
            self.usage = None;
        }
        if let Some(readings) = &self.readings {
            let card = self.watching.filter(|part| part.is_graphics());
            readings.set_measured(wanted.then_some((self.spoken, card)));
        }
    }

    /// What has to be looked up on the web before there is an answer. If that is not possible, the
    /// answer says so.
    fn look_further(
        &mut self,
        number: u64,
        answer: &mut Result<Reply, Trouble>,
        month: Month,
    ) -> Option<Inquiry> {
        let reply = answer.as_mut().ok().filter(|_| self.chat.awaits(number))?;
        let question = reply.search.take()?;
        let alone = reply.wishes.is_empty()
            && reply.conversions.is_empty()
            && reply.apps.is_empty()
            && reply.usage.is_none()
            && reply.orders.is_empty()
            && reply.deeds.is_empty()
            && reply.changes.is_empty();
        if !self.settings.searches_web || !alone {
            let line = if alone {
                "say-web-off"
            } else {
                "say-web-alone"
            };
            *reply = Reply {
                instead: Some(NOT_DONE.to_owned()),
                ..Reply::from(self.language.say(&Text::new(line)))
            };
            return None;
        }
        // The question before may have used up the rest
        if self.purse.is_empty(self.settings.budget, month) {
            *answer = Err(Trouble::Spent);
            return None;
        }
        let clock = timers::written_moment(now_millis(), &offset);
        let Some(inquiry) = Inquiry::new(&question, &clock) else {
            *answer = Err(Trouble::Lost);
            return None;
        };
        let reply = reply.clone();
        self.chat.search(number, reply);
        Some(inquiry)
    }

    fn answer_and_act(&mut self, length: Option<usize>) {
        self.pet.answer(length);
        if let Some(act) = self.chat.act() {
            self.pet.perform(act);
        }
    }

    /// What the changes make of the settings, if Peeko has everything it is to put on.
    fn restyled(&self, changes: &[Restyle]) -> Result<Option<Settings>, Text> {
        if changes.is_empty() {
            return Ok(None);
        }
        let missing = |thing: Wear| {
            let name = self.language.say(&thing.label());
            Text::new("say-wear-missing").name("name", name)
        };
        let settings = self.settings.with(changes, |thing| self.has(thing));
        settings.map(Some).map_err(missing)
    }

    fn save_alarms(&self) {
        if let Err(error) = storage::save_alarms(&self.repeats) {
            eprintln!("peekoro: the alarms are not saved: {error}");
        }
    }

    /// Without the file nobody knows what was bought.
    fn has(&self, thing: Wear) -> bool {
        let shells = self.pet.shells();
        shells.map_or_else(|| Shells::default().has(thing), |shells| shells.has(thing))
    }

    /// Does what the answer is about, as far as it can be done here.
    fn take(
        &mut self,
        number: u64,
        mut answer: Result<Reply, Trouble>,
        desk: Option<Desk>,
    ) -> Errands {
        let mut left = Errands::default();
        if self.chat.awaits(number)
            && let Ok(reply) = &mut answer
        {
            let known = Rates::default();
            let known = self.settings.rates_in.map_or(&known, |_| &self.rates);
            let filled = known.fill(&reply.text, &reply.conversions, &self.language);
            let errand = &reply.apps;
            // All of it is done or nothing
            let done = filled.and_then(|filled| {
                if errand.is_empty() {
                    return Ok(Plan {
                        said: filled,
                        ..Plan::default()
                    });
                }
                let desk = desk.filter(|_| self.settings.opens_apps);
                let desk = desk.ok_or(Text::new("say-app-off"))?;
                errand.plan(&filled, &desk, &self.language)
            });
            let part = reply.usage.filter(|_| self.measures);
            let unseen = part.and_then(|part| part.unseen(&self.vitals));
            let done = done.and_then(|done| {
                if let Some(unseen) = unseen {
                    return Err(unseen);
                }
                if !reply.orders.is_empty() {
                    if self.listening.is_none() {
                        return Err(Text::new("say-music-off"));
                    }
                    left.presses = Some(self.music.obey(&reply.orders, now())?);
                }
                if !reply.deeds.is_empty() {
                    if self.steward.is_none() {
                        return Err(Text::new("say-computer-off"));
                    }
                    left.deeds = Some((number, control::plan(&reply.deeds)?));
                }
                left.settings = self.restyled(&reply.changes)?;
                let (timers, repeats) = (&mut self.timers, &mut self.repeats);
                let kept = alarms::fulfil(timers, repeats, &reply.wishes, now_millis(), &offset);
                kept.map(|()| done).map_err(|problem| problem.text())
            });
            match done {
                Ok(plan) => {
                    // Claude gets back what it has said itself, without the names
                    let said = std::mem::replace(&mut reply.text, plan.said);
                    let said = match &plan.card {
                        Some(card) if card.kind == Kind::Which => ASKED.to_owned(),
                        _ => said,
                    };
                    reply.instead = (!errand.is_empty()).then_some(said);
                    left.hung = plan.card.as_ref().map(|card| rows(card, &self.language));
                    let part = part.filter(|_| plan.card.is_none());
                    let hides = plan.card.is_some();
                    reply.card = plan.card;
                    if part.is_some() || hides {
                        self.watch_part(part);
                    }
                    left.opening = Some((number, plan.open)).filter(|(_, apps)| !apps.is_empty());
                    if !reply.wishes.is_empty() {
                        if let Err(error) = storage::save_timers(&self.timers) {
                            eprintln!("peekoro: timers not saved: {error}");
                        }
                        self.save_alarms();
                    }
                }
                // It has said that it was done
                Err(line) => {
                    reply.text = self.language.say(&line);
                    reply.act = None;
                    left = Errands::default();
                    let promised = !errand.is_empty()
                        || part.is_some()
                        || !reply.orders.is_empty()
                        || !reply.deeds.is_empty()
                        || !reply.changes.is_empty();
                    reply.instead = promised.then(|| NOT_DONE.to_owned());
                }
            }
        }
        let length = answer.as_ref().ok().map(|reply| reply.text.chars().count());
        let notes = self.settings.remembers.then_some(&mut self.memory);
        if self.chat.answer(number, answer, now(), notes) {
            self.save_notes();
        }
        if !self.chat.is_thinking() {
            self.answer_and_act(length);
        }
        left
    }
}

/// What an answer still leaves to do, which takes more than the view itself.
#[derive(Default)]
struct Errands {
    /// The apps to open, with the number of the question.
    opening: Option<(u64, Vec<App>)>,
    /// The card to show.
    hung: Option<QStringList>,
    presses: Option<(Player, Vec<MusicPress>)>,
    /// For the computer, with the number of the question.
    deeds: Option<(u64, Vec<Deed>)>,
    settings: Option<Settings>,
}

fn system_languages() -> Vec<String> {
    let languages = ffi::system_languages();
    languages.iter().map(ToString::to_string).collect()
}

pub fn system_language() -> Language {
    Language::preferred(system_languages())
}

fn pages(language: &Words) -> QMap<QMapPair_QString_QVariant> {
    let mut map = QMap::default();
    for (name, text) in language.pages() {
        map.insert(QString::from(name), QVariant::from(&QString::from(&text)));
    }
    map
}

fn names(language: &Words) -> QStringList {
    list(Setting::ALL.iter().map(|s| language.say(&s.label())))
}

fn shown(language: &Words, settings: &Settings) -> QStringList {
    list(
        Setting::ALL
            .iter()
            .map(|&s| language.say(&settings.shown(s))),
    )
}

fn chosen(settings: &Settings) -> QStringList {
    list(Setting::ALL.iter().map(|&s| settings.chosen(s).to_string()))
}

fn tabs(settings: &Settings) -> QStringList {
    list(settings.layout.tabs().map(str::to_owned))
}

fn opens_with(settings: &Settings) -> QString {
    QString::from(settings.opens_with.map_or("", Page::name))
}

fn theme(settings: &Settings) -> QString {
    QString::from(match settings.theme {
        Theme::System => "system",
        Theme::Light => "light",
        Theme::Dark => "dark",
    })
}

fn setting_at(index: i32) -> Option<Setting> {
    let index = usize::try_from(index).ok()?;
    Setting::ALL.get(index).copied()
}

fn counted(shells: Option<&Shells>) -> i32 {
    shells.map_or(-1, |shells| shells.count().try_into().unwrap_or(i32::MAX))
}

fn wares(words: &Words) -> QStringList {
    list(SHOP.iter().flat_map(|&(thing, name, price)| {
        let label = words.say(&thing.label());
        [
            name.into(),
            label,
            price.to_string(),
            thing.layer().to_string(),
        ]
    }))
}

fn unsold(shells: Option<&Shells>) -> QStringList {
    let left = SHOP.iter();
    let left = left.filter(|(thing, ..)| !shells.is_some_and(|shells| shells.has(*thing)));
    list(left.map(|(_, name, _)| (*name).to_owned()))
}

fn list(texts: impl Iterator<Item = String>) -> QStringList {
    let texts: Vec<QString> = texts.map(|text| QString::from(&text)).collect();
    texts.iter().collect()
}

fn name_of(place: Option<&Place>) -> QString {
    place.map_or_else(QString::default, |place| QString::from(&place.name))
}

fn sky_name(sky: Sky, day: bool) -> &'static str {
    match sky {
        Sky::Clear if day => "clear",
        Sky::Clear => "night",
        Sky::Cloudy => "cloudy",
        Sky::Fog => "fog",
        Sky::Rain => "rain",
        Sky::Snow => "snow",
        Sky::Storm => "storm",
    }
}

/// The standard library's own source of a different number every time.
fn random() -> usize {
    RandomState::new().hash_one(0) as usize
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}

fn now_millis() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_millis() as u64)
}

/// Seconds the user's clock is ahead of UTC.
fn offset(moment: u64) -> i64 {
    ffi::clock_offset(moment as i64).into()
}

fn sheet_name(mood: Mood, sheet: Sheet) -> QString {
    QString::from(&format!("{}-{}", mood.name(), sheet.name()))
}

/// For what reaches the application without going through QML.
static VIEW: OnceLock<Mutex<CxxQtThread<ffi::PetView>>> = OnceLock::new();

/// Another copy was started, which has left it to this one.
pub fn open_window() {
    if let Some(Ok(thread)) = VIEW.get().map(Mutex::lock) {
        let _ = thread.queue(|view| view.window_wanted());
    }
}

impl Default for PetViewRust {
    fn default() -> Self {
        let (mut settings, place) = storage::load();
        let memory = storage::load_notes();
        let spoken = settings.language.unwrap_or_else(system_language);
        let language = Words::new(spoken);
        let mut reporter = Reporter::default();
        reporter.remember(storage::load_rate_day());
        reporter.remember_short(storage::load_disk_short());
        let mut pet = Pet::new(random() as u64);
        let plant = storage::load_plant();
        pet.set_plant(plant);
        let purchases = storage::load_shells().map_err(|error| {
            eprintln!("peekoro: shells could not be read: {error}");
        });
        let purchases = purchases.ok();
        if let Some(shells) = &purchases {
            settings.take_off_unless(|thing| shells.has(thing));
        }
        pet.set_shells(purchases.clone());
        pet.configure(settings);
        Self {
            trigger_shown: true,
            pet_shown: false,
            called: false,
            starts_itself: startup::is_on(),
            ticking: false,
            lively: false,
            at_rest: false,
            pixel: SPRITE_SCALE,
            stage_width: STAGE_WIDTH,
            stage_height: STAGE_HEIGHT,
            ground: GROUND,
            sheet: QString::default(),
            mood: QString::default(),
            frame: 0,
            sprite_x: 0,
            sprite_y: 0,
            sprite_width: Sheet::Peek.size().0,
            sprite_height: Sheet::Peek.size().1,
            mirrored: false,
            preparing: false,
            words: pages(&language),
            talking: false,
            held: false,
            line: QString::default(),
            cpu: -1,
            cpu_temp: -1,
            cpu_hot: false,
            gpu: -1,
            gpu_temp: -1,
            gpu_hot: false,
            gpu_asleep: false,
            gpu_label: QString::default(),
            integrated: -1,
            integrated_temp: -1,
            ram: -1,
            disk: -1,
            disk_room: QString::default(),
            disk_short: false,
            battery: -1,
            network: QStringList::default(),
            trace: Trace::default(),
            fans: QStringList::default(),
            pieces: list(settings.layout.names()),
            tabs: tabs(&settings),
            opens_with: opens_with(&settings),
            settings_open: false,
            setting_keys: list(Setting::ALL.iter().map(|s| s.key().into())),
            setting_names: names(&language),
            setting_chosen: chosen(&settings),
            setting_values: shown(&language, &settings),
            sky: QString::default(),
            outside: QString::default(),
            outside_temp: 0,
            weather_hours: QStringList::default(),
            weather_facts: QStringList::default(),
            weather_days: QStringList::default(),
            weather_blocks: i32::from(BLOCKS),
            place_name: name_of(place.as_ref()),
            places: QStringList::default(),
            search_note: QString::default(),
            agents_shown: settings.watches_claude || settings.watches_gemini,
            claude_shown: settings.watches_claude,
            agent_folders: QStringList::default(),
            agent_states: QStringList::default(),
            agents_note: QString::default(),
            limit_names: QStringList::default(),
            limit_values: QStringList::default(),
            limit_resets: QStringList::default(),
            gemini_shown: settings.watches_gemini,
            gemini_note: QString::default(),
            gemini_names: QStringList::default(),
            gemini_values: QStringList::default(),
            gemini_resets: QStringList::default(),
            rates_shown: false,
            rate_names: QStringList::default(),
            rate_prices: QStringList::default(),
            rate_changes: QStringList::default(),
            rate_graphs: QStringList::default(),
            rates_note: QString::default(),
            chat_shown: settings.chats,
            chat_question: QString::default(),
            chat_offer: QString::default(),
            thinking: false,
            chat_change: QString::default(),
            notes: list(memory.list().iter().cloned()),
            apps_known: peekoro_apps::SUPPORTED,
            controls_known: peekoro_system::CONTROLS,
            notes_used: settings.chats && settings.remembers,
            spent: QString::default(),
            timing: false,
            calling_break: false,
            focus_button: QString::default(),
            timers_full: false,
            alarms: QStringList::default(),
            alarms_full: false,
            dials: QStringList::default(),
            timer_cards: QStringList::default(),
            app_card: QStringList::default(),
            measures: peekoro_apps::measures(),
            music_known: peekoro_music::SUPPORTED,
            breaks_known: peekoro_system::user::can_tell(),
            music_card: QStringList::default(),
            listening: None,
            steward: None,
            hush: Hush::default(),
            hushed: false,
            attendance: None,
            here: true,
            breaks: Breaks::default(),
            disturbs: None,
            rested: None,
            music: Music::default(),
            watched: QString::default(),
            tag_shown: false,
            calling: QString::default(),
            key_state: QString::default(),
            notice: QString::default(),
            theme: theme(&settings),
            colour: QString::from(settings.colour.name()),
            worn: list(settings.worn().into_iter().map(str::to_owned)),
            shells: counted(purchases.as_ref()),
            wares: wares(&language),
            unsold: unsold(purchases.as_ref()),
            anchor: settings.anchor(),
            closes_outside: settings.closing == Closing::Outside,
            bubble: QRectF::default(),
            panel: QRectF::default(),
            asking: QRectF::default(),
            cards: QRectF::default(),
            app_place: QRectF::default(),
            tag_place: QRectF::default(),
            stage_top: 0.0,
            hung: QStringList::default(),
            watching: None,
            usage: None,
            leader: None,
            using: QStringList::default(),
            pictures: HashMap::new(),
            language,
            spoken,
            settings,
            place,
            weather: None,
            herald: Herald::default(),
            forecasts: None,
            searched: None,
            wanted: String::new(),
            found: Vec::new(),
            agents: None,
            sessions: None,
            limits: Vec::new(),
            claude_missing: false,
            gemini: None,
            gemini_limits: Vec::new(),
            gemini_silence: None,
            exchange: None,
            rates: Rates::default(),
            rates_missing: false,
            reporter,
            chatting: false,
            section: Section::Usual,
            chat: Chat::default(),
            memory,
            timers: storage::load_timers(),
            turned: storage::load_dials(),
            repeats: storage::load_alarms(),
            purse: storage::load_purse(),
            conversation: None,
            not_saved: false,
            pet,
            speech: Speech::default(),
            tips: storage::load_tips(),
            plant,
            purchases,
            whispering: false,
            whisper: QString::default(),
            tip_section: QString::default(),
            peek_reach: peek_reach(),
            has_battery: false,
            heat: HeatWatch::default(),
            hot: Heat::default(),
            vitals: Vitals::default(),
            readings: None,
            last_tick: None,
            handover: 0,
            shape: (Vec::new(), 0.0, 0.0, Default::default()),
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

    fn point(mut self: Pin<&mut Self>) {
        let rested = self.pet.is_at_rest();
        self.as_mut().rust_mut().pet.point();
        if rested {
            self.publish();
        }
    }

    fn click(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().pet.click();
        self.publish();
    }

    fn grab(mut self: Pin<&mut Self>) -> bool {
        let caught = self.as_mut().rust_mut().pet.grab();
        self.publish();
        caught
    }

    fn carry(mut self: Pin<&mut Self>, pixels: f64) {
        self.as_mut().rust_mut().pet.carry(pixels as f32);
    }

    fn let_go(mut self: Pin<&mut Self>, anchor: f64) {
        self.as_mut().rust_mut().pet.let_go();
        let mut settings = self.settings;
        settings.move_to(anchor);
        self.as_mut().apply(settings);
        self.publish();
    }

    fn close(mut self: Pin<&mut Self>) {
        // Whoever sends it away has seen why it came
        if self.pet.is_out() && self.as_mut().rust_mut().timers.answer_all() {
            self.save_timers();
        }
        self.as_mut().rust_mut().pet.close();
        self.publish();
    }

    fn invite(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().pet.invite();
        self.publish();
    }

    fn tidy(&self) {
        ffi::give_memory_back();
    }

    fn start_itself(mut self: Pin<&mut Self>, on: bool) {
        let done = startup::set(on);
        if let Err(error) = &done {
            eprintln!("peekoro: starting with the computer cannot be changed: {error}");
        }
        self.as_mut().rust_mut().not_saved = done.is_err();
        self.as_mut().look_at_startup();
        self.publish();
    }

    fn look_at_startup(mut self: Pin<&mut Self>) {
        let on = startup::is_on();
        if self.starts_itself != on {
            self.as_mut().rust_mut().starts_itself = on;
            self.starts_itself_changed();
        }
    }

    fn toggle_settings(mut self: Pin<&mut Self>) {
        let open = !self.settings_open;
        self.as_mut().show_settings(open);
        self.publish();
    }

    fn show_settings(mut self: Pin<&mut Self>, open: bool) {
        let mut rust = self.as_mut().rust_mut();
        let busy = open || rust.chatting;
        rust.pet.set_attentive(busy);
        rust.not_saved = false;
        if rust.settings_open != open {
            rust.settings_open = open;
            self.settings_open_changed();
        }
    }

    fn step_setting(self: Pin<&mut Self>, index: i32, up: bool) {
        if let Some(setting) = setting_at(index) {
            let mut settings = self.settings;
            settings.step(setting, up);
            self.apply(settings);
        }
    }

    fn choices(&self, index: i32) -> QStringList {
        let choices = setting_at(index).map(|setting| self.settings.choices(setting));
        let choices = choices.unwrap_or_default();
        list(choices.iter().map(|choice| self.language.say(choice)))
    }

    fn buy(mut self: Pin<&mut Self>, name: &QString) {
        let name = name.to_string();
        let Some(&(thing, ..)) = SHOP.iter().find(|(_, ware, _)| *ware == name) else {
            return;
        };
        let after = self.pet.shells().map(|shells| shells.after_buying(thing));
        let Some(Ok(after)) = after else {
            return;
        };
        let saved = storage::save_shells(&after);
        let mut rust = self.as_mut().rust_mut();
        rust.not_saved = saved.is_err();
        if let Err(error) = saved {
            eprintln!("peekoro: not bought, the shells cannot be saved: {error}");
            return self.publish();
        }
        rust.purchases = Some(after.clone());
        rust.pet.set_shells(Some(after));
        let mut settings = self.settings;
        settings.put_on(thing);
        self.as_mut().apply(settings);
        self.publish();
    }

    fn choose_setting(self: Pin<&mut Self>, index: i32, choice: i32) {
        if let Some((setting, choice)) = setting_at(index).zip(usize::try_from(choice).ok()) {
            let mut settings = self.settings;
            settings.choose(setting, choice);
            self.apply(settings);
        }
    }

    fn show_piece(self: Pin<&mut Self>, name: &QString, shown: bool) {
        if let Some(piece) = Piece::from_name(&name.to_string()) {
            let mut settings = self.settings;
            settings.layout.show(piece, shown);
            self.apply(settings);
        }
    }

    fn shift_piece(self: Pin<&mut Self>, name: &QString, up: bool) {
        if let Some(piece) = Piece::from_name(&name.to_string()) {
            let mut settings = self.settings;
            settings.layout.shift(piece, up);
            self.apply(settings);
        }
    }

    fn shift_tab(self: Pin<&mut Self>, name: &QString, up: bool) {
        if let Some(page) = Page::from_name(&name.to_string()) {
            let mut settings = self.settings;
            settings.layout.shift_tab(page, up);
            self.apply(settings);
        }
    }

    fn reset_settings(mut self: Pin<&mut Self>) {
        self.as_mut().apply(Settings::default());
        self.as_mut().set_place(None);
        if self.starts_itself {
            self.start_itself(false);
        }
    }

    fn search_place(mut self: Pin<&mut Self>, name: &QString) {
        let name = name.to_string().trim().to_owned();
        let note = (!name.is_empty()).then_some(Text::new("note-searching"));
        if let Some(forecasts) = self.forecasts.as_ref().filter(|_| !name.is_empty()) {
            // People also write names as they know them from the rest of their system
            let system = system_languages().into_iter().next();
            let mut languages = vec![self.spoken.code().to_owned()];
            languages.extend(system.map(|tag| two_letters(&tag)));
            forecasts.search(name.clone(), languages);
        }
        self.as_mut().rust_mut().wanted = name;
        self.show_found(Vec::new(), note);
    }

    fn show_found(mut self: Pin<&mut Self>, found: Vec<Found>, note: Option<Text>) {
        let names = found.iter().map(|Found { place, region, .. }| {
            let separator = if region.is_empty() { "" } else { ", " };
            QString::from(&format!("{}{separator}{region}", place.name))
        });
        let names: Vec<QString> = names.collect();
        let mut rust = self.as_mut().rust_mut();
        rust.found = found;
        rust.places = names.iter().collect();
        rust.searched = note;
        self.as_mut().places_changed();
        self.publish();
    }

    fn choose_place(self: Pin<&mut Self>, index: i32) {
        let found = usize::try_from(index).ok().and_then(|i| self.found.get(i));
        if let Some(place) = found.map(|found| found.place.clone()) {
            self.set_place(Some(place));
        }
    }

    fn forget_place(self: Pin<&mut Self>) {
        self.set_place(None);
    }

    fn set_place(mut self: Pin<&mut Self>, place: Option<Place>) {
        self.as_mut().rust_mut().wanted.clear();
        self.as_mut().show_found(Vec::new(), None);
        if self.place == place {
            return;
        }
        if let Some(forecasts) = &self.forecasts {
            forecasts.set_place(place.clone());
        }
        let mut rust = self.as_mut().rust_mut();
        rust.place = place;
        rust.weather = None;
        self.as_mut().write_down();
        self.publish();
    }

    fn learn(mut self: Pin<&mut Self>, report: Report) {
        match report {
            Report::Weather(place, weather) => {
                if self.place.as_ref() == Some(&place) {
                    self.as_mut().rust_mut().weather = Some(weather);
                    self.publish();
                }
            }
            Report::Found(name, found) if name == self.wanted => {
                let note = match &found {
                    Ok(found) if found.is_empty() => Some(Text::new("note-unknown_place")),
                    Ok(_) => None,
                    Err(error) => {
                        eprintln!("peekoro: no places: {error}");
                        Some(Text::new("note-no_search"))
                    }
                };
                self.show_found(found.unwrap_or_default(), note);
            }
            Report::Found(..) => {}
        }
    }

    fn meet(mut self: Pin<&mut Self>, report: agents::Report) {
        let wanted = match report {
            agents::Report::Gemini(_) => self.settings.watches_gemini,
            _ => self.settings.watches_claude,
        };
        if !wanted {
            // Came too late
            return;
        }
        let mut rust = self.as_mut().rust_mut();
        match report {
            agents::Report::Gemini(Ok(limits)) => {
                rust.reporter.measure(&limits, now());
                rust.gemini_limits = limits;
                rust.gemini_silence = None;
            }
            agents::Report::Gemini(Err(silence)) => rust.gemini_silence = Some(silence),
            agents::Report::Sessions(sessions) => {
                rust.reporter.meet(&sessions, now());
                rust.sessions = Some(sessions);
                rust.claude_missing = false;
            }
            agents::Report::Limits(limits) => {
                rust.reporter.measure(&limits, now());
                rust.limits = limits;
                rust.claude_missing = false;
            }
            agents::Report::Missing => rust.claude_missing = true,
        }
        self.publish();
    }

    fn trade(mut self: Pin<&mut Self>, rates: Option<Rates>) {
        let mut rust = self.as_mut().rust_mut();
        rust.rates_missing = rates.is_none();
        if let Some(rates) = rates {
            rust.rates = rates;
        }
        self.publish();
    }

    fn listen_to(mut self: Pin<&mut Self>, players: Vec<Player>) {
        if self.settings.shows_music {
            self.as_mut().rust_mut().music.hear(players, now());
            self.publish();
        }
    }

    /// The computer did not do what Peeko has said already.
    fn leave_undone(mut self: Pin<&mut Self>, number: u64, refusal: &Refusal) {
        let mut rust = self.as_mut().rust_mut();
        let line = rust.language.say(&refusal.text());
        rust.chat.correct(number, line, NOT_DONE);
        self.publish();
    }

    fn press_music(self: Pin<&mut Self>, name: &QString, value: f64) {
        let button = MusicPress::read(&name.to_string(), value);
        let player = self.music.current(now()).cloned();
        if let Some(((listening, button), player)) = self.listening.as_ref().zip(button).zip(player)
        {
            listening.press(player, button);
        }
    }

    fn look_at_agents(&self) {
        if let Some(agents) = &self.agents {
            agents.look();
        }
        if let Some(gemini) = &self.gemini {
            gemini.look();
        }
    }

    fn look_at_chat(mut self: Pin<&mut Self>, open: bool) {
        let mut rust = self.as_mut().rust_mut();
        rust.chatting = open;
        let busy = rust.settings_open || open;
        rust.pet.set_attentive(busy);
        if !open {
            rust.pet.hush();
        }
        self.as_mut().look_for_key();
        self.publish();
    }

    fn look_at_section(mut self: Pin<&mut Self>, section: &QString) {
        let mut rust = self.as_mut().rust_mut();
        rust.section = match section.to_string().as_str() {
            "chat" => Section::Chat,
            "memory" => Section::Memory,
            _ => Section::Usual,
        };
        rust.not_saved = false;
        // The user may have changed it in the system's own settings
        self.as_mut().look_at_startup();
        self.as_mut().look_for_key();
        self.publish();
    }

    /// Only once it is needed, because the system may ask the user to unlock the store.
    fn look_for_key(mut self: Pin<&mut Self>) {
        let needed = self.settings.chats && (self.chatting || self.section == Section::Chat);
        // Still unknown with the thread running means that it is just being asked
        if needed && self.chat.access() == Access::Unknown && self.conversation.is_none() {
            self.as_mut().tell(Conversation::look);
        }
    }

    fn tell(mut self: Pin<&mut Self>, job: impl FnOnce(&Conversation)) {
        if self.conversation.is_none() {
            let thread = self.qt_thread();
            let conversation = Conversation::start(move |report| {
                let _ = thread.queue(move |view| view.listen(report));
            });
            self.as_mut().rust_mut().conversation = Some(conversation);
        }
        if let Some(conversation) = &self.conversation {
            job(conversation);
        }
    }

    fn save_timers(&self) {
        if let Err(error) = storage::save_timers(&self.timers) {
            eprintln!("peekoro: timers not saved: {error}");
        }
    }

    fn press_timer(mut self: Pin<&mut Self>, id: &QString, button: &QString) {
        let button = Button::from_name(&button.to_string());
        let Some((id, button)) = id.to_string().parse().ok().zip(button) else {
            return;
        };
        let rests = button == Button::Done && self.timers.offers_break(id);
        let mut rust = self.as_mut().rust_mut();
        if rust.timers.press(id, button, now_millis()) {
            if rests {
                rust.take_break();
            }
            self.save_timers();
            self.publish();
        }
    }

    fn begin_focus(mut self: Pin<&mut Self>, minutes: i32) {
        let mut rust = self.as_mut().rust_mut();
        let begun = rust.timers.focus(minutes.into(), now_millis());
        if begun.is_ok() {
            self.save_timers();
            self.close();
        }
    }

    fn turn_dial(mut self: Pin<&mut Self>, dial: &QString, up: bool, held: bool) {
        if let Some(dial) = Dial::from_name(&dial.to_string()) {
            self.as_mut().rust_mut().turned.turn(dial, up, held);
            self.publish();
        }
    }

    fn enter_dial(mut self: Pin<&mut Self>, dial: &QString, text: &QString) {
        if let Some(dial) = Dial::from_name(&dial.to_string()) {
            let mut rust = self.as_mut().rust_mut();
            rust.turned.enter(dial, &text.to_string());
            self.publish();
        }
    }

    fn toggle_day(mut self: Pin<&mut Self>, day: i32) {
        if let Ok(day) = usize::try_from(day) {
            self.as_mut().rust_mut().turned.toggle_day(day);
            self.publish();
        }
    }

    fn start_tool(mut self: Pin<&mut Self>, tool: &QString) {
        let (dials, now) = (self.turned, now_millis());
        let mut rust = self.as_mut().rust_mut();
        let name = String::new();
        let wish = match &*tool.to_string() {
            "focus" => {
                if rust.timers.focus(dials.focus(), now).is_ok() {
                    self.save_timers();
                    self.save_dials();
                    self.close();
                }
                return;
            }
            "countdown" => {
                let seconds = dials.countdown() * 60;
                rust.timers
                    .fulfil(&[Wish::Countdown { seconds, name }], now, &offset)
            }
            "alarm" => {
                if let Some(days) = dials.days() {
                    if rust.repeats.set(dials.alarm(), days, "", now, &offset) {
                        self.save_alarms();
                        self.save_dials();
                        self.publish();
                    }
                    return;
                }
                rust.timers.alarm(dials.alarm(), now, &offset)
            }
            "stopwatch" => rust
                .timers
                .fulfil(&[Wish::Stopwatch { name }], now, &offset),
            _ => return,
        };
        if wish.is_ok() {
            self.save_timers();
            self.save_dials();
            self.publish();
        }
    }

    fn press_alarm(mut self: Pin<&mut Self>, id: &QString, press: &QString) {
        let press = alarms::Press::from_name(&press.to_string());
        let Some((id, press)) = id.to_string().parse().ok().zip(press) else {
            return;
        };
        let mut rust = self.as_mut().rust_mut();
        if rust.repeats.press(id, press, now_millis(), &offset) {
            self.save_alarms();
            self.publish();
        }
    }

    fn save_dials(&self) {
        if let Err(error) = storage::save_dials(self.turned) {
            eprintln!("peekoro: the tools are not saved: {error}");
        }
    }

    fn end_focus(mut self: Pin<&mut Self>) {
        if self.as_mut().rust_mut().timers.end_focus(now_millis()) {
            self.save_timers();
            self.publish();
        }
    }

    /// Do Not Disturb follows the time to focus.
    fn keep_quiet(mut self: Pin<&mut Self>) {
        let wanted =
            peekoro_system::CONTROLS && self.settings.focus_quiet && self.timers.is_focused();
        if self.hushed != wanted {
            let reason = self.language.say(&Text::new("computer-focus"));
            let mut rust = self.as_mut().rust_mut();
            rust.hushed = wanted;
            rust.hush.set(wanted.then_some(reason));
        }
    }

    /// # Safety
    /// `window` must be null or a live window.
    unsafe fn keep_time(mut self: Pin<&mut Self>, window: *mut ffi::QQuickWindow) -> i32 {
        self.as_mut().look_at_clock();
        self.as_mut().publish();
        // SAFETY: guaranteed by the caller.
        unsafe { self.as_mut().update_shape(window) };
        let now = now_millis();
        self.timers.next_look(now).min(self.repeats.next_look(now)) as i32
    }

    fn look_at_clock(mut self: Pin<&mut Self>) {
        if self.timers.is_empty() && self.repeats.is_idle() {
            return;
        }
        let now = now_millis();
        let was_visible = self.pet.is_visible();
        let due = self.as_mut().rust_mut().repeats.update(now, &offset);
        if !due.is_empty() {
            let mut rust = self.as_mut().rust_mut();
            for (alarm, at) in due {
                let name = rust.repeats.name(alarm).to_owned();
                rust.timers.recur(alarm, &name, at);
            }
            // At once, or one that was missed would be told again after the next start
            self.save_alarms();
            self.save_timers();
        }
        let mut rust = self.as_mut().rust_mut();
        if rust.timers.update(now) {
            rust.pet.ring();
            if !was_visible {
                rust.handover = HANDOVER_FRAMES;
            }
        }
        if rust.timers.chime(now) && rust.settings.sounds {
            sound::chime();
        }
    }

    fn listen(mut self: Pin<&mut Self>, report: conversation::Report) {
        let month = timers::month(now_millis(), &offset);
        if let conversation::Report::Answer(_, _, spent, _)
        | conversation::Report::Found(_, _, spent) = &report
            && spent.micros() > 0
        {
            self.as_mut().rust_mut().purse.spend(spent.micros(), month);
            if let Err(error) = storage::save_purse(&self.purse) {
                eprintln!("peekoro: costs not saved: {error}");
            }
        }
        if !self.settings.chats {
            // Came too late
            return;
        }
        let mut inquiry = None;
        let mut left = Errands::default();
        let mut rust = self.as_mut().rust_mut();
        let rust = &mut *rust;
        match report {
            conversation::Report::Key(key) => rust.chat.learn_access(key),
            conversation::Report::NotOpened(number, app) => {
                let line = Text::new("say-app-failed").name("name", app.name);
                let line = rust.language.say(&line);
                rust.chat.correct(number, line, NOT_DONE);
            }
            conversation::Report::Gone(number, name) => {
                let line = rust
                    .language
                    .say(&Text::new("say-app-gone").name("name", name));
                rust.chat.correct(number, line, OUTDATED);
            }
            conversation::Report::Found(number, finding, _) => {
                let length = finding.as_ref().ok();
                let length = length.map(|finding| finding.said.chars().count());
                let notes = rust.settings.remembers.then_some(&mut rust.memory);
                if !rust.chat.awaits(number) {
                    return;
                }
                if rust.chat.found(number, finding, now(), notes) {
                    rust.save_notes();
                }
                left.hung = rust.chat.card().map(|card| rows(card, &rust.language));
                if left.hung.is_some() {
                    rust.watch_part(None);
                }
                rust.answer_and_act(length);
            }
            conversation::Report::Answer(number, mut answer, _, desk) => {
                match rust.look_further(number, &mut answer, month) {
                    Some(further) => inquiry = Some((number, further)),
                    None => left = rust.take(number, answer, desk),
                }
            }
        }
        if let Some((listening, (player, presses))) = rust.listening.as_ref().zip(left.presses) {
            for press in presses {
                listening.press(player.clone(), press);
            }
        }
        if let Some((steward, (number, deeds))) = rust.steward.as_ref().zip(left.deeds) {
            let reason = rust.language.say(&Text::new("computer-quiet"));
            steward.perform(number, deeds, reason);
        }
        if let Some(settings) = left.settings {
            self.as_mut().apply(settings);
        }
        if let Some(hung) = left.hung {
            self.as_mut().rust_mut().hung = hung;
        }
        if let Some((number, apps)) = left.opening {
            self.as_mut().tell(|to| to.open(number, apps));
        }
        if let Some((number, inquiry)) = inquiry {
            self.as_mut().tell(|to| to.look_up(number, inquiry));
        }
        self.publish();
    }

    fn watch(mut self: Pin<&mut Self>, part: &QString) {
        let part = Part::from_name(&part.to_string()).filter(|_| self.measures);
        let part = part.filter(|part| self.watching != Some(*part));
        let part = part.filter(|part| part.unseen(&self.vitals).is_none());
        self.as_mut().rust_mut().watch_part(part);
        self.publish();
    }

    fn press_app(mut self: Pin<&mut Self>, row: i32) {
        if self.watching.is_some() {
            // Its rows only show something
            if row < 0 {
                self.as_mut().rust_mut().watch_part(None);
                self.publish();
            }
            return;
        }
        let Some(row) = usize::try_from(row).ok() else {
            self.as_mut().rust_mut().chat.drop_card();
            self.publish();
            return;
        };
        let pressed = self.as_mut().rust_mut().chat.press(row);
        let settings = self.settings;
        match pressed {
            Some((_, _, Press::Visit(address))) if settings.searches_web => {
                if !ffi::visit(&QString::from(&address)) {
                    eprintln!("peekoro: the browser did not open");
                }
            }
            _ if !settings.opens_apps => {}
            Some((number, name, Press::Open(app))) => {
                let mut rust = self.as_mut().rust_mut();
                let line = rust.language.say(&opening(&name));
                rust.chat.correct(number, line, CHOSEN);
                self.as_mut().tell(|to| to.open(number, vec![app]));
                self.publish();
            }
            Some((number, name, Press::Raise(window))) => {
                self.tell(|to| to.raise(number, window, name));
            }
            _ => {}
        }
    }

    fn ask(mut self: Pin<&mut Self>, text: &QString) -> bool {
        if !self.settings.chats {
            return false;
        }
        let mut rust = self.as_mut().rust_mut();
        let rust = &mut *rust;
        let settings = rust.settings;
        let millis = now_millis();
        let month = timers::month(millis, &offset);
        if rust.purse.is_empty(settings.budget, month) {
            let said = rust.chat.decline(&text.to_string(), Trouble::Spent, now());
            self.publish();
            return said;
        }
        let clock = timers::written_moment(millis, &offset);
        let mut running = rust.timers.describe(millis, &offset);
        running.extend(rust.repeats.describe());
        let rates = settings.rates_in;
        let rates = rates.map(|home| rust.rates.rows(home, &settings.rates));
        let looks = settings.looks(|thing| rust.has(thing));
        let sight = Sight {
            vitals: rust.vitals,
            weather: rust.weather.as_ref(),
            rates: rates.as_deref().unwrap_or_default(),
            exchange: rust.rates.last().zip(settings.rates_in),
            now: now(),
            clock: &clock,
            timers: &running,
            apps: settings.opens_apps && peekoro_apps::SUPPORTED,
            web: settings.searches_web,
            usage: rust.measures,
            acts: rust.pet.may_perform(),
            music: rust.listening.is_some(),
            computer: rust.steward.is_some(),
            looks: &looks,
        };
        let apps = sight.apps.then_some(rust.spoken);
        let notes = settings.remembers.then_some(&rust.memory);
        let asked = rust
            .chat
            .ask(&text.to_string(), settings.personality, &sight, notes);
        let Some((number, question)) = asked else {
            return false;
        };
        self.as_mut().tell(|to| to.ask(number, question, apps));
        self.publish();
        true
    }

    fn ask_again(mut self: Pin<&mut Self>) {
        let question = QString::from(self.chat.asked());
        if !question.is_empty() {
            self.ask(&question);
        } else if self.settings.chats {
            self.as_mut().rust_mut().chat.await_access();
            self.as_mut().tell(Conversation::look);
            self.publish();
        }
    }

    fn save_key(mut self: Pin<&mut Self>, text: &QString) {
        let text = text.to_string();
        if !self.settings.chats || text.trim().is_empty() {
            return;
        }
        if let Some(key) = Key::new(&text) {
            self.as_mut().rust_mut().chat.await_access();
            self.as_mut().tell(|to| to.save(key));
        } else {
            let refused = Err(Trouble::BadKey);
            self.as_mut().rust_mut().chat.learn_access(refused);
        }
        self.publish();
    }

    fn forget_key(mut self: Pin<&mut Self>) {
        if self.settings.chats {
            self.as_mut().rust_mut().chat.await_access();
            self.as_mut().tell(Conversation::forget);
            self.publish();
        }
    }

    fn forget_note(mut self: Pin<&mut Self>, note: &QString) {
        let mut memory = self.memory.clone();
        if memory.remove(&note.to_string()) {
            self.as_mut().set_memory(memory);
        }
    }

    fn forget_notes(self: Pin<&mut Self>) {
        self.set_memory(Notes::default());
    }

    fn set_memory(mut self: Pin<&mut Self>, memory: Notes) {
        let saved = storage::save_notes(&memory);
        if let Err(error) = &saved {
            eprintln!("peekoro: notes not saved: {error}");
        }
        let mut rust = self.as_mut().rust_mut();
        rust.not_saved = saved.is_err();
        // What is still in the file has to stay in the list
        if saved.is_ok() {
            rust.memory = memory;
        }
        rust.chat.start_over();
        self.publish();
    }

    fn memory_line(&self) -> Text {
        let used = self.settings.chats && self.settings.remembers;
        Text::new(match (used, self.memory.list().is_empty()) {
            (false, true) => "say-memory-ask",
            (false, false) => "say-memory-kept",
            (true, true) => "say-memory-empty",
            (true, false) => "say-memory-some",
        })
    }

    fn apply(mut self: Pin<&mut Self>, mut settings: Settings) {
        if let Some(shells) = self.pet.shells() {
            settings.take_off_unless(|thing| shells.has(thing));
        }
        if self.settings == settings {
            return;
        }
        let watching = settings.watches_claude;
        let turned = self.settings.watches_claude != watching;
        let gemini = settings.watches_gemini;
        let gemini_turned = self.settings.watches_gemini != gemini;
        let rates = settings.rates_in.is_some();
        if let Some(exchange) = &self.exchange
            && self.settings.rates_in.is_some() != rates
        {
            exchange.want(rates);
        }
        let mut rust = self.as_mut().rust_mut();
        rust.settings = settings;
        rust.pet.configure(settings);
        if !settings.shows_music {
            rust.listening = None;
            rust.music = Music::default();
        }
        if !(settings.controls_computer && settings.chats) {
            rust.steward = None;
        }
        if settings.break_every().is_none() {
            rust.attendance = None;
            rust.breaks.forget();
        }
        if !settings.chats {
            rust.chat = Chat::default();
            rust.conversation = None;
        }
        if turned {
            rust.sessions = None;
            rust.limits.clear();
            rust.reporter.forget_agents();
            rust.claude_missing = false;
            if let Some(agents) = &rust.agents {
                agents.watch(watching);
            }
        }
        if gemini_turned {
            rust.gemini_limits.clear();
            rust.gemini_silence = None;
            rust.reporter.forget_limits(Service::Gemini);
            if let Some(agents) = &rust.gemini {
                agents.watch(gemini);
            }
        }
        self.as_mut().write_down();
        self.as_mut().look_for_key();
        self.as_mut().publish();
        if self.wanted_language() != self.spoken {
            self.language_chosen();
        }
    }

    fn wanted_language(&self) -> Language {
        self.settings.language.unwrap_or_else(system_language)
    }

    fn speak(mut self: Pin<&mut Self>) {
        let wanted = self.wanted_language();
        if self.spoken == wanted {
            return;
        }
        let mut rust = self.as_mut().rust_mut();
        rust.spoken = wanted;
        rust.language = Words::new(wanted);
        rust.words = pages(&rust.language);
        rust.setting_names = names(&rust.language);
        rust.wares = wares(&rust.language);
        self.as_mut().words_changed();
        self.as_mut().setting_names_changed();
        self.as_mut().wares_changed();
        self.publish();
    }

    fn write_down(mut self: Pin<&mut Self>) {
        let saved = storage::save(&self.settings, self.place.as_ref());
        if let Err(error) = &saved {
            eprintln!("peekoro: settings not saved: {error}");
        }
        self.as_mut().rust_mut().not_saved = saved.is_err();
    }

    fn tap(mut self: Pin<&mut Self>) {
        if self.as_mut().rust_mut().pet.tap() {
            let thread = self.qt_thread();
            attendance::ask(move |undisturbed| {
                // Fails only when the app is closing
                let _ = thread.queue(move |mut view| {
                    if !undisturbed {
                        view.as_mut().rust_mut().pet.play_hidden();
                        view.publish();
                    }
                });
            });
        }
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
        let thinking = rust.chat.is_thinking() && rust.chatting && rust.pet.is_out();
        rust.pet.set_thinking(thinking);
        rust.pet.tick(elapsed.min(LONGEST_TICK));
        if rust.pet.take_idea() {
            let rust = &mut *rust;
            let now = self::now();
            if rust.tips.tell(now) {
                rust.speech.set_tip(rust.tips.line(now));
                rust.remember_tips();
            }
        }
        self.as_mut().look_at_clock();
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
            // In the hand there is only Peeko
            let out = self.pet.is_out() && !self.pet.is_held();
            let bubble = if out || self.pet.is_whispering() {
                self.bubble.clone()
            } else {
                QRectF::default()
            };
            let (panel, asking, cards, apps) = if out {
                (
                    self.panel.clone(),
                    self.asking.clone(),
                    self.cards.clone(),
                    self.app_place.clone(),
                )
            } else {
                Default::default()
            };
            let tag = if self.pet.is_tag_shown() {
                self.tag_place.clone()
            } else {
                QRectF::default()
            };
            let boxes = [bubble, panel, asking, cards, apps, tag];
            let shape = (rects, self.stage_top, pixel, boxes);
            if self.shape != shape {
                let stage_width = f64::from(STAGE_WIDTH) * pixel;
                ffi::set_input_shape(window, &shape.0, stage_width, shape.1, pixel, &shape.3);
                self.as_mut().rust_mut().shape = shape;
            }
        }
    }

    fn next_tap(&self, random: f32) -> i32 {
        self.pet.next_tap(random).as_millis() as i32
    }

    fn top_margin(&self, screen_height: i32, window_height: i32, below: i32, anchor: f64) -> i32 {
        top_margin(screen_height, window_height, below, anchor)
    }

    fn anchor_at(&self, screen_height: i32, window_height: i32, below: i32, top: f64) -> f64 {
        let (highest, lowest) = Settings::reach();
        anchor_at(screen_height, window_height, below, top).clamp(highest, lowest)
    }

    /// Peeko starts talking once it stands outside. Everything is read from its first step on, so
    /// that the bubble opens with all there is to say. Until then only the temperatures are read.
    fn converse(mut self: Pin<&mut Self>) {
        if self.readings.is_none() {
            let thread = self.qt_thread();
            VIEW.get_or_init(|| Mutex::new(self.qt_thread()));
            let readings = Readings::start(move |reading| {
                // Fails only when the app is closing
                let _ = thread.queue(move |view| view.hear(reading));
            });
            self.as_mut().rust_mut().readings = Some(readings);
        }
        if self.forecasts.is_none() {
            let thread = self.qt_thread();
            let forecasts = Forecasts::start(self.place.clone(), move |report| {
                let _ = thread.queue(move |view| view.learn(report));
            });
            self.as_mut().rust_mut().forecasts = Some(forecasts);
        }
        if self.agents.is_none() {
            let thread = self.qt_thread();
            let agents = Agents::claude(self.settings.watches_claude, move |report| {
                let _ = thread.queue(move |view| view.meet(report));
            });
            self.as_mut().rust_mut().agents = Some(agents);
        }
        if self.gemini.is_none()
            && let Some(folder) = storage::antigravity()
        {
            let thread = self.qt_thread();
            let watching = self.settings.watches_gemini;
            let gemini = Agents::gemini(folder, watching, move |report| {
                let _ = thread.queue(move |view| view.meet(report));
            });
            self.as_mut().rust_mut().gemini = Some(gemini);
        }
        if self.exchange.is_none() {
            let thread = self.qt_thread();
            let exchange = Exchange::start(self.settings.rates_in.is_some(), move |rates| {
                let _ = thread.queue(move |view| view.trade(rates));
            });
            self.as_mut().rust_mut().exchange = Some(exchange);
        }
        if self.listening.is_none() && self.settings.shows_music && peekoro_music::SUPPORTED {
            let thread = self.qt_thread();
            let listening = Listening::start(move |players| {
                let _ = thread.queue(move |view| view.listen_to(players));
            });
            self.as_mut().rust_mut().listening = Some(listening);
        }
        let controls = self.settings.controls_computer && self.settings.chats;
        if self.steward.is_none() && controls && peekoro_system::CONTROLS {
            let thread = self.qt_thread();
            let steward = Steward::start(&self.hush, move |number, refusal| {
                let _ = thread.queue(move |view| view.leave_undone(number, &refusal));
            });
            self.as_mut().rust_mut().steward = Some(steward);
        }
        let reminds = self.settings.break_every().is_some() && self.breaks_known;
        if self.attendance.is_none() && reminds {
            let thread = self.qt_thread();
            let attendance = Attendance::start(move |here| {
                let _ = thread.queue(move |mut view| view.as_mut().rust_mut().here = here);
            });
            let mut rust = self.as_mut().rust_mut();
            rust.here = true;
            rust.attendance = Some(attendance);
        }
        let out = self.pet.is_called_out();
        if let Some(listening) = &self.listening {
            listening.watch(out);
        }
        if out && !self.preparing {
            let mut rust = self.as_mut().rust_mut();
            rust.speech.begin();
            rust.vitals = Vitals::default();
            rust.trace = Trace::default();
            self.as_mut().show_settings(false);
        } else if !out && (self.settings_open || self.chatting) {
            // The page itself stays until the bubble has faded out
            self.as_mut().rust_mut().pet.set_attentive(false);
        }
        if !out && self.watching.is_some() {
            self.as_mut().rust_mut().watch_part(None);
        }
        self.as_mut().rust_mut().preparing = out;
        if let Some(readings) = &self.readings {
            readings.set_talking(out);
            readings.set_resting(self.pet.is_at_rest());
        }
    }

    fn hear(mut self: Pin<&mut Self>, reading: Reading) {
        let was_visible = self.pet.is_visible();
        let settings = self.settings;
        let mut rust = self.as_mut().rust_mut();
        let hot = rust
            .heat
            .update(&reading.vitals, &settings, reading.elapsed);
        rust.hot = hot;
        rust.pet.feel(Mood::of(hot), reading.elapsed);
        if reading.full {
            rust.speech.update(&reading.vitals, hot);
            rust.vitals = reading.vitals;
            if let Some(flow) = reading.vitals.network {
                rust.trace.add(flow);
            }
            // It has fallen asleep or was taken out
            let gone = |part: Part| part.unseen(&reading.vitals).is_some();
            if rust.watching.is_some_and(gone) {
                rust.watch_part(None);
            }
            if rust.speech.has_news() {
                rust.pet.rouse();
            }
        }
        let rust = &mut *rust;
        if let Some(usage) = reading.usage {
            let reason = usage.culprit().zip(reading.vitals.cpu_temp);
            if let Some((user, temp)) = reason {
                let reason = usage::reason(user, temp, &rust.language);
                rust.speech.explain(reason);
            }
            rust.usage = Some(usage);
            rust.show_usage();
        }
        rust.measure();
        rust.remember_plant();
        rust.remember_shells();
        let now = now();
        let weather = rust.weather.as_ref();
        let act = weather.and_then(|weather| weather.act(now));
        rust.pet.notice(act);
        let south = rust.place.as_ref().is_some_and(|p| p.latitude() < 0.0);
        let today = timers::today(now_millis(), &offset);
        rust.pet
            .look_outside(Outside::new(ffi::hour_now(), today, south));
        let sessions = rust.sessions.as_deref().unwrap_or_default();
        let mut topics = acts(sessions, rust.limits.iter().chain(&rust.gemini_limits));
        if let Some(home) = settings.rates_in {
            topics.extend(rates::acts(&rust.rates.rows(home, &settings.rates)));
        }
        if rust.music.is_playing() {
            topics.push(Act::Music);
        }
        rust.pet.follow(topics);
        rust.chat.expire(now);
        let out = rust.pet.is_out();
        let usual = !rust.settings_open && !rust.chatting;
        let heard = out && usual && rust.speech.tells_news();
        let hold = rust.hold(now);
        let held = hold != Hold::Nothing;
        rust.reporter.hold(hold);
        let weather = weather.filter(|_| !held);
        let outlook = weather.and_then(|weather| weather.news(now));
        rust.reporter.let_weather_first(outlook.is_some());
        if !held {
            let jump = settings.rates_in;
            let jump = jump.and_then(|home| rust.rates.jump(home, &settings.rates, now));
            rust.reporter.trade(jump, now);
        }
        // Both can wait to be looked at: what is still so afterwards is news then
        if let Some(disk) = reading.vitals.disk.filter(|_| !held) {
            let before = rust.reporter.is_short();
            rust.reporter.stock(disk, now);
            let short = rust.reporter.is_short();
            if short != before
                && let Err(error) = storage::save_disk_short(short)
            {
                eprintln!("peekoro: news not remembered: {error}");
            }
        }
        rust.reporter.update(&settings, out, heard, now);
        let story = rust.reporter.current(now);
        let told = rust.reporter.is_told(out, now);
        rust.speech
            .set_news(story.map(|story| story.line().clone()), told);
        rust.pet.set_news(story.map(|story| story.act()));
        rust.speech.set_outlook(outlook);
        if let Some((weather, act)) = weather.zip(act)
            && rust.herald.is_due(weather, now)
        {
            rust.pet.announce(act);
        }
        let traded = rust.reporter.has_called_rates();
        if let Some(act) = rust.reporter.call() {
            rust.pet.call(act);
            if !traded
                && rust.reporter.has_called_rates()
                && let Some(day) = rust.reporter.rate_day()
                && let Err(error) = storage::save_rate_day(day)
            {
                eprintln!("peekoro: news not remembered: {error}");
            }
        }
        let wants_answer = rust.think_of_break(usual, held, now);
        rust.has_battery |= reading.vitals.battery.is_some();
        if rust.tips.watch(&reading.vitals, hot, now) {
            rust.remember_tips();
        }
        let free = out && usual && !held && rust.speech.is_free();
        if rust.tips.is_due(&settings, free, now) && rust.pet.muse() {
            rust.think_of_tip();
        }
        let visit = rust.tips.is_visit_due(&settings, now, random());
        if visit && !held && !out && rust.speech.is_quiet() && rust.pet.whisper() {
            rust.think_of_tip();
            rust.tips.tell(now);
            rust.remember_tips();
        }
        rust.speech.set_tip(rust.tips.line(now));
        if !was_visible && rust.pet.is_visible() {
            // It came out by itself. The trigger leaves once the window is in place.
            rust.handover = HANDOVER_FRAMES;
        }
        if wants_answer {
            let thread = self.qt_thread();
            attendance::ask(move |undisturbed| {
                let _ = thread.queue(move |mut view| {
                    view.as_mut().rust_mut().disturbs = Some((now, Some(!undisturbed)));
                });
            });
        }
        self.publish();
    }

    fn said(&self, text: Option<&Text>) -> QString {
        text.map_or_else(QString::default, |text| {
            QString::from(&self.language.say(text))
        })
    }

    fn publish(mut self: Pin<&mut Self>) {
        self.as_mut().converse();
        self.as_mut().keep_quiet();
        macro_rules! update {
            ($field:ident, $changed:ident, $value:expr) => {
                let value = $value;
                if self.$field != value {
                    self.as_mut().rust_mut().$field = value;
                    self.as_mut().$changed();
                }
            };
        }
        let millis = now_millis();
        let ringing = self.timers.line(&offset);
        let called = ringing.as_ref().map(|(_, line)| line.clone());
        let at_edge = self.timers.is_at_edge();
        let focused = self.timers.is_focused();
        let mut rust = self.as_mut().rust_mut();
        rust.pet.set_tagged(at_edge);
        rust.pet.set_accompanying(focused);
        if ringing.is_none() {
            rust.pet.stop_ringing();
        }
        update!(tag_shown, tag_shown_changed, self.pet.is_tag_shown());
        let button = QString::from(self.timers.focus_button());
        update!(focus_button, focus_button_changed, button);
        update!(timers_full, timers_full_changed, self.timers.is_full());
        let next = timers::next_time(self.turned.alarm(), millis, &offset);
        let day = match (self.turned.days(), next) {
            (Some(days), _) => days.name(),
            (None, Some((_, true))) => "tomorrow".into(),
            (None, _) => "today".into(),
        };
        let picked = self.turned.days().map_or(String::new(), |days| {
            days.each().map(|day| day.to_string()).collect()
        });
        let dials = [Dial::Focus, Dial::Countdown, Dial::Hour, Dial::Minute]
            .map(|dial| self.language.say(&self.turned.written(dial)));
        let dials = list(dials.into_iter().chain([day, picked]));
        update!(dials, dials_changed, dials);
        update!(alarms, alarms_changed, list(self.repeats.rows()));
        update!(alarms_full, alarms_full_changed, self.repeats.is_full());
        let timing = !self.timers.is_empty() || !self.repeats.is_idle();
        update!(timing, timing_changed, timing);
        let cards = self.timers.cards(millis, &offset);
        let cards = cards.iter().map(|card| {
            let note = card.note.as_ref().map(|note| self.language.say(note));
            [
                &*card.id.to_string(),
                card.kind.name(),
                card.state.name(),
                &self.language.say(&card.title),
                &card.clock,
                &card.tenths,
                &card.rest.to_string(),
                &note.unwrap_or_default(),
                if card.offers_break { "break" } else { "" },
            ]
            .join("\t")
        });
        let cards = list(cards);
        update!(timer_cards, timer_cards_changed, cards);
        let hangs = self.settings.chats
            && self.chat.card().is_some_and(|card| match card.kind {
                Kind::Sources => self.settings.searches_web,
                Kind::Open | Kind::Which => self.settings.opens_apps,
                Kind::Used(_) => false,
            });
        let watched = self.watching.map_or("", Part::name);
        update!(watched, watched_changed, QString::from(watched));
        let card = if self.watching.is_some() {
            self.using.clone()
        } else if hangs {
            self.hung.clone()
        } else {
            QStringList::default()
        };
        update!(app_card, app_card_changed, card);
        let playing = self.music.current(now()).map(|player| {
            let (first, second) = player.lines();
            let state = match player.state {
                State::Playing => "playing",
                State::Paused | State::Stopped => "paused",
            };
            let (length, position, at, rate) = player.place.map_or((0, 0, 0, 1.0), |place| {
                (place.length, place.position, place.at, place.rate)
            });
            let volume = player.sound.map_or(-1, |sound| i32::from(sound.volume));
            let muted = player.sound.is_some_and(|sound| sound.muted);
            let audible = player.sound.is_some_and(|sound| sound.there);
            let card = [
                state.to_owned(),
                first,
                second,
                player.holds.to_string(),
                player.skips.to_string(),
                player.goes_back.to_string(),
                length.to_string(),
                position.to_string(),
                at.to_string(),
                rate.to_string(),
                volume.to_string(),
                muted.to_string(),
                audible.to_string(),
                player.picture.clone(),
                player.live.to_string(),
            ];
            list(card.into_iter())
        });
        update!(music_card, music_card_changed, playing.unwrap_or_default());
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
        update!(called, called_changed, self.pet.is_called_out());
        update!(ticking, ticking_changed, ticking);
        update!(lively, lively_changed, self.pet.is_lively());
        update!(at_rest, at_rest_changed, self.pet.is_at_rest());

        let settings = self.settings;
        update!(
            setting_values,
            setting_values_changed,
            shown(&self.language, &settings)
        );
        update!(setting_chosen, setting_chosen_changed, chosen(&settings));
        update!(theme, theme_changed, theme(&settings));
        update!(
            colour,
            colour_changed,
            QString::from(settings.colour.name())
        );
        update!(
            worn,
            worn_changed,
            list(settings.worn().into_iter().map(str::to_owned))
        );
        let shells = self.pet.shells();
        let (count, left) = (counted(shells), unsold(shells));
        update!(shells, shells_changed, count);
        update!(unsold, unsold_changed, left);
        update!(anchor, anchor_changed, settings.anchor());
        update!(
            closes_outside,
            closes_outside_changed,
            settings.closing == Closing::Outside
        );

        update!(pieces, pieces_changed, list(settings.layout.names()));
        update!(tabs, tabs_changed, tabs(&settings));
        update!(opens_with, opens_with_changed, opens_with(&settings));
        let (claude, gemini) = (settings.watches_claude, settings.watches_gemini);
        update!(agents_shown, agents_shown_changed, claude || gemini);
        update!(claude_shown, claude_shown_changed, claude);
        update!(gemini_shown, gemini_shown_changed, gemini);
        let sessions = self.sessions.as_deref().unwrap_or_default();
        // Without them there is room for more sessions
        let limits = match settings.layout.shows(Piece::Limits) {
            true => &*self.limits,
            false => &[],
        };
        let (busy, rest) = overview(sessions, limits);
        let folders = list(busy.iter().map(|session| session.folder.clone()));
        let states = busy.iter().map(|session| match session.waits() {
            true => "waiting",
            false => "working",
        });
        let states = list(states.map(str::to_owned));
        let note = if !claude {
            None
        } else if self.claude_missing {
            Some(Text::new("note-no_claude"))
        } else if self.sessions.is_none() {
            Some(Text::new("note-asking"))
        } else {
            rest
        };
        let note = self.said(note.as_ref());
        let columns = |limits: &[Limit]| {
            let resets = limits.iter().map(|limit| limit.resets);
            let resets = resets.map(|reset| reset.map_or_else(String::new, |r| r.to_string()));
            (
                list(limits.iter().map(|limit| self.language.say(&limit.label()))),
                list(limits.iter().map(|limit| limit.percent.to_string())),
                list(resets),
            )
        };
        let (names, values, resets) = columns(shown_limits(&self.limits));
        let (gemini_names, gemini_values, gemini_resets) = columns(&self.gemini_limits);
        let silence = match &self.gemini_silence {
            _ if !self.gemini_limits.is_empty() => None,
            None => Some(Text::new("note-asking")),
            Some(Silence::Missing) => Some(Text::new("note-no_antigravity")),
            Some(Silence::Failed) => Some(Text::new("note-antigravity_silent")),
        };
        let gemini_note = self.said(silence.as_ref());
        update!(agent_states, agent_states_changed, states);
        update!(agent_folders, agent_folders_changed, folders);
        update!(agents_note, agents_note_changed, note);
        update!(limit_values, limit_values_changed, values);
        update!(limit_resets, limit_resets_changed, resets);
        update!(limit_names, limit_names_changed, names);
        update!(gemini_note, gemini_note_changed, gemini_note);
        update!(gemini_values, gemini_values_changed, gemini_values);
        update!(gemini_resets, gemini_resets_changed, gemini_resets);
        update!(gemini_names, gemini_names_changed, gemini_names);

        update!(
            rates_shown,
            rates_shown_changed,
            settings.rates_in.is_some()
        );
        if let Some(home) = settings.rates_in {
            let rows = self.rates.rows(home, &settings.rates);
            let note = match self.rates.note(home, &rows) {
                Some(note) => note,
                None if self.rates_missing => Text::new("note-no_rates"),
                None => Text::new("note-asking"),
            };
            let note = self.said(Some(&note));
            let say = |text: &Text| self.language.say(text);
            let changes = rows.iter().map(|row| row.change);
            let changes =
                list(changes.map(|c| c.map_or_else(String::new, |c| say(&written_change(c)))));
            let digits = |graph: &Vec<u8>| graph.iter().map(u8::to_string).collect();
            let graphs = list(rows.iter().map(|row| digits(&row.graph)));
            let prices = list(rows.iter().map(|row| say(&row.price)));
            let names = list(rows.iter().map(|row| say(&row.money.name())));
            update!(rate_changes, rate_changes_changed, changes);
            update!(rate_graphs, rate_graphs_changed, graphs);
            update!(rate_prices, rate_prices_changed, prices);
            update!(rate_names, rate_names_changed, names);
            update!(rates_note, rates_note_changed, note);
        }

        update!(chat_shown, chat_shown_changed, settings.chats);
        let question = QString::from(self.chat.asked());
        update!(chat_question, chat_question_changed, question);
        let offer = match self.chat.offer() {
            Offer::Nothing => "",
            Offer::Hints => "hints",
            Offer::Retry => "retry",
            Offer::AddKey => "add_key",
            Offer::NewKey => "new_key",
            Offer::MoreBudget => "budget",
        };
        update!(chat_offer, chat_offer_changed, QString::from(offer));
        update!(thinking, thinking_changed, self.chat.is_thinking());
        let change = match self.chat.change() {
            Some(Change::Noted) => "noted",
            Some(Change::Forgotten) => "forgotten",
            None => "",
        };
        update!(chat_change, chat_change_changed, QString::from(change));
        let used = settings.chats && settings.remembers;
        update!(notes_used, notes_used_changed, used);
        let notes = list(self.memory.list().iter().cloned());
        update!(notes, notes_changed, notes);
        let spent = self.purse.written(timers::month(millis, &offset));
        update!(spent, spent_changed, {
            let text = Text::new("note-spent").number("dollars", spent);
            self.said(Some(&text))
        });
        let key = match self.chat.access() {
            Access::Unknown => "asking",
            Access::Stored => "stored",
            Access::Missing(_) => "missing",
        };
        update!(key_state, key_state_changed, QString::from(key));
        let notice = match self.section {
            _ if self.not_saved => Some(NOT_SAVED.clone()),
            Section::Usual => None,
            Section::Chat => self.chat.key_line().filter(|_| settings.chats),
            Section::Memory => Some(self.memory_line()),
        };
        update!(notice, notice_changed, self.said(notice.as_ref()));

        update!(place_name, place_name_changed, name_of(self.place.as_ref()));
        let weather = self.weather.as_ref().filter(|w| w.is_fresh(now()));
        let sky = weather.map_or("", |weather| sky_name(weather.sky, weather.day));
        let page = weather.map(|weather| {
            let temp = weather.temp.round() as i32;
            let outside = self.said(Some(&weather.outlook()));
            (temp, outside, weather_rows(weather, now(), &self.language))
        });
        if let Some((temp, outside, (hours, facts, days))) = page {
            update!(outside_temp, outside_temp_changed, temp);
            update!(outside, outside_changed, outside);
            update!(weather_hours, weather_hours_changed, hours);
            update!(weather_facts, weather_facts_changed, facts);
            update!(weather_days, weather_days_changed, days);
        }
        // Last, so that the tab comes with everything in place
        update!(sky, sky_changed, QString::from(sky));
        let note = self.said(self.searched.as_ref());
        update!(search_note, search_note_changed, note);

        let vitals = self.vitals;
        let whole = |value: Option<f32>| value.map_or(-1, |v| v.round() as i32);
        let asleep = vitals.gpu == Some(Gpu::Asleep);
        if self.preparing {
            // While the bubble fades out it keeps what it said last
            let own = self.chatting.then(|| self.chat.line());
            // Whoever goes on chatting has heard it
            let asked = if self.chatting { self.chat.last() } else { 0 };
            let ringing = ringing.filter(|(rang, _)| asked * 1000 < *rang);
            let line = if self.not_saved {
                &NOT_SAVED
            } else if let Some((_, ringing)) = &ringing {
                ringing
            } else if let Some(own) = &own {
                own
            } else {
                let asking = self.settings_open.then_some(&ASKING);
                self.speech.line(asking.or(self.pet.aside()))
            };
            let tip = self.tips.line(now());
            let section = self.tips.section().filter(|_| tip.as_ref() == Some(line));
            let line = self.said(Some(line));
            // The bubble asks for it when the line changes
            let section = QString::from(section.unwrap_or_default());
            update!(tip_section, tip_section_changed, section);
            update!(line, line_changed, line);
            update!(cpu, cpu_changed, whole(vitals.cpu));
            update!(cpu_temp, cpu_temp_changed, whole(vitals.cpu_temp));
            update!(cpu_hot, cpu_hot_changed, self.hot.cpu);
            update!(gpu, gpu_changed, whole(vitals.gpu_load()));
            update!(gpu_temp, gpu_temp_changed, whole(vitals.gpu_temp()));
            update!(gpu_hot, gpu_hot_changed, self.hot.gpu);
            update!(gpu_asleep, gpu_asleep_changed, asleep);
            let label = vitals.gpu.map_or("GPU", Gpu::label);
            update!(gpu_label, gpu_label_changed, QString::from(label));
            let integrated = vitals.integrated;
            let load = whole(integrated.and_then(Gpu::load));
            update!(integrated, integrated_changed, load);
            let temp = whole(integrated.and_then(Gpu::temp));
            update!(integrated_temp, integrated_temp_changed, temp);
            update!(ram, ram_changed, whole(vitals.ram));
            let disk = vitals.disk;
            let room = self.said(disk.map(Disk::room).as_ref());
            update!(disk, disk_changed, whole(disk.map(Disk::percent)));
            update!(disk_room, disk_room_changed, room);
            let short = disk.is_some_and(Disk::is_short);
            update!(disk_short, disk_short_changed, short);
            update!(
                battery,
                battery_changed,
                whole(vitals.battery.map(|b| b.level))
            );
            let network = vitals.network.map(|flow| {
                let ways = self.trace.graphs().into_iter().zip([flow.down, flow.up]);
                list(ways.map(|(graph, bytes)| {
                    let (number, unit) = speed(bytes);
                    let (number, unit) = (self.language.say(&number), self.language.say(&unit));
                    format!("{graph}\t{number}\t{unit}")
                }))
            });
            update!(network, network_changed, network.unwrap_or_default());
            let fans = vitals.fans.iter().flatten().map(u32::to_string);
            update!(fans, fans_changed, list(fans));
        }
        let whispering = self.pet.is_whispering();
        let calling = self.pet.is_calling() && whispering;
        let id = self.timers.ringing().filter(|_| calling);
        let rests = id.is_some_and(|id| self.timers.offers_break(id));
        update!(calling_break, calling_break_changed, rests);
        let id = id.map_or_else(String::new, |id| id.to_string());
        update!(calling, calling_changed, QString::from(&id));
        if calling {
            update!(tip_section, tip_section_changed, QString::default());
            let words = self.said(called.as_ref());
            update!(whisper, whisper_changed, words);
        } else if whispering && !self.whispering {
            let pause = self.breaks.line().cloned();
            let section = self.tips.section().filter(|_| pause.is_none());
            let section = QString::from(section.unwrap_or_default());
            update!(tip_section, tip_section_changed, section);
            let words = self.said(pause.or_else(|| self.tips.line(now())).as_ref());
            update!(whisper, whisper_changed, words);
        }
        update!(whispering, whispering_changed, whispering);
        // Last, so that the bubble opens with everything in place
        update!(talking, talking_changed, self.pet.is_out());
        update!(held, held_changed, self.pet.is_held());
    }
}
/// `weather_hours`, `weather_facts` and `weather_days` for QML.
fn weather_rows(
    weather: &Weather,
    now: u64,
    words: &Words,
) -> (QStringList, QStringList, QStringList) {
    let hours = weather.columns(now).into_iter().map(|column| {
        let sky = sky_name(column.sky, column.day);
        let (hour, temp, chance) = (column.hour, column.temp.round() as i32, column.chance);
        format!("{hour}\t{sky}\t{temp}\t{chance}")
    });
    let facts = weather.facts(now).into_iter();
    let facts = facts.map(|(name, value)| format!("{}\t{}", words.say(&name), words.say(&value)));
    let week = weather.week(now);
    let days = week.iter().zip(blocks(week)).map(|(day, (from, to))| {
        // Sunday is 0, as in QML
        let weekday = (day.number + 4).rem_euclid(7);
        let sky = sky_name(day.sky, true);
        let (low, high) = (day.low.round() as i32, day.high.round() as i32);
        let chance = day.chance.map_or(-1, i32::from);
        format!("{weekday}\t{sky}\t{chance}\t{low}\t{high}\t{from}\t{to}")
    });
    (list(hours), list(facts), list(days))
}

/// `app_card` for QML.
fn rows(card: &Card, words: &Words) -> QStringList {
    static NUMBER: AtomicU64 = AtomicU64::new(0);
    let number = NUMBER.fetch_add(1, Ordering::Relaxed);
    let missing = match card.more {
        0 => String::new(),
        left => words.say(&more(left)),
    };
    lines(&format!("app-{number}"), card, &missing, picture)
}

fn picture(icon: &str) -> QString {
    ffi::icon_of(&QString::from(icon), ICON)
}

fn lines(
    id: &str,
    card: &Card,
    missing: &str,
    mut picture: impl FnMut(&str) -> QString,
) -> QStringList {
    let rows = card.rows.iter().map(|row| {
        // A service has none
        let picture = if row.icon.is_empty() && !row.amount.is_empty() {
            QString::default()
        } else {
            picture(&row.icon)
        };
        let usable = row.press != Press::Nothing;
        // A window can call itself anything
        let name = row.name.replace(char::is_control, " ");
        let Row { amount, share, .. } = row;
        format!("{name}\t{picture}\t{usable}\t{amount}\t{share}")
    });
    let first = format!("{id}\t{}\t{missing}", card.kind.name());
    list(std::iter::once(first).chain(rows))
}
