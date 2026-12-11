---
name: queues-and-workflows
description: Builds queued jobs, durable workflows, events, listeners, scheduled tasks, and concurrent background work in Laravel for Rust. Use when adding jobs, workflows, events, listeners, or scheduled tasks.
---

# Queues, Workflows, Events & Scheduling

Consult the installed framework docs (locate via `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`) for full details: `queues.md`, `workflows.md`, `events.md`, `scheduling.md`, and `tasks.md`.

## Choosing the Right Primitive

- Use a queued job (`src/jobs/`) for work that should run off the request thread with retries and durability (sending webhooks, processing uploads, generating exports).
- Use a workflow (`src/workflows/`) for long-running multi-step processes that span hours or days, sleep between steps, or pause waiting for external callbacks/webhooks.
- Use events (`src/events/`) and `#[listener]` functions (`src/listeners/`) to decouple side effects from a primary action (e.g., `OrderPlaced` triggering receipt email and audit logging).
- Use `laravel::task` (`tasks.md`) for lightweight in-process concurrency that does not need crash durability or retries.

## Critical Footguns & Conventions

- Laravel discovers `#[job]`, `#[workflow]`, `#[listener]`, `#[command]`, and `#[schedule::tasks]` automatically across your crate, **only** in modules that Rust compiles. Always declare new modules in `src/lib.rs` and submodules in `mod.rs`—if you forget a `mod` line, Rust skips the file without a warning and nothing in it runs.
- Store owned values or IDs (never borrowed references) in job, workflow, and event structs. Derive `Queueable` on jobs and workflows, and `Event` on events.
- A job that returns an error is attempted once by default. Add `tries` and `backoff` to `#[job]` when an operation deserves a retry, and make it idempotent because a worker can crash after the work but before Laravel records it.
- When using database-backed queues or workflows, add migrations using `laravel::queue::tables!()` or `laravel::workflow::tables!()` (new applications do not include workflow tables by default).
- In workflows, keep `handle` deterministic across replays: wrap every side effect or non-deterministic read inside `run.step("name", ...)` and suspend with `run.sleep(...)` or waits—never block a worker thread with `tokio::time::sleep`.
- Keep scheduled callbacks in `src/console/mod.rs` thin: dispatch a job or call an action function so the underlying logic can be tested directly without running `schedule:run`. For work that takes more than a few seconds, schedule the job itself with `schedule.job(...)`.
- Remember that tests route all jobs to the `sync` connection by default unless faked with `let queue = queue::fake();`. On the `sync` connection a workflow pauses at its first sleep until a test advances it.

## Jobs

A job is a struct that derives `Queueable`, paired with a `#[job]` impl containing its `handle` method. Place jobs in `src/jobs/`, declare the module in `src/lib.rs`, and Laravel finds them without registration.

```rust
// src/jobs/process_podcast.rs
use laravel::queue::{Queueable, job};

use crate::models::Podcast;

#[derive(Queueable)]
pub struct ProcessPodcast {
    pub podcast_id: u64,
}

#[job]
impl ProcessPodcast {
    pub async fn handle(self) -> laravel::Result<()> {
        let podcast = Podcast::find_or_fail(self.podcast_id).await?;

        // Process the podcast...
        let _ = podcast;

        Ok(())
    }
}
```

Dispatch the job from a handler, action, or another job with `.dispatch().await?`. Add `.on_queue(..)`, `.on_connection(..)`, and `.delay(30.seconds())` to the dispatch to override the job's defaults for one run. Inside `db::transaction`, the dispatch happens only after the transaction commits.

`handle` consumes `self`. It may also accept services through `Inject<T>`, config sections through `Section<T>`, and the current `&Attempt` in any order. Use `attempt.number()`, `attempt.release(30.seconds())`, `attempt.delete()`, and `attempt.fail(error)` to control the attempt.

A job field may hold a model instead of an ID. Laravel serializes only the primary key and reloads the row before `handle`. When the row no longer exists, the worker deletes the job without running it, unless the job uses `#[job(fail_when_missing_models)]`.

### Retries, Timeouts & Failures

Set retries, backoff, and a timeout on the `#[job]` attribute. Options apply to jobs that are already queued once you deploy the new code.

