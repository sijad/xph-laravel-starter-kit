//! Resets and confirms passwords.

use laravel::auth::{Auth, Passwords};
use laravel::hash::Password;
use laravel::prelude::*;

use crate::http::handlers::{dashboard, sessions};
use crate::http::page::{self, views};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

pub async fn forgot(session: Session) -> laravel::Result<Response> {
    page::render::<views::ForgotPassword>(&views::auth_forgot_password::Props {
        errors: page::errors(&session, "default"),
        old: page::old(&session, &["email"]),
        status: page::status(&session),
    })
    .await
}

pub async fn send_link(passwords: Passwords<User>, request: Request) -> laravel::Result<Response> {
    let form: ForgotPassword = request.validate().await?;
    passwords.send_reset_link(&form.email).await?;

    // The same for an unknown address, so that this doesn't tell who has an account.
    Ok(page::message(
        request.wants_json(),
        "If that email has an account, we have emailed it a password reset link.",
        Redirect::back(),
    ))
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::auth::page(reset_password)]
pub async fn reset(
    session: Session,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Response> {
    page::render::<views::ResetPassword>(&views::auth_reset_password::Props {
        token,
        email,
        errors: page::errors(&session, "default"),
        old: page::old(&session, &["email"]),
        status: page::status(&session),
    })
    .await
}

pub async fn store_reset(passwords: Passwords<User>, request: Request) -> laravel::Result<Response> {
    let form: ResetPassword = request.validate().await?;
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(page::message(
        request.wants_json(),
        "Your password has been reset.",
        redirect!(sessions::create),
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(confirm_password)]
pub async fn confirm(session: Session) -> laravel::Result<Response> {
    page::render::<views::ConfirmPassword>(&views::auth_confirm_password::Props {
        errors: page::errors(&session, "default"),
        old: page::old(&session, &[]),
        status: page::status(&session),
    })
    .await
}

pub async fn store_confirmation(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let form: ConfirmPassword = request.validate().await?;
    auth.confirm_password(&form.password).await?;

    Ok(page::respond(
        request.wants_json(),
        StatusCode::CREATED,
        Redirect::intended(dashboard::show, ()),
    ))
}

#[laravel::query]
pub struct Within {
    /// Three hours by default, like the pages that need a confirmed password.
    #[default = 10_800]
    seconds: u64,
}

/// Tells whether the password was confirmed in the last `seconds`.
pub async fn confirmation_status(session: Session, Query(within): Query<Within>) -> Json<serde_json::Value> {
    let confirmed = session
        .get::<std::time::SystemTime>("auth.password_confirmed_at")
        .and_then(|at| at.elapsed().ok())
        .is_some_and(|age| age.as_secs() < within.seconds);

    Json(serde_json::json!({ "confirmed": confirmed }))
}
