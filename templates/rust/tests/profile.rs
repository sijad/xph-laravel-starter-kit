use app::models::User;
use laravel::auth::MustVerifyEmail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn profile_page_is_displayed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see(&user.email);

    Ok(())
}

#[laravel::test]
async fn profile_information_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", "test@example.com")])
        .await
        .assert_redirect_to("/settings/profile")
        .assert_valid(&["name", "email"]);

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.name, "Test User");
    assert_eq!(user.email, "test@example.com");
    assert!(!user.has_verified_email());

    Ok(())
}

#[laravel::test]
async fn email_verification_status_is_unchanged_when_the_email_address_is_unchanged(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/settings/profile")
        .assert_valid(&["name", "email"]);

    assert!(User::find_or_fail(user.id).await?.has_verified_email());

    Ok(())
}

#[laravel::test]
async fn user_can_delete_their_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_guest();

    app.assert_model_missing(&user).await;

    Ok(())
}

#[laravel::test]
async fn correct_password_must_be_provided_to_delete_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([("password", "wrong-password")])
        .await
        .assert_redirect_to("/settings/profile")
        .assert_invalid_in("userDeletion", &["password"]);

    app.assert_model_exists(&user).await;

    Ok(())
}

#[laravel::test]
async fn email_is_stored_in_lowercase_and_unique_regardless_of_case(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let form = [("name", "Test User"), ("email", "Test@Example.com")];

    app.patch("/settings/profile")
        .acting_as(&user)
        .form(form)
        .await
        .assert_valid(&["email"]);
    assert_eq!(User::find_or_fail(user.id).await?.email, "test@example.com");

    app.patch("/settings/profile")
        .acting_as(&other)
        .form(form)
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn appearance_page_is_displayed_to_verified_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let unverified = User::factory().unverified().create().await?;

    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("System");
    app.get("/settings/appearance")
        .acting_as(&unverified)
        .await
        .assert_redirect_to("/email/verify");

    Ok(())
}
