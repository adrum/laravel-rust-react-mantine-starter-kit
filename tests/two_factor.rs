use app::models::User;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use totp_rs::{Secret, Totp};

fn confirmed() -> serde_json::Value {
    json!({ "password_confirmed_at": laravel::now().timestamp().as_second() })
}

fn current_code(user: &User) -> String {
    let secret = user
        .two_factor_secret
        .as_deref()
        .expect("two-factor authentication is enabled");
    let secret = Secret::try_from_base32(secret).expect("the secret is Base32");
    let totp = totp_rs::Builder::new()
        .with_secret(secret)
        .build()
        .expect("the secret is valid");
    let now = u64::try_from(laravel::now().timestamp().as_second()).expect("the time is after 1970");

    Totp::generate(&totp, now).to_string()
}

async fn user_with_two_factor() -> laravel::Result<User> {
    let mut user = create!(User::factory() { password: "password" }).await?;

    update!(user {
        two_factor_secret: app::two_factor::generate_secret(),
        two_factor_recovery_codes: app::two_factor::generate_recovery_codes(),
        two_factor_confirmed_at: laravel::now(),
    })
    .await?;

    Ok(user)
}

#[laravel::test]
async fn two_factor_authentication_can_be_enabled_and_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/two-factor-authentication")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_redirect();

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(user.two_factor_secret.is_some());
    assert!(user.two_factor_confirmed_at.is_none());

    app.get("/user/two-factor-qr-code")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_ok()
        .assert_json_matches(|json| json.has("svg").has("url"));

    app.get("/user/two-factor-secret-key")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_ok()
        .assert_json(json!({ "secretKey": user.two_factor_secret.as_deref() }));

    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .with_session(confirmed())
        .form([("code", current_code(&user))])
        .await
        .assert_redirect()
        .assert_valid(&["code"]);

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(user.has_enabled_two_factor_authentication());

    Ok(())
}

#[laravel::test]
async fn two_factor_authentication_is_not_confirmed_with_an_invalid_code(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/two-factor-authentication")
        .acting_as(&user)
        .with_session(confirmed())
        .await;

    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .with_session(confirmed())
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"]);

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(!user.has_enabled_two_factor_authentication());

    Ok(())
}

#[laravel::test]
async fn managing_two_factor_authentication_requires_password_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/two-factor-authentication")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    Ok(())
}

#[laravel::test]
async fn two_factor_authentication_can_be_disabled(app: Application) -> laravel::Result<()> {
    let user = user_with_two_factor().await?;

    app.delete("/user/two-factor-authentication")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_redirect();

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(user.two_factor_secret.is_none());
    assert!(!user.has_enabled_two_factor_authentication());

    Ok(())
}

#[laravel::test]
async fn recovery_codes_can_be_shown_and_regenerated(app: Application) -> laravel::Result<()> {
    let user = user_with_two_factor().await?;
    let codes = user
        .two_factor_recovery_codes
        .clone()
        .expect("codes exist")
        .into_inner();

    app.get("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_ok()
        .assert_json(json!(codes));

    app.post("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_redirect();

    let user = User::find(user.id).await?.expect("the user exists");
    assert_ne!(user.two_factor_recovery_codes.expect("codes exist").into_inner(), codes);

    Ok(())
}

#[laravel::test]
async fn the_two_factor_challenge_redirects_to_login_without_a_pending_login(app: Application) {
    app.get("/two-factor-challenge").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_two_factor_challenge_can_be_rendered(app: Application) -> laravel::Result<()> {
    let user = user_with_two_factor().await?;

    app.get("/two-factor-challenge")
        .with_session(json!({ "two_factor_login": { "id": user.id } }))
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/two-factor-challenge");

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_with_a_two_factor_code(app: Application) -> laravel::Result<()> {
    let user = user_with_two_factor().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    login.assert_redirect_to("/two-factor-challenge").assert_guest();

    let challenge = app
        .post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", current_code(&user))])
        .await;

    challenge
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_two_factor_code_only_works_once(app: Application) -> laravel::Result<()> {
    let user = user_with_two_factor().await?;
    let code = current_code(&user);
    let session = json!({ "two_factor_login": { "id": user.id } });

    app.post("/two-factor-challenge")
        .with_session(session.clone())
        .form([("code", code.as_str())])
        .await
        .assert_authenticated_as(&user);

    app.post("/two-factor-challenge")
        .with_session(session)
        .form([("code", code.as_str())])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_with_a_recovery_code(app: Application) -> laravel::Result<()> {
    let user = user_with_two_factor().await?;
    let code = user
        .two_factor_recovery_codes
        .clone()
        .expect("codes exist")
        .into_inner()
        .remove(0);

    app.post("/two-factor-challenge")
        .with_session(json!({ "two_factor_login": { "id": user.id } }))
        .form([("recovery_code", code.as_str())])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(!user.two_factor_recovery_codes.expect("codes exist").contains(&code));

    Ok(())
}

#[laravel::test]
async fn an_invalid_recovery_code_is_rejected(app: Application) -> laravel::Result<()> {
    let user = user_with_two_factor().await?;

    app.post("/two-factor-challenge")
        .with_session(json!({ "two_factor_login": { "id": user.id } }))
        .form([("recovery_code", "invalid-code")])
        .await
        .assert_invalid(&["recovery_code"])
        .assert_guest();

    Ok(())
}
