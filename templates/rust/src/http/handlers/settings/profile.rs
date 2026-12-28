use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::page::{self, views};
use crate::models::User;

pub async fn edit(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    page::render::<views::Profile>(&views::settings_profile::Props {
        user: page::user(&user),
        errors: page::errors(&session, "default"),
        deletion_errors: page::errors(&session, "userDeletion"),
        old: page::old(&session, &["name", "email"]),
        status: page::status(&session),
    })
    .await
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let verified_at = user.email_verified_at.filter(|_| user.email == form.email);

    update!(user {
        name: &form.name,
        email: &form.email,
        email_verified_at: verified_at,
    })
    .await?;

    Ok(redirect!(edit).with("status", "profile-updated"))
}

#[laravel::input]
#[validate(authenticated, form = "userDeletion")]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    #[allow(dead_code)]
    password: Password,
}

pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    _form: Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;
    user.delete().await?;

    Ok(Redirect::to("/"))
}
