use app::models::User;
use laravel::auth::{MustVerifyEmail, ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn login_screen_can_be_rendered(app: Application) {
    app.get("/login").await.assert_ok().assert_see("Remember me");
}

#[laravel::test]
async fn users_can_authenticate_using_the_login_screen(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_can_not_authenticate_with_invalid_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_to("/login")
        .assert_invalid(&["email"])
        .assert_guest();

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .follow_redirects()
        .await
        .assert_see("These credentials do not match our records.")
        .assert_see(&user.email);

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
async fn registration_screen_can_be_rendered(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_see("Already have an account?");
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

    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);
}

#[laravel::test]
async fn email_verification_screen_can_be_rendered(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/email/verify")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Resend verification email");

    Ok(())
}

#[laravel::test]
async fn email_can_be_verified(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();
    let emails = mail.queued::<VerificationEmail>();

    app.get(emails[0].mailable().url.as_str())
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard?verified=1");

    assert!(User::find_or_fail(user.id).await?.has_verified_email());

    Ok(())
}

#[laravel::test]
async fn email_is_not_verified_with_invalid_hash(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();
    let emails = mail.queued::<VerificationEmail>();
    let (link, query) = emails[0].mailable().url.split_once('?').expect("a signed link");
    let (link, _hash) = link.rsplit_once('/').expect("a hash");

    app.get(format!("{link}/wrong-hash?{query}"))
        .acting_as(&user)
        .await
        .assert_forbidden();

    assert!(!User::find_or_fail(user.id).await?.has_verified_email());

    Ok(())
}

#[laravel::test]
async fn unverified_users_can_not_see_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/email/verify");

    Ok(())
}

#[laravel::test]
async fn confirm_password_screen_can_be_rendered(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("secure area");

    Ok(())
}

#[laravel::test]
async fn password_can_be_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_valid(&["password"]);

    Ok(())
}

#[laravel::test]
async fn password_is_not_confirmed_with_invalid_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    Ok(())
}

#[laravel::test]
async fn reset_password_link_screen_can_be_rendered(app: Application) {
    app.get("/forgot-password")
        .await
        .assert_ok()
        .assert_see("Email password reset link");
}

#[laravel::test]
async fn reset_password_link_can_be_requested(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", user.email.as_str())])
        .follow_redirects()
        .await
        .assert_see("we have emailed it a password reset link");

    assert_eq!(mail.queued::<ResetPasswordEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn reset_password_screen_can_be_rendered(app: Application) {
    app.get("/reset-password/some-token?email=taylor@laravel.com")
        .await
        .assert_ok()
        .assert_see("some-token")
        .assert_see("taylor@laravel.com");
}

#[laravel::test]
async fn password_can_be_reset_with_valid_token(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();
    let emails = mail.queued::<ResetPasswordEmail>();

    app.post("/reset-password")
        .form([
            ("token", emails[0].mailable().token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn reset_link_requests_do_not_tell_who_has_an_account(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    // The second request for the user is throttled.
    for email in [user.email.as_str(), user.email.as_str(), "unknown@example.com"] {
        app.post("/forgot-password")
            .from("/forgot-password")
            .form([("email", email)])
            .follow_redirects()
            .await
            .assert_see("If that email has an account, we have emailed it a password reset link.");
    }

    assert_eq!(mail.queued::<ResetPasswordEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn failed_resets_do_not_tell_who_has_an_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for email in [user.email.as_str(), "unknown@example.com"] {
        app.post("/reset-password")
            .from("/reset-password/wrong-token")
            .form([
                ("token", "wrong-token"),
                ("email", email),
                ("password", "new-password"),
                ("password_confirmation", "new-password"),
            ])
            .follow_redirects()
            .await
            .assert_see("This password reset token is invalid.");
    }

    Ok(())
}

#[laravel::test]
async fn password_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/security")
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/settings/security")
        .assert_session_has("status", "password-updated");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn correct_password_must_be_provided_to_update_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/security")
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/settings/security")
        .assert_invalid(&["current_password"]);

    Ok(())
}
