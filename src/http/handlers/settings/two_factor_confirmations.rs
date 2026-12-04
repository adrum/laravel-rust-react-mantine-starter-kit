use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;
use crate::two_factor;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactor {
    #[validate(required)]
    code: String,
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    if !two_factor::verify(&user, &form.code).await? {
        invalid!(code => "The provided two factor authentication code was invalid.");
    }

    update!(user {
        two_factor_confirmed_at: laravel::now()
    })
    .await?;

    Ok(Redirect::back())
}
