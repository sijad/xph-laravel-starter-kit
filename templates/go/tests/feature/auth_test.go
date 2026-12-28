package feature_test

import (
	"net/url"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/mailtest"

	"app/database/factories"
	"app/tests"
)

func TestLoginScreenCanBeRendered(t *testing.T) {
	tests.New(t).Get("/login").AssertOK().AssertSee("Remember me")
}

func TestUsersCanAuthenticateUsingTheLoginScreen(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.Post("/login", url.Values{"email": {user.Email}, "password": {"password"}}).
		AssertRedirect("/dashboard").
		AssertAuthenticatedAs(&user)
}

func TestUsersCanNotAuthenticateWithInvalidPassword(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.From("/login").Post("/login", url.Values{"email": {user.Email}, "password": {"wrong-password"}}).
		AssertRedirectBackWithErrors("email").
		AssertGuest().
		AssertSee("These credentials do not match our records.").
		AssertSee(user.Email)
}

func TestUsersCanLogout(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).Post("/logout", nil).AssertRedirect("/").AssertGuest()
}

func TestRegistrationScreenCanBeRendered(t *testing.T) {
	tests.New(t).Get("/register").AssertOK().AssertSee("Already have an account?")
}

func TestNewUsersCanRegister(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)

	client.WithoutRedirects().Post("/register", url.Values{
		"name":                  {"Test User"},
		"email":                 {"test@example.com"},
		"password":              {"password"},
		"password_confirmation": {"password"},
	}).AssertRedirect("/dashboard").AssertAuthenticated()

	if sent := emails.Queued[auth.VerificationEmail](); len(sent) != 1 {
		t.Fatalf("queued %d verification emails, want one", len(sent))
	}
}

func TestEmailVerificationScreenCanBeRendered(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User.State(factories.Unverified))

	client.ActingAs(&user).Get("/email/verify").AssertOK().AssertSee("Resend verification email")
}

func parse(t *testing.T, address string) *url.URL {
	t.Helper()
	link, err := url.Parse(address)
	if err != nil {
		t.Fatal(err)
	}

	return link
}

func TestEmailCanBeVerified(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	user := client.Create(factories.User.State(factories.Unverified))

	client.ActingAs(&user).Post("/email/verification-notification", nil)
	link := parse(t, emails.Queued[auth.VerificationEmail]()[0].Mailable.URL)

	client.ActingAs(&user).Get(link.RequestURI()).AssertRedirect("/dashboard?verified=1")

	client.Refresh(&user)
	if !user.HasVerifiedEmail() {
		t.Error("the email is not verified")
	}
}

func TestEmailIsNotVerifiedWithInvalidHash(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	user := client.Create(factories.User.State(factories.Unverified))

	client.ActingAs(&user).Post("/email/verification-notification", nil)
	link := parse(t, emails.Queued[auth.VerificationEmail]()[0].Mailable.URL)
	link.Path = link.Path[:strings.LastIndex(link.Path, "/")] + "/wrong-hash"

	client.ActingAs(&user).Get(link.RequestURI()).AssertForbidden()

	client.Refresh(&user)
	if user.HasVerifiedEmail() {
		t.Error("the email is verified")
	}
}

func TestUnverifiedUsersCanNotSeeTheDashboard(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User.State(factories.Unverified))

	client.ActingAs(&user).Get("/dashboard").AssertRedirect("/email/verify")
}

func TestConfirmPasswordScreenCanBeRendered(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).Get("/user/confirm-password").AssertOK().AssertSee("secure area")
}

func TestPasswordCanBeConfirmed(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).Post("/user/confirm-password", url.Values{"password": {"password"}}).
		AssertRedirect("/dashboard").
		AssertValid()
}

func TestPasswordIsNotConfirmedWithInvalidPassword(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).Post("/user/confirm-password", url.Values{"password": {"wrong-password"}}).
		AssertInvalid("password")
}

func TestResetPasswordLinkScreenCanBeRendered(t *testing.T) {
	tests.New(t).Get("/forgot-password").AssertOK().AssertSee("Email password reset link")
}

func TestResetPasswordLinkCanBeRequested(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	user := client.Create(factories.User)

	client.From("/forgot-password").Post("/forgot-password", url.Values{"email": {user.Email}}).
		AssertRedirect("/forgot-password").
		AssertSee("we have emailed it a password reset link")

	if sent := emails.Queued[auth.ResetPasswordEmail](); len(sent) != 1 {
		t.Fatalf("queued %d reset emails, want one", len(sent))
	}
}

func TestResetPasswordScreenCanBeRendered(t *testing.T) {
	tests.New(t).Get("/reset-password/some-token?email=taylor@laravel.com").
		AssertOK().
		AssertSee("some-token").
		AssertSee("taylor@laravel.com")
}

func TestPasswordCanBeResetWithValidToken(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	user := client.Create(factories.User)

	client.Post("/forgot-password", url.Values{"email": {user.Email}})
	link := parse(t, emails.Queued[auth.ResetPasswordEmail]()[0].Mailable.URL)
	token := strings.TrimPrefix(link.Path, "/reset-password/")

	client.Post("/reset-password", url.Values{
		"token":                 {token},
		"email":                 {user.Email},
		"password":              {"new-password"},
		"password_confirmation": {"new-password"},
	}).AssertRedirect("/login").AssertSee("Your password has been reset.")

	client.Post("/login", url.Values{"email": {user.Email}, "password": {"new-password"}}).
		AssertAuthenticatedAs(&user)
}

func TestResetLinkRequestsDoNotTellWhoHasAnAccount(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	user := client.Create(factories.User)

	// The second request for the user is throttled.
	for _, email := range []string{user.Email, user.Email, "unknown@example.com"} {
		client.From("/forgot-password").Post("/forgot-password", url.Values{"email": {email}}).
			AssertRedirect("/forgot-password").
			AssertValid().
			AssertSee("If that email has an account, we have emailed it a password reset link.")
	}

	if sent := emails.Queued[auth.ResetPasswordEmail](); len(sent) != 1 {
		t.Fatalf("queued %d reset emails, want one", len(sent))
	}
}

func TestFailedResetsDoNotTellWhoHasAnAccount(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	for _, email := range []string{user.Email, "unknown@example.com"} {
		client.From("/reset-password/wrong-token").Post("/reset-password", url.Values{
			"token":                 {"wrong-token"},
			"email":                 {email},
			"password":              {"new-password"},
			"password_confirmation": {"new-password"},
		}).AssertInvalid("email").AssertSee("This password reset token is invalid.")
	}
}

func TestPasswordCanBeUpdated(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).PasswordConfirmed().From("/settings/security").Put("/settings/password", url.Values{
		"current_password":      {"password"},
		"password":              {"new-password"},
		"password_confirmation": {"new-password"},
	}).AssertRedirect("/settings/security").AssertValid()

	client.NewBrowser().Post("/login", url.Values{"email": {user.Email}, "password": {"new-password"}}).
		AssertAuthenticatedAs(&user)
}

func TestCorrectPasswordMustBeProvidedToUpdatePassword(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).PasswordConfirmed().From("/settings/security").Put("/settings/password", url.Values{
		"current_password":      {"wrong-password"},
		"password":              {"new-password"},
		"password_confirmation": {"new-password"},
	}).AssertRedirect("/settings/security").AssertInvalid("current_password")
}