```rust
use laravel::queue::job;

#[job(
    queue = "podcasts",
    tries = 3,
    backoff = [10.seconds(), 1.minutes()],
    timeout = 2.minutes(),
)]
impl ProcessPodcast {
    // ...
}
```

Give the job a `failed` method next to `handle` to clean up after the final attempt. It receives `&laravel::Error` and the same injected arguments as `handle`, and it runs with a fresh copy of the stored payload.

```rust
use laravel::queue::job;

#[job(tries = 3)]
impl ProcessPodcast {
    // ...

    async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        tracing::error!(podcast = self.podcast_id, %error, "podcast processing failed");

        Ok(())
    }
}
```

Assign a stable `name = "podcasts.process"` when the type may move, so jobs already on the queue still resolve after a refactor. Add `#[serde(default)]` to new fields so previously queued jobs still deserialize.

## Events & Listeners

An event is a plain struct that derives `Event`. A `#[listener]` function receives `Event<T>` and runs inline, so keep fast work there. For slow work such as sending mail or calling a third-party API, add `queued` to the listener and derive `Queueable` on the event:

```rust
use laravel::event::{Event, listener};
use laravel::mail;
use laravel::queue::Queueable;

use crate::mail::OrderReceipt;

#[derive(Event, Queueable)]
pub struct OrderPlaced {
    pub order_id: u64,
    pub email: String,
    pub total: u64,
}

#[listener(queued)]
pub async fn send_receipt(event: Event<OrderPlaced>) -> laravel::Result<()> {
    mail::to(&event.email)
        .send(OrderReceipt {
            order_id: event.order_id,
        })
        .await?;

    Ok(())
}
```

Dispatch the event with `.dispatch().await?` on the struct. Queued listeners run on a worker, accept the same injected arguments as jobs, and wait for a surrounding transaction to commit before the job is pushed.

## Workflows

A workflow is a struct that derives `Queueable` paired with a `#[workflow]` impl. Its fields are the run's input, and each advance deserializes them again, so store IDs or models rather than borrowed data.

The `database` workflow store needs five tables. New applications do not include them, so add one migration with the macro:

```rust
// database/migrations/2026_01_01_000000_create_workflow_tables.rs
laravel::workflow::tables!();
```

Start a run with the generated `start` method, which persists the run and queues its first advance:

```rust
// src/workflows/onboard_user.rs
use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

#[derive(Queueable)]
pub struct OnboardUser {
    pub user_id: u64,
}

#[workflow(name = "users.onboard")]
impl OnboardUser {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("send welcome email", self.send_welcome_email()).await?;

        run.sleep(3.days()).await?;

        if run.step("count projects", self.count_projects()).await? == 0 {
            run.step("send tips", self.send_tips()).await?;
        }

        Ok(())
    }
}
```

```rust
OnboardUser { user_id: user.id }.start().await?;
```

- Pass each future to `run.step` without awaiting it. Laravel runs the step once, stores its result, and returns the stored result on every replay.
- Keep step names unique within a run; add an index or key when calling steps in a loop.
- Use `run.sleep(3.days())` or `run.sleep_until(timestamp)` instead of sleeping a worker thread. Sequential sleeps are numbered for you, and `.named("trial grace period")` labels one.
- Use `run.wait_for::<T>("token")` to pause until another part of the application calls `workflow::resume("token", value)`, such as a webhook or approval link.
- Perform every query, HTTP call, and random or clock read inside a step. Branch only on inputs and recorded results. Awaiting anything other than an operation on `&Run` outside a step fails the run with the last step it passed.
- Assign `name = "domain.action"` before deploying. In-flight runs resolve the implementation by name, so renaming the type without a name orphans them.
- A step that exhausts its retries fails the run. Wrap an error with `workflow::fatal(error)` to stop retrying immediately, and pass `workflow::current_step().key()` as an idempotency key to external APIs.

## Scheduling

`src/console/mod.rs` holds the schedule. Keep callbacks thin, and schedule a queued job for work that takes more than a few seconds:

```rust
use laravel::schedule::{self, Schedule, Weekday};

use crate::jobs::SendWeeklyDigest;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .job(SendWeeklyDigest)
        .weekly_on(Weekday::Monday, "08:00");
}
```

Use `on_queue` and `on_connection` to override the job's queue, and `on_one_runner()` for tasks that must not run on several servers at once. Test the job or action directly instead of running `schedule:run`.
