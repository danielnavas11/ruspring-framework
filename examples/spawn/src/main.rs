//! `#[spawn]`: `async` methods that run as background tokio tasks.
//!
//! `#[ruspring::web]` without a port only provides the tokio runtime, logging
//! and the `ApplicationContext`: no HTTP server is started.
#[cfg(not(rust_analyzer))]
extern crate ruspring;
#[cfg(rust_analyzer)]
extern crate ruspring_dev as ruspring;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ruspring::logging;
use ruspring::prelude::*;

struct Mailer {
    sent: AtomicUsize,
}

#[service]
impl Mailer {
    #[inject]
    fn new() -> Self {
        Self {
            sent: AtomicUsize::new(0),
        }
    }

    /// `self: &Arc<Self>`: the macro clones the `Arc` for the task, so the
    /// caller keeps its own. The method returns `JoinHandle<String>`.
    #[spawn]
    async fn send(self: &Arc<Self>, to: String) -> String {
        self.sent.fetch_add(1, Ordering::SeqCst);
        logging::info!("sending mail to {to} in the background");
        format!("mail sent to {to}")
    }

    fn sent(&self) -> usize {
        self.sent.load(Ordering::SeqCst)
    }
}

#[ruspring::web]
async fn main(context: ApplicationContext) -> Result<(), BoxError> {
    let mailer: Arc<Mailer> = context.get()?;

    // Fire-and-forget: the handle is ignored while the task runs.
    let background = mailer.send("ada@example.com".to_owned());

    // The handle can also be awaited to get the result.
    let result = mailer.send("grace@example.com".to_owned()).await?;
    logging::info!("{result}");

    // The runtime shuts down when `main` returns, so we await the "detached"
    // task to avoid cancelling it midway.
    logging::info!("{}", background.await?);

    logging::info!("mails processed: {}", mailer.sent());

    Ok(())
}
