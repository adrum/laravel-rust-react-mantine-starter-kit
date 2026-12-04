use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::http::PASSWORD_RULES;
use crate::http::handlers::settings::two_factor;
use crate::models::User;

pub async fn edit(Authenticated(mut user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    // A setup the user walked away from before confirming a code shouldn't linger.
    if user.two_factor_secret.is_some()
        && user.two_factor_confirmed_at.is_none()
        && !two_factor::is_being_set_up(&session)
    {
        update!(user {
            two_factor_secret: None::<String>,
            two_factor_recovery_codes: None::<Vec<String>>,
            two_factor_confirmed_at: None::<Timestamp>,
        })
        .await?;
    }

    Ok(inertia::render(
        "settings/security",
        props! {
            passwordRules => PASSWORD_RULES,
            canManageTwoFactor => true,
            requiresConfirmation => true,
            twoFactorEnabled => user.has_enabled_two_factor_authentication(),
        },
    ))
}
