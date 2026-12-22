# Ruspring

A Spring-inspired IoC/DI container for Rust, designed to stay idiomatic while
offering a familiar annotation-driven API. Constructor injection, procedural
macros, typed configuration, a web runtime on axum, scheduling and SQLx data
access all live in one framework.

> **Status:** pre-1.0 (`0.1.0`). The DI container, procedural macros, typed
> configuration, web runtime, actuator, scheduling (fixed rate, fixed delay and
> cron), in-memory caching and SQLx data access are implemented.

## Crates

| Crate | Role |
| --- | --- |
| `ruspring` | Container, macros re-export, config, web, scheduling and data modules |
| `ruspring-macros` | Procedural macros, re-exported by `ruspring` |
| `ruspring-web` | Web-focused facade re-exporting `ruspring` with the `web` runtime |
| `ruspring-data` | Thin alias re-exporting `ruspring::data` |

Applications normally depend on `ruspring` only.

## Installing

### With the ruspring toolchain

The framework is distributed as a Rust toolchain that already contains the
compiled `ruspring` runtime in its sysroot. Download the asset for your Rust
version and platform from the releases and link it with rustup:

```sh
./link_toolchain.sh ruspring-toolchain-1.100.0-aarch64-apple-darwin.tar.gz
```

The application does not declare `ruspring` as a dependency:

```toml
# rust-toolchain.toml
[toolchain]
channel = "ruspring"
```

```rust
// src/main.rs
#[cfg(not(rust_analyzer))]
extern crate ruspring;
#[cfg(rust_analyzer)]
extern crate ruspring_dev as ruspring;
```

The `cargo ruspring init` subcommand configures a project: it writes the
registry entry, creates `rust-toolchain.toml` and adds the development stub
dependency.

### Development

During development, use a registry dependency:

```toml
[dependencies]
ruspring-dev = { version = "0.1", registry = "ruspring" }
```

No feature is enabled by default:

| Feature | Adds |
| --- | --- |
| `tracing` | `tracing` events while scanning, building beans and running hooks; `ruspring.log-level` support; `ruspring::logging` |
| `web` | axum web runtime: `#[ruspring::web]`, routed controllers, request scope, validation, error mapping, filters, re-exports of `axum`, `serde`, `tokio` and `tower` |
| `actuator` | Implies `web` + `tracing`; adds health, info and metrics routes with request IDs and latency |
| `scheduling` | `#[scheduled]`, `#[ruspring::scheduling]`, `ruspring::scheduling` |
| `cache` | In-memory named caches, `#[cacheable]`, `ruspring::cache`, `ruspring.cache.*` configuration |
| `async` | `#[spawn]` for background tasks, `ruspring::task` (`spawn`, `JoinHandle`) |
| `data` | SQLx `Any` repositories, `#[transactional]`, pagination, datasource auto-configuration; implies `tracing` |

## A example application

The example application serves a `GET /users` endpoint backed by
PostgreSQL.

Extructure;

```text
src/
  main.rs
  user_repo.rs
  user_service.rs
  user_controller.rs
application.properties
.env
```

### Entry point (main.rs)

```rust
#[cfg(not(rust_analyzer))]
extern crate ruspring;
#[cfg(rust_analyzer)]
extern crate ruspring_dev as ruspring;

mod user_controller;
mod user_repo;
mod user_service;

#[ruspring::web]
async fn main() {}
or
#[ruspring::web(host=0.0.0.0, port=8080)]
async fn main() {}
```

`#[ruspring::web]` creates the tokio runtime, scans and builds an eager
application context, serves HTTP and handles shutdown. `main` can stay empty:
host and port come from `application.properties`.

### Entity and repository (user_repo.rs)

```rust
use ruspring::prelude::*;
use ruspring::web::serde::Serialize;

#[entity(name = "users")]
#[derive(Clone, Debug, Serialize)]
#[serde(crate = "ruspring::web::serde")]
pub struct User {
    #[pk]
    #[column(name = "id")]
    id: i32,
    #[column(name = "email")]
    email: String,
    #[column(name = "accountnumber")]
    accountnumber: String,
}

impl UserRepository {
    // custom methods
}
```

`#[entity]` reads the table name and the `#[pk]` / `#[column]` annotations and
generates:

