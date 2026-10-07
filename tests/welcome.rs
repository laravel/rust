use laravel::Application;
use laravel::testing::MakesHttpRequests;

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
