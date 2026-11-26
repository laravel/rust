<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web application framework. Every web application needs routing, sessions, a database, queues, and tests. Laravel provides them, so you can spend your time on what your application does. This repository is the application skeleton that new applications start from, set up with [Inertia](../rust-framework/docs/inertia.md), React, TypeScript, Tailwind, and [Vite Plus](https://viteplus.dev/).

Laravel handles the work that most web applications share, such as:

- [Routing](../rust-framework/docs/routing.md) to async handlers, with [middleware](../rust-framework/docs/middleware.md) and [rate limiting](../rust-framework/docs/rate-limiting.md).
- A [service container](../rust-framework/docs/container.md) that injects services into handlers, commands, and listeners.
- Several back ends for [session](../rust-framework/docs/session.md) and [cache](../rust-framework/docs/cache.md) storage.
- [Models](../rust-framework/docs/models.md) and a [query builder](../rust-framework/docs/queries.md) for PostgreSQL, MySQL, and SQLite.
- [Schema migrations](../rust-framework/docs/migrations.md) that run unchanged on each of those databases, and [seeders](../rust-framework/docs/seeding.md) that fill them with rows.
- [Background jobs](../rust-framework/docs/queues.md) on a database, Redis, or Amazon SQS.
- [Real-time event broadcasting](../rust-framework/docs/broadcasting.md).
- [Inertia pages](../rust-framework/docs/inertia.md) with server-side rendering.

## Getting started

For now, the skeleton depends on the framework through sibling paths, so clone [`laravel/rust-framework`](https://github.com/laravel/rust-framework) next to this repository, then run these commands from this directory:

```bash
cp .env.example .env
cargo run -- key:generate
npm install
npm run dev
```

The [installation guide](../rust-framework/docs/installation.md) covers the required Rust and Node.js versions, setting up your database, and running your application in production.

Your Laravel applications share their compiled dependencies in `~/.cargo/build/laravel-rust`, as `.cargo/config.toml` sets, and each application keeps its own binaries in `target/`. A new application's first build reuses what the others compiled, so each application takes megabytes of disk space instead of gigabytes. To free the space, run `cargo clean` in any application. In CI, set `CARGO_BUILD_BUILD_DIR=target/build` so that a cache of `target/` keeps every artifact.

## Learning Laravel

The [Laravel documentation](../rust-framework/docs/README.md) covers each part of the framework, with examples from real applications. If you're new to Laravel, start with [Installation](../rust-framework/docs/installation.md) and [Directory structure](../rust-framework/docs/structure.md), then build your first page with [Routing](../rust-framework/docs/routing.md) and [Inertia](../rust-framework/docs/inertia.md).

## Contributing

Thank you for considering contributing to Laravel! You can find the contribution guide in the [Laravel documentation](https://laravel.com/docs/contributions).

## Code of conduct

To keep the Laravel community welcoming to all, please review and follow the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security vulnerabilities

If you discover a security vulnerability within Laravel, please send an email to [security@laravel.com](mailto:security@laravel.com). We address all security vulnerabilities promptly.

## License

Laravel is open-source software licensed under the [MIT license](https://opensource.org/licenses/MIT).
