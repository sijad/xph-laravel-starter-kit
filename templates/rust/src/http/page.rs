//! Renders the pages in `resources/xph`, which build.rs compiles into the `views` module.

use laravel::prelude::*;
use laravel::view::Html;

use crate::models::User;

include!(concat!(env!("OUT_DIR"), "/xph.rs"));

pub type Errors = xph::IndexMap<String, Vec<String>>;
pub type Old = xph::IndexMap<String, String>;

/// Render a page to a response.
pub async fn render<C: xph::Component>(props: &C::Props) -> laravel::Result<Response> {
    let mut renderer = xph::Renderer::new(&views::MANIFEST);
    let body = renderer.render::<C>(props).await?.to_string();
    let assets = format!("{}{}</head>", renderer.styles(), renderer.scripts());

    // Pages have the user's data and CSRF token in them, so no shared cache may keep them.
    Ok(Html::raw(body.replacen("</head>", &assets, 1))
        .with_header("cache-control", "no-cache, private")
        .into_response())
}

/// The messages of a form's invalid fields. The form without a name is `default`.
pub fn errors(session: &Session, form: &str) -> Errors {
    session
        .get::<std::collections::BTreeMap<String, Vec<String>>>(&format!("errors.{form}"))
        .unwrap_or_default()
        .into_iter()
        .collect()
}

/// What the user typed into the fields of a form that was invalid.
pub fn old(session: &Session, fields: &[&str]) -> Old {
    fields
        .iter()
        .filter_map(|field| {
            // An empty field is flashed as null.
            let value = session.old::<Option<String>>(field)?;
            Some(((*field).to_owned(), value.unwrap_or_default()))
        })
        .collect()
}

/// The flashed status.
pub fn status(session: &Session) -> Option<String> {
    session.get("status")
}

/// What pages show of a user.
pub fn user(user: &User) -> views::types::User {
    use laravel::auth::MustVerifyEmail;

    views::types::User {
        name: user.name.clone(),
        email: user.email.clone(),
        initials: initials(&user.name),
        verified: user.has_verified_email(),
    }
}

fn initials(name: &str) -> String {
    let mut names = name.split_whitespace();

    [names.next(), names.next_back()]
        .into_iter()
        .flatten()
        .filter_map(|name| name.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

/// Redirect a browser, and answer a client that wants JSON with an empty response, as Laravel
/// Fortify does.
pub fn respond(json: bool, status: StatusCode, redirect: Redirect) -> Response {
    match (json, status) {
        (false, _) => redirect.into_response(),
        (true, StatusCode::NO_CONTENT) => status.into_response(),
        (true, _) => Json("").with_status(status).into_response(),
    }
}

/// Redirect a browser with a flashed status, and give a client that wants JSON the message.
pub fn message(json: bool, message: &str, redirect: Redirect) -> Response {
    if json {
        Json(serde_json::json!({ "message": message })).into_response()
    } else {
        redirect.with("status", message).into_response()
    }
}

/// The CSS and JavaScript of the pages, which are embedded in the binary.
pub async fn asset(Params(path): Params<String>) -> Response {
    match views::MANIFEST.file(&path) {
        Some(file) => file
            .bytes
            .to_vec()
            .with_header("content-type", file.content_type)
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
