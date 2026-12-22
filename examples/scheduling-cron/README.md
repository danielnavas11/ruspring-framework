# Scheduling cron example

Standalone application showing cron scheduling with a time zone.

```sh
cd examples/scheduling-cron
cargo run
```

What it shows:

- `#[scheduled(cron = "* * * * * *", zone = "UTC")]`: six fields (second,
  minute, hour, day-of-month, month, day-of-week), firing every second, in the
  `UTC` time zone (IANA names such as `America/Argentina/Buenos_Aires` also
  work; the default is UTC).
- Logs at every level from the scheduled method: `trace` on each start,
  `debug` after evaluating the expression, `info` for the run, `warn` every
  third run and `error` every fifth run.
- `#[ruspring::scheduling] async fn main(context: ScheduledContext)` starts
  the tasks and shuts everything down on Ctrl-C.

`application.properties` sets `ruspring.log-level=debug`; `RUST_LOG` takes
precedence (`RUST_LOG=trace cargo run` also shows the `TRACE` lines).

`cron` cannot be combined with `fixed_rate`, `fixed_delay` or `initial_delay`
on the same schedule.
