use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;
use crate::two_factor;

const SETTING_UP: &str = "two_factor.setting_up";

/// Whether the user enabled two-factor authentication on the previous request and is now
/// scanning the QR code.
pub fn is_being_set_up(session: &Session) -> bool {
    session.has(SETTING_UP)
}

pub async fn store(Authenticated(mut user): Authenticated<User>, session: Session) -> laravel::Result<Redirect> {
    if user.two_factor_secret.is_none() {
        update!(user {
            two_factor_secret: two_factor::generate_secret(),
            two_factor_recovery_codes: two_factor::generate_recovery_codes(),
            two_factor_confirmed_at: None::<Timestamp>,
        })
        .await?;
    }

    session.flash(SETTING_UP, true);

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(user {
        two_factor_secret: None::<String>,
        two_factor_recovery_codes: None::<Vec<String>>,
        two_factor_confirmed_at: None::<Timestamp>,
    })
    .await?;

    Ok(Redirect::back())
}
