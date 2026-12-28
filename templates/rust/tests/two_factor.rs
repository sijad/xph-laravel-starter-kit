use app::models::User;
use laravel::auth::TwoFactorCredentials;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::json;

async fn user_with_two_factor() -> laravel::Result<(User, TwoFactorCredentials)> {
    let credentials = TwoFactorCredentials::generate()?;
    let user = create!(User::factory() {
        two_factor: &credentials,
    })
    .await?;

    Ok((user, credentials))
}

async fn challenge(app: &Application, user: &User) -> TestResponse {
    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    response.assert_redirect_to("/two-factor-challenge").assert_guest();

    response
}

#[laravel::test]
async fn two_factor_challenge_needs_a_password(app: Application) {
    app.get("/two-factor-challenge").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_log_in_with_a_code_only_once(app: Application) -> laravel::Result<()> {
    let (user, credentials) = user_with_two_factor().await?;
    let code = credentials.current_code();

    let login = challenge(&app, &user).await;
    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"])
        .assert_guest();
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", code.clone())])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    let login = challenge(&app, &user).await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", code)])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_with_a_recovery_code_only_once(app: Application) -> laravel::Result<()> {
    let (user, credentials) = user_with_two_factor().await?;
    let code = credentials.recovery_codes()[0].clone();

    let login = challenge(&app, &user).await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("recovery_code", "wrong-code")])
        .await
        .assert_invalid(&["recovery_code"])
        .assert_guest();
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("recovery_code", code.clone())])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    let login = challenge(&app, &user).await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("recovery_code", code)])
        .await
        .assert_invalid(&["recovery_code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn code_guesses_are_limited(app: Application) -> laravel::Result<()> {
    let (user, credentials) = user_with_two_factor().await?;

    let login = challenge(&app, &user).await;
    for _ in 0..5 {
        app.post("/two-factor-challenge")
            .with_cookies_from(&login)
            .form([("code", "000000")])
            .await
            .assert_guest();
    }
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", credentials.current_code())])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn security_page_requires_password_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.delete("/user/two-factor-authentication")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.get("/settings/security")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_ok()
        .assert_see("Enable 2FA")
        .assert_header("cache-control", "no-store, private");

    Ok(())
}

#[laravel::test]
async fn two_factor_authentication_can_be_enabled_and_disabled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let page = "/settings/security";

    let setup = app
        .post("/user/two-factor-authentication")
        .from(page)
        .acting_as(&user)
        .password_confirmed()
        .await;
    setup.assert_redirect_to(page);
    app.get(page)
        .acting_as(&user)
        .with_cookies_from(&setup)
        .await
        .assert_see("Continue setup");

    app.post("/user/confirmed-two-factor-authentication")
        .from(page)
        .acting_as(&user)
        .with_cookies_from(&setup)
        .form([("code", "000000")])
        .await
        .assert_invalid_in("confirmTwoFactorAuthentication", &["code"]);
    assert!(!User::find_or_fail(user.id).await?.has_two_factor());

    app.post("/user/confirmed-two-factor-authentication")
        .from(page)
        .acting_as(&user)
        .with_cookies_from(&setup)
        .form([("code", setup.two_factor_code())])
        .await
        .assert_redirect_to(page);
    let user = User::find_or_fail(user.id).await?;
    assert!(user.has_two_factor());

    app.post("/user/two-factor-recovery-codes")
        .from(page)
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_redirect_to(page);
    let regenerated = User::find_or_fail(user.id).await?;
    let codes = |user: &User| {
        user.two_factor
            .as_ref()
            .map(|credentials| credentials.recovery_codes().to_vec())
    };
    assert_ne!(codes(&user), codes(&regenerated));

    app.delete("/user/two-factor-authentication")
        .from(page)
        .acting_as(&regenerated)
        .password_confirmed()
        .await
        .assert_redirect_to(page);
    assert!(!User::find_or_fail(user.id).await?.has_two_factor());

    Ok(())
}

#[laravel::test]
async fn json_clients_get_the_responses_of_fortify(app: Application) -> laravel::Result<()> {
    let (user, credentials) = user_with_two_factor().await?;
    let other = User::factory().create().await?;
    let json = |request: TestRequest| request.header("accept", "application/json");

    let login = json(app.post("/login"))
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_ok().assert_json(json!({ "two_factor": true }));
    json(app.post("/two-factor-challenge"))
        .with_cookies_from(&login)
        .form([("code", credentials.current_code())])
        .await
        .assert_no_content();

    let login = json(app.post("/login"))
        .form([("email", other.email.as_str()), ("password", "password")])
        .await;
    login.assert_json(json!({ "two_factor": false }));
    json(app.get("/user/confirmed-password-status"))
        .with_cookies_from(&login)
        .await
        .assert_json(json!({ "confirmed": false }));
    let confirmed = json(app.post("/user/confirm-password"))
        .with_cookies_from(&login)
        .form([("password", "password")])
        .await;
    confirmed.assert_status(201);
    json(app.get("/user/confirmed-password-status"))
        .with_cookies_from(&confirmed)
        .await
        .assert_json(json!({ "confirmed": true }));
    json(app.get("/user/two-factor-secret-key"))
        .with_cookies_from(&confirmed)
        .await
        .assert_status(404);
    json(app.get("/user/two-factor-recovery-codes"))
        .with_cookies_from(&confirmed)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store, private");

    Ok(())
}

#[laravel::test]
async fn errors_use_the_wording_of_fortify(app: Application) -> laravel::Result<()> {
    let (user, _) = user_with_two_factor().await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .header("accept", "application/json")
        .form([("password", "wrong")])
        .await
        .assert_json_path("message", "The provided password was incorrect.");
    let login = challenge(&app, &user).await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .header("accept", "application/json")
        .form([("code", "000000")])
        .await
        .assert_json_path("message", "The provided two factor authentication code was invalid.");

    Ok(())
}
