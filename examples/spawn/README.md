# Spawn example

Standalone application showing `#[spawn]`, the Spring `@Async` analogue: an
`async` method runs as a background tokio task instead of being awaited by the
caller.

```sh
cd examples/spawn
cargo run
```

What it shows:

- `#[spawn]` on `Mailer::send`, a method with a `self: &Arc<Self>` receiver.
  The macro clones the `Arc` for the task, so the caller keeps its own value.
- The generated method is synchronous and returns
  `ruspring::task::JoinHandle<String>`:
  - fire-and-forget: the handle is dropped while the task keeps running;
  - awaited: `handle.await?` yields the method result.
- The background method runs on another tokio worker thread (watch the thread
  name in the log lines).
- Logs at every level: `trace`, `debug`, `info`, `warn` and `error`.
- `#[ruspring::web]` without a port only provides the tokio runtime, logging
  and the `ApplicationContext`; no HTTP server is started.

`application.properties` sets `ruspring.log-level=debug`; `RUST_LOG` takes
precedence (`RUST_LOG=trace cargo run` also shows the `TRACE` line).

Expected output (framework logs omitted):

```text
DEBUG ruspring::app : DEBUG: useful detail during development
INFO  ruspring::app : INFO: normal event
WARN  ruspring::app : WARN: something unexpected but recoverable
ERROR ruspring::app : ERROR: simulated failure
INFO  ruspring::app : sending mail to ada@example.com in the background
INFO  ruspring::app : sending mail to grace@example.com in the background
INFO  ruspring::app : mail sent to grace@example.com
INFO  ruspring::app : mail sent to ada@example.com
INFO  ruspring::app : mails processed: 2
```

The example needs a toolchain packaged with the `async` feature
(`FEATURES="...,async" ./package_toolchain.sh`).
