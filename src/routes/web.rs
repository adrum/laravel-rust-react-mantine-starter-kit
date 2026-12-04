use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::auth::{
    email_verifications, password_confirmations, password_reset_links, password_resets, registrations, sessions,
    two_factor_challenges,
};
use crate::http::handlers::settings::{
    passwords, profile, security, two_factor, two_factor_confirmations, two_factor_qr_codes, two_factor_recovery_codes,
    two_factor_secret_keys,
};
use crate::http::handlers::{dashboard, welcome};
use crate::http::middleware::require_password;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);

        route.get("/login", sessions::create);
        route.post("/login", sessions::store);

        route.get("/two-factor-challenge", two_factor_challenges::create);
        route
            .post("/two-factor-challenge", two_factor_challenges::store)
            .middleware(Throttle::per_minute(5).bucket("two-factor"));

        route.get("/forgot-password", password_reset_links::create);
        route.post("/forgot-password", password_reset_links::store);

        route.get("/reset-password/{token}", password_resets::create);
        route.post("/reset-password", password_resets::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/email/verify", email_verifications::create);
        route
            .post("/email/verification-notification", email_verifications::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/email/verify/{id}/{hash}", email_verifications::show)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.get("/user/confirm-password", password_confirmations::create);
        route.post("/user/confirm-password", password_confirmations::store);

        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);

            route.delete("/settings/profile", profile::destroy);

            route
                .put("/settings/password", passwords::update)
                .middleware(Throttle::per_minute(6).bucket("password-update"));

            route.inertia("/settings/appearance", "settings/appearance");

            route.middleware(require_password).group(|route| {
                route.get("/settings/security", security::edit);

                route.post("/user/two-factor-authentication", two_factor::store);
                route.delete("/user/two-factor-authentication", two_factor::destroy);
                route.post(
                    "/user/confirmed-two-factor-authentication",
                    two_factor_confirmations::store,
                );
                route.get("/user/two-factor-qr-code", two_factor_qr_codes::show);
                route.get("/user/two-factor-secret-key", two_factor_secret_keys::show);
                route.get("/user/two-factor-recovery-codes", two_factor_recovery_codes::index);
                route.post("/user/two-factor-recovery-codes", two_factor_recovery_codes::store);
            });
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
