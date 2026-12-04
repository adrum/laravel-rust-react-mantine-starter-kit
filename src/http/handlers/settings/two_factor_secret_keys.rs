use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let Some(secret) = &user.two_factor_secret else {
        laravel::abort!(404, "Two factor authentication has not been enabled.");
    };

    Ok(Json(json!({ "secretKey": secret.as_str() })))
}
