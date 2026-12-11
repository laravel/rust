---
name: validation-and-input
description: Validates request bodies, query strings, forms, uploads, and custom rules in Laravel for Rust. Use when defining input or query structs, validating requests, handling PATCH updates, or writing custom validation rules.
---

# Validation & Typed Request Input

Consult `<docs>/validation.md` and `<docs>/requests.md` (locate via `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`) for the full rule catalog, nested/list validation, custom messages, and custom rule APIs.

## Core Rules & Footguns

- Never use Axum's `Form<T>`, `Json<T>`, or `Query<T>` extractors—they skip Laravel's error handling and respond with plain text. Always use Laravel's `Valid<T>` (`#[laravel::input]`) for bodies and `Query<T>` (`#[laravel::query]`) for query strings.
- Body input and query strings are strictly separated. `Valid<T>` and `request.parse()` read only the request body; `Query<T>` and `request.query()` read only the query string.
- `Valid<T>` consumes the request body and must be the handler's last argument. If your handler needs both validated input and `Request`, take `ValidRequest<T>` as the last argument instead of both.
- Every `#[laravel::input]` struct validated from a request must declare who may submit it via `#[validate(anyone)]`, `#[validate(authenticated)]`, or a `ValidatesRequest::authorize` hook—omitting it fails to compile.
- Use parenthesized rule arguments in `#[validate(...)]` (e.g., `max_length(255)`, `min_value(1)`, `unique(Post::title)`, `exists(Post::id)`). You do not need type rules like `string` or `integer` because the Rust field types enforce them.
- Attach `fills = Model` (`#[laravel::input(fills = Post)]`) when the form writes to a model so `create!(Post { ..form })` only fills declared fields and ignores any extra submitted fields.
- Use `Option<T>` for nullable fields (empty text inputs are trimmed and converted to `null` by default middleware). Use `Sometimes<T>` for `PATCH` or partial-update forms where a missing field means "keep current value", and `Sometimes<Option<T>>` when a submitted `null` means "clear it".
- Use `laravel::numeric::Decimal` (never `f64`) for money and exact decimal values.
- Mark filter/search structs with `#[laravel::query]` and extract them with `Query<T>`. Fields with fallbacks (`Option<T>`, `#[default]`, `#[default = value]`) are lenient—bad or blank query parameters fall back cleanly instead of failing the page.
- Keep one-off custom rules in the handler file that uses them; place reusable `ValidationRule` implementations in `src/rules.rs` or `src/rules/`.

## Quickstart

```rust
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Post, User};

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct StorePost {
    #[validate(required, max_length(255), unique(Post::title))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

#[laravel::query]
pub struct PostFilters {
    pub search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StorePost>,
) -> laravel::Result<Redirect> {
    let post = create!(Post { user: &user, ..form }).await?;

    Ok(redirect!(show, &post))
}
```

## Custom Rules

Implement `ValidationRule` and name the rule in `#[validate(...)]`. Nothing registers it. A rule is any Rust expression, so `Slug`, `my_package::Slug`, and `Slug::new().max_length(50)` all work. Wrap one in `Rule::custom(Slug)` when you add it from a `rules` hook instead of an attribute.

```rust
use laravel::validation::{Field, RuleError, ValidationRule};

pub struct Slug;

impl ValidationRule for Slug {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if !value.is_empty() && value.chars().all(|c| c.is_ascii_lowercase() || c == '-') => Ok(()),
            _ => Err(field.reject("The :attribute field must be a slug.")),
        }
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreArticle {
    #[validate(required, max_length(100), Slug)]
    pub slug: String,
}
```

`Field` gives a rule what it needs:

- `value` is the submitted `InputValue`, or `None` when the field is missing. It holds text, numbers, booleans, arrays, objects, and uploaded files alike, so a rule may read text with `value.as_str()` or inspect a file with `value.as_file()`.
- `name` is the field's path, such as `items.7.slug`.
- `get("other")` reads another field of the same struct, or `None` when the request did not send it. In a list or map of addresses, `get("country")` reads the same entry's country.
- `input` is the whole request's input, for reading a field outside the current object.

`get` and `input` name fields as the request sends them (`"shippingCountry"` for a struct with `#[serde(rename_all = "camelCase")]`). For example, this rule reads the country of the address it checks:

```rust
impl ValidationRule for PostalCode {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let country = field.get("country").and_then(|value| value.as_str());

        // Check the postal code's format for the country...
        let _ = country;

        Ok(())
    }
}
```

- Return `Ok(())` to accept the value, or `Err(field.reject(message))` to reject it with a field error.
- Your message may use `:attribute`, `:Attribute`, `:ATTRIBUTE`, `:index`, and `:position`. Add your own placeholders with `Message::new("...").with("country", country)`.
- Like most built-in rules, a custom rule skips missing fields, blank strings, and `null` on nullable fields. Return `true` from `implicit` to check those values too.
- Rules are async, so a rule may query the database or call an HTTP client and return errors with `?`. An error returned with `?` stops validation and reaches the error handler instead of showing up as a field error. Put cheap rules first and add `bail` so invalid input never reaches the query.

## Nested Input & Lists

Define each nested object as its own `#[laravel::input]` struct. A field of that type (`shipping: Address`) validates with the nested struct's rules. A JSON client sends `{"shipping": {"city": "Chicago"}}`; an HTML form sends `shipping[city]`. Both decode into the same shape.

