use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_links_to_log_in_and_register(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("Log in")
        .assert_see("Register")
        .assert_dont_see("Dashboard");
}

#[laravel::test]
async fn users_see_a_link_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Dashboard")
        .assert_dont_see("Log in")
        .assert_dont_see("Register");

    Ok(())
}