- `impl Entity for User` (`Id`, `TABLE`, `PRIMARY_KEY`, `COLUMNS`),
- `impl FromRow` for SQLx,
- a `UserRepository` component registered in the container with `find_all`,
  `find_by_<column>`, `find`, `save`, `update` and `delete`,
- `db()`, which exposes the underlying `Arc<SqlxRepository>`.

A second `impl UserRepository` block adds custom queries:

```rust
impl UserRepository {
    async fn find_by_domain(&self, domain: &str) -> ruspring::data::SqlxResult<Vec<User>> {
        self.db()
            .query_as_with_params::<User>(
                "SELECT id, email, accountnumber FROM users WHERE email LIKE ?",
                (format!("%{domain}"),),
            )
            .await
    }
}
```

### Service (user_service.rs)

```rust
use std::sync::Arc;

use crate::user_repo::{User, UserRepository};
use ruspring::prelude::*;

pub(crate) struct UserService {
    repository: Arc<UserRepository>,
}

#[service]
impl UserService {
    #[inject]
    fn new(repository: Arc<UserRepository>) -> Self {
        Self { repository }
    }

    pub async fn list_users(&self) -> Vec<User> {
        self.repository.find_all().await.expect("query")
    }
}
```

`#[service]` is an alias of `#[component]`: it registers the type and its
constructor. `#[inject]` marks the constructor and resolves each `Arc<T>`
argument from the container.

### Controller (user_controller.rs)

```rust
use std::sync::Arc;

use crate::{user_repo, user_service};
use ruspring::prelude::*;
use ruspring::web::axum::Json;
use user_repo::User;
use user_service::UserService;

struct UserController {
    user_service: Arc<UserService>,
}

#[controller(get = "/users")]
impl UserController {
    #[inject]
    fn new(user_service: Arc<UserService>) -> Self {
        Self { user_service }
    }

    /// Handler called for `GET /users`.
    async fn list_users(&self) -> Json<Vec<User>> {
        Json(self.user_service.list_users().await)
    }
}
```

`#[controller(get = "/users")]` maps `GET /users` to the first handler of the
impl block. Handlers may be sync or async, can take axum extractors and return
any `IntoResponse`.

### Configuration

```properties
# application.properties
# Web Server
ruspring.web.host=${HOST}
ruspring.web.port=${PORT}

# Actuator
ruspring.web.actuator.base-path=/

# App Level or RUST_LOG is read
ruspring.log-level=${LOG_LEVEL}

# Database config
ruspring.datasource.driver=postgres
ruspring.datasource.host=${DATABASE_HOST}
ruspring.datasource.port=${DATABASE_PORT}
ruspring.datasource.database=${DATABASE_NAME}
ruspring.datasource.username=${DATABASE_USERNAME}
ruspring.datasource.password=${DATABASE_PASSWORD}
ruspring.datasource.max-connections=10
ruspring.datasource.min-connections=1
```

Values may reference environment variables: `${NAME}` is replaced with the
variable's value and `${NAME:default}` falls back to `default` when unset or
empty. `.env` files are loaded with `dotenvy` first, without overriding
variables that are already set:

```dotenv
HOST=127.0.0.1
PORT=3000
LOG_LEVEL=debug
DATABASE_HOST=localhost
DATABASE_PORT=5432
DATABASE_NAME=db
DATABASE_USERNAME=user
DATABASE_PASSWORD=secret
```

## Logging

Logging uses `tracing` and the console format:

```text
2026-12-15T10:18:33.946-03:00 DEBUG ruspring::web :
http_request{request_id=request-1 method=GET path=/users status=200}:
request finished status=200 elapsed=5.271958ms elapsed_secs=0.005271958
```

The maximum level is resolved in this order:

1. `RUST_LOG`, when set and non-empty. Full `EnvFilter` syntax is accepted, for
   example `RUST_LOG=debug` or `RUST_LOG=ruspring=debug,sqlx=warn`.
2. `ruspring.log-level` from `application.properties`
   (`trace`, `debug`, `info`, `warn`, `error` or `off`, case-insensitive).
3. `info` by default.

An application-installed subscriber wins over the framework's.

Application code logs through `ruspring::logging`, with `format!`-style
arguments:

```rust
use ruspring::logging;

logging::info!("server started on {}", "127.0.0.1:3000");
```

The macros `logging::{trace, debug, info, warn, error}!` emit on the
`ruspring::app` target: `RUST_LOG=ruspring=debug` enables them, and
`RUST_LOG=ruspring::app=debug` targets only application messages.

