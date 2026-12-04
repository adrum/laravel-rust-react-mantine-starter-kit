use app::models::User;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_screen_can_be_rendered(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/login")
        .equals("canResetPassword", true);
}

#[laravel::test]
async fn users_can_authenticate_using_the_login_screen(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_with_two_factor_enabled_are_redirected_to_the_two_factor_challenge(
    app: Application,
) -> laravel::Result<()> {
    let mut user = create!(User::factory() { password: "password" }).await?;

    update!(user {
        two_factor_secret: app::two_factor::generate_secret(),
        two_factor_recovery_codes: app::two_factor::generate_recovery_codes(),
        two_factor_confirmed_at: laravel::now(),
    })
    .await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/two-factor-challenge")
        .assert_session_has("two_factor_login.id", user.id)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_not_authenticate_with_an_invalid_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_logout(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_are_rate_limited(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_invalid(&["email"]);
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_too_many_requests()
        .assert_guest();

    Ok(())
}
