mod common;

use laravel::testing::MakesHttpRequests;

#[tokio::test]
async fn the_inspire_package_is_installed() {
    let response = common::app().get("/inspire").await;

    response.assert_ok();
    assert!(response.header("x-inspiration").is_some());
}
