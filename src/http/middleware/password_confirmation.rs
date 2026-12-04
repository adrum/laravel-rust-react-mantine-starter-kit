use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::auth::password_confirmations;

const CONFIRMED_AT: &str = "password_confirmed_at";
const INTENDED: &str = "password_confirmation_intended";
const TIMEOUT_SECONDS: i64 = 3 * 60 * 60;

/// Sends the user to confirm their password before a sensitive page, unless they confirmed it in
/// the last three hours.
#[middleware]
pub async fn require_password(request: Request, next: Next) -> laravel::Result<Response> {
    let session = request.session()?;
    let now = laravel::now().timestamp().as_second();
    let confirmed = session
        .get::<i64>(CONFIRMED_AT)
        .is_some_and(|confirmed_at| now - confirmed_at < TIMEOUT_SECONDS);

    if confirmed {
        return Ok(next.run(request).await);
    }

    if request.wants_json() {
        return Err(laravel::abort_with(423, "Password confirmation required."));
    }

    if request.method() == Method::GET {
        session.put(INTENDED, request.full_url());
    }

    Ok(redirect!(password_confirmations::create).into_response())
}

/// Records that the user just confirmed their password, and returns the page they were on their
/// way to.
pub fn confirm_password(session: &Session) -> Option<String> {
    session.put(CONFIRMED_AT, laravel::now().timestamp().as_second());

    session.pull(INTENDED)
}
