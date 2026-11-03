# Laravel Omega Application Skeleton

Start a Laravel Omega application with [Inertia](../inertia-omega), React, TypeScript, Tailwind and [Vite Plus](https://viteplus.dev/). The [framework guide](../omega-framework/docs/README.md) explains the APIs; this README covers the starter's setup and layout.

## Setup

For now, dependencies use sibling paths. Follow the [workspace setup](https://github.com/laravel/omega-workspace#setup) to clone the projects together. You'll need Rust 1.94 or later and Node.js 22.18+ on the 22.x line, 24.11+ on the 24.x line, or 26+.

From this directory:

```bash
cp .env.example .env
cargo run -- key:generate
npm install
```

`key:generate` sets `APP_KEY`, which encrypts cookies and sessions. Keep `.env` out of source control.

The npm scripts use project-local Vite Plus, Nodemon and concurrently, all installed by `npm install`. No global development tools are needed beyond Rust and Node.js.

Start the application, a queue worker and Vite Plus together:

```bash
npm run dev
```

The application serves on port 8000 and Vite Plus on port 5173, or the next free port when another application is using it. Output has colored `server`, `queue` and `vite` prefixes; Ctrl+C stops all three processes.

Nodemon rebuilds and restarts the application and the queue worker when Rust source under `src/`, `Cargo.toml`, `Cargo.lock` or `.env` changes, including the Git-ignored `.env`. Changes to logs, sessions and build output do not trigger restarts. The server stops before recompiling, so it is briefly unavailable during a build. Compilation errors appear in the terminal; the watcher stays running and retries when you save a correction. Environment changes reload startup configuration without requiring a Rust rebuild unless other inputs changed. Variables inherited from your shell still take precedence over `.env`.

To run one process separately, use `npm run dev:server`, `npm run dev:queue` or `npm run dev:vite`. Plain `cargo run` still starts the application without watching for changes.

The [Laravel Vite plugin](https://github.com/laravel/vite-plugin) writes the dev server address to `public/hot`, and pages load assets from it while it runs. React edits use hot reloading; changes under `resources/views/` refresh the page without restarting Rust (keep `APP_DEBUG=true` to read template edits on each render). After Rust or `.env` changes, refresh the browser once the server has restarted. SSR is off by default; set `INERTIA_SSR=true` in `.env` to also render pages on the server through Vite.

To rename the application, change `[package] name` in `Cargo.toml`. Keep `[lib] name = "app"`, so imports remain the same.

Your Laravel Omega applications share their compiled dependencies in `~/.cargo/build/laravel-omega`, as `.cargo/config.toml` sets, while each keeps its binaries in `target/`. A new application's first build then reuses what the others compiled, and each application takes megabytes instead of gigabytes. Builds of different applications take turns on the shared directory. Run `cargo clean` in any application to free the space, including what earlier framework versions and deleted applications left behind; each application rebuilds on its next run. In CI, set `CARGO_BUILD_BUILD_DIR=target/build` so a cache of `target/` keeps every artifact.

## Production

Stop Vite, set `APP_ENV=production` and `APP_DEBUG=false`, then build and run:

```bash
npm run build
cargo run --release
```

With SSR enabled, use `npm run build:ssr` instead, and run `node bootstrap/ssr/app.js` in a separate terminal or managed process alongside the Rust application. The SSR server listens on `:13714` by default.

See [deployment setup](../omega-framework/docs/installation.md#running-in-production) for paths, health checks and shutdown behavior.

## Layout

| Path | Purpose |
| --- | --- |
| `src/main.rs` | Runs the application's console and server |
| `src/app.rs` | Configures packages, services, routes, middleware and error handling |
| `src/console/` | Application commands and scheduled tasks registered from `src/app.rs` |
| `src/events/mod.rs` | Application event structs, grouped here or split into modules |
| `src/listeners/mod.rs` | Tagged event listeners, grouped here or split into modules |
| `src/config/` | Application configuration, including CORS settings and third-party credentials |
| `src/testing.rs` | Creates isolated applications for tests |
| `src/routes/web.rs` | Web routes, with sessions, cookies, CSRF protection and Inertia |
| `src/routes/api.rs` | Stateless API routes, prefixed with `/api` |
| `src/routes/channels.rs` | Private and presence channel authorization, with an `example-channel` registration |
| `src/http/handlers/` | Async handlers grouped by resource |
| `src/http/middleware/` | Middleware, including `HandleInertiaRequests` for shared page data and an example `#[middleware]` function |
| `resources/views/app.html` | The HTML root view for Inertia pages |
| `resources/js/pages/` | React page components |
| `public/` | Static files and built assets |
| `storage/` | Files your application stores, in `storage/app`, logs and, when using `SESSION_DRIVER=file`, session files |
| `tests/` | HTTP and console tests using the application's test clients |

CORS settings live in `src/config/cors.rs`, with Laravel Classic's defaults.

Database settings live in `src/config/database.rs`, with a `postgres` connection to a local `laravel` database; create that database and configure credentials before using it. `DB_CONNECTION` selects the default connection, and `DATABASE_URL` overrides its URL while preserving its other settings. Unused connections never open, and nothing connects at application boot or for non-database commands.

`Cargo.toml` enables PostgreSQL with the `database-postgres` feature on `laravel-omega`, so only that driver is compiled. To use SQLite or MySQL/MariaDB, add or swap in the `database-sqlite` or `database-mysql` feature, then change both `DB_CONNECTION` and `DATABASE_URL`, for example to `sqlite` and `sqlite://storage/app/database.sqlite?mode=rwc`. SQLite paths are relative to the application base path, and `?mode=rwc` creates the file on first use. Add more named definitions directly in the config file; see the [database guide](../omega-framework/docs/database.md) for advanced connection settings, raw queries, read/write routing and transactions.

Migrations live in `database/migrations`, one Rust file per change, and `src/app.rs` registers the directory. The skeleton's migrations create the `users` table, the queue's `jobs` and `failed_jobs` tables, and the `features` table that [feature flags](../omega-framework/docs/feature-flags.md) store their values in. Run them with `cargo run -- migrate`. To create an empty migration, run `cargo run -- make:migration create_posts_table`. Migrations only run forward, so to change a table, add a new migration. To rebuild your development database from every migration, run `cargo run -- migrate:fresh`. `build.rs` rebuilds the application when you add a migration. See the [migrations guide](../omega-framework/docs/migrations.md).

Cache settings live in `src/config/cache.rs`, with named `memory`, `database`, `discard` and `failover` stores. The `failover` store uses the `database` store, and the `memory` store while the database is unavailable. `CACHE_STORE` selects the default, `memory`, which keeps values in the application's memory and needs no setup. The `database` store uses the default connection with a `cache` table for values and a `cache_locks` table for [locks](../omega-framework/docs/cache.md#atomic-locks); the `DB_CACHE_*` variables in `.env.example` change them. Create both tables from the schemas in the [cache guide](../omega-framework/docs/cache.md#the-database-cache-table) before switching to it.

Queue settings live in `src/config/queue.rs`, with named `database`, `redis`, `sqs`, `sync` and `discard` connections. `QUEUE_CONNECTION` selects the default, `database`, which stores [jobs](../omega-framework/docs/queues.md) in a `jobs` table on the default connection. The `DB_QUEUE_*` variables in `.env.example` change the connection, table and default queue. Jobs that fail for good move to a `failed_jobs` table, and the `DB_QUEUE_FAILED_*` variables change its connection and table name. The skeleton's `create_jobs_table` migration creates both tables on PostgreSQL, so run `cargo run -- migrate` before you dispatch jobs, or set `QUEUE_CONNECTION=sync` to run jobs as they're dispatched. To use [batches](../omega-framework/docs/queues.md#the-batches-tables), add a migration for their tables. Tests always use the `sync` connection.

`npm run dev` also runs a worker with `cargo run -- queue:work`. Until you run the migrations, the worker reports that the `jobs` table is missing and tries again. With `QUEUE_CONNECTION=sync`, the worker exits with an error at startup, and the server keeps running.

To keep jobs in Redis, enable the framework's `redis` feature in `Cargo.toml` and set `QUEUE_CONNECTION=redis`. `REDIS_QUEUE_CONNECTION` and `REDIS_QUEUE` choose the Redis connection and the default queue. To keep jobs in Amazon SQS, enable the framework's `sqs` feature, set `QUEUE_CONNECTION=sqs`, and fill in the `AWS_*` and `SQS_*` variables. On Laravel Cloud with managed queues, enable the `sqs` feature and set `QUEUE_CONNECTION=cloud`.

Redis settings live in `src/config/redis.rs`, with a `default` connection and a `cache` connection on separate databases of the server at `REDIS_URL`. `REDIS_DB` and `REDIS_CACHE_DB` select those databases. Using Redis needs the `redis` feature on `laravel-omega`, which the skeleton leaves off. Add it to `Cargo.toml`, then follow the [Redis guide](../omega-framework/docs/redis.md). Nothing connects until the first command.

Third-party credentials live in `src/config/services.rs`, as [config sections](../omega-framework/docs/configuration.md#your-own-config-sections) for Resend and AWS. Each field names the variable it's read from, such as `RESEND_API_KEY`, and they're read when the application starts with nothing to register. Take one as a handler or service function argument, such as `Section<Aws>`, and add sections for your own services alongside them.

`SESSION_DRIVER` selects where sessions are kept: `cookie` by default, `file`, or `database`. The `database` driver uses the default connection with a `sessions` table; `SESSION_CONNECTION` and `SESSION_TABLE` change them. Create the table from the schema in the [session guide](../omega-framework/docs/session.md#the-database-session-table) before switching to it. Tests always use the `memory` cache store and session driver.

Add other [config files](../omega-framework/docs/configuration.md#config-files) when `.env` and the defaults aren't enough. Register services directly in `src/app.rs`, or group them into [providers](../omega-framework/docs/providers.md) as the application grows.

## Events

Laravel Omega automatically discovers the application's `#[laravel::event::listener]` functions because its library is named `app`. Put listeners in compiled modules, such as `src/listeners/`, and declare those modules as usual. Events are structs that derive `Event`, as `src/events/mod.rs` shows; async listeners receive `Event<T>` and may take `Inject<T>` services. Dispatch with `ExampleEvent { id: 1 }.dispatch().await?`, or use `.dispatch_background()?` for work that may outlive the request. See [Events](../omega-framework/docs/events.md).

## Building Your First Feature

Start with [routing](../omega-framework/docs/routing.md) and [handlers](../omega-framework/docs/handlers.md), then [render an Inertia page](../omega-framework/docs/inertia.md#rendering-pages). The [requests](../omega-framework/docs/requests.md), [responses](../omega-framework/docs/responses.md) and [HTTP testing](../omega-framework/docs/testing.md) guides cover forms and their tests.

## Commands and Tests

```bash
cargo run -- route:list       # add --json or -v
cargo run -- list
cargo run -- inspire
cargo run -- help inspire
cargo test
npm run check
npm run types:check
npm run build:ssr
```

Run `cargo run -q -- inspire` to print a random quote without Cargo's build messages.

The `inspire` command in `src/console/inspire.rs` is an async function marked with `#[command("inspire")]`, using the framework's inspiring quotes through `Inject<Inspiring>`. Add your own commands the same way, in a module declared in `src/console/mod.rs`; they're found automatically, with nothing to register. Framework, package and application commands appear together in `list` and use the same help and typed argument parsing. See [Console Commands](../omega-framework/docs/console.md) for arguments, options and command tests.

`npm run check` checks frontend formatting, lint rules and TypeScript types. Use `npm run check:fix` to format files and apply lint fixes.

Use `#[laravel::test]` for unit and application tests. Add an `app: Application` argument to get a fresh, booted application and use its helpers directly. Without arguments, it runs a plain sync or async unit test. Application tests use `src/testing.rs`, with a fresh encryption key and in-memory sessions, independently of `.env`. Services are built the first time they're used, so a test can swap one for a fake with `app.swap(..)` before making requests. See [Testing](../omega-framework/docs/testing.md) for examples, swapping services and custom configuration.

Tests need PostgreSQL. `src/testing.rs` calls `refresh_database`, so each test that runs at the same time borrows a numbered copy of the `laravel` database, such as `laravel_1`. Tests never use `laravel` itself. Laravel Omega creates each copy and runs your migrations on it the first time. It runs them again only when a migration changes. Each test runs in a transaction that's never committed, so its rows disappear when it ends. The connection's user needs permission to create databases. Tests ignore `.env`, so to use other credentials, add `.with_env("DATABASE_URL", ...)` in `src/testing.rs`. See [Refreshing the database](../omega-framework/docs/testing.md#refreshing-the-database).

## Scheduled Tasks

Define scheduled tasks in the `schedule` function in `src/console/mod.rs`, connected by `with_schedule` in `src/app.rs`. The starter schedules `inspire` hourly. All schedules and time windows use UTC, with no application or per-task timezone option. Replace the example with your application's commands or async callbacks:

```rust
pub(crate) fn schedule(schedule: &mut laravel::schedule::Schedule, _: &laravel::config::Config) {
    schedule.command("inspire").hourly();
    schedule.call(async || { tracing::info!("heartbeat"); }).name("heartbeat").every_five_minutes();
}
```

Inspect definitions with `cargo run -- schedule:list` (or `--json`), run due tasks with `cargo run -- schedule:run`, and use `cargo run -- schedule:work` to invoke the scheduler at each minute boundary locally. All work runs sequentially in the foreground; process output is discarded unless directed to a file. Callbacks can dispatch durable queued jobs once your application has a queue integration. In-process background tasks are not a substitute: console invocations do not wait for them before exiting.

In production, add one cron entry using the deployed binary, not Cargo:

```cron
* * * * * cd /path/to/app && ./target/release/laravel-omega-skeleton schedule:run >> /dev/null 2>&1
```

There is no overlap or multi-server protection yet. Run cron on one scheduler host and avoid concurrent invocations when tasks must not overlap. See [Task Scheduling](../omega-framework/docs/scheduling.md).
