package settings

import (
	"go.laravel.com/auth"
	"go.laravel.com/hash"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"app/handlers/page"
	"app/models"
	"app/views"
)

func Security(r *web.Request) *web.Response {
	props := views.SecurityProps{
		User:        page.User(r),
		Errors:      page.Errors(r, ""),
		Status:      page.Status(r),
		SetupErrors: page.Errors(r, "confirmTwoFactorAuthentication"),
	}

	if credentials := r.User[models.User]().TwoFactorCredentials(); credentials != nil {
		codes := credentials.RecoveryCodes()
		props.RecoveryCodes = &codes
	}

	// As in Laravel Fortify, a setup that was left unfinished has to be started again.
	started := props.Status != nil && *props.Status == "two-factor-authentication-enabled"
	if started || len(props.SetupErrors) > 0 {
		pending, err := auth.PendingTwoFactorSetup(r)
		if err != nil {
			return web.Fail(err)
		}
		if pending != nil {
			svg, err := pending.QRCodeSVG()
			if err != nil {
				return web.Fail(err)
			}
			props.Setup = &views.TwoFactorSetup{QrCode: svg, Key: pending.Secret()}
		}
	}

	return page.Render(r, views.Security, props).WithHeader("Cache-Control", "no-store, private")
}

type UpdatePassword struct {
	CurrentPassword string `json:"current_password"`
	Password        string `json:"password"`
}

func (UpdatePassword) Authorize(r *web.Request) error {
	return auth.Authenticated(r)
}

func (f *UpdatePassword) Rules() validation.Rules {
	return validation.For(f,
		rule.Field(&f.CurrentPassword, rule.Required, auth.CurrentPassword),
		rule.Field(&f.Password, rule.Required, rule.Min(8), hash.Password, rule.Confirmed),
	)
}

func ChangePassword(r *web.Request) *web.Response {
	form, err := r.Validate[UpdatePassword]()
	if err != nil {
		return web.Fail(err)
	}

	if err := auth.UpdatePassword(r, form.Password); err != nil {
		return web.Fail(err)
	}

	return web.Back().With("status", "password-updated")
}