## Web runtime

```rust
#[cfg(not(rust_analyzer))]
extern crate ruspring;
#[cfg(rust_analyzer)]
extern crate ruspring_dev as ruspring;

use ruspring::prelude::*;
use ruspring::web::axum;

struct HelloController;

#[controller]
impl HelloController {
    fn new() -> Self {
        Self
    }

    #[get("/hello/{name}")]
    fn greet(&self, axum::extract::Path(name): axum::extract::Path<String>) -> String {
        format!("hello, {name}")
    }
}

#[ruspring::web(port = 3000)]
async fn main() {}
```

- `#[controller]` registers a controller component. Routes can be declared at
  the controller level (`#[controller(get = "/users")]`) or per method
  (`#[get(...)]`, `#[post(...)]`, `#[put]`, `#[patch]`, `#[delete]`, `#[head]`,
  `#[options]`, `#[trace]`, `#[connect]`). A controller may declare several
  routes.
- `#[controller(scope = request)]` gives one bean per HTTP request
  (`Scope::Request`), with per-request lifecycle hooks.
- Validation: implement `Validate` and use `Validated`, `ValidatedQuery` or
  `ValidatedForm`; invalid payloads return `422 Unprocessable Entity`.
- Error mapping: `WebError`, `WebResult`, `IntoWebError`; handlers can return
  `Result<T, E>` where `E: IntoResponse`.
- Filters: `#[filter(order = N)]` on an injected singleton with
  `async fn handle(&self, request, next)`. Lower `order` runs first.
  `WebBuilder::filter` and `WebBuilder::layer` add middleware, and
  `#[controller(filter = ...)]` adds controller-level middleware.
- `ruspring::web::router(&context)` builds the raw controller router;
  `WebBuilder::new(&context)` adds filters and actuator routes, and
  `.router()` returns the final axum `Router`.
- `#[ruspring::web]` accepts `port = 3000`, `address = "127.0.0.1:3000"`, or
  falls back to `ruspring.web.host` / `ruspring.web.port` and then
  `127.0.0.1:3000`.
- `ruspring::web` re-exports `axum`, `serde`, `tokio` and `tower`, so a single
  `ruspring` dependency is enough for most web apps.

### Actuator

With the `actuator` feature:

- `GET /actuator/health` returns `{ "status": "UP" }`.
- `GET /actuator/info` returns `{}`.
- `GET /actuator/metrics` returns counters (`requests_total`,
  `requests_completed`, `requests_failed`, `requests_in_flight`) and latency
  (`request_duration_millis_total`, `request_duration_millis_max`).
- Responses carry `x-request-id`, propagated or generated; requests emit
  `tracing` events with method, path, request ID, status and latency.
- `ruspring.web.actuator.base-path` changes the prefix; with `/` the routes are
  `GET /health`, `GET /info` and `GET /metrics`.

## Scheduling

```rust
#[cfg(not(rust_analyzer))]
extern crate ruspring;
#[cfg(rust_analyzer)]
extern crate ruspring_dev as ruspring;

use ruspring::prelude::*;

struct Heartbeat;

#[component]
impl Heartbeat {
    fn new() -> Self {
        Self
    }

    #[scheduled(fixed_rate = "1s", initial_delay = "1s")]
    fn tick(&self) {
        println!("heartbeat");
    }
}

#[ruspring::scheduling]
async fn main(context: ScheduledContext) {
    println!("{} scheduled task(s); press Ctrl-C to stop", context.len());
}
```

- `#[scheduled(...)]` on `&self` methods of registered components; repeatable.
  Triggers: `fixed_rate`, `fixed_delay`, `initial_delay` (aliases `fixedRate`,
  `fixedDelay`, `initialDelay`). A schedule with only `initial_delay` runs once.
- `fixed_rate` measures each period from the start of that execution;
  `fixed_delay` measures after completion. Durations accept `ns`, `us`, `ms`,
  `s`, `m`, `h`, `d` or an integer of milliseconds.
- `cron = "0 30 10 * * MON-FRI"` uses six fields (second, minute, hour,
  day-of-month, month, day-of-week). `zone = "America/Argentina/Buenos_Aires"`
  selects an IANA time zone; the default is UTC. `cron` cannot be combined with
  `fixed_rate`, `fixed_delay` or `initial_delay`.
