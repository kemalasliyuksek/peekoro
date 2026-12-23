//! Takes readings in the background while Peeko talks.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, Thread};
use std::time::Duration;

use peekoro_core::vitals::Vitals;
use peekoro_system::Sampler;

/// The first reading needs a moment to compare the CPU load with.
const FIRST: Duration = Duration::from_millis(400);
pub const INTERVAL: Duration = Duration::from_secs(1);

/// Stops, and lets go of the graphics card, when dropped.
pub struct Readings {
    stopped: Arc<AtomicBool>,
    thread: Thread,
}

impl Readings {
    pub fn start(report: impl Fn(Vitals) + Send + 'static) -> Self {
        let stopped = Arc::new(AtomicBool::new(false));
        let stop = stopped.clone();
        let handle = thread::spawn(move || {
            let mut sampler = Sampler::default();
            thread::park_timeout(FIRST);
            while !stop.load(Ordering::Acquire) {
                report(sampler.sample());
                thread::park_timeout(INTERVAL);
            }
        });
        Self {
            stopped,
            thread: handle.thread().clone(),
        }
    }
}

impl Drop for Readings {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        self.thread.unpark();
    }
}
