//! Scheduled component example.
//!
//! Runs until Ctrl-C: the fixed-rate task keeps firing every second and logs
//! at several levels.
#[cfg(not(rust_analyzer))]
extern crate ruspring;
#[cfg(rust_analyzer)]
extern crate ruspring_dev as ruspring;

use std::sync::atomic::{AtomicUsize, Ordering};

use ruspring::logging;
use ruspring::prelude::*;

struct Heartbeat {
    ticks: AtomicUsize,
}

#[component]
impl Heartbeat {
    fn new() -> Self {
        Self {
            ticks: AtomicUsize::new(0),
        }
    }

    #[scheduled(fixed_rate = "1s", initial_delay = "1s")]
    fn tick(&self) {
        let tick = self.ticks.fetch_add(1, Ordering::SeqCst) + 1;

        logging::trace!("tick {tick}: start");
        logging::debug!("tick {tick}: heartbeat processed");
        logging::info!("heartbeat {tick}");

        if tick % 3 == 0 {
            logging::warn!("tick {tick}: slow task (simulated)");
        }

        if tick % 5 == 0 {
            logging::error!("tick {tick}: simulated failure");
        }
    }
}

#[ruspring::scheduling]
async fn main(context: ScheduledContext) {
    logging::info!("{} scheduled task(s); Ctrl-C to stop", context.len());
}
