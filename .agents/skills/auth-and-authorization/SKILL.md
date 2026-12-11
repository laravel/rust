---
name: auth-and-authorization
description: Implements authentication, login flows, session/request guards, policies, and permission checks in Laravel for Rust. Use when working on login, registration, logout, protected routes, policies, email verification, password resets, or social login.
---

# Authentication & Authorization

Consult the installed framework docs (locate via `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`) for complete details: `authentication.md`, `authorization.md`, `passwords.md`, `verification.md`, and `social-login.md`.

## Authentication

- Your user model derives `Authenticatable` (wired to the session guard in `src/app.rs` via `auth.session::<model::Users<User>>()`).
- Neither `PasswordHash` nor `RememberToken` implements `Serialize`, so always annotate both with `#[serde(skip)]` on `User`—this prevents secrets from leaking into Inertia props or JSON responses.
- Mark core auth page handlers with `#[laravel::auth::page(...)]` (e.g., `#[laravel::auth::page(login)]`) only for the pages your app uses so guest redirects, password resets, and email verification links resolve to the right routes.
- Extract the signed-in user in handlers with `Authenticated(user): Authenticated<User>` (or `Auth<User>` and `auth.user().await?` when guests are allowed). Protect route groups with auth middleware—don't hand-roll session checks inside handlers.
- Register one session guard for one `User` type. Represent roles (like admin) on `User` and check them in policies rather than adding extra guards.
- Apply rate limiting to login, password reset, and verification endpoints.

The starter registers the guard but leaves login, registration, and logout routes to the application. Mark the login page, then post the form to a handler that takes `Auth<User>`:

```rust
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("auth/Login", props! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
```

- `Password` keeps the plain text out of logs and fails validation when it is too long to hash. Do not use `String` for a password field.
- `attempt` returns a validation error on bad credentials, so the browser goes back to the form with the message on the `email` field and a JSON client gets a `422`. `attempt` also regenerates the session ID and rehashes the password when `BCRYPT_ROUNDS` changed.
- `Redirect::intended` returns the user to the page that sent them to login, and falls back to the route you pass.
- To log in a user you just created, call `auth.login(&user).await?` instead. `create!` hashes the password on its own.

Throttle failed attempts so nobody can try thousands of passwords a minute. Extract `ValidRequest<Login>` so you have the request IP, check the limit before `attempt`, and count only failures:

```rust
use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

pub async fn login(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);

    let key = format!("login:{}|{}", login.email.to_lowercase(), login.request().ip());

    rate_limit::check(&key, limit).await??;

    if let Err(error) = auth.attempt(&login.email, &login.password).remember(login.remember).await {
        rate_limit::hit(&key, limit).await?;

        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
```

### Protecting Routes & Logging Out

Put the login page in a guests-only group and protected pages in an authenticated group in `src/routes/web.rs`:

```rust
// src/routes/web.rs
use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{auth, dashboard, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
    });

    route.fallback(async || laravel::abort(404));
}
```

`Authenticate` redirects a guest to the marked login page (or answers `401` to a JSON request), and `RedirectIfAuthenticated` sends a signed-in user to the marked home page. For a handler that allows both, take `Auth<User>` and call `auth.user().await?`, which returns `Option<User>`.

Log out with `Auth::logout`, and clear Inertia history so the browser's back button cannot show the pages the user saw while signed in:

```rust
use laravel::auth::Auth;
use laravel::inertia::Inertia;
use laravel::prelude::*;

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
```

`logout` clears the session, regenerates the session ID and CSRF token, and invalidates the "remember me" cookie. To sign the user out on their other devices, validate their current password with `#[validate(required, current_password)]` and call `auth.update_password(&form.password).await?`.

## Authorization & Policies

- Authentication is not authorization, and validation is not authorization—always check permissions explicitly on protected actions. Prefer `404` over `403` when cross-tenant isolation should not reveal whether a record exists.
- Define policies by applying `#[policy]` to an `impl PostPolicy` block on a unit struct, kept right beside the model in `src/models/post.rs` (ordered top-down as model, then policy, then factory, and re-exported from `src/models/mod.rs`).
- Every function inside a `#[policy]` block is treated as an ability—put private helper functions in a separate `impl PostPolicy` block without `#[policy]`.
- Return `bool` for standard checks or `Access` (`Access::allow()` / `Access::deny("...")`) when you need a custom denial message.
- Check abilities with `user.authorize(PostPolicy::update, &post).await?` (passing the policy method directly so names and types are verified at compile time), or authorize directly on a `#[laravel::input]` struct via `ValidatesRequest::authorize`.

```rust
// src/models/post.rs (alongside Post and PostFactory)
use laravel::auth::policy;

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn update(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }

    pub fn delete(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }
}
```
