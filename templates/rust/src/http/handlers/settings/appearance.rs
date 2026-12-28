use laravel::prelude::*;

use crate::http::page::{self, views};
use crate::models::User;

pub async fn edit(user: Authenticated<User>) -> laravel::Result<Response> {
    page::render::<views::Appearance>(&views::settings_appearance::Props {
        user: page::user(&user),
    })
    .await
}