- Methods may be sync or async and return `()` or `Result<(), E>`.

## Caching

```rust
use std::sync::Arc;

use ruspring::cache::CacheManager;
use ruspring::prelude::*;

struct UserService {
    repository: Arc<UserRepository>,
    cache: Arc<CacheManager>,
}

#[service]
impl UserService {
    #[inject]
    fn new(repository: Arc<UserRepository>, cache: Arc<CacheManager>) -> Self {
        Self { repository, cache }
    }

    #[cacheable(cache = "users")]
    async fn list_users(&self) -> Vec<User> {
        self.repository.find_all().await.expect("query")
    }
}
```

- `CacheManager` is registered automatically in every application context;
  inject `Arc<CacheManager>` and annotate `&self` methods with
  `#[cacheable(cache = "name")]`.
- The default key hashes the method and its arguments; `key = <expr>` uses a
  custom expression instead (any `Hash` value).
- `condition = <expr>` decides before the call whether the cache is used;
  `unless = <expr>` decides after it whether the result is stored (`result` is
  a reference to the value that would be cached).
- The return type must be `Clone + Send + Sync + 'static`, directly or as the
  `Ok` type of a literal `Result<T, E>`; only `Ok` values are cached.
- `manager = "field"` selects another field than the default `cache`.
- `application.properties`: `ruspring.cache.ttl` / `ruspring.cache.max-size`
  for every cache, and `ruspring.cache.<name>.ttl` /
  `ruspring.cache.<name>.max-size` per cache. Durations accept `500ms`, `5s`,
  `1m`, `1h`, `1d`, milliseconds, or `none`; `max-size` evicts the least
  recently used entry first.
- Invalidate with `Cache::evict(key)`, `Cache::clear()` or
  `CacheManager::clear()`.

## Background tasks

```rust
use std::sync::Arc;

use ruspring::prelude::*;

struct Mailer;

#[service]
impl Mailer {
    #[inject]
    fn new() -> Self {
        Self
    }

    #[spawn]
    async fn send(self: &Arc<Self>, to: String) {
        // Runs in the background; the caller does not wait.
    }
}
```

- `#[spawn]` runs an async method as a tokio task instead of awaiting it.
- The receiver must not be borrowed: `self: &Arc<Self>` (the macro clones the
  `Arc`), `self: Arc<Self>`, another owned receiver, or no receiver.
- Receiver, arguments and return type must be `Send + 'static`.
- The generated method is synchronous and returns `ruspring::task::JoinHandle<T>`:
  ignore it for fire-and-forget or await it (`handle.await??` for a `Result`).
- Spawning needs a tokio runtime, so call it from a web handler, a scheduled
  task or `#[tokio::main]`.

## Data access

```rust
#[cfg(not(rust_analyzer))]
extern crate ruspring;
#[cfg(rust_analyzer)]
extern crate ruspring_dev as ruspring;

use std::sync::Arc;

use ruspring::prelude::*;
use ruspring::data::SqlxRepository;

struct MetricsRepository {
    db: Arc<SqlxRepository>,
}

#[repository]
impl MetricsRepository {
    #[inject]
    fn new(db: Arc<SqlxRepository>) -> Self {
        Self { db }
    }

    #[transactional]
    async fn count(&self) -> Result<i64, ruspring::data::sqlx::Error> {
        self.db.scalar("SELECT COUNT(*) FROM users").await
    }
}
```

- `SqlxRepository` wraps a `sqlx::AnyPool`: `execute`, `execute_with_args`,
  `query`, `query_as`, `query_as_with_args`, `query_as_with_params`, `scalar`,
  `paginate` and `transaction`. `query_as_with_params` takes a tuple such as
  `("Ada", 0i64)` or a prebuilt `AnyArguments`; `arguments` and `bind` build
  `AnyArguments`.
- `#[transactional]` runs an async `&self` method returning `Result<T, E>` with
  `E: From<sqlx::Error>` inside a Spring **REQUIRED** transaction: nested calls
  share the ambient transaction, `Ok` commits and `Err` rolls back.
- `Page<T>`, `PageRequest`, `Sort` and `Direction` provide zero-based pages,
  checked size/offset, page totals, `map`, safe `ORDER BY` and
  `LIMIT ? OFFSET ?`.
