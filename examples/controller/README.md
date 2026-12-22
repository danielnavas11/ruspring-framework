# Controller example

Standalone axum controller using Ruspring constructor injection and the web
runtime.

```sh
cd examples/controller
cargo run
```

Then:

```sh
curl http://127.0.0.1:3000/users
# ["Daniel","Ada","Grace"]
```

Logging: the `AccessLogFilter` logs every request at a level that follows the
HTTP status (`info` for 2xx/3xx, `warn` for 4xx, `error` for 5xx), plus a
`trace` line on entry and a `debug` line with repository details.
`application.properties` sets `ruspring.log-level=debug`; `RUST_LOG` takes
precedence (`RUST_LOG=ruspring::app=trace cargo run` shows everything from the
application).

## Routes

| Method | Path | What it shows |
| --- | --- | --- |
| `GET` | `/users` | Controller-level route `#[controller(get = "/users")]` with injected `Arc<UserRepository>` and `Json` response |
| `GET` | `/request-id` | Request scope: `#[controller(scope = request)]` + `#[component(scope = request)]`; a new id per request |
| `GET` | `/multi` | Per-method route on a controller with no controller-level route |
| `GET` | `/multi/id/{id}` | axum `Path` extractor |
| `GET` | `/multi/search?q=...` | axum `Query` extractor |
| `POST` | `/multi/bulk` | `Json<Vec<String>>` request DTO |
| `POST` | `/multi/validated` | `Validated<CreateUser>`; invalid payloads return `422` |
| `GET` | `/multi/missing` | `WebResult` + `WebError::not_found` → mapped `404` |

## What it demonstrates

- `#[controller]` registers a controller component; routed controllers use
  `scope = singleton` (default) or `scope = request` (`prototype` is
  rejected).
- Multiple routes per controller, controller-level routes coexisting with
  per-method `#[get]`, `#[post]`, … routes.
- Handler extractors after `&self` (`Path`, `Query`, `Json`, …), sync and
  async handlers, and any axum `IntoResponse` return type.
- Constructor injection: the generated handler state is `Arc<Self>`, and
  controller constructors receive `Arc<UserRepository>`.
- Request DTOs and validation: implement `Validate` and use `Validated`,
  `ValidatedQuery` or `ValidatedForm`.
- Exception mapping: `WebError` has status constructors (`bad_request`,
  `not_found`, `internal`, …); `IntoWebError` is the extension point for
  application error types.
- Middleware and filters: `#[filter]` declares an injected singleton with
  `async fn handle(&self, request, next)`; `AccessLogFilter` injects
  `Arc<UserRepository>` and adds `x-ruspring: on` and `x-user-count: 3`.
  `#[filter(order = N)]` controls ordering (lower runs first),
  `WebBuilder::filter` / `layer` add middleware manually, and
  `#[controller(filter = ...)]` adds controller-level middleware.
- `#[ruspring::web(port = 3000)] async fn main() {}` creates tokio, scans
  components, builds an eager context, binds `127.0.0.1:3000`, serves until
  `ctrl-c`, then runs shutdown. Use `address = "0.0.0.0:3000"` for another bind
  address, or bare `#[ruspring::web]` with `ruspring.web.host` /
  `ruspring.web.port` in `application.properties`.
- A single dependency: the `ruspring` toolchain already includes the `web`
  runtime, which re-exports `axum`, `serde`, `tokio` and `tower`; no separate
  axum/tokio/serde/tower dependencies are needed. The `ruspring-web` facade
  remains available for web-focused projects.

Raw router vs. filtered router:

```rust
let raw = ruspring::web::router(&context)?;          // controller routes only
let filtered = WebBuilder::new(&context)?.router();  // + #[filter] middleware
```

## Tests

The example's tests cover multiple routes and extractors, JSON request DTOs,
request scope, validation, exception mapping and filters:

```sh
cd examples/controller
cargo test
```
