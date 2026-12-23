//! Takes readings in the background: temperatures all the time, everything while Peeko talks.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

use peekoro_core::vitals::Vitals;
use peekoro_system::Sampler;

/// The first full reading needs a moment to compare the CPU load with.
const FIRST: Duration = Duration::from_millis(400);
const TALKING: Duration = Duration::from_secs(1);
const WATCHING: Duration = Duration::from_secs(if cfg!(target_os = "linux") { 2 } else { 5 });

pub struct Reading {
    pub vitals: Vitals,
    /// Whether it holds everything, not just the temperatures.
    pub full: bool,
    /// Time since the reading before.
    pub elapsed: Duration,
}

pub struct Readings {
    talking: Arc<AtomicBool>,
    stopped: Arc<AtomicBool>,
    thread: Thread,
}

impl Readings {
    pub fn start(report: impl Fn(Reading) + Send + 'static) -> Self {
        let talking = Arc::new(AtomicBool::new(false));
        let stopped = Arc::new(AtomicBool::new(false));
        let (talk, stop) = (talking.clone(), stopped.clone());
        let handle = thread::spawn(move || {
            let mut sampler = Sampler::default();
            let mut full = false;
            let mut last = Instant::now();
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
                } else {
                    sampler.temperatures()
                };
                let pause = if full { TALKING } else { WATCHING };
                // Time in which the computer slept says nothing about heat
                let elapsed = last.elapsed().min(pause);
                last = Instant::now();
                report(Reading {
                    vitals,
                    full,
                    elapsed,
                });
                thread::park_timeout(pause);
            }
        });
        Self {
            talking,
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
}

impl Drop for Readings {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        self.thread.unpark();
    }
}
