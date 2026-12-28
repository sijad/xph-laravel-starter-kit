package passwords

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

type ForgotPassword struct {
	Email string `json:"email" transform:"lowercase"`
}

func (f *ForgotPassword) Rules() validation.Rules {
	return validation.For(f, rule.Field(&f.Email, rule.Required, rule.Email))
}

func Forgot(r *web.Request) *web.Response {
	return page.Render(r, views.ForgotPassword, views.ForgotPasswordProps{
		Errors: page.Errors(r, ""),
		Old:    page.Old(r, "email"),
		Status: page.Status(r),
	})
}

func SendLink(r *web.Request) *web.Response {
	form, err := r.Validate[ForgotPassword]()
	if err != nil {
		return web.Fail(err)
	}

	if err := auth.SendResetLink[models.User](r, form.Email); err != nil {
		return web.Fail(err)
	}

	// The same for an unknown address, so that this doesn't tell who has an account.
	return page.Message(r, "If that email has an account, we have emailed it a password reset link.", web.Back())
}

type ResetPassword struct {
	Token    string `json:"token"`
	Email    string `json:"email" transform:"lowercase"`
	Password string `json:"password"`
}

func (f *ResetPassword) Rules() validation.Rules {
	return validation.For(f,
		rule.Field(&f.Token, rule.Required),
		rule.Field(&f.Email, rule.Required, rule.Email),
		rule.Field(&f.Password, rule.Required, rule.Min(8), hash.Password, rule.Confirmed),
	)
}

func Reset(r *web.Request) *web.Response {
	return page.Render(r, views.ResetPassword, views.ResetPasswordProps{
		Token:  r.PathValue("token"),
		Email:  r.URL.Query().Get("email"),
		Errors: page.Errors(r, ""),
		Old:    page.Old(r, "email"),
		Status: page.Status(r),
	})
}

func StoreReset(r *web.Request) *web.Response {
	form, err := r.Validate[ResetPassword]()
	if err != nil {
		return web.Fail(err)
	}

	if _, err := auth.ResetPassword[models.User](r, form.Email, form.Token, form.Password); err != nil {
		return web.Fail(err)
	}

	return page.Message(r, "Your password has been reset.", web.RedirectRoute("login"))
}
