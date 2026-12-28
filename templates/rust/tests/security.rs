use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn password_guesses_are_limited(app: Application) -> laravel::Result<()> {
    for (uri, method) in [
        ("/user/confirm-password", "post"),
        ("/settings/password", "put"),
        ("/settings/profile", "delete"),
    ] {
        let user = User::factory().create().await?;
        let form = [("_method", method), ("password", "wrong-password")];

        for _ in 0..6 {
            app.post(uri).acting_as(&user).form(form).await.assert_redirect();
        }
        app.post(uri).acting_as(&user).form(form).await.assert_status(429);
    }

    Ok(())
}

#[laravel::test]
async fn pages_are_not_kept_by_shared_caches(app: Application) {
    app.get("/login")
        .await
        .assert_header("cache-control", "no-cache, private");
}
