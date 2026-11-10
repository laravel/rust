---
name: laravel-rust-structure
description: "Apply this skill whenever creating, organizing, reviewing, or refactoring the code of a Laravel Rust application, the Rust framework. This includes deciding where new code belongs and adding actions, contracts, services, drivers, support helpers, session state, enums, errors, models, policies, handlers, request types, request guards, resources, middleware, routes, validation rules, jobs, mailables, notifications, events, listeners, console commands, seed data, rate limits, head metadata, feature flags, config sections, views, Inertia pages, frontend layouts, hooks, or tests. Triggers for questions about where code should go, for `src/actions`, `src/contracts`, `src/services`, `src/support`, or `src/http/session`, for fat handlers, for business logic in the wrong layer, for third-party APIs, and for new modules or directories in `src/`. Use it when the code carries `laravel::`, `#[model]`, `#[laravel::form]`, `Inject<`, or `Valid<`. Do not use it for the API details of a single framework feature."
license: MIT
metadata:
  author: laravel
---

# Laravel Rust application structure

Where each piece of code in a Laravel Rust application lives, what it's named, and what it may depend on.

## Consistency first

Before applying any rule, check the project's own instructions and the sibling files. An established pattern wins over this skill, so follow it and don't introduce a second way: inconsistency is worse than a suboptimal pattern. These rules are defaults for when no pattern exists yet.

## How to apply

1. Read [`rules/structure.md`](rules/structure.md) before you edit. It holds every rule of this skill, and [Folders](rules/structure.md#folders) says where your code goes.
2. Check the sibling files in that folder, and copy their shape and naming.
3. Declare each new file with a `mod` line. See [Declare every module](rules/structure.md#declare-every-module).
4. Re-read the diff against [Dependency direction](rules/structure.md#dependency-direction) before finishing.
