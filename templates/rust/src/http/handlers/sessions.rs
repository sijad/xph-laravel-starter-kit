use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::http::page::{self, views};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create(session: Session) -> laravel::Result<Response> {
    page::render::<views::Login>(&views::auth_login::Props {
        errors: page::errors(&session, "default"),
        old: page::old(&session, &["email"]),
        status: page::status(&session),
    })
    .await
}

pub async fn store(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let form: Login = request.validate().await?;

    // Also limits the attempts for each email address.
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .await?;

    if request.wants_json() {
        return Ok(Json(serde_json::json!({ "two_factor": false })).into_response());
    }

    Ok(Redirect::intended(dashboard::show, ()).into_response())
}

pub async fn destroy(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    auth.logout().await?;

    Ok(page::respond(
        request.wants_json(),
        StatusCode::NO_CONTENT,
        Redirect::to("/"),
    ))
}
