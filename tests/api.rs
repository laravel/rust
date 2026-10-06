use laravel::Application;
use laravel::testing::MakesHttpRequests;
use serde_json::json;

#[laravel::test]
async fn users_are_listed(app: Application) {
    app.get("/api/users").await.assert_ok().assert_json(json!([
        { "id": 1, "name": "Taylor Otwell", "email": "taylor@laravel.com" },
    ]));
}

#[laravel::test]
async fn users_are_cached(app: Application) {
    app.get("/api/users").await.assert_ok();

    let cached: Option<serde_json::Value> = app.scope(laravel::cache::get("users")).await.unwrap();
    assert!(cached.is_some());
}

#[laravel::test]
async fn the_api_is_rate_limited(app: Application) {
    app.get("/api/users")
        .await
        .assert_header("x-ratelimit-limit", "60")
        .assert_header("x-ratelimit-remaining", "59");
}
