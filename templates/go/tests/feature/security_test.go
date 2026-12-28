package feature_test

import (
	"net/url"
	"testing"

	"app/database/factories"
	"app/tests"
)

func TestPasswordGuessesAreLimited(t *testing.T) {
	for uri, method := range map[string]string{"/user/confirm-password": "post", "/settings/password": "put", "/settings/profile": "delete"} {
		t.Run(uri, func(t *testing.T) {
			client := tests.New(t)
			user := client.Create(factories.User)
			form := url.Values{"_method": {method}, "password": {"wrong-password"}}

			for range 6 {
				client.ActingAs(&user).From("/settings/profile").Post(uri, form).AssertOK()
			}
			client.ActingAs(&user).From("/settings/profile").Post(uri, form).AssertTooManyRequests()
		})
	}
}

func TestPagesAreNotKeptBySharedCaches(t *testing.T) {
	tests.New(t).Get("/login").AssertHeader("Cache-Control", "no-cache, private")
}
