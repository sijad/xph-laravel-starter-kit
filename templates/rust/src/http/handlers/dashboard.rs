use laravel::prelude::*;

use crate::http::page::{self, views};
use crate::models::User;

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Response> {
    page::render::<views::Dashboard>(&views::dashboard::Props {
        user: page::user(&user),
    })
    .await
}
