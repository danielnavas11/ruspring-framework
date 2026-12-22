//! Standalone example consuming `ruspring` from the ruspring toolchain.
#[cfg(not(rust_analyzer))]
extern crate ruspring;
#[cfg(rust_analyzer)]
extern crate ruspring_dev as ruspring;

use std::sync::Arc;

use ruspring::prelude::*;

struct Clock;

impl Clock {
    fn today(&self) -> &'static str {
        "2026-12-07"
    }
}

#[component]
impl Clock {
    fn new() -> Self {
        Self
    }
}

struct Suffix(&'static str);

struct AppConfiguration;

#[configuration]
impl AppConfiguration {
    #[bean]
    fn suffix() -> Suffix {
        Suffix("!!")
    }
}

struct GreetingService {
    clock: Arc<Clock>,
    suffix: Arc<Suffix>,
}

impl GreetingService {
    fn greet(&self, name: &str) -> String {
        format!(
            "Hello, {name}. Today is {}{}",
            self.clock.today(),
            self.suffix.0
        )
    }
}

#[service]
impl GreetingService {
    #[inject]
    fn new(clock: Arc<Clock>, suffix: Arc<Suffix>) -> Self {
        Self { clock, suffix }
    }

    #[post_construct]
    fn ready(&self) {
        ruspring::logging::info!(
            "[lifecycle] GreetingService ready (clock: {})",
            self.clock.today()
        );
    }

    #[pre_destruct]
    fn closed(&self) {
        ruspring::logging::info!("[lifecycle] GreetingService closed");
    }
}

fn main() -> Result<(), BoxError> {
    // A plain `main` does not install the subscriber: it must be initialized.
    ruspring::logging::init()?;

    ruspring::logging::trace!("building the application context");
    let context = ApplicationContext::builder().scan().eager().build()?;
    ruspring::logging::debug!("context ready with {} beans", context.len());

    // The five levels: visible according to `ruspring.log-level` or `RUST_LOG`.
    ruspring::logging::trace!("TRACE: fine detail, usually hidden");
    ruspring::logging::debug!("DEBUG: useful detail during development");
    ruspring::logging::info!("INFO: normal event");
    ruspring::logging::warn!("WARN: something unexpected but recoverable");
    ruspring::logging::error!("ERROR: simulated failure");

    let service: Arc<GreetingService> = context.get()?;
    ruspring::logging::info!("{}", service.greet("Daniel"));

    context.shutdown()?;

    Ok(())
}
