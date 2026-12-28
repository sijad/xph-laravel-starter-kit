package feature_test

import (
	"testing"

	"app/database/factories"
	"app/tests"
)

func TestGuestsSeeLinksToLogInAndRegister(t *testing.T) {
	tests.New(t).Get("/").AssertOK().AssertSee("Log in").AssertSee("Register").AssertDontSee("Dashboard")
}

func TestUsersSeeALinkToTheDashboard(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).Get("/").
		AssertOK().AssertSee("Dashboard").AssertDontSee("Log in").AssertDontSee("Register")
}
