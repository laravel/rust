use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn users_are_listed(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/api/users").await.assert_ok().assert_json(json!([{
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "email_verified_at": null,
    }]));

    Ok(())
}
