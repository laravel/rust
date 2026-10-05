# laravel-omega-skeleton

The application skeleton every new Laravel Omega app starts from, `laravel/laravel`'s counterpart. It pairs the [Laravel Omega framework](../laravel-omega) with [Inertia](../inertia-omega) and React 19, TypeScript, Tailwind 4 and Vite 8.

## Running

```bash
cp .env.example .env
cargo run -- key:generate    # sets APP_KEY, which encrypts cookies and sessions
npm install
npm run dev          # Vite on :5173 (writes public/hot)
cargo run            # http://127.0.0.1:8000
```

While Vite runs, pages load their assets from it and are server-side rendered through it. For production:

```bash
npm run build:ssr                # public/build and bootstrap/ssr/app.js
node bootstrap/ssr/app.js        # the SSR server on :13714
cargo run --release
```

The binary is also the console: `cargo run -- route:list` (add `--json` or `-v`), `cargo run -- list`.

## Layout

| Path | |
| --- | --- |
| `Cargo.toml` | The project's name, in `[package]`. Its library is always named `app`, like PHP Laravel's `App` namespace, so code never mentions the project's name |
| `src/app.rs` | Configures the application: config, packages' service providers, services, routing and middleware (`bootstrap/app.php`, `bootstrap/providers.php`). There's no `AppServiceProvider`: `with_services` and `booted` do its job. `app::configure()` is the builder, which `main` builds; `app::create()` builds it from your `.env` and environment, for serving it from code of your own, never for tests |
| `src/routes/web.rs` | Web routes, with sessions and Inertia |
| `src/routes/api.rs` | API routes, prefixed with `/api` and stateless |
| `src/http/handlers/` | Handlers: async functions, in a module per resource (`users::index`, `users::show`), where PHP Laravel has controller classes (`app/Http/Controllers`) |
| `src/http/middleware/` | Middleware, including `HandleInertiaRequests`, which shares data with every page |
| `resources/views/app.html` | The root view: the HTML document pages render in, with `@vite`, `@inertiaHead` and `@inertia` directives |
| `resources/js/pages/` | Page components |
| `public/` | Static files, served as-is |
| `storage/framework/sessions/` | Session files, with the default `file` driver |
| `tests/` | Tests that send requests to the application |
| `tests/common/mod.rs` | What every test shares (`phpunit.xml`, `TestCase`): `common::app()`, the application with an environment of its own, so tests never read `.env` or the shell's variables |

## Features