- With `#[ruspring::web]`, `application.properties` can configure the
  datasource (`ruspring.datasource.*`, see above). Supported drivers are
  `sqlite` (default), `postgres`/`postgresql`, `mysql` and `mariadb`. Any
  `ruspring.datasource.*` key enables auto-configuration; connection attempts
  are logged with passwords redacted.

## Typed configuration

```rust
#[cfg(not(rust_analyzer))]
extern crate ruspring;
#[cfg(rust_analyzer)]
extern crate ruspring_dev as ruspring;

use ruspring::prelude::*;

#[config(prefix = "app")]
struct AppConfig {
    host: String,
    #[config(default = "8080")]
    port: u16,
    #[config(rename = "APP_FEATURE_FLAGS")]
    flags: Vec<String>,
    replicas: Option<u32>,
}

fn main() -> Result<(), BoxError> {
  let context = ApplicationContext::builder().scan().build()?;
  let config = context.get::<AppConfig>()?;
  println!("listening on {}:{}", config.host, config.port);

  context.shutdown()?;

  Ok(())
}
```

Keys are derived from the prefix and field name (`APP_HOST`). Parsing uses
`FromStr`; `Option<T>`, `Vec<T>` (comma-separated) and `Option<Vec<T>>` are
supported directly, as are `#[config(default = "...")]`,
`#[config(rename = "...")]` and `#[config(name = "...")]`.

## Container

- Constructor injection through `#[inject]` (alias `#[autowired]`), falling
  back to a method named `new` and finally to `Default`. Constructors may
  return `Result<Self, E>`.
- `FromContainer` implementations for `Arc<T>`, `Option<Arc<T>>` and
  `ApplicationContext`; named variants through `#[inject(param = "name")]`.
- `ApplicationContext::{get, get_named, try_get, try_get_named, contains,
  contains_named, len, is_empty, bean_names, request_scope,
  has_request_scope, shutdown, close}`. The context is thread-safe and cheap to
  clone.
- Scopes: `Scope::Singleton` (default), `Scope::Prototype` and
  `Scope::Request`.
- Named beans with `name = "..."`, selected through
  `#[inject(param = "name")]` or `#[bean(qualifiers(param = "name"))]`.
- Trait bindings with `bind = dyn Trait`, exposing a component or bean as
  `Arc<dyn Trait>` without duplicating the underlying value.
- Duplicate-registration detection, dependency-cycle detection with the full
  chain, and contextual errors (`A -> B -> C`); `BeanError::root_cause()`
  exposes the original cause.
- Lifecycle hooks (`#[post_construct]`, `#[pre_destruct]`) run in reverse
  startup order on shutdown. Shutdown is idempotent.
- Explicit registration with `register_component::<T>()` /
  `register_configuration::<T>()`, or manual `register` / `register_named` /
  `register_arc` / `register_arc_named` plus hook registration.

## Named beans and trait bindings

```rust
#[cfg(not(rust_analyzer))]
extern crate ruspring;
#[cfg(rust_analyzer)]
extern crate ruspring_dev as ruspring;

use std::sync::Arc;

use ruspring::prelude::*;

trait Cache: Send + Sync {
    fn name(&self) -> &'static str;
}

struct MemoryCache;

impl Cache for MemoryCache {
    fn name(&self) -> &'static str {
        "memory"
    }
}

#[component(bind = dyn Cache)]
impl MemoryCache {
    fn new() -> Self {
        Self
    }
}

struct ReportService {
    memory: Arc<dyn Cache>,
}

#[service]
impl ReportService {
    #[inject]
    fn new(memory: Arc<dyn Cache>) -> Self {
        Self { memory }
    }
}
```

A `bind` creates an additional bean key for the trait object. The alias
resolves the underlying component, so singleton identity is preserved and
prototype aliases build a new concrete value on each request.

## Spring ↔ Ruspring

