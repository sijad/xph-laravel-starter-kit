package feature_test

import (
	"net/url"
	"testing"

	"app/database/factories"
	"app/tests"
)

func TestProfilePageIsDisplayed(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).Get("/settings/profile").AssertOK().AssertSee(user.Email)
}

func TestProfileInformationCanBeUpdated(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).
		Patch("/settings/profile", url.Values{"name": {"Test User"}, "email": {"test@example.com"}}).
		AssertRedirect("/settings/profile").
		AssertValid()

	client.Refresh(&user)
	if user.Name != "Test User" || user.Email != "test@example.com" || user.HasVerifiedEmail() {
		t.Errorf("unexpected user: %+v", user)
	}
}

func TestEmailVerificationStatusIsUnchangedWhenTheEmailAddressIsUnchanged(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).
		Patch("/settings/profile", url.Values{"name": {"Test User"}, "email": {user.Email}}).
		AssertRedirect("/settings/profile").
		AssertValid()

	client.Refresh(&user)
	if !user.HasVerifiedEmail() {
		t.Error("the email is not verified anymore")
	}
}

func TestUserCanDeleteTheirAccount(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).Post("/settings/profile", url.Values{"_method": {"delete"}, "password": {"password"}}).AssertRedirect("/").AssertGuest()

	client.AssertModelMissing(&user)
}

func TestCorrectPasswordMustBeProvidedToDeleteAccount(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	client.ActingAs(&user).From("/settings/profile").
		Post("/settings/profile", url.Values{"_method": {"delete"}, "password": {"wrong-password"}}).
		AssertRedirect("/settings/profile").
		AssertInvalidIn("userDeletion", "password")

	client.AssertModelExists(&user)
}

func TestEmailIsStoredInLowercaseAndUniqueRegardlessOfCase(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)
	other := client.Create(factories.User)

	client.ActingAs(&user).
		Patch("/settings/profile", url.Values{"name": {"Test User"}, "email": {"Test@Example.com"}}).
		AssertValid()
	client.Refresh(&user)
	if user.Email != "test@example.com" {
		t.Errorf("the email is stored as %s", user.Email)
	}

	client.ActingAs(&other).
		Patch("/settings/profile", url.Values{"name": {"Test User"}, "email": {"Test@Example.com"}}).
		AssertInvalid("email")
}

func TestAppearancePageIsDisplayedToVerifiedUsers(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)
	unverified := client.Create(factories.User.State(factories.Unverified))

	client.ActingAs(&user).Get("/settings/appearance").AssertOK().AssertSee("System")
	client.ActingAs(&unverified).Get("/settings/appearance").AssertRedirect("/email/verify")
}
