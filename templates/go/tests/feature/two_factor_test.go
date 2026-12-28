package feature_test

import (
	"net/url"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/laraveltest"

	"app/database/factories"
	"app/models"
	"app/tests"
)

func userWithTwoFactor(t *testing.T, client *laraveltest.Client) (models.User, auth.TwoFactorCredentials) {
	t.Helper()
	credentials, err := auth.GenerateTwoFactorCredentials(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	user := client.Create(factories.User, func(user *models.User) {
		user.TwoFactor = new(crypt.NewEncrypted(credentials))
	})

	return user, credentials
}

func challenge(client *laraveltest.Client, user models.User) {
	client.Post("/login", url.Values{"email": {user.Email}, "password": {"password"}}).
		AssertRedirect("/two-factor-challenge").
		AssertGuest()
}

func TestTwoFactorChallengeNeedsAPassword(t *testing.T) {
	tests.New(t).Get("/two-factor-challenge").AssertRedirect("/login")
}

func TestUsersCanLogInWithACodeOnlyOnce(t *testing.T) {
	client := tests.New(t)
	user, credentials := userWithTwoFactor(t, client)
	code := url.Values{"code": {credentials.CurrentCode(client.Context())}}

	challenge(client, user)
	client.Get("/dashboard").AssertRedirect("/login")
	client.Post("/two-factor-challenge", url.Values{"code": {"000000"}}).AssertInvalid("code").AssertGuest()
	client.Post("/two-factor-challenge", code).AssertRedirect("/dashboard").AssertAuthenticatedAs(&user)

	other := client.NewBrowser()
	challenge(other, user)
	other.Post("/two-factor-challenge", code).AssertInvalid("code").AssertGuest()
}

func TestUsersCanLogInWithARecoveryCodeOnlyOnce(t *testing.T) {
	client := tests.New(t)
	user, credentials := userWithTwoFactor(t, client)
	code := url.Values{"recovery_code": {credentials.RecoveryCodes()[0]}}

	challenge(client, user)
	client.Post("/two-factor-challenge", url.Values{"recovery_code": {"wrong-code"}}).
		AssertInvalid("recovery_code").
		AssertGuest()
	client.Post("/two-factor-challenge", code).AssertRedirect("/dashboard").AssertAuthenticatedAs(&user)

	other := client.NewBrowser()
	challenge(other, user)
	other.Post("/two-factor-challenge", code).AssertInvalid("recovery_code").AssertGuest()
}

func TestCodeGuessesAreLimited(t *testing.T) {
	client := tests.New(t)
	user, credentials := userWithTwoFactor(t, client)

	challenge(client, user)
	for range 5 {
		client.Post("/two-factor-challenge", url.Values{"code": {"000000"}})
	}
	client.Post("/two-factor-challenge", url.Values{"code": {credentials.CurrentCode(client.Context())}}).
		AssertInvalid("code").
		AssertGuest()
}

func TestSecurityPageRequiresPasswordConfirmation(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).Get("/settings/security").AssertRedirect("/user/confirm-password")
	client.ActingAs(&user).Delete("/user/two-factor-authentication").AssertRedirect("/user/confirm-password")
	client.ActingAs(&user).PasswordConfirmed().Get("/settings/security").
		AssertOK().
		AssertSee("Enable 2FA").
		AssertHeader("Cache-Control", "no-store, private")
}

func TestTwoFactorAuthenticationCanBeEnabledAndDisabled(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)
	page := "/settings/security"

	setup := client.ActingAs(&user).PasswordConfirmed().From(page).Post("/user/two-factor-authentication", nil)
	setup.AssertRedirect(page).AssertSee("Continue setup").AssertSee("QR code")

	client.ActingAs(&user).From(page).
		Post("/user/confirmed-two-factor-authentication", url.Values{"code": {"000000"}}).
		AssertInvalidIn("confirmTwoFactorAuthentication", "code")
	client.Refresh(&user)
	if auth.HasTwoFactor(&user) {
		t.Fatal("two-factor authentication is on after a wrong code")
	}

	client.ActingAs(&user).From(page).
		Post("/user/confirmed-two-factor-authentication", url.Values{"code": {setup.TwoFactorCode()}}).
		AssertRedirect(page)
	client.Refresh(&user)
	if !auth.HasTwoFactor(&user) {
		t.Fatal("two-factor authentication is off after confirming it")
	}
	first := user.TwoFactorCredentials().RecoveryCodes()[0]
	client.ActingAs(&user).PasswordConfirmed().Get(page).AssertSee("Disable 2FA").AssertSee(first)

	client.ActingAs(&user).PasswordConfirmed().From(page).Post("/user/two-factor-recovery-codes", nil).
		AssertRedirect(page)
	client.Refresh(&user)
	client.ActingAs(&user).PasswordConfirmed().Get(page).AssertSee("Disable 2FA").AssertDontSee(first)

	client.ActingAs(&user).PasswordConfirmed().From(page).Delete("/user/two-factor-authentication").AssertRedirect(page)
	client.Refresh(&user)
	if auth.HasTwoFactor(&user) {
		t.Fatal("two-factor authentication is still on")
	}
}

func TestJSONClientsGetTheResponsesOfFortify(t *testing.T) {
	client := tests.New(t)
	user, credentials := userWithTwoFactor(t, client)
	other := client.Create(factories.User)

	client.WithHeader("Accept", "application/json").Post("/login", url.Values{"email": {user.Email}, "password": {"password"}}).
		AssertOK().
		AssertExactJSON(map[string]any{"two_factor": true})
	client.WithHeader("Accept", "application/json").Post("/two-factor-challenge", url.Values{"code": {credentials.CurrentCode(client.Context())}}).
		AssertStatus(204)
	client.WithHeader("Accept", "application/json").Post("/logout", nil).AssertStatus(204)
	client.WithHeader("Accept", "application/json").Post("/login", url.Values{"email": {other.Email}, "password": {"password"}}).
		AssertExactJSON(map[string]any{"two_factor": false})
	client.WithHeader("Accept", "application/json").Get("/user/confirmed-password-status").AssertExactJSON(map[string]any{"confirmed": false})
	client.WithHeader("Accept", "application/json").Post("/user/confirm-password", url.Values{"password": {"password"}}).AssertStatus(201)
	client.WithHeader("Accept", "application/json").Get("/user/confirmed-password-status").AssertExactJSON(map[string]any{"confirmed": true})
	client.WithHeader("Accept", "application/json").Get("/user/two-factor-secret-key").AssertStatus(404)
	client.WithHeader("Accept", "application/json").Get("/user/two-factor-recovery-codes").AssertOK().
		AssertHeader("Cache-Control", "no-store, private")
}

func TestErrorsUseTheWordingOfFortify(t *testing.T) {
	client := tests.New(t)
	user, _ := userWithTwoFactor(t, client)

	client.ActingAs(&user).WithHeader("Accept", "application/json").
		Post("/user/confirm-password", url.Values{"password": {"wrong"}}).
		AssertJSONPath("message", "The provided password was incorrect.")
	challenge(client, user)
	client.WithHeader("Accept", "application/json").
		Post("/two-factor-challenge", url.Values{"code": {"000000"}}).
		AssertJSONPath("message", "The provided two factor authentication code was invalid.")
}
