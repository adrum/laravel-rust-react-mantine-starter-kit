use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::dashboard;
use crate::http::middleware::confirm_password;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("auth/confirm-password", ())
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<ConfirmPassword>,
) -> laravel::Result<Redirect> {
    if !auth.check_password(&form.password).await? {
        invalid!(password => "The provided password was incorrect.");
    }

    Ok(match confirm_password(&session) {
        Some(intended) => Redirect::to(intended),
        None => redirect!(dashboard::show),
    })
}
