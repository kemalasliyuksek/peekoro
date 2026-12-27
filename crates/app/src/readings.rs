//! Takes readings in the background: temperatures all the time, everything while Peeko talks, and
//! in between a look at the memory, the disk and the battery. Who uses the most only when somebody asks.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

use peekoro_apps::Meter;
use peekoro_core::usage::{Part, Usage};
use peekoro_core::vitals::Vitals;
use peekoro_core::words::Language;
use peekoro_system::Sampler;

/// Who is wanted: the language for the names and the graphics card to look at as well.
pub type Wanted = (Language, Option<Part>);

/// The first full reading needs a moment to compare the CPU load with.
const FIRST: Duration = Duration::from_millis(400);
const TALKING: Duration = Duration::from_secs(1);
/// While Peeko sleeps on the panel, which may be all night.
const RESTING: Duration = Duration::from_secs(5);
const WATCHING: Duration = Duration::from_secs(if cfg!(target_os = "linux") { 2 } else { 5 });

/// Between two looks at the memory, the disk and the battery while nobody watches.
const SUPPLIES: Duration = Duration::from_secs(60);

pub struct Reading {
    pub vitals: Vitals,
    /// Whether it holds everything, not just the temperatures and sometimes a little more.
    pub full: bool,
    /// Time since the reading before.
    pub elapsed: Duration,
    /// Only while it is wanted. The first one has no loads yet.
    pub usage: Option<Usage>,
}

pub struct Readings {
    talking: Arc<AtomicBool>,
    resting: Arc<AtomicBool>,
    /// While it is wanted who uses the most.
    measured: Arc<Mutex<Option<Wanted>>>,
    stopped: Arc<AtomicBool>,
    thread: Thread,
}

impl Readings {
    pub fn start(report: impl Fn(Reading) + Send + 'static) -> Self {
        let talking = Arc::new(AtomicBool::new(false));
        let resting = Arc::new(AtomicBool::new(false));
        let stopped = Arc::new(AtomicBool::new(false));
        let measured = Arc::new(Mutex::new(None));
        let (talk, rest, stop) = (talking.clone(), resting.clone(), stopped.clone());
        let measure = measured.clone();
        let handle = thread::spawn(move || {
            let mut sampler = Sampler::default();
            let mut full = false;
            let mut last = Instant::now();
            let mut supplies: Option<Instant> = None;
            let mut meter: Option<Meter> = None;
            while !stop.load(Ordering::Acquire) {
                if talk.load(Ordering::Acquire) != full {
                    full = !full;
                    if full {
                        sampler.look_closely();
                        thread::park_timeout(FIRST);
                    } else {
                        sampler.look_away();
                    }
                }
                let vitals = if full {
                    sampler.sample()
                } else if supplies.is_none_or(|looked| looked.elapsed() >= SUPPLIES) {
                    supplies = Some(Instant::now());
                    let Vitals {
                        ram, disk, battery, ..
                    } = sampler.supplies();
                    Vitals {
                        ram,
                        disk,
                        battery,
                        ..sampler.temperatures()
                    }
                } else {
                    sampler.temperatures()
                };
                let pause = if full { TALKING } else { WATCHING };
                // Time in which the computer slept says nothing about heat, and one reading after a
                // long rest must not count as lasting heat
                let elapsed = last.elapsed().min(pause);
                last = Instant::now();
                let wanted = *measure.lock().unwrap_or_else(PoisonError::into_inner);
                let wanted = wanted.filter(|_| full);
                let card = wanted.and_then(|(_, card)| card);
                meter = wanted.map(|(language, _)| {
                    let same = meter.take().filter(|meter| meter.language() == language);
                    same.unwrap_or_else(|| Meter::new(language))
                });
                let graphics = card.and_then(|card| Some((card, sampler.graphics(card)?)));
                let begins = graphics.is_some();
                let usage = meter.as_mut().map(|meter| meter.look(graphics));
                // Somebody waits for the second look
                let known = |usage: &Usage| {
                    let card = card.filter(|_| begins);
                    usage.covers(Part::Cpu) && card.is_none_or(|card| usage.covers(card))
                };
                let first = usage.as_ref().is_some_and(|usage| !known(usage));
                report(Reading {
                    vitals,
                    full,
                    elapsed,
                    usage,
                });
                let rests = full && meter.is_none() && rest.load(Ordering::Acquire);
                thread::park_timeout(match (first, rests) {
                    (true, _) => FIRST,
                    (_, true) => RESTING,
                    _ => pause,
                });
            }
        });
        Self {
            talking,
            resting,
            measured,
            stopped,
            thread: handle.thread().clone(),
        }
    }

    /// Starts or stops reading everything.
    pub fn set_talking(&self, talking: bool) {
        if self.talking.swap(talking, Ordering::AcqRel) != talking {
            self.thread.unpark();
        }
    }

    /// Reads everything less often, or again as often as usual.
    pub fn set_resting(&self, resting: bool) {
        if self.resting.swap(resting, Ordering::AcqRel) && !resting {
            self.thread.unpark();
        }
    }

    /// Starts or stops looking at who uses the most.
    pub fn set_measured(&self, wanted: Option<Wanted>) {
        let mut measured = self.measured.lock().unwrap_or_else(PoisonError::into_inner);
        let card = |wanted: Option<Wanted>| wanted.and_then(|(_, card)| card);
        let other = card(wanted).is_some() && card(wanted) != card(*measured);
        let starts = measured.is_none() && wanted.is_some() || other;
        *measured = wanted;
        drop(measured);
        if starts {
            self.thread.unpark();
        }
    }
}

impl Drop for Readings {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        self.thread.unpark();
    }
}
