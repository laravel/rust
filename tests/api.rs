mod common;

use laravel::testing::MakesHttpRequests;
use serde_json::json;

#[tokio::test]
async fn users_are_listed() {
    common::app().get("/api/users").await.assert_ok().assert_json(json!([
        { "id": 1, "name": "Taylor Otwell", "email": "taylor@laravel.com" },
    ]));
}
