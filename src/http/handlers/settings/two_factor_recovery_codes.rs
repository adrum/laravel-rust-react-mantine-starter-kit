use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;
use crate::two_factor;

pub async fn index(Authenticated(user): Authenticated<User>) -> Json<Vec<String>> {
    Json(
        user.two_factor_recovery_codes
            .map(|codes| codes.into_inner())
            .unwrap_or_default(),
    )
}

pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if user.two_factor_secret.is_none() {
        return Ok(Redirect::back());
    }

    update!(user {
        two_factor_recovery_codes: two_factor::generate_recovery_codes()
    })
    .await?;

    Ok(Redirect::back())
}
