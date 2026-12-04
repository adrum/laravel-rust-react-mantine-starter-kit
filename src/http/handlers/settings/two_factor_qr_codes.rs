use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;
use crate::two_factor;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let Some(url) = two_factor::url(&user)? else {
        return Ok(Json(json!({})));
    };

    Ok(Json(json!({ "svg": two_factor::qr_code_svg(&url)?, "url": url })))
}
