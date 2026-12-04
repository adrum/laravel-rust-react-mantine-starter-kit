use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

fn confirmed() -> serde_json::Value {
    json!({ "password_confirmed_at": laravel::now().timestamp().as_second() })
}

#[laravel::test]
async fn the_security_page_is_displayed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/security")
        .equals("canManageTwoFactor", true)
        .equals("twoFactorEnabled", false)
        .equals("requiresConfirmation", true)
        .has("passwordRules");

    Ok(())
}

#[laravel::test]
async fn the_security_page_requires_password_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    Ok(())
}

#[laravel::test]
async fn the_password_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/security")
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_without_errors();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_correct_password_must_be_provided_to_update_the_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/security")
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    Ok(())
}

#[laravel::test]
async fn the_appearance_page_is_displayed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/appearance");

    Ok(())
}

#[laravel::test]
async fn the_appearance_cookie_sets_the_color_scheme(app: Application) {
    app.get("/")
        .cookie("appearance", "dark")
        .await
        .assert_ok()
        .assert_see_html(r#"data-mantine-color-scheme="dark""#);
}
