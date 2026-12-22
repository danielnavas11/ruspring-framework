# Ruspring basic example

Standalone Rust application that consumes `ruspring` from the ruspring
toolchain, the same way any external app would.

```sh
cd examples/basic
cargo run
```

What it shows:

- `#[component]` on `Clock` with a plain `new` constructor.
- `#[configuration]` + `#[bean]` producing a `Suffix` bean.
- `#[service]` + `#[inject]` constructor injection for `GreetingService`
  (`Arc<Clock>` and `Arc<Suffix>`).
- `#[post_construct]` and `#[pre_destruct]` lifecycle hooks.
- `ApplicationContext::builder().scan().eager().build()`, explicit
  `context.get::<GreetingService>()`, and `context.shutdown()`.
- `ruspring::logging`: `logging::init()` in a plain `main`, then `trace!`,
  `debug!`, `info!`, `warn!` and `error!` with `format!`-style arguments.

`application.properties` sets `ruspring.log-level=trace`, so every level is
visible; `RUST_LOG` takes precedence (`RUST_LOG=info cargo run` hides `TRACE`
and `DEBUG`).

Expected output (the clock date is hardcoded in the example; framework logs
are omitted):

```text
TRACE ruspring::app : building the application context
DEBUG ruspring::app : context ready with 4 beans
INFO  ruspring::app : [lifecycle] GreetingService ready (clock: 2026-12-07)
TRACE ruspring::app : TRACE: fine detail, usually hidden
DEBUG ruspring::app : DEBUG: useful detail during development
INFO  ruspring::app : INFO: normal event
WARN  ruspring::app : WARN: something unexpected but recoverable
ERROR ruspring::app : ERROR: simulated failure
INFO  ruspring::app : Hello, Daniel. Today is 2026-12-07!!
INFO  ruspring::app : [lifecycle] GreetingService closed
```
