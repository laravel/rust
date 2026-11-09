use laravel::prelude::*;

use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/users", users);
}

async fn users() -> laravel::Result<Json<Vec<User>>> {
    Ok(Json(User::all().await?))
}
