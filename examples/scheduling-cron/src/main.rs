//! Cron-scheduled component example.
//!
//! Runs until Ctrl-C: the scheduled task keeps firing every second and logs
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

    #[scheduled(cron = "* * * * * *", zone = "UTC")]
    fn every_second(&self) {
        let tick = self.ticks.fetch_add(1, Ordering::SeqCst) + 1;

        logging::trace!("cron {tick}: start");
        logging::debug!("cron {tick}: expression evaluated");
        logging::info!("every-second {tick}");

        if tick % 3 == 0 {
            logging::warn!("cron {tick}: slow execution (simulated)");
        }

        if tick % 5 == 0 {
            logging::error!("cron {tick}: simulated failure");
        }
    }
}

#[ruspring::scheduling]
async fn main(context: ScheduledContext) {
    logging::info!("{} scheduled task(s); Ctrl-C to stop", context.len());
}
