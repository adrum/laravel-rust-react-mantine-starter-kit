//! Time-based one-time passwords (TOTP) and recovery codes for two-factor authentication.

use laravel::cache;
use laravel::prelude::*;
use laravel::str;
use qrcode::QrCode;
use qrcode::render::svg;
use totp_rs::{Secret, Totp};

use crate::models::User;

const RECOVERY_CODE_COUNT: usize = 8;

/// A new random secret, encoded in Base32 so users can type it into an authenticator app.
pub fn generate_secret() -> String {
    Secret::generate().to_base32()
}

pub fn generate_recovery_codes() -> Vec<String> {
    (0..RECOVERY_CODE_COUNT).map(|_| generate_recovery_code()).collect()
}

fn generate_recovery_code() -> String {
    format!("{}-{}", str::random(10), str::random(10))
}

fn totp(secret: &str, account: &str) -> laravel::Result<Totp> {
    let secret = Secret::try_from_base32(secret).map_err(|error| laravel::Error::msg(error.to_string()))?;

    totp_rs::Builder::new()
        .with_secret(secret)
        .with_issuer(Some(laravel::config().app.name.replace(':', "")))
        .with_account_name(account.replace(':', ""))
        .build()
        .map_err(|error| laravel::Error::msg(error.to_string()))
}

/// The `otpauth://` URL that authenticator apps read from the QR code.
pub fn url(user: &User) -> laravel::Result<Option<String>> {
    let Some(secret) = &user.two_factor_secret else {
        return Ok(None);
    };

    let url = totp(secret, &user.email)?
        .to_url()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;

    Ok(Some(url))
}

pub fn qr_code_svg(url: &str) -> laravel::Result<String> {
    let code = QrCode::new(url).map_err(|error| laravel::Error::msg(error.to_string()))?;

    Ok(code
        .render::<svg::Color<'_>>()
        .min_dimensions(192, 192)
        .dark_color(svg::Color("#2d3748"))
        .light_color(svg::Color("#ffffff"))
        .build())
}

/// Whether the code matches the user's secret right now. Each code works only once, so someone
/// who sees a code the user typed can't reuse it.
pub async fn verify(user: &User, code: &str) -> laravel::Result<bool> {
    let Some(secret) = &user.two_factor_secret else {
        return Ok(false);
    };

    let now = u64::try_from(laravel::now().timestamp().as_second()).unwrap_or_default();

    let Some(step) = totp(secret, &user.email)?.check(code.trim(), now) else {
        return Ok(false);
    };

    cache::add(&format!("two_factor:{}:{step}", user.id), true, 5.minutes()).await
}
