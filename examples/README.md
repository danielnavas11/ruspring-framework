# Ruspring examples

Standalone examples that consume `ruspring` from the ruspring toolchain like an
external application. Each example lives in its own Cargo project in a
subdirectory and keeps its own `Cargo.lock`, `target/` and `[workspace]`, so it
does not inherit the library workspace.

Run each example from its own directory (its `rust-toolchain.toml` selects the
`ruspring` toolchain and its `.cargo/config.toml` the local registry):

```sh
cd examples/basic && cargo run
cd examples/controller && cargo run
cd examples/scheduling && cargo run
cd examples/scheduling-cron && cargo run
cd examples/spawn && cargo run
```

- [`basic`](basic/) — components, services, configuration, `#[inject]`,
  `#[bean]`, `post_construct` / `pre_destruct`, `.scan().eager()`, `shutdown`
  and the five logging levels.
- [`controller`](controller/) — web runtime on axum: injected
  `Arc<UserRepository>`, multiple routes, extractors, request scope, DTO
  validation, mapped errors and filters. The filter logs every request at a
  level that follows the HTTP status. Also has router tests.
- [`scheduling`](scheduling/) — `#[scheduled(fixed_rate = "1s")]` with an
  initial delay, `#[ruspring::scheduling] async fn main`, `ScheduledContext`
  and logs at several levels.
- [`scheduling-cron`](scheduling-cron/) — `#[scheduled(cron = "* * * * * *",
  zone = "UTC")]` firing every second, running until Ctrl-C, with logs at
  several levels.
- [`spawn`](spawn/) — `#[spawn]` runs async methods as background tokio tasks:
  fire-and-forget and awaited `JoinHandle`, `self: &Arc<Self>` receivers and
  logs at several levels.

The examples set `ruspring.log-level` in their `application.properties`;
`RUST_LOG` takes precedence, so `RUST_LOG=trace cargo run` shows every level
(including `TRACE`).

Add new examples as `examples/<name>/Cargo.toml`. The workspace root excludes
`examples/`, so each example is checked independently.