package verification

import (
	"net/http"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"app/handlers/page"
	"app/models"
	"app/views"
)

func Notice(r *web.Request) *web.Response {
	if r.User[models.User]().HasVerifiedEmail() {
		return auth.RedirectIntendedRoute("dashboard")
	}

	return page.Render(r, views.VerifyEmail, views.VerifyEmailProps{Status: page.Status(r)})
}

func Send(r *web.Request) *web.Response {
	user := r.User[models.User]()
	if user.HasVerifiedEmail() {
		return page.Respond(r, http.StatusNoContent, auth.RedirectIntendedRoute("dashboard"))
	}

	if err := auth.SendVerificationLink(r, user); err != nil {
		return web.Fail(err)
	}

	return page.Respond(r, http.StatusAccepted, web.Back().With("status", "verification-link-sent"))
}

func Verify(r *web.Request) *web.Response {
	if _, err := auth.VerifyEmail[models.User](r); err != nil {
		return web.Fail(err)
	}

	return page.Respond(r, http.StatusNoContent, auth.RedirectIntended("/dashboard?verified=1"))
}