| Spring (Java) | Ruspring (Rust) |
| --- | --- |
| `@Component` / `@Service` / `@Repository` | `#[component]` / `#[service]` / `#[repository]` |
| `@RestController` | `#[controller]`, routed with `#[controller(get = ...)]` |
| `@SpringBootApplication` | `#[ruspring::web(port = 3000)] async fn main` |
| `@GetMapping`, `@PostMapping`, … | `#[get(...)]`, `#[post(...)]`, … |
| `@Autowired` | `#[inject]` (alias `#[autowired]`), `Arc<T>` |
| `@Qualifier("x")` | `#[inject(param = "x")]`, `name = "x"`, `bind = dyn Trait` |
| `@Configuration` + `@Bean` | `#[configuration]` + `#[bean]` |
| `@ConfigurationProperties` | `#[config(prefix = "app")]` |
| `@PostConstruct` / `@PreDestroy` | `#[post_construct]` / `#[pre_destruct]` |
| `@Scheduled` | `#[scheduled(fixed_rate = ...)]`, `cron = ...` |
| `@Transactional` | `#[transactional]`, `SqlxRepository::transaction` |
| `@Cacheable` | `#[cacheable(cache = ..., key = ..., condition = ..., unless = ...)]` |
| `@CacheEvict` / `@CachePut` | `Cache::evict`, `Cache::clear`, `CacheManager::clear` |
| `@Async` | `#[spawn]` on async methods, returns `JoinHandle` |
| `@Valid` | `Validate`, `Validated`, `ValidatedQuery`, `ValidatedForm` |
| `@ExceptionHandler` | `WebError`, `WebResult`, `IntoWebError` |
| Servlet `Filter` | `#[filter(order = N)]` + `async fn handle` |
| `@ComponentScan` | `ApplicationContext::builder().scan()` |
| `getBean` | `get`, `get_named`, `try_get`, `try_get_named` |

## Limits

- No reflection; macros generate registration code at compile time.
- Constructor injection only. No field/setter injection, `&T`, `&mut`, `Box`,
  `Rc`, `Weak` or `Box<dyn Trait>`.
- Injectable types are `Send + Sync + 'static`. No generic components or
  beans; no async constructors or hooks.
- `Option<Arc<T>>` means "absent", not "failed": construction errors are still
  propagated.
- No dependency cycles, `@Primary`, profiles, conditional beans, ordered beans
  or multiple qualifier dimensions.
- Scopes are singleton, prototype and request. No session scope, parent/child
  context hierarchy or runtime registration after `build`.
- Prototype beans do not receive `pre_destruct`.
- `#[config]` supports named-field structs, `FromStr`, `Option<T>`, `Vec<T>`,
  `Option<Vec<T>>`, `default`, `rename`, `prefix` and `name`. No nested config,
  profiles or built-in TOML/YAML.
- Web: no `@ControllerAdvice` annotations, content negotiation extras,
  conditional routes or route-conflict checks beyond axum. `#[get]`,
  `#[post]`, etc. are consumed by `#[controller]`, not top-level macros.
- Data access has no schema migrations, AOP or reactive support.
- Not implemented: Spring Security and other Spring modules.

## Examples

This repository contains standalone consumer applications, each with its own
`Cargo.toml`, `Cargo.lock`, `target` and `[workspace]`:

- `basic` — components, services, configuration, `#[inject]`, `#[bean]`,
  `post_construct` / `pre_destruct`, `.scan().eager()`, `shutdown` and the five
  logging levels.
- `controller` — web runtime on axum: injected `Arc<UserRepository>`, multiple
  routes, extractors, request scope, DTO validation, mapped errors and filters,
  plus router tests. The filter logs each request at a level that follows the
  HTTP status.
- `scheduling` — fixed rate and fixed delay tasks, logging at several levels.
- `scheduling-cron` — cron expressions with a time zone, logging at several
  levels.
- `spawn` — `#[spawn]` background tasks on a tokio runtime (`JoinHandle`,
  fire-and-forget and awaited), plus the logging levels.

Each example runs from its own directory (its `rust-toolchain.toml` selects the
`ruspring` toolchain):

```sh
# -----------------------------------------------------------------------------
# Example Basic
cd examples/basic
cargo run
# -----------------------------------------------------------------------------
# -----------------------------------------------------------------------------
# Example Web app
cd examples/controller
cargo run
# -----------------------------------------------------------------------------
# -----------------------------------------------------------------------------
# Example scheduling
cd examples/scheduling
cargo run
# -----------------------------------------------------------------------------
# -----------------------------------------------------------------------------
# Example scheduling cron
cd examples/scheduling-cron
cargo run
# -----------------------------------------------------------------------------
# -----------------------------------------------------------------------------
# Example spawn
cd examples/spawn
cargo run
```

The examples configure `ruspring.log-level` in their `application.properties`;
`RUST_LOG` takes precedence, so `RUST_LOG=trace cargo run` shows every level.

## MSRV

Rust 1.85 (edition 2024).
