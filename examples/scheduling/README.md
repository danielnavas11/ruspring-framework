# Scheduling example

Standalone application showing scheduling on a Ruspring component.

```sh
cd examples/scheduling
cargo run
```

What it shows:

- `#[component]` on `Heartbeat` with a plain `new` constructor.
- `#[scheduled(fixed_rate = "1s", initial_delay = "1s")]` on a `&self`
  method: the first run happens after one second, then once per second,
  measured between starts.
- Logs at every level from the scheduled method: `trace` on each start,
  `debug` after processing, `info` for the heartbeat, `warn` every third tick
  and `error` every fifth tick.
- `#[ruspring::scheduling] async fn main(context: ScheduledContext)`: the
  macro scans an eager `ApplicationContext`, starts the scheduled tasks and
  handles `SIGINT` / `SIGTERM`. The task keeps running until Ctrl-C.

`application.properties` sets `ruspring.log-level=debug`; `RUST_LOG` takes
precedence (`RUST_LOG=trace cargo run` also shows the `TRACE` lines).

Expected output (repeating once per second until Ctrl-C, framework logs
omitted):

```text
INFO  ruspring::app : 1 scheduled task(s); Ctrl-C to stop
DEBUG ruspring::app : tick 1: heartbeat processed
INFO  ruspring::app : heartbeat 1
DEBUG ruspring::app : tick 3: heartbeat processed
INFO  ruspring::app : heartbeat 3
WARN  ruspring::app : tick 3: slow task (simulated)
ERROR ruspring::app : tick 5: simulated failure
```

Duration strings accept `ns`, `us`, `ms`, `s`, `m`, `h`, `d` or an integer of
milliseconds. Triggers can be combined and repeated (`fixed_rate`,
`fixed_delay`, `initial_delay`; aliases `fixedRate`, `fixedDelay`,
`initialDelay`); a schedule with only `initial_delay` runs once. Methods may
be sync or async and return `()` or `Result<(), E>`. See the
`scheduling-cron` example for cron expressions with a time zone.
