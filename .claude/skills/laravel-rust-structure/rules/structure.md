# Laravel Rust application structure

How to structure a Laravel Rust application: where each piece of code lives, what it's named, and what it may depend on.

These are general rules, not requirements. Follow them by default, and follow the user or the application's own pattern when either decides otherwise.

The examples come from one todo application, in which each user owns their todos, and a moderation API checks each title before it's saved.

## Folders

This is the whole application, one line per folder, with what goes inside. The skeleton ships the folders without a `+`. Create a folder marked `+` only when the application has its first item for it, and never in advance.

```text
.
├── database/
│   ├── migrations/            one file per schema change, written by make:migration
│   └── seeders/               one file per seeder, using the model factories: posts in posts.rs; mod.rs holds the default database seeder
├── public/                    the files served as they are: favicon.ico, robots.txt
├── resources/
│   ├── css/                   the stylesheet
│   ├── images/                the images that pages import
│   ├── views/                 app.html, the root of each page
│   │   ├── mail/          +   the templates of the emails
│   │   ├── layouts/       +   the layouts that views extend: app.html
│   │   ├── partials/      +   the pieces that views include: nav.html
│   │   ├── components/    +   the macros that views import
│   │   ├── errors/        +   the error views of routes without Inertia: 404.html, 5xx.html
│   │   └── vendor/        +   your copies of framework and package views: laravel/auth/reset-password.html
│   └── js/
│       ├── app.tsx            the entry of the frontend
│       ├── pages/             one page per handler action: Todos/Index.tsx; Error.tsx for every error
│       ├── components/    +   the components that two pages or more use: TodoRow.tsx
│       │   └── ui/        +   the primitives that know nothing of the application: Button.tsx, Input.tsx, InputError.tsx
│       ├── layouts/       +   the layouts that pages share: AppLayout.tsx
│       ├── hooks/         +   the hooks that two components or more use, one per file: useTodoFilter.ts
│       ├── lib/           +   small helpers that talk to nothing, one file per subject: dates.ts
│       └── types/         +   the TypeScript shape of each model a page receives: todo.ts, shared.ts for the props that HandleInertiaRequests shares, and one file per other shape that pages share: pagination.ts
├── storage/                   the files the application writes: app/public for uploads anyone may download, app/private for the rest, logs/
├── tests/
│   └── feature/           +   one test crate that mirrors src/
└── src/
    ├── app.rs                 the wiring: service bindings, auth, routes, middleware
    ├── lib.rs                 one mod line per folder
    ├── main.rs                the binary, as the skeleton wrote it
    ├── testing.rs             the application of each test
    ├── ticks.rs           +   the ticks, and the in-memory state each one flushes: ViewCounts, flush_view_counts
    ├── actions/           +   the use cases that two callers or more share, one model per file: CreateTodo in todo.rs
    ├── config/                one file per framework section: cache.rs; services.rs holds a section per third-party service: OpenAi
    ├── console/               the commands of one resource per file: todos:prune in todos.rs; mod.rs holds the schedule
    ├── contracts/         +   one trait per system outside the application: Moderation
    ├── drivers/           +   the drivers of one framework system per file: MemcachedStore in cache.rs
    ├── enums/             +   the enums of one model per file, in the singular: TodoStatus in todo.rs
    ├── errors/            +   the error types of one model or subject per file: TitleFlagged in todo.rs
    ├── events/                the facts of one model per file, in the past tense: TodoCompleted in todo.rs
    ├── features.rs        +   the feature flags: todo_reminders
    ├── http/
    │   ├── guards.rs      +   the request guards, which log a user in from the request: ApiTokens
    │   ├── handlers/          one module per resource, with only the seven resource actions: todos.rs
    │   ├── middleware/        one middleware per file: HandleInertiaRequests
    │   ├── requests/      +   one file per resource, with the input of each of its handlers: todos.rs
    │   ├── responses.rs   +   the response types that several handlers return: Accepted
    │   ├── resources/     +   the bodies of JSON API responses and the head metadata of pages, one model per file: TodoResource in todo.rs
    │   └── session/       +   the state that the session carries, one model per file: TodoFilter in todo.rs
    ├── jobs/              +   the queued jobs and Slack actions of one model per file: ModerateTodo in todo.rs; middleware.rs
    ├── listeners/             the listener functions of one model's events per file: update_streak in todo.rs
    ├── mail/              +   the emails of one model per file: TodoReminder in todo.rs
    ├── models/                one table per file, with its relations, scopes, reads, and factory: Todo
    ├── notifications/     +   the messages over several channels of one model per file: TodoDue in todo.rs
    ├── policies/          +   one policy per model, in the model's singular module: TodoPolicy in todo.rs
    ├── routes/                web.rs for pages, api.rs for stateless APIs, channels.rs for broadcasts
    ├── rules/             +   one custom validation rule per file: ValidReachableUrls
    ├── services/          +   one folder per contract, with a real and a fake implementation:
    │   └── moderation/            mod.rs (resolve), openai.rs, fake.rs
    └── support/           +   small helpers that talk to nothing, one file per subject: urls.rs
```

An image that a page imports goes in `resources/images/`, and a file served by its URL in `public/`. Don't edit what a tool builds: `public/build/`, `public/hot`, `bootstrap/ssr/`, and `target/`.

Import from `resources/js/` with the `@/` alias, as in `@/components/TodoRow`, not with a relative path. A component, hook, or helper that one page or one layout uses stays in its file, and moves to its folder at the second caller. A primitive goes in `components/ui/` at its first use. Move it sooner only when it becomes really big, so the page is hard to read even after a cleanup, such as a `TodoFilters` panel with its own state and form, never ahead of time.