A cheatsheet of what Laravel Omega does. The [framework's documentation](../laravel-omega/docs/README.md) explains each part.

### Routing

```rust
// src/routes/web.rs
route.get("/", home);
route.get("/users/{user}", users::show);                        // Path<u64> extracts {user}
route.post("/users", users::store);                             // also put, patch, delete, options, any
route.on(&[Method::GET, Method::POST], "/search", search);
route.get("/files/{*path}", files::show);                       // wildcard
route.redirect("/old", "/new");                                 // or permanent_redirect
route.fallback(not_found);

route.prefix("/admin").middleware(EnsureAdmin).group(|route| {
    route.get("/", admin::dashboard);
});

route.post("/webhooks/stripe", stripe).without_middleware::<PreventRequestForgery>();
```

### Requests

```rust
async fn store(request: Request) -> laravel::Result<Redirect> {   // reads the body, so it's the last argument
    request.input("user.name");                                 // JSON or form, merged with the query string
    request.string("name");
    request.integer("age");
    request.boolean("subscribe");
    request.has("name");
    request.filled("name");
    request.only(&["name", "email"]);
    request.except(&["password"]);
    request.query("page");
    let input: NewUser = request.parse()?;                      // 422 when it doesn't match

    request.method();
    request.path();                                             // /users/1
    request.url();                                              // https://example.com/users/1
    request.full_url();
    request.is("admin/*");
    request.route_is(users::show);
    request.route_param("user");
    request.header("accept");
    request.bearer_token();
    request.ip();
    request.cookie("theme");
    request.expects_json();
    request.config().app.name;
    // ..
}
```

### URLs and redirects

```rust
laravel::route(users::show, 1)?;                      // http://localhost/users/1; routes have no names
laravel::route(comments::show, (1, 2))?;              // positional
laravel::route(users::index, [("page", 2)])?;         // parameters by name; extras join the query string
laravel::url("/about");

Redirect::to("/dashboard");
Redirect::route(users::show, 1)?;
Redirect::back();
Redirect::to("/new").permanent();                   // or .status(StatusCode::SEE_OTHER)
```

### Middleware

```rust
struct EnsureAdmin;

impl Middleware for EnsureAdmin {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        laravel::abort_unless(is_admin(&request), 403)?;
        Ok(next.run(request).await)
    }
}

// src/app.rs
.with_middleware(|middleware, _| {
    middleware.append(LogRequests);                                         // global; also prepend
    middleware.web(|web| { web.append(inertia::middleware(HandleInertiaRequests)); });   // or api(..)
    middleware.replace(PreventRequestForgery::new().except(["webhooks/*"]));
    middleware.remove::<ConvertEmptyStringsToNull>();
    middleware.trust_proxies(["10.0.0.0/8"]);
    middleware.append(layer(CompressionLayer::new()));                      // any tower layer
})

MiddlewareGroup::new().with(Authenticate).with(EnsureAdmin);                // a reusable group
```

### Errors

```rust
let user = find(id).await.or_abort(404)?;
laravel::abort_if(!user.can_edit(&post), 403)?;
laravel::abort_unless(user.is_admin(), 403)?;
laravel::abort!(409, "That name is taken");
let file = std::fs::read("data.json")?;               // any error is a 500

// src/app.rs
.with_exceptions(|exceptions, config| {               // after packages' `exceptions`
    exceptions
        .status::<PaymentFailed>(402)                       // a client status: not reported
        .render(|error: &PaymentFailed, request, status| {  // newest renderer first; `None` falls through
            if request.expects_json() {                     // `api` routes always do
                return Some((status, Json(json!({ "message": error.to_string() }))).into_response());
            }
            Some((status, request.inertia()?.render("Billing/Declined", props! {})).into_response())
        })
        .report(|error: &GatewayDown| { /* send to an error tracker */ })
        .dont_report::<ClientDisconnected>();
})
```

### Configuration

```rust
// .env and Laravel's defaults cover most settings. To change a section in code, add a
// config file: see docs/configuration.md#config-files.
// src/config/session.rs: the defaults read from the environment, with your changes
pub fn config(env: &Env) -> Session {
    Session { driver: env.get("SESSION_DRIVER").unwrap_or(Driver::File), ..Session::from_env(env) }
}

// Your own sections, in src/config/mod.rs
config.set(Services { stripe_key: env.get("STRIPE_KEY").expect("STRIPE_KEY is required") });

async fn checkout(services: Section<Services>) { /* services.stripe_key */ }
request.config().section::<Services>();
request.config().get::<Services>();                   // Option
```

### Service container

```rust
// src/app.rs: runs after every package's provider
Application::configure()
    .with_services(|app| {                                // app.config() is final here
        app.instance(HttpClient::new());
        app.singleton(|app| async move {
            let http = app.get::<HttpClient>().await?;
            Ok(Stripe::new(http.clone(), &app.config().section::<StripeConfig>().key))
        });
    })
    .booted(|app| {                                       // every service is built
        app.service_mut::<Events>().listen(send_receipt);
    })

// A package's provider, or a group of the app's own, has the same hooks
impl ServiceProvider for StripeServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(StripeConfig::from_env(env));          // defaults, before the app's with_config
    }

    fn register(&self, app: &mut Registrar) { /* … */ }
    fn boot(&self, app: &mut Container) -> laravel::Result<()> { /* … */ Ok(()) }

    fn routes(&self, routing: &mut Routing, config: &Config) { routing.web(stripe_routes); }
    fn middleware(&self, middleware: &mut MiddlewareConfig, config: &Config) { middleware.web(|web| { web.append(Billing); }); }
}

async fn checkout(stripe: Inject<Stripe>) { /* .. */ }    // in handlers
request.service::<Stripe>();                               // in middleware
laravel::service::<Stripe>();                                // anywhere else in a request
```

### The context

```rust
// Computed once per request (or app.scope); concurrent calls share the computation.
pub async fn current_team() -> Option<Team> {
    laravel::once(|| async { laravel::service::<Teams>().current().await }).await
}

// Once per context and key. The closure can't capture, so values go in the key.
pub async fn find_post(team_id: u64, slug: &str) -> Option<Post> {
    laravel::once_for((team_id, slug), |(team_id, slug)| async move {
        laravel::service::<Posts>().find(team_id, slug).await
    })
    .await
}

// Spawned tasks take the context along.
let context = Context::current().expect("handling a request");
tokio::spawn(context.scope(async { laravel::route(home, ()) }));

// In tests, run helpers without a request: URLs start with APP_URL.
let team = common::app().scope(current_team()).await;
```

### Cookies

```rust
let cookies = laravel::cookies();

cookies.get("theme");                                                     // decrypted, or queued
cookies.has("theme");
cookies.queue(("theme", "dark"));                                         // until the browser closes
cookies.queue(Cookie::build(("remember", "1")).max_age(Duration::days(30)));
cookies.forget("theme");
cookies.has_queued("theme");
cookies.unqueue("theme");

middleware.replace(EncryptCookies::except(["theme"]));                    // not encrypted
```

### Sessions

```rust
async fn store(session: Session) -> laravel::Result<Redirect> {
    session.put("cart.items", vec![1, 2]);              // dot-notation keys
    session.get::<Vec<u64>>("cart.items");
    session.pull::<String>("coupon");
    session.has("cart");                                // or exists, for null values
    session.forget("cart");
    session.flush();

    session.flash("status", "Saved!");                  // for the next request
    session.now("status", "Saved!");                    // for this one
    session.reflash();
    session.keep(&["status"]);

    session.regenerate()?;                              // after logging in
    session.invalidate()?;                              // after logging out
    session.token();
    session.previous_url();
    // ..
}
```

Drivers: `SESSION_DRIVER=file` (the default), `cookie` or `array`. `SESSION_ENCRYPT=true` encrypts them at rest.

### Encryption

```rust
let payload = laravel::crypt::encrypt_string("secret")?;   // Laravel-compatible
laravel::crypt::decrypt_string(&payload)?;
laravel::crypt::encrypt(&order)?;                          // any serde value
let order: Order = laravel::crypt::decrypt(&payload)?;
```

`APP_KEY` from `cargo run -- key:generate`, `APP_CIPHER` (`AES-256-CBC` by default), `APP_PREVIOUS_KEYS` for rotation.

### Forgery protection

```rust
middleware.replace(PreventRequestForgery::new().except(["webhooks/*"]));
middleware.replace(PreventRequestForgery::new().origin_only());       // Sec-Fetch-Site only
middleware.replace(PreventRequestForgery::new().allow_same_site());   // subdomains too
```

Same-origin requests pass. Others need the CSRF token: `_token`, `X-CSRF-TOKEN`, or `X-XSRF-TOKEN` (sent by Inertia from the `XSRF-TOKEN` cookie). A mismatch is a `419`.

### Inertia

```rust
pub async fn show(inertia: Inertia) -> inertia::Response {
    inertia.render("Users/Show", props! {
        "user" => user,
        "stats" => inertia::lazy(|| async { stats().await }),             // only when sent
        "billing" => inertia::optional(|| async { billing().await }),     // only when asked for
        "activity" => inertia::defer(|| async { activity().await }).group("feed"),
        "flags" => inertia::always(flags),                                // even on partial reloads
        "posts" => inertia::merge(posts).match_on("id"),                  // or deep_merge(..)
        "plans" => inertia::once(|| async { plans().await }),             // remembered by the client
        "feed" => inertia::scroll(paginator),                             // <InfiniteScroll>
    })
}

pub async fn store(inertia: Inertia, Json(form): Json<NewUser>) -> Response {
    if form.name.is_empty() {
        let errors = ValidationErrors::new().with("name", "The name field is required.");
        return inertia.back_with_errors(errors).into_response();   // shared as the `errors` prop
    }

    inertia.flash("toast", "User created!");
    Redirect::route(users::index, ()).into_response()              // a Result: errors render too; or Redirect::back(), inertia.location(url)
}

inertia.render("Billing", props).encrypt_history(true);
inertia.clear_history();

// src/http/middleware/handle_inertia_requests.rs
fn share(&self, request: &Request) -> Props {
    props! { "name" => request.config().app.name.clone() }
}
```

`INERTIA_SSR=true` server-side renders pages.

### Testing

```rust
mod common;

use laravel::testing::MakesHttpRequests;

#[tokio::test]
async fn users_can_be_created() {
    let app = common::app();

    app.get("/").await.assert_ok().assert_see("Welcome");
    app.post("/users").json(&json!({ "name": "Taylor" })).await.assert_redirect_to_route(users::show, 1);
    app.post("/login").form(&[("email", "taylor@laravel.com")]).await.assert_redirect_to("/dashboard");
    app.get("/users/1").header("accept", "application/json").await.assert_json_path("name", "Taylor");

    let first = app.post("/cart").await;
    app.get("/cart").with_cookies_from(&first).await.assert_ok();   // keeps the session

    app.get("/users/1")
        .await
        .assert_inertia()
        .component("Users/Show")
        .equals("user.name", "Taylor")
        .missing("user.password");
}
```

Also `assert_status`, `assert_created`, `assert_not_found`, `assert_forbidden`, `assert_unprocessable`, `assert_server_error`, `assert_header`, `assert_dont_see` and `assert_json`.

### Console

```bash
cargo run                                   # serve on 127.0.0.1:8000 (--host, --port)
cargo run -- route:list                     # --json, -v, --handler=users, --path=admin
cargo run -- key:generate
cargo run -- list
```

## Testing

```bash
cargo test
```
