//! The paths of Laravel Fortify.

use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequirePassword, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::settings::{appearance, profile, security};
use crate::http::handlers::{dashboard, passwords, registrations, sessions, two_factor, verification};
use crate::http::page;

/// Every form that checks the password shares this, so that a stolen session can't guess it.
fn password_check() -> Throttle {
    Throttle::per_minute(6).bucket("password-check")
}

pub fn routes(route: &mut Router) {
    route.get("/xph/{*path}", page::asset);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/two-factor-challenge", two_factor::show_challenge);
        route.post("/two-factor-challenge", two_factor::challenge);

        route.get("/register", registrations::create);
        route.post("/register", registrations::store);

        route.get("/forgot-password", passwords::forgot);
        route.post("/forgot-password", passwords::send_link);
        route.get("/reset-password/{token}", passwords::reset);
        route.post("/reset-password", passwords::store_reset);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/email/verify", verification::notice);
        route
            .get("/email/verify/{id}/{hash}", verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
        route
            .post("/email/verification-notification", verification::send)
            .middleware(Throttle::per_minute(6).bucket("verification-send"));

        route.get("/user/confirm-password", passwords::confirm);
        route
            .post("/user/confirm-password", passwords::store_confirmation)
            .middleware(password_check());
        route.get("/user/confirmed-password-status", passwords::confirmation_status);

        route.get("/settings", || async { Redirect::to("/settings/profile") });
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);
    });

    route
        .middleware(Authenticate)
        .middleware(RequirePassword::default())
        .group(|route| {
            route.post("/user/two-factor-authentication", two_factor::enable);
            route.post("/user/confirmed-two-factor-authentication", two_factor::confirm);
            route.delete("/user/two-factor-authentication", two_factor::disable);
            route.get("/user/two-factor-qr-code", two_factor::qr_code);
            route.get("/user/two-factor-secret-key", two_factor::secret_key);
            route.get("/user/two-factor-recovery-codes", two_factor::recovery_codes);
            route.post("/user/two-factor-recovery-codes", two_factor::regenerate_recovery_codes);
        });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);

            route
                .delete("/settings/profile", profile::destroy)
                .middleware(password_check());
            route
                .get("/settings/security", security::edit)
                .middleware(RequirePassword::default());
            route
                .put("/settings/password", security::update)
                .middleware(password_check());
            route.get("/settings/appearance", appearance::edit);
        });
}