Each folder in `src/` also holds a `mod.rs`, never a file of the same name next to it: `handlers/todos/mod.rs`, not `handlers/todos.rs` beside `handlers/todos/`. Below the folders of this tree, only `http/handlers/`, `http/requests/`, and `services/` hold a folder, apart from a file that grows into one. The first two hold one for a [child resource](#handlers), and `api/` for the handlers of `routes/api.rs`, named as any other module: `api::todos::index` in `handlers/api/todos.rs`.

A long file is fine: keep the items of one model together. Only when a file becomes really big, hard to read even after a cleanup, turn it into a folder of the same name, and re-export each item from its `mod.rs`, so callers don't change. Never split a file ahead of time, or because it holds several items. A few kinds start as one file, because an application has few of them: `features.rs`, `ticks.rs`, `http/guards.rs`, and `http/responses.rs`. One of them splits into one file per model or subject, such as `http/responses/todo.rs`. A file of one model, resource, or subject, such as `actions/todo.rs`, `console/todos.rs`, or `drivers/cache.rs`, splits into one file per item, named in the snake case of the item, such as `actions/todo/create_todo.rs`. A model never splits: it stays in `models/<model>.rs`, however big it grows. A handler module grows by moving a [child resource](#handlers) into its folder, and its request types follow it.

Don't create a top-level folder in `src/` that this tree doesn't list without approval. Organize `src/` by kind of code, not by feature: don't add `src/todos/` next to `src/actions/`.

## The skeleton's examples

The skeleton ships examples that do nothing. When you first add code next to one, remove it in the same change, and keep its file. Changing code the skeleton already uses, such as `HandleInertiaRequests`, doesn't count:

- `src/events/mod.rs` holds `ExampleEvent`, and `src/listeners/mod.rs` holds its listener `handle_example`. Remove both at once, when you add the first event or listener.
- `src/http/middleware/mod.rs` holds the `example_middleware` function. Remove it with its two lines in `src/app.rs`, the import and `.append(example_middleware)`, when you add the first middleware of your own.
- `src/routes/channels.rs` holds `example-channel`. Replace it with the first channel.
- `src/console/inspire.rs` holds the `inspire` command, and `src/console/mod.rs` schedules it every hour. When you add the first command, delete the file and its `mod` line, and replace the schedule line with the first scheduled task.
- `src/app.rs` adds `laravel_rust_package::InspireServiceProvider`, an example package. Remove that line, and `laravel-rust-package` from `Cargo.toml`, when you add the first package.

`src/routes/api.rs` ships `GET /api/users`, which returns every user to anyone who asks. When you start an application, delete the route and its test, `tests/api.rs`, and leave the `routes` function with only a `//` until the application has an API. When `/` becomes a page of the application, delete the `welcome` handler, `pages/Welcome.tsx`, and `tests/welcome.rs`.

## Dependency direction

Dependencies point from the edge of the application, such as handlers, commands, and jobs, to its core, such as models and enums. If a change needs the core to reach back to the edge, the code is probably in the wrong place:

- Nothing outside `src/services/` and the binding in `src/app.rs` names a service that implements a contract. Everything else asks for `Inject<dyn Moderation>`.
- Actions, models, and services don't know about HTTP. An action never takes a `Request`, a `Session`, or a request type, because a job or a command must be able to call it.
- Nothing outside `src/http/` reads or writes the session. A job or a command has no session.

## Declare every module

Rust compiles only what a `mod` line reaches, and Laravel Rust discovers commands, the schedule, listeners, jobs, service functions, feature flags, and config sections only in compiled modules. A file without a `mod` line doesn't fail. It's just silently absent.

Laravel Rust discovers them in the library named `app` by default, so keep `[lib] name = "app"` in `Cargo.toml`. Another crate, such as a package, opts in from its service provider: `app.discover(..)` in `register`, and `config.discover(..)` in `config` for its config sections.

Laravel Rust has one generator, `make:migration`, so you write every other file by hand.

Edit a migration in place only while it isn't committed. Once it's committed, treat it as deployed, and change the schema with a new migration from `make:migration`.

Declare each file of a folder privately, and re-export its items. Callers then write `crate::actions::CreateTodo`:

```rust
mod todo;

pub use todo::{CompleteTodo, CreateTodo};
```

Make a module `pub` when callers need its functions, as with `crate::support::urls::urls_in`. Tests live in a separate crate, so anything that a test names must be `pub`.

## Naming

| Element | Convention | Example |
| --- | --- | --- |
| Action | Verb and noun, no suffix | `CreateTodo` |
| Contract | Capability, no `Contract` or `Interface` suffix | `Moderation` |
| Real service | Provider or protocol, and contract | `OpenAiModeration` |
| Fake service | `Fake` and contract | `FakeModeration` |
| Driver | Backend and the framework's type; a user provider, the users it lets in | `MemcachedStore`, `PostmarkTransport`, `ActiveUsers` |
| Enum | Singular | `TodoStatus` |
| Model | Singular | `Todo` |
| Factory | Model and `Factory` | `TodoFactory` |
| Factory state | What the row is | `completed`, `archived` |
| Action input | What it holds | `NewTodo` |
| Handler module | Plural resource, or singular when there's one per user or per parent | `todos`, `profile`, `todos::status` |
| Handler | One of the seven resource actions, never another verb | `index`, `create`, `store`, `show`, `edit`, `update`, `destroy` |
| Request type | Action, resource, `Request` | `IndexTodoRequest`, `StoreTodoRequest`, `UpdateTodoRequest`, `StoreApiTodoRequest` |
| Resource | Noun and `Resource` | `TodoResource` |
| Session state | What the session holds | `TodoFilter` |
| Request guard | What it reads, in the plural | `ApiTokens` |
| Policy | Model and `Policy` | `TodoPolicy` |
| Validation rule | Starts with `Valid` | `ValidReachableUrls` |
| Job | Verb and noun | `ModerateTodo` |
| Mailable | What the email is | `TodoReminder` |
| Notification | What the message tells the user | `TodoDue` |
| Event | Noun and past tense | `TodoCompleted` |
| Error | What went wrong; an enum of several cases ends in `Error` | `TitleFlagged`, `ModerationError` |
| Listener | Verb, as a function | `update_streak` |
| Command | `resource:verb` | `todos:prune` |
| Support file | What it does, never `helpers`, `utils`, or `common` | `support/urls.rs` |
| Inertia page | Handler module and action, in PascalCase | `pages/Todos/Index.tsx`, `pages/AuthenticatedSession/Create.tsx` |

By default, a folder holds one file per model, named in the singular like the model's file, with every item of its kind about that model: `events/todo.rs` holds `TodoCompleted` and `TodoArchived`. This is the rule in `actions`, `enums`, `errors`, `events`, `jobs`, `listeners`, `mail`, `notifications`, `policies`, `http/resources`, and `http/session`. Name the file of an item that's about no single model after its subject, such as `enums/weekday.rs`.

Three kinds follow the resource instead, in the plural, like their handler module: `http/handlers/todos.rs`, `http/requests/todos.rs` with `StoreTodoRequest`, `UpdateTodoRequest`, and the others of `http/handlers/todos.rs`, and `console/todos.rs`. Models, contracts, rules, and HTTP middleware hold one item per file, named in the snake case of the item: `models/todo.rs`, `contracts/moderation.rs`, `rules/valid_reachable_urls.rs`, and `middleware/handle_inertia_requests.rs`.

## Actions

Write a use case in the code that runs it. A handler, a job, a command, or a listener holds its own `create!`, `update!`, `db::transaction`, and the jobs, events, and emails that follow, even when the code is a few lines long. A read never becomes an action: it lives in its [model](#models).

Move a use case to an action in `src/actions/`, in the file of its model, such as `actions/todo.rs`, when a second caller needs it: another handler, a job, a command, a listener, a scheduled task, a webhook, a session type, or the user provider. Move it in the change that adds the second caller, and make the first caller call the action too. Once an action exists, every caller that runs its use case calls it, even a caller that does more around it. Don't write an action for a caller that doesn't exist yet. Actions have no special meaning to Laravel Rust: they're a convention, so don't look for framework support.

Each action does one thing, so its name doesn't need "and" or "manage": `CreateTodo` and `CompleteTodo`, not `TodoManager`.

Write a struct that derives `Service`, with a `handle` method that takes `&self`. Derive it even when the action holds no service, so its callers resolve it from the container the same way, and a service added later doesn't change them. The action reaches the database, the queue, and the mailer through the application context.

Hold each service that an action needs in a field, by its contract, such as `moderation: Arc<dyn Moderation>`. The container fills the fields when it builds the action. An action's fields are services, other actions, and config sections, never the data of one use case:

```rust
#[derive(Service)]
pub struct CreateTodo {
    moderation: Arc<dyn Moderation>,
}

impl CreateTodo {
    pub async fn handle(&self, user: &User, new_todo: NewTodo) -> laravel::Result<Todo> {
        //
    }
}
```

Ask for an action with `Inject<T>`, never by building it yourself. When a second caller needs `CreateTodo`, the `store` from [Handlers](#handlers) stops writing the todo itself and calls the action. It takes the action after the user and before the request type, which reads the body and comes last, and names the argument after the action:

```rust
pub async fn store(
    Authenticated(user): Authenticated<User>,
    create_todo: Inject<CreateTodo>,
    Valid(request): Valid<StoreTodoRequest>,
) -> laravel::Result<Redirect> {
    create_todo.handle(&user, request.into()).await?;

    Ok(Redirect::route(index, ()))
}
```

A job, a command, and a listener take `Inject<T>` the same way. Code without injected arguments, such as a scheduled task, calls `laravel::resolve::<CreateTodo>().await?`.

`handle` takes models, enums, scalars, and its own input struct, such as `NewTodo`, which lives next to the action in its file. It returns data, not a response. Its caller decides whether that becomes a redirect, a JSON body, or a console line.

The action owns its `db::transaction`, so its caller doesn't open one around it.

An action can call another action, which it holds in a field, such as `complete_todo: Arc<CompleteTodo>`. Prefer that to copying a sequence of writes.

## Contracts and services

A contract is a trait for a system outside the application, such as a moderation API, one per file in `src/contracts/`: `contracts/moderation.rs` holds `Moderation`, with the structs it takes and returns. Rust can't call an `async fn` through `dyn`, so add the `async-trait` crate and put `#[async_trait]` on the trait and on each implementation. A service implements it in `src/services/<name>/`, with the real implementation and a fake in their own files, and a `resolve` function in `mod.rs` that picks one:

```text
src/services/moderation/
├── mod.rs      resolve
├── openai.rs   OpenAiModeration
└── fake.rs     FakeModeration
```

The fake lives in `src/`, not `tests/`, so a local server runs on it without the provider's credentials. `resolve` returns the real implementation when the provider's key is set, such as `OPENAI_API_KEY` in the `OpenAi` section of `config/services.rs`, and the fake otherwise. `src/app.rs` binds it with `singleton_as`:

```rust
// src/services/moderation/mod.rs
pub async fn resolve(container: Container) -> laravel::Result<Arc<dyn Moderation>> {
    //
}

// src/app.rs
.with_services(|app| {
    app.singleton_as(services::moderation::resolve);
})
```

Everything else asks for the trait, `Inject<dyn Moderation>`, never `Inject<OpenAiModeration>`.

Tests always run on the fake: `for_testing` in `src/testing.rs` ignores `.env`, so the key is never set there. Don't set it for tests. Test the real implementation with unit tests at the end of its own file, such as `services/moderation/openai.rs`.

Give every third-party API a contract and a service, however the application calls it: `laravel::http::client`, the provider's SDK, or gRPC. Call `laravel::http::client` directly only for a URL that comes from data, such as a link a user pasted or a customer's webhook. Use Laravel Rust's own fakes for the queue, storage, mail, and events.

`src/services/` holds only the implementations of contracts, never business logic: a `TodoService` with `create`, `complete`, and `archive` is three handlers, or three [actions](#actions) when other callers share them.

## Drivers

A driver plugs a backend that the framework doesn't support into one of its systems, such as a cache store on Memcached, or a notification channel on Discord. Put it in `src/drivers/`, in the file of the system it extends, named after that system: `drivers/cache.rs` holds `MemcachedStore`, `drivers/mail.rs` holds `PostmarkTransport`, and `drivers/notifications.rs` holds the `Discord` channel. Register it in `src/app.rs`, except a notification channel, which `#[notification::channel]` registers. Put its settings in `src/config/`. A driver implements a framework trait, not a contract, so it has no fake.

A custom user provider, which implements `UserProvider` to choose who can log in, is a driver too: `drivers/auth.rs` holds it, named after the users it lets in, such as `ActiveUsers`. The framework calls its write methods, such as `update_password`, the way it calls a handler. Its write goes there, like any use case, and moves to an action when a second caller shares it.

## Models

Put a `#[model]` struct in a singular module in `src/models/`, one per table. Declare its relations, such as `#[belongs_to]` and `#[has_many]`, as fields of the model. Keep the table's scopes and its read functions in the same file:

```rust
#[model]
#[derive(Clone, Debug, Serialize)]
pub struct Todo {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub status: TodoStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Todo {
    pub fn is_open() -> Condition {
        Self::status.eq(TodoStatus::Open)
    }

    pub fn latest_for(user: &User) -> Builder<Todo> {
        user.todos().order_by(Self::created_at.desc())
    }
}
```

The owner declares the other side, `#[has_many] pub todos: HasMany<Todo>` on `User`. Give each foreign key between two models a relation on both of them: `#[belongs_to]` on the model with the key, and `#[has_many]` or `#[has_one]` on the owner. Use `#[belongs_to_many]` for a join table. A relation can't share a column's name, so name it after what it holds.

Write a read of one line where it's needed. Put a read that orders, limits, or joins in an associated function of the model, such as `Todo::latest_for(&user)`. It returns the query, and its caller runs it. A handler paginates it, as in `Todo::latest_for(&user).paginate(15)`, because the page comes from the request. A read that answers a question rather than listing rows, such as `user.follows(&other)` returning a `bool`, is an async method of the model that returns the answer.

Re-export the model with its factory, `pub use todo::{Todo, TodoFactory};`, as the skeleton does for `User`.

Put the model's factory in the same file, below the model. A factory is a `#[factory(Todo)]` unit struct with a `definition` and one method per state:

```rust
#[factory(Todo)]
pub struct TodoFactory;

impl TodoFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Todo> {
        create!(Todo {
            user: User::factory(),
            title: fake.sentence(),
            status: TodoStatus::Open,
        })
    }

    pub fn completed(self) -> Self {
        self.state(|todo, _| todo.status(TodoStatus::Completed))
    }
}
```

The factory lives in `src/`, not `tests/`, because the test crate reaches it as `Todo::factory()`.

A row that isn't a whole model, read with `db::FromRow`, goes in `src/models/`, next to its query.

A model doesn't dispatch jobs, send mail, call a contract, or know about HTTP. Its methods answer questions about the row it holds. A model hook, `#[model(hooks)]`, may change what a write stores or refuse the write, but a side effect belongs in the caller of the write.

Write the conversion of a model into a mail `Address` once, in the model's file, so no caller repeats the email and the name. Implement each `Receives*` trait of a notifiable, such as `ReceivesMail for User`, in the model's file too.

To link to a model by another column than its key, such as a slug in `/todos/buy-milk`, name the column on the model with `#[model(route_key = "slug")]`. Don't write a separate type for it.

## Enums

Put every enum in `src/enums/`, even one that only a request or a job takes, such as a filter. Put the enums of one model in one file there, named in the singular like the model's file, so `enums/todo.rs` holds `TodoStatus` and `TodoPriority`. Give an enum that belongs to no single model, such as the `Weekday` that a repeating todo and a reminder share, a file of its own. Derive `db::Enum` when a column stores it, and give it the methods that answer questions about its values, so a `match` on the status doesn't spread across the application:

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, db::Enum)]
#[serde(rename_all = "snake_case")]
pub enum TodoStatus {
    Open,
    Completed,
    Archived,
}

impl TodoStatus {
    pub fn is_completable(self) -> bool {
        matches!(self, Self::Open)
    }
}
```

Prefer an enum to a string, a boolean flag, or two optional fields that must agree. Reuse a model's enum rather than writing a second one for the same values: a filter where none means all takes `Option<TodoStatus>`, not a `TodoStatusFilter` with an `All` case.

## Errors

Put an error type of the application in `src/errors/`, in the file of its model, such as `errors/todo.rs` for `TitleFlagged`, or of its subject, such as `errors/moderation.rs` for `ModerationError`. An action, a service, or a handler returns it, so it lives below all of them. When it can reach a response, give it its status next to the type, with `#[derive(Status)]` and `#[status(..)]`. Decide how an error renders and how it's reported in `with_exceptions` in `src/app.rs`, and map an error type from another crate to its status there.

## Handlers

A request passes through a route, a request type when it sends input, and a handler. The request type validates and authorizes the input, and the handler runs one use case and returns a page, a redirect, or, in an API, a resource:

```rust
pub async fn index(user: Authenticated<User>) -> laravel::Result<Response> {
    let todos = Todo::latest_for(&user).paginate(15).await?;

    inertia::render("Todos/Index", props! { todos })
}

pub async fn store(Authenticated(user): Authenticated<User>, Valid(request): Valid<StoreTodoRequest>) -> laravel::Result<Redirect> {
    create!(Todo {
        user: &user,
        status: TodoStatus::Open,
        ..request
    })
    .await?;

    Ok(Redirect::route(index, ()))
}

pub async fn destroy(user: Authenticated<User>, todo: Todo) -> laravel::Result<Redirect> {
    user.authorize(TodoPolicy::delete, &todo).await?;

    todo.delete().await?;

    Ok(Redirect::route(index, ()))
}
```

Give each resource one module in `src/http/handlers/`, and give the module only the seven resource actions: `index`, `create`, `store`, `show`, `edit`, `update`, and `destroy`. Register each handler in the route file with its own line, so the file reads as the list of the application's URLs:

```rust
route.get("/todos", todos::index);
route.post("/todos", todos::store);
route.put("/todos/{todo}", todos::update);
route.delete("/todos/{todo}", todos::destroy);
```

When several handlers return the same kind of response, such as a `202 Accepted` with a link to check on the work later, give it a type in `src/http/responses.rs`, such as `Accepted`.

Give each handler one URL. A handler with two URLs can't build its link, so `Redirect::route` to it fails at runtime.

When a handler needs another verb, the verb names a resource that the application hasn't modelled yet. Make that resource a module of its own, and map the verb to one of the seven actions. The new module gets its own request type and policy method:

| Instead of | Write |
| --- | --- |
| `todos::complete`, `todos::reopen` | `todos::status::update` |
| `todos::reorder` | `todos::order::update` |
| `auth::show_login`, `auth::login`, `auth::logout` | `authenticated_session::create`, `store`, `destroy` |
| `sign_up` | `registered_user::store` |
| `passwords::show_forgot_password`, `passwords::send_reset_link` | `password_reset_link::create`, `store` |
| `passwords::show_reset_password`, `passwords::reset_password` | `new_password::create`, `store` |
| `verification::notice`, `verification::resend`, `verification::verify` | `email_verification::create`, `store`, `show` |
| `logout_other_devices` | `other_browser_sessions::destroy` |
| `social::redirect`, `social::callback` | `social_session::create`, `show` |
| `lists::switch` | `current_list::update` |
| `dashboard::show` | `todos::index` at `GET /dashboard` |

When a button changes the state of a record on its own, such as complete, reopen, archive, pause, or publish, the state is the resource. Give the record a singular `status` module in its folder with one `update` handler, such as `todos::status::update` at `PUT /todos/{todo}/status`, and take the new state as an [enum](#enums). Never invent a resource for one state, such as `completed_todos`: it splits one column across two modules. When the state is a field of the record's own form, such as a status select next to a todo's title, it's a field of the record's request type, and `update` saves it with the rest.

Name a module in the plural. Name it in the singular when there's exactly one of that resource for the user or for its parent, such as `profile`, `current_list`, or a todo's `status`. A singular resource has no `index`, and no ID of its own in its URL. Authentication keeps the names of Laravel's starter kits, such as `registered_user` and `new_password`, in the singular.

Name a module after the record that its handlers read and write, never after a page or a URL.

A file served as it is, such as `robots.txt` or an icon, goes in `public/`, with no route. A page with no model behind it, such as the landing page or a sitemap built at request time, is a singular resource named after what it serves, with one `show` handler: `landing::show` at `GET /`, `sitemap::show` at `GET /sitemap.xml`.

Put a resource that belongs to another one in its parent's folder, as in `http/handlers/todos/comments.rs`, and give it URLs under its parent's, such as `route.post("/todos/{todo}/comments", todos::comments::store)`. The parent's own handlers then move to `http/handlers/todos/mod.rs`, next to `pub mod comments;`. Its request types, tests, and pages follow the same path: `http/requests/todos/comments.rs`, `tests/feature/http/todos/comments.rs`, and `pages/Todos/Comments/Index.tsx`. Nest a module only when its URL goes through its parent's ID, as `/todos/{todo}/comments` does. What belongs to the current user stays flat, with a singular name, such as `profile` or `password`.

## Request types

Put each input in `src/http/requests/`, in one file per resource that mirrors its handler module, such as `requests/todos.rs` for `handlers/todos.rs`, and mark it `#[laravel::form]`. It holds the rules and the authorization, so the handler receives only a valid input from a user who may send it. Don't repeat its rules or its checks in the handler.

When the handler writes the input to a model, name the model with `fills`, so the request type lists the columns that the request may write, and the handler fills them with `..request` in `create!` or `update!`, as [Handlers](#handlers) shows:

```rust
#[laravel::form(fills = Todo)]
#[validate(authenticated)]
pub struct StoreTodoRequest {
    #[validate(required, max_length = 255, ValidReachableUrls)]
    pub title: String,
}
```

When an [action](#actions) runs the use case instead, convert the request into the action's input, such as `NewTodo`, and keep that `From` conversion in the request's file.

A handler that reads no field, such as a `GET` or a `DELETE`, has no request type. Its route logs the user in, and it checks a policy itself, as `destroy` does in [Handlers](#handlers).

A handler's other input goes in the same file, next to its request types: a struct of route parameters, such as `ArchiveParams`, or a body that `request.json()` or `request.parse()` reads, such as `ImportedTodo`. It stays in `src/http/`, because only the handler sees it.

## Policies

Put a rule about what a user may do to a record in `src/policies/`, one policy per model, and name each method after the action it allows:

```rust
pub struct TodoPolicy;

#[policy]
impl TodoPolicy {
    pub fn delete(user: &User, todo: &Todo) -> Access {
        if user.id != todo.user_id {
            return Access::deny_as_not_found();
        }

        Access::allow()
    }
}
```

Name the policy on the request type, so Laravel Rust loads the record once, for both the policy and the handler:

```rust
#[laravel::form(fills = Todo)]
#[validate(authorize(TodoPolicy::update, route("todo")))]
pub struct UpdateTodoRequest {
    #[validate(required, max_length = 255)]
    pub title: String,
}
```

Don't write a check in an action. It runs for jobs and commands too, where no user is signed in.

## Resources

Resources are for APIs. Every API response that has a body returns a resource: a handler of a route in `src/routes/api.rs` never returns a model, a `json!` value, or a struct of its own. A response with no body, such as a `204 No Content` from `destroy`, needs no resource. A resource shapes the body of a JSON API response. Put it in `src/http/resources/`, in the file of its model, such as `http/resources/todo.rs`. It lists each field that leaves the server, so a new column never reaches the API's clients by accident, and it holds the values derived for them:

```rust
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodoResource {
    id: i64,
    title: String,
    status: TodoStatus,
    can_complete: bool,
}

impl From<Todo> for TodoResource {
    fn from(todo: Todo) -> Self {
        //
    }
}
```

A page gets no resource. Its handler passes the models as they are, as in `props! { todos }`, and changes the props right there only when the page needs something else. A value about the whole page becomes a prop of its own, such as `can_create`. A column the page mustn't receive, such as a heavy body on a list, is left out by mapping the rows to the fields the page shows, with `json!` in the handler: `.map(|post| json!({ "title": post.title, "slug": post.slug }))`. Never map them into a struct of their own, such as a `PostSummary`, even when two handlers show the same fields. A value about each row, such as whether the user liked it or may delete it, goes in that row, in the same `json!` map, so it travels with the row when a paginator or an endless list loads more.

A page's head metadata follows the same split. Defaults and error pages go in `with_head` in `src/app.rs`, and a title known ahead of time goes on its route or group with `.with_head(..)`. A handler adds metadata from the request with `head::merge(..)`. When a model describes its own page, write `From<&Todo> for Head` in `http/resources/todo.rs`, not in the model, so the handler calls `head::merge(&todo)`. A `Schema` struct for structured data, such as `JobPosting`, goes in `http/resources/<model>.rs` too, in the file of the model it describes.

A resource of one row doesn't query. Its caller loads the rows and passes them in. A resource of a whole response, which gathers several reads, may have an `async fn load` that calls the read functions of its [models](#models). It never builds a query itself.

## Session state

Some state lives in the session between requests, such as the filter that a user picked for their todos, or the page to return to after a form. Give each one a type in `src/http/session/`, in the file of its model, such as `http/session/todo.rs`, with the session key and the functions that read and write it:

```rust
#[derive(Default, Serialize, Deserialize)]
pub struct TodoFilter {
    pub status: Option<TodoStatus>,
}

impl TodoFilter {
    const KEY: &'static str = "todo_filter";

    pub fn current(session: &Session) -> Self {
        //
    }

    pub fn clear(session: &Session) {
        //
    }
}
```

A handler, a middleware, or a request type calls it with the request's `Session`. When it must also change the database, write there.

## Routes and middleware

Register URLs in `src/routes/web.rs` for pages with sessions, `src/routes/api.rs` for stateless APIs, and `src/routes/channels.rs` for broadcast channels. A route file is a list of URLs: don't write a handler's body in it, except for a one-line fallback, or a channel's short authorization closure in `channels.rs`.

Build a URL from its handler, with `Redirect::route(todos::index, ())` or `laravel::url::route(..)`. Renaming or deleting the handler then fails to compile. A handler without a route, or a missing parameter, fails only at runtime.

Design a `GET` URL for the person who reads it, and a `POST`, `PUT`, `PATCH`, or `DELETE` URL for the code. A user bookmarks and shares a `GET` URL, so it stays readable: `/todos/{todo}/edit`, `/settings/profile`. A form's URL names only its resource, and its method is the action's own:

| Action | Method and URL |
| --- | --- |
| `todos::store` | `POST /todos` |
| `profile::update` | `PUT /settings/profile` |
| `todos::status::update` | `PUT /todos/{todo}/status` |
| `todos::comments::store` | `POST /todos/{todo}/comments` |

Keep a URL that a system outside the application calls, such as a webhook or an OAuth endpoint. Changing it breaks that caller.

Authentication follows the same rule. Its pages keep the URLs that users, password managers, and Laravel expect, and its forms send to the URL of their resource:

| Handler | Method and URL |
| --- | --- |
| `authenticated_session::create` | `GET /login` |
| `authenticated_session::store` | `POST /authenticated-session` |
| `authenticated_session::destroy` | `DELETE /authenticated-session` |
| `registered_user::create` | `GET /register` |
| `registered_user::store` | `POST /registered-user` |
| `password_reset_link::create` | `GET /forgot-password` |
| `password_reset_link::store` | `POST /password-reset-link` |
| `new_password::create` | `GET /reset-password/{token}` |
| `new_password::store` | `POST /new-password` |
| `email_verification::create` | `GET /verify-email` |
| `email_verification::store` | `POST /email-verification` |
| `email_verification::show` | `GET /verify-email/{id}/{hash}` |
| `password::edit` | `GET /settings/password` |
| `password::update` | `PUT /settings/password` |
| `other_browser_sessions::destroy` | `DELETE /settings/other-browser-sessions` |
| `social_session::create` | `GET /auth/{provider}/redirect` |
| `social_session::show` | `GET /auth/{provider}/callback` |

`email_verification::show` marks the email verified, and `social_session::show` logs the user in, because the link in an email and a provider's callback can only be a `GET`. Mark each page that Laravel sends users to with `#[laravel::auth::page(..)]`: `home` on the page that a logged-in user lands on, such as `todos::index` at `/dashboard`, `login` on `authenticated_session::create`, and `reset_password` on `new_password::create`. Once `User` derives `MustVerifyEmail`, mark `verification_notice` on `email_verification::create` and `verify_email` on `email_verification::show`. Without it, those two fail at startup.

Put the routes of guests in a `RedirectIfAuthenticated` group, and the others in an `Authenticate` group:

```rust
route.middleware(RedirectIfAuthenticated).group(|route| {
    route.get("/login", authenticated_session::create);
    route.post("/authenticated-session", authenticated_session::store);
    // registered_user, password_reset_link, new_password, social_session
});

route.middleware(Authenticate).group(|route| {
    route.delete("/authenticated-session", authenticated_session::destroy);
    // email_verification, password, other_browser_sessions
});
```

Put each middleware in its own file in `src/http/middleware/`, and attach it to a group in `src/app.rs` or to a route. Use it for work that applies to many routes, such as sharing Inertia props. A check for one handler belongs in its request type, or in the handler when it has none.

Attach a `Throttle` to its route or group in the route file, so the file shows each URL's limit, and a throttle for every API route to the `api` group in `src/app.rs`. A limit chosen from the request, such as from the user's plan, is a `#[middleware]` function in `src/http/middleware/`, such as `throttle_api.rs`. A `Limit` that code counts with `laravel::rate_limit`, such as failed logins, is a `const` in the module that counts it, such as `LOGIN` in `handlers/authenticated_session.rs`.

Put every request guard, which logs a user in from the request instead of the session, such as from an API token, in `src/http/guards.rs`. Attach it to its routes in the route file.

## Jobs

Put a job in `src/jobs/`, in the file of its model, such as `jobs/todo.rs`. A job derives `Queueable`, and `#[job]` goes on the `impl` that holds `handle`, which takes services with `Inject<T>`:

```rust
#[derive(Queueable)]
pub struct ModerateTodo {
    pub todo: Todo,
}

#[job(name = "todos.moderate")]
impl ModerateTodo {
    async fn handle(self, moderation: Inject<dyn Moderation>) -> laravel::Result<()> {
        //
    }
}
```

A use case decides what work follows it, so `dispatch` belongs in the code that runs the use case. Don't write a job that only sends one email: `mail::to(..).queue(..)` already queues it.

A Slack action, `#[slack::action]`, runs as a queued job, so it goes in the file of its model too: `Refund` in `jobs/invoice.rs`. Slack sends the action's path back with each click, so before you move or rename one, give it its old path with `name = ".."`, or the buttons in messages already sent stop working.

Put job middleware, `#[middleware]` from `laravel::queue`, in `jobs/middleware.rs`.

## Mail and notifications

Put a mailable in `src/mail/`, in the file of its model, such as `mail/todo.rs`. It derives `Mailable` and holds the data of one email. It doesn't query the database, so its caller loads what it needs:

```rust
#[derive(Mailable)]
#[mail(subject = "Your todo is due today")]
pub struct TodoReminder {
    pub todo: Todo,
}
```

Its content lives in a view named after the struct in kebab case, so `TodoReminder` renders `resources/views/mail/todo-reminder.html`. Implement `build` yourself only when the message needs tags, headers, or a shape that changes with its data.

Use a notification when one message goes out over several channels, or to a user's preferred channel. Use a mailable for one email. Put a notification in `src/notifications/`, in the file of its model, such as `notifications/todo.rs`.

## Views

A view that a handler renders mirrors the handler, like an Inertia page, in snake case: `todos::index` renders `view("todos.index", ..)` from `resources/views/todos/index.html`. `pages/Error.tsx` renders every error on Inertia routes. A page that a custom renderer in `with_exceptions` shows goes in `pages/Errors/`, named after the error: `Errors/TooManyAttempts.tsx`. To change a framework or package view, copy it to `resources/views/vendor/<namespace>/` with the same path, and edit the copy.

## Events and listeners

Put an event in `src/events/`, in the file of its model, such as `events/todo.rs`, and name it in the past tense. Put a listener in `src/listeners/`, in the file of the model of the event it reacts to: `update_streak` reacts to `TodoCompleted`, so it's in `listeners/todo.rs`. Mark a listener with `#[listener]`, and Laravel Rust discovers it. Don't also register it with `events.listen`, or it runs twice.

```rust
#[derive(Event)]
pub struct TodoCompleted {
    pub todo_id: i64,
}
```

```rust
#[listener]
pub async fn update_streak(event: Event<TodoCompleted>) -> laravel::Result<()> {
    //
}
```

Use an event when other parts of the application react to a fact, and the code that states the fact shouldn't know about them. When a use case always has one known next step, dispatch a job directly from the code that runs the use case. It's easier to follow.

## Commands and the schedule

Put the commands of one resource in one file in `src/console/`, named like the resource, as async functions with `#[command("resource:verb")]`. Name each function after its verb, so `todos:prune` is `prune` in `console/todos.rs`, the way `todos::store` is `store` in `http/handlers/todos.rs`. Don't repeat the resource in the function or the file, as in `prune_todos` or `prune_archived_todos.rs`. Write each description in a `///` line, because the help screen shows it. A command parses its arguments, runs its use case, and prints the result:

```rust
/// Delete each archived todo.
#[command("todos:prune")]
async fn prune(console: &mut Console) -> laravel::Result<()> {
    //
}
```

Write a command as a function, which Laravel Rust discovers. Write a command struct, `#[derive(clap::Parser)]`, only when its input needs one, in the same file, and register it in `src/app.rs` with `add`.

Write seed data as a `#[seeder]` function in `database/seeders/`, using the model factories. Give each seeder its own file, named like the seeder, such as `posts` in `seeders/posts.rs`. The default `database` seeder in `seeders/mod.rs` calls the others in order.

Register scheduled tasks in the `#[schedule::tasks]` function in `src/console/mod.rs`:

```rust
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("todos:prune").daily();
}
```

## Validation rules

Put a custom validation rule in its own file in `src/rules/`. Write one when built-in rules can't express a check, or when several request types would repeat the same check. Use it in `#[validate(..)]` by name:

```rust
pub struct ValidReachableUrls;

impl ValidationRule for ValidReachableUrls {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        //
    }
}
```

A rule that needs an outside system calls its contract, as in `laravel::resolve::<dyn CrateRegistry>()`. When the system is down, the field fails with a message to try again, never a server error.

## Support

`src/support/` holds small helpers that talk to nothing: no database, no queue, no outside system. Formatting, parsing, hashing, and signature checks fit. Each one is a function or a small type in a file named after what it does, such as `support/urls.rs` or `support/due_dates.rs`. A file named `helpers.rs`, `utils.rs`, or `common.rs` says nothing about what it holds.

Before adding a helper, check that the framework doesn't have one, such as `laravel::str` or `laravel::time`. A helper that reads the database, or works out an answer from a model's rows, is a model function, one that writes belongs in its caller, and one that calls an outside system is a contract and a service.

Put a function that only one module uses in that module. Move it to support at the second caller.

## Feature flags

Put every `#[flag]` function in `src/features.rs`, named in the snake case of the feature, such as `todo_reminders`. Callers write `features::todo_reminders`. When a flag's value is more than on or off, put its type in `src/enums/`.

## Config

`src/config/` holds the framework's sections, one file each, such as `cache.rs` and `database.rs`, where a `#[config::section]` function changes one of them. Put the settings of each third-party service that the application calls, such as `OpenAi`, in `src/config/services.rs`, as a `#[derive(Debug, Clone, Section)]` struct next to the skeleton's `Resend` and `Aws`. Give settings that belong to the application itself, such as the length of a free trial, a file of their own, named after them, such as `src/config/billing.rs`.

```rust
#[derive(Debug, Clone, Section)]
pub struct OpenAi {
    #[env("OPENAI_API_KEY")]
    pub key: Option<String>,
}
```

Take it in a handler or job with `Section<OpenAi>`, and read it elsewhere with `laravel::config().section::<OpenAi>()`. Add each variable to `.env.example`, with no secret value.

## The entry files

`src/app.rs` configures the application: its migrations, packages, auth, routes, middleware, service bindings and drivers, command structs, ticks, exceptions, logging, and head defaults. It holds no business logic. Don't split it into service providers inside the application: a service provider is for a package.

Register each tick with `with_ticks`, and keep its function in `src/ticks.rs`, next to the state it flushes, such as `flush_view_counts` and the `ViewCounts` service that handlers fill with `Inject<ViewCounts>`.

Keep `src/main.rs` as the skeleton wrote it. `src/lib.rs` holds only `mod` lines and the re-export of `configure` and `create`. `src/testing.rs` builds the application of each test, so change test configuration, such as the database URL, there and not in each test.

## Tests

The skeleton starts with its tests as separate files in `tests/`, such as `tests/welcome.rs`. Each of them compiles and links as its own binary, which gets slow as an application grows. When you add the first test of your own, move them into one crate, with its root in `tests/feature/main.rs`, and mirror the path of the entry point:

| Entry point | Test |
| --- | --- |
| `src/http/handlers/todos.rs` | `tests/feature/http/todos.rs` |
| `src/console/todos.rs` | `tests/feature/console/todos.rs` |
| `src/jobs/todo.rs` | `tests/feature/jobs/todo.rs` |
| A route without a handler, in `src/routes/web.rs` | `tests/feature/routes/web.rs` |

Declare each directory in `tests/feature/main.rs`, and keep a helper that several test files share there:

```rust
mod console;
mod http;
mod jobs;
```

Test an action through its callers. It has no test file in `tests/feature/` and no `mod tests` of its own, because each caller's test runs it with the input that caller sends.

Test everything else on its own, as a unit test in a `#[cfg(test)] mod tests` at the end of its file: a policy, a model's reads, an enum, a validation rule, a resource, a service's real implementation, or a support helper, such as `TodoPolicy::delete(&user, &todo)` and `Todo::latest_for(&user)`. A unit test that needs the application, such as one that creates records, takes `#[laravel::test(app = crate::testing::create)]` and an `Application` argument, such as `_app: Application`, because the plain attribute looks for the `app` crate from outside. A feature test in `tests/feature/` is only for the entry points in the table.

## Decision rules

- Prefer framework features over new helpers or dependencies. Laravel Rust's `#[model]`, `#[laravel::form]`, `#[job]`, pagination, and `mail::to(..).queue(..)` usually already do the job.
- Avoid speculative abstractions. A contract without an outside system, an option without a caller, or a layer that only forwards calls doesn't earn its place.
- Keep one crate. Don't split the application into a Cargo workspace.
- Extract a package with its own service provider only when a second application needs the same code.
