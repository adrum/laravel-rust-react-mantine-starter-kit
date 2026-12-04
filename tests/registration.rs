use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_registration_screen_can_be_rendered(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/register")
        .has("passwordRules");
}

#[laravel::test]
async fn new_users_can_register(app: Application) {
    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Test User"),
            ("email", "test@example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    app.assert_database_has("users", json!({ "name": "Test User", "email": "test@example.com" }))
        .await;

    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);
}

#[laravel::test]
async fn users_cannot_register_with_an_email_that_is_taken(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/register")
        .form([
            ("name", "Test User"),
            ("email", user.email.as_str()),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}
