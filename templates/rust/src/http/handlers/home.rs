use laravel::prelude::*;

use crate::http::page::{self, views};
use crate::models::User;

pub async fn show(user: Option<Authenticated<User>>) -> laravel::Result<Response> {
    page::render::<views::Welcome>(&views::welcome::Props {
        authenticated: user.is_some(),
        docs: "https://laravel.com/rust/docs".to_owned(),
    })
    .await
}
