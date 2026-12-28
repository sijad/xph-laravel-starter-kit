//! Manages two-factor authentication and asks for its codes at login, with the paths and responses
//! of Laravel Fortify.

use laravel::auth::TwoFactor;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::http::handlers::{dashboard, sessions};
use crate::http::page::{self, views};
use crate::models::User;

#[laravel::auth::page(two_factor_challenge)]
pub async fn show_challenge(two_factor: TwoFactor<User>, session: Session) -> laravel::Result<Response> {
    if two_factor.challenged_user().await?.is_none() {
        return Ok(redirect!(sessions::create).into_response());
    }

    page::render::<views::TwoFactorChallenge>(&views::auth_two_factor_challenge::Props {
        errors: page::errors(&session, "default"),
        old: page::old(&session, &[]),
        status: page::status(&session),
    })
    .await
}

#[laravel::input]
#[validate(anyone)]
pub struct Challenge {
    #[validate(required_without(recovery_code))]
    code: Option<Password>,
    recovery_code: Option<Password>,
}

pub async fn challenge(two_factor: TwoFactor<User>, request: Request) -> laravel::Result<Response> {
    let form: Challenge = request.validate().await?;

    if let Some(code) = &form.recovery_code {
        two_factor.challenge(code).await.map_err(for_recovery_code)?;
    } else if let Some(code) = &form.code {
        two_factor.challenge(code).await?;
    }

    Ok(page::respond(
        request.wants_json(),
        StatusCode::NO_CONTENT,
        Redirect::intended(dashboard::show, ()),
    ))
}

/// Laravel reports the errors of both kinds of codes on `code`.
fn for_recovery_code(error: laravel::Error) -> laravel::Error {
    let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
        return error;
    };
    let renamed = if error.status() == StatusCode::UNPROCESSABLE_ENTITY {
        let message = laravel::lang::get!("The provided two factor recovery code was invalid.");
        InvalidInput::new().with("recovery_code", message)
    } else {
        invalid
            .errors()
            .values()
            .flatten()
            .fold(InvalidInput::new(), |errors, message| {
                errors.with("recovery_code", message)
            })
    };

    laravel::Error::new(error.status(), renamed)
}

pub async fn enable(two_factor: TwoFactor<User>, request: Request) -> laravel::Result<Response> {
    two_factor.enable().await?;

    Ok(done(&request, "two-factor-authentication-enabled"))
}

#[laravel::input]
#[validate(authenticated, form = "confirmTwoFactorAuthentication")]
pub struct Confirmation {
    #[validate(required)]
    code: Password,
}

pub async fn confirm(two_factor: TwoFactor<User>, request: Request) -> laravel::Result<Response> {
    let form: Confirmation = request.validate().await?;
    two_factor.confirm(&form.code).await?;

    Ok(done(&request, "two-factor-authentication-confirmed"))
}

pub async fn disable(two_factor: TwoFactor<User>, request: Request) -> laravel::Result<Response> {
    two_factor.disable().await?;

    Ok(done(&request, "two-factor-authentication-disabled"))
}

pub async fn qr_code(two_factor: TwoFactor<User>) -> laravel::Result<Response> {
    let Some(pending) = two_factor.pending()? else {
        return Ok(Json(json!([])).into_response());
    };

    Ok(
        Json(json!({ "svg": pending.qr_code_svg()?, "url": pending.otpauth_url() }))
            .with_header("cache-control", "no-store, private")
            .into_response(),
    )
}

pub async fn secret_key(two_factor: TwoFactor<User>) -> laravel::Result<Response> {
    let Some(pending) = two_factor.pending()? else {
        laravel::abort!(404, "Two factor authentication has not been enabled.");
    };

    Ok(Json(json!({ "secretKey": pending.secret() }))
        .with_header("cache-control", "no-store, private")
        .into_response())
}

pub async fn recovery_codes(user: Authenticated<User>) -> Response {
    let codes = user
        .two_factor
        .as_ref()
        .map(|credentials| credentials.recovery_codes().to_vec());

    Json(codes.unwrap_or_default())
        .with_header("cache-control", "no-store, private")
        .into_response()
}

pub async fn regenerate_recovery_codes(two_factor: TwoFactor<User>, request: Request) -> laravel::Result<Response> {
    two_factor.regenerate_recovery_codes().await?;

    Ok(done(&request, "recovery-codes-generated"))
}

fn done(request: &Request, status: &str) -> Response {
    page::respond(
        request.wants_json(),
        StatusCode::OK,
        Redirect::back().with("status", status),
    )
}
