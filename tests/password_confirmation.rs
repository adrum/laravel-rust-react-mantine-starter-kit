use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_confirm_password_screen_can_be_rendered(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/confirm-password");

    Ok(())
}

#[laravel::test]
async fn password_confirmation_requires_authentication(app: Application) {
    app.get("/user/confirm-password").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_password_can_be_confirmed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let visit = app.get("/settings/security").acting_as(&user).await;
    visit.assert_redirect_to("/user/confirm-password");

    let confirmation = app
        .post("/user/confirm-password")
        .acting_as(&user)
        .with_cookies_from(&visit)
        .form([("password", "password")])
        .await;

    confirmation
        .assert_redirect_contains("/settings/security")
        .assert_session_present("password_confirmed_at");

    app.get("/settings/security")
        .acting_as(&user)
        .with_cookies_from(&confirmation)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_password_is_not_confirmed_with_an_invalid_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"])
        .assert_session_missing("password_confirmed_at");

    Ok(())
}
