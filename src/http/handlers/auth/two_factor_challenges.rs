use laravel::auth::Auth;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::auth::sessions;
use crate::http::handlers::dashboard;
use crate::models::User;
use crate::two_factor;

const LOGIN_ID: &str = "two_factor_login.id";
const LOGIN_REMEMBER: &str = "two_factor_login.remember";

#[laravel::input]
#[validate(anyone)]
pub struct TwoFactorChallenge {
    code: Option<String>,
    recovery_code: Option<String>,
}

/// Holds on to a user whose password checked out until they enter their two-factor code.
pub fn remember_login(session: &Session, user: &User, remember: bool) {
    session.put(LOGIN_ID, user.id);
    session.put(LOGIN_REMEMBER, remember);
}

async fn challenged_user(session: &Session) -> laravel::Result<Option<User>> {
    match session.get::<u64>(LOGIN_ID) {
        Some(id) => User::find(id).await,
        None => Ok(None),
    }
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    if challenged_user(&session).await?.is_none() {
        return Ok(redirect!(sessions::create).into_response());
    }

    Ok(inertia::render("auth/two-factor-challenge", ()).into_response())
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<TwoFactorChallenge>,
) -> laravel::Result<Redirect> {
    let Some(mut user) = challenged_user(&session).await? else {
        return Ok(redirect!(sessions::create));
    };

    if let Some(recovery_code) = form.recovery_code.as_deref().filter(|code| !code.is_empty()) {
        let mut codes = user
            .two_factor_recovery_codes
            .clone()
            .map(|codes| codes.into_inner())
            .unwrap_or_default();

        let Some(index) = codes.iter().position(|code| code == recovery_code.trim()) else {
            invalid!(recovery_code => "The provided two factor recovery code was invalid.");
        };

        codes[index] = two_factor::generate_recovery_codes().remove(0);
        update!(user {
            two_factor_recovery_codes: codes
        })
        .await?;
    } else if !two_factor::verify(&user, form.code.as_deref().unwrap_or_default()).await? {
        invalid!(code => "The provided two factor authentication code was invalid.");
    }

    let remember = session.pull::<bool>(LOGIN_REMEMBER).unwrap_or_default();
    session.forget(LOGIN_ID);

    auth.login(&user).remember(remember).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
