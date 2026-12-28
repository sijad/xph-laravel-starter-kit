use laravel::auth::events::Registered;
use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::http::page::{self, views};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    page::render::<views::Register>(&views::auth_register::Props {
        errors: page::errors(&session, "default"),
        old: page::old(&session, &["name", "email"]),
        status: page::status(&session),
    })
    .await
}

pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    request: Request,
) -> laravel::Result<Response> {
    let form: Register = request.validate().await?;

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    laravel::event::dispatch(Registered { user: user.clone() }).await?;
    auth.login(&user).await?;
    verification.send_link(&user).await?;

    Ok(page::respond(
        request.wants_json(),
        StatusCode::CREATED,
        Redirect::intended(dashboard::show, ()),
    ))
}
