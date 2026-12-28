use laravel::auth::{EmailVerification, MustVerifyEmail};
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::http::page::{self, views};
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn notice(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()).into_response());
    }

    let props = views::auth_verify_email::Props {
        status: page::status(&session),
    };

    page::render::<views::VerifyEmail>(&props).await
}

pub async fn send(
    user: Authenticated<User>,
    verification: EmailVerification<User>,
    request: Request,
) -> laravel::Result<Response> {
    let json = request.wants_json();

    if user.has_verified_email() {
        return Ok(page::respond(
            json,
            StatusCode::NO_CONTENT,
            Redirect::intended(dashboard::show, ()),
        ));
    }

    verification.send_link(&user).await?;

    let redirect = Redirect::back().with("status", "verification-link-sent");

    Ok(page::respond(json, StatusCode::ACCEPTED, redirect))
}

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>, request: Request) -> laravel::Result<Response> {
    verification.verify().await?;

    Ok(page::respond(
        request.wants_json(),
        StatusCode::NO_CONTENT,
        Redirect::intended(dashboard::show, [("verified", "1")]),
    ))
}
