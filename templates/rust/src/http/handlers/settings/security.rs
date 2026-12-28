use laravel::auth::{Auth, TwoFactor};
use laravel::hash::Password;
use laravel::prelude::*;

use crate::http::page::{self, views};
use crate::models::User;

pub async fn edit(
    user: Authenticated<User>,
    two_factor: TwoFactor<User>,
    session: Session,
) -> laravel::Result<Response> {
    let status = page::status(&session);
    let setup_errors = page::errors(&session, "confirmTwoFactorAuthentication");

    // As in Laravel Fortify, a setup that was left unfinished has to be started again.
    let started = status.as_deref() == Some("two-factor-authentication-enabled");
    let setup = match two_factor.pending()? {
        Some(pending) if started || !setup_errors.is_empty() => Some(views::types::TwoFactorSetup {
            qr_code: pending.qr_code_svg()?,
            key: pending.secret().to_owned(),
        }),
        _ => None,
    };

    let page = page::render::<views::Security>(&views::settings_security::Props {
        user: page::user(&user),
        errors: page::errors(&session, "default"),
        status,
        setup,
        setup_errors,
        recovery_codes: user
            .two_factor
            .as_ref()
            .map(|credentials| credentials.recovery_codes().to_vec()),
    })
    .await?;

    Ok(page.with_header("cache-control", "no-store, private"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn update(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", "password-updated"))
}
