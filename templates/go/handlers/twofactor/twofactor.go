// Package twofactor manages two-factor authentication and asks for its codes at login, with the
// paths and responses of Laravel Fortify.
package twofactor

import (
	"errors"
	"net/http"

	"go.laravel.com/auth"
	"go.laravel.com/lang"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"app/handlers/page"
	"app/models"
	"app/views"
)

func ShowChallenge(r *web.Request) *web.Response {
	user, err := auth.ChallengedUser[models.User](r)
	if err != nil {
		return web.Fail(err)
	}
	if user == nil {
		return web.RedirectRoute("login")
	}

	return page.Render(r, views.TwoFactorChallenge, views.TwoFactorChallengeProps{
		Errors: page.Errors(r, ""),
		Old:    page.Old(r),
		Status: page.Status(r),
	})
}

type Challenge struct {
	Code         string `json:"code"`
	RecoveryCode string `json:"recovery_code"`
}

func StoreChallenge(r *web.Request) *web.Response {
	form, err := r.Validate[Challenge]()
	if err != nil {
		return web.Fail(err)
	}

	code := form.Code
	if form.RecoveryCode != "" {
		code = form.RecoveryCode
	}

	if err := auth.CompleteTwoFactorChallenge(r, code); err != nil {
		if invalid, ok := errors.AsType[*web.InputError](err); ok && form.RecoveryCode != "" {
			for i := range invalid.Fields {
				invalid.Fields[i].Field = "recovery_code"
				if web.StatusOf(err) == http.StatusUnprocessableEntity {
					invalid.Fields[i].Messages = []string{lang.Get(r, "The provided two factor recovery code was invalid.")}
				}
			}
			invalid.DontFlash = append(invalid.DontFlash, "recovery_code")
		}

		return web.Fail(err)
	}

	return page.Respond(r, http.StatusNoContent, auth.RedirectIntendedRoute("dashboard"))
}

func Enable(r *web.Request) *web.Response {
	if err := auth.EnableTwoFactor(r); err != nil {
		return web.Fail(err)
	}

	return page.Respond(r, http.StatusOK, web.Back().With("status", "two-factor-authentication-enabled"))
}

type Confirmation struct {
	Code string `json:"code"`
}

func (Confirmation) Authorize(r *web.Request) error {
	return auth.Authenticated(r)
}

func (f *Confirmation) Rules() validation.Rules {
	return validation.For(f, rule.Field(&f.Code, rule.Required))
}

func Confirm(r *web.Request) *web.Response {
	form, err := r.ValidateIn[Confirmation]("confirmTwoFactorAuthentication")
	if err != nil {
		return web.Fail(err)
	}

	if err := auth.ConfirmTwoFactor(r, form.Code); err != nil {
		return web.Fail(err)
	}

	return page.Respond(r, http.StatusOK, web.Back().With("status", "two-factor-authentication-confirmed"))
}

func Disable(r *web.Request) *web.Response {
	if err := auth.DisableTwoFactor(r); err != nil {
		return web.Fail(err)
	}

	return page.Respond(r, http.StatusOK, web.Back().With("status", "two-factor-authentication-disabled"))
}

func QRCode(r *web.Request) *web.Response {
	pending, err := auth.PendingTwoFactorSetup(r)
	if err != nil {
		return web.Fail(err)
	}
	if pending == nil {
		return web.JSON([]string{})
	}
	svg, err := pending.QRCodeSVG()
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(map[string]string{"svg": svg, "url": pending.OTPAuthURL()}).
		WithHeader("Cache-Control", "no-store, private")
}

func SecretKey(r *web.Request) *web.Response {
	pending, err := auth.PendingTwoFactorSetup(r)
	if err != nil {
		return web.Fail(err)
	}
	if pending == nil {
		return web.Fail(&web.Error{
			Status:  http.StatusNotFound,
			Message: "Two factor authentication has not been enabled.",
		})
	}

	return web.JSON(map[string]string{"secretKey": pending.Secret()}).WithHeader("Cache-Control", "no-store, private")
}

func RecoveryCodes(r *web.Request) *web.Response {
	codes := []string{}
	if credentials := r.User[models.User]().TwoFactorCredentials(); credentials != nil {
		codes = append(codes, credentials.RecoveryCodes()...)
	}

	return web.JSON(codes).WithHeader("Cache-Control", "no-store, private")
}

func RegenerateRecoveryCodes(r *web.Request) *web.Response {
	if err := auth.RegenerateRecoveryCodes(r); err != nil {
		return web.Fail(err)
	}

	return page.Respond(r, http.StatusOK, web.Back().With("status", "recovery-codes-generated"))
}
