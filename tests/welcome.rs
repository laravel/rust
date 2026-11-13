use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .equals("laravelVersion", laravel::VERSION)
        .equals("name", app.config().app.name.as_str());
}

#[laravel::test]
async fn unknown_pages_render_the_error_page(app: Application) {
    app.get("/missing")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("status", 404)
        .equals("message", "Not Found");
}

#[laravel::test]
async fn expired_inertia_forms_go_back_with_a_notice(app: Application) {
    app.patch("/missing")
        .header("sec-fetch-site", "cross-site")
        .header("x-inertia", "true")
        .header("referer", "http://localhost/settings")
        .await
        .assert_status(303)
        .assert_redirect_to("/settings")
        .assert_session_has("notice", "The page expired. Please try again.");
}

#[laravel::test]
async fn expired_json_requests_keep_the_419(app: Application) {
    app.post("/missing")
        .header("sec-fetch-site", "cross-site")
        .header("accept", "application/json")
        .await
        .assert_status(419)
        .assert_json_path("message", "CSRF token mismatch.");
}
