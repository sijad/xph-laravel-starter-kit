# xph Laravel Starter Kit

Laravel's [starter kits](https://laravel.com/docs/starter-kits) with server-rendered xph pages and
Tailwind CSS, for Laravel in PHP, Go and Rust: login, registration, password reset, email verification,
two-factor authentication and settings.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/screenshot-dark.png" />
  <img src=".github/screenshot-light.png" alt="The security settings page, with a sidebar, a form to change the password, and two-factor authentication" />
</picture>

## Install

In a new Laravel application without authentication, commit your work, then run the command for its
language and follow the steps it prints:

```sh
npx xph init --template=sijad/xph-laravel-starter-kit/templates/php
npx xph init --template=sijad/xph-laravel-starter-kit/templates/go
npx xph init --template=sijad/xph-laravel-starter-kit/templates/rust
```

Open `/register`. The link to verify your email address is in `storage/logs/laravel.log` in PHP, and in
the server's output in Go and Rust.

## Change the pages

In an application, the pages are in `resources/views/xph/` in PHP, and `resources/xph/` in Go and Rust.
`/` shows `Welcome.xph`, so you can delete Laravel's own welcome page.

In this repository, edit `shared/`, not the copies in `templates/`. Then run:

```sh
npm install && composer install
npm run format        # formats everything, and updates the copies
npm run try -- go     # creates apps/go with your changes, and tests it; or php, rust
```

## Authentication

PHP uses [Laravel Fortify](https://laravel.com/docs/fortify). Go and Rust have the same paths, field names
and JSON responses. There are no passkeys or teams.

## Before deploying

Set `APP_ENV=production` and `APP_URL`: other hosts than `APP_URL`'s and its subdomains are rejected.
Serve the application over HTTPS, with `SESSION_SECURE_COOKIE=true`.

## License

[MIT](LICENSE)
