package routes

import (
	"go.laravel.com/auth"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"app/handlers/dashboard"
	"app/handlers/page"
	"app/handlers/passwords"
	"app/handlers/registrations"
	"app/handlers/sessions"
	"app/handlers/settings"
	"app/handlers/twofactor"
	"app/handlers/verification"
)

// authRoutes has the paths and names of Laravel Fortify. Only the two-factor challenge has another
// name, which Laravel for Go needs.
func authRoutes(route *routing.Router) {
	route.Handle("GET /xph/{path...}", page.Assets)

	// Every form that checks the password shares this, so that a stolen session can't guess it.
	passwordCheck := middleware.ThrottlePerMinute(6).WithBucket("password-check")

	route.Middleware(auth.RedirectIfAuthenticated{}).Group(func(route *routing.Router) {
		route.Get("/login", sessions.Create).Name("login")
		route.Post("/login", sessions.Store).Name("login.store")
		route.Get("/two-factor-challenge", twofactor.ShowChallenge).Name("two-factor.challenge")
		route.Post("/two-factor-challenge", twofactor.StoreChallenge).Name("two-factor.login.store")

		route.Get("/register", registrations.Create).Name("register")
		route.Post("/register", registrations.Store).Name("register.store")

		route.Get("/forgot-password", passwords.Forgot).Name("password.request")
		route.Post("/forgot-password", passwords.SendLink).Name("password.email")
		route.Get("/reset-password/{token}", passwords.Reset).Name("password.reset")
		route.Post("/reset-password", passwords.StoreReset).Name("password.update")
	})

	route.Middleware(auth.Authenticate{}).Group(func(route *routing.Router) {
		route.Post("/logout", sessions.Destroy).Name("logout")

		route.Get("/email/verify", verification.Notice).Name("verification.notice")
		route.Get("/email/verify/{id}/{hash}", verification.Verify).Name("verification.verify").
			Middleware(middleware.ThrottlePerMinute(6).WithBucket("verification-verify"))
		route.Post("/email/verification-notification", verification.Send).Name("verification.send").
			Middleware(middleware.ThrottlePerMinute(6).WithBucket("verification-send"))

		route.Get("/user/confirm-password", passwords.Confirm).Name("password.confirm")
		route.Post("/user/confirm-password", passwords.StoreConfirmation).Name("password.confirm.store").
			Middleware(passwordCheck)
		route.Get("/user/confirmed-password-status", passwords.ConfirmationStatus).Name("password.confirmation")

		route.Get("/settings", func(*web.Request) *web.Response { return web.Redirect("/settings/profile") })
		route.Get("/settings/profile", settings.Profile).Name("profile.edit")
		route.Patch("/settings/profile", settings.UpdateProfileInformation).Name("profile.update")
	})

	route.Middleware(auth.Authenticate{}, auth.RequirePassword{}).Group(func(route *routing.Router) {
		route.Post("/user/two-factor-authentication", twofactor.Enable).Name("two-factor.enable")
		route.Post("/user/confirmed-two-factor-authentication", twofactor.Confirm).Name("two-factor.confirm")
		route.Delete("/user/two-factor-authentication", twofactor.Disable).Name("two-factor.disable")
		route.Get("/user/two-factor-qr-code", twofactor.QRCode).Name("two-factor.qr-code")
		route.Get("/user/two-factor-secret-key", twofactor.SecretKey).Name("two-factor.secret-key")
		route.Get("/user/two-factor-recovery-codes", twofactor.RecoveryCodes).Name("two-factor.recovery-codes")
		route.Post("/user/two-factor-recovery-codes", twofactor.RegenerateRecoveryCodes).
			Name("two-factor.regenerate-recovery-codes")
	})

	route.Middleware(auth.Authenticate{}, auth.RequireVerifiedEmail{}).Group(func(route *routing.Router) {
		route.Get("/dashboard", dashboard.Show).Name("dashboard")

		route.Delete("/settings/profile", settings.Destroy).Name("profile.destroy").Middleware(passwordCheck)
		route.Get("/settings/security", settings.Security).Name("security.edit").Middleware(auth.RequirePassword{})
		route.Put("/settings/password", settings.ChangePassword).Name("user-password.update").Middleware(passwordCheck)
		route.Get("/settings/appearance", settings.Appearance).Name("appearance.edit")
	})
}
