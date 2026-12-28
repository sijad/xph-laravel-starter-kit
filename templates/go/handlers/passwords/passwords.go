// Package passwords resets and confirms passwords.
package passwords

import (
	"net/http"
	"strconv"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"app/handlers/page"
	"app/views"
)

type ConfirmPassword struct {
	Password string `json:"password"`
}

func (f *ConfirmPassword) Rules() validation.Rules {
	return validation.For(f, rule.Field(&f.Password, rule.Required))
}

func Confirm(r *web.Request) *web.Response {
	return page.Render(r, views.ConfirmPassword, views.ConfirmPasswordProps{
		Errors: page.Errors(r, ""),
		Old:    page.Old(r),
		Status: page.Status(r),
	})
}

func StoreConfirmation(r *web.Request) *web.Response {
	form, err := r.Validate[ConfirmPassword]()
	if err != nil {
		return web.Fail(err)
	}

	if err := auth.ConfirmPassword(r, form.Password); err != nil {
		return web.Fail(err)
	}

	return page.Respond(r, http.StatusCreated, auth.RedirectIntendedRoute("dashboard"))
}

// ConfirmationStatus tells whether the password was confirmed in the last three hours, or `seconds`.
func ConfirmationStatus(r *web.Request) *web.Response {
	within := 3 * time.Hour
	if seconds, err := strconv.Atoi(r.URL.Query().Get("seconds")); err == nil {
		within = time.Duration(seconds) * time.Second
	}
	confirmedAt, ok := r.Session().Value[time.Time]("auth.password_confirmed_at")

	return web.JSON(map[string]bool{"confirmed": ok && time.Since(confirmedAt) < within})
}
