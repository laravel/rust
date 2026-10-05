mod common;

use laravel::testing::MakesHttpRequests;

#[tokio::test]
async fn the_welcome_page_renders() {
    common::app()
        .get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .equals("laravelVersion", laravel::VERSION)
        .has("name");
}

#[tokio::test]
async fn unknown_pages_render_the_error_page() {
    common::app()
        .get("/missing")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("status", 404)
        .equals("message", "Not Found");
}