```rust
use crate::models::Podcast;

#[laravel::input]
#[validate(anyone)]
pub struct StoreOrder {
    #[validate(required)]
    pub items: Vec<OrderItem>,
    #[validate(required)]
    pub shipping: Address,
    pub billing: Option<Address>,
}

#[laravel::input]
pub struct OrderItem {
    #[validate(required, exists(Podcast::id))]
    pub podcast_id: u64,
    #[validate(required, min_value(1), max_value(99))]
    pub quantity: u32,
}

#[laravel::input]
pub struct Address {
    #[validate(required, max_length(255))]
    pub street: String,
    #[validate(required)]
    pub city: String,
    pub country: String,
    #[validate(required_if(country, "US"))]
    pub postal_code: Option<String>,
}
```

- Only the type the handler takes (`StoreOrder`) needs `anyone`, `authenticated`, or `authorize`. Nested structs do not, because Laravel only checks them as part of the parent.
- Errors use dot notation: a missing city arrives as `shipping.city`, the third item's quantity as `items.2.quantity`, and the fourth tag as `tags.3`.
- Rules outside `each(...)` apply to the list itself, so `required` rejects an empty list. Use `min_items(10)`/`max_items(1)` for size, `distinct` for duplicates, and `contains("editor")`/`doesnt_contain("admin")` for membership.
- Rules for text or number list items go inside `each(...)`: `#[validate(max_items(10), distinct, each(required, max_length(50)))] tags: Vec<String>`.
- `Option<Vec<T>>` accepts a missing list, and `Vec<Option<T>>` accepts `null` items.
- A `HashMap<String, T>` of an input struct validates every entry with that struct's rules, and `each(...)` applies rules to every value in a map of strings, numbers, or files:

```rust
use std::collections::HashMap;

#[laravel::input]
#[validate(anyone)]
pub struct LocalizedPost {
    #[validate(required, each(required, max_length(255)))]
    pub titles: HashMap<String, String>,
    #[validate(allowed_keys("name", "email"), required_keys("email"))]
    pub contact: HashMap<String, Option<String>>,
}
```

- A map value's errors appear under its key, such as `titles.fr`. `allowed_keys` rejects unknown keys, and `required_keys` rejects a map that omits one.

## File Uploads

Declare an upload as an `UploadedFile` field in a validated struct, with the file rules on the field. The handler receives the file only after it passes, so store it from the validated struct. Use `Option<UploadedFile>` for a file the user may leave out, and `Vec<UploadedFile>` for a `multiple` input named `photos[]`.

```rust
use laravel::http::UploadedFile;
use laravel::prelude::*;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateCover {
    #[validate(required, image, max_kilobytes(2048))]
    pub cover: UploadedFile,
    #[validate(extensions("csv"), max_kilobytes(1024))]
    pub transcript: Option<UploadedFile>,
}

pub async fn upload(Valid(form): Valid<UpdateCover>) -> laravel::Result<Redirect> {
    let path = form.cover.store("covers").disk("public").await?;

    let _ = path;

    Ok(Redirect::back())
}
```

- `image` accepts JPEG, PNG, GIF, BMP, and WebP, and `mimes("pdf", "video/*")` accepts a type by extension or MIME wildcard. Both read the file's contents, not its name, so a renamed text file fails and SVG fails `image`.
- A text format such as CSV has no signature, so `mimes("csv")` rejects every CSV. Check those with `extensions("csv")`, which only looks at the end of the name.
- A multipart form may be up to 16 MB with at most 20 files by default, rejected with `413` before validation runs. Raise the body limit on the route with `.middleware(LimitUploads::megabytes(100))`, and raise the file count with `SERVER_MAX_FILE_UPLOADS`. Keep the `LimitUploads` limit above your largest `max_kilobytes`.
- `store("covers")` writes the upload to a filesystem disk under a random name and the temporary copy is deleted after the request. Use `bytes().await?` for small files and `path()` for a large file that a library should read itself.
- Never trust `client_name`, `client_extension`, or `client_content_type` to decide what a file is or to build a path.

## PATCH Updates

A JSON `PATCH` request or an Inertia form that sends only changed fields leaves out untouched fields. An `Option` field would then write `null` and clear the column. Declare those fields as `Sometimes<T>`: an omitted field is `Sometimes::Missing` and validation and `..input` skip it, while a sent field is `Sometimes::Present` and its rules run.

```rust
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::Podcast;

#[laravel::input(fills = Podcast)]
#[validate(authenticated)]
pub struct EditPodcast {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(max_length(5000))]
    pub description: Sometimes<Option<String>>,
}

pub async fn update(
    Params(id): Params<u64>,
    Valid(input): Valid<EditPodcast>,
) -> laravel::Result<Redirect> {
    let mut podcast = Podcast::find_or_fail(id).await?;

    update!(podcast { ..input }).await?;

    Ok(Redirect::back())
}
```

| The request sends | `title` | `description` | Result |
| --- | --- | --- | --- |
| Neither field | `Missing` | `Missing` | Both columns keep their values |
| `title: "Plan B"` | `Present("Plan B")` | `Missing` | Title changes, description keeps its value |
| `description: null` | `Missing` | `Present(None)` | Description is cleared, title keeps its value |
| `title: null` or blank | Fails: "The title field is required." | `Missing` | Nothing is saved |

- `required` on a `Sometimes` field means "not empty, if sent". A sent `Sometimes<String>` must hold text even without `required`, so declare a field that may be sent empty as `Sometimes<Option<String>>`.
- In a handler, match the variant or use `present()`, `is_missing()`, and `is_null()` instead of unwrapping.
- `create!` also skips missing `Sometimes` fields, so their columns receive database defaults. Do not use `Sometimes` on fields that a creation form must always supply.
- One form cannot tell "keep the value" from "clear it" with a plain `Option`; use `Sometimes<Option<T>>` and send an explicit `null` to clear.
