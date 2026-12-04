use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::http::toast;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("settings/profile", props! { mustVerifyEmail => true })
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if form.email == user.email {
        update!(user { name: &form.name }).await?;
    } else {
        update!(user {
            name: &form.name,
            email: &form.email,
            email_verified_at: None::<Timestamp>,
        })
        .await?;
    }

    toast::success("Profile updated.")?;

    Ok(redirect!(edit))
}

pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(_): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;

    user.delete().await?;

    Ok(Redirect::to("/"))
}
