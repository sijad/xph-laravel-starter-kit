package models

import (
	"go.laravel.com/auth"
	"go.laravel.com/mail"
)

var (
	_ auth.MustVerifyEmail          = User{}
	_ auth.TwoFactorAuthenticatable = User{}
)

func (u User) HasVerifiedEmail() bool {
	return u.EmailVerifiedAt != nil
}

func (u User) EmailForVerification() string {
	return u.Email
}

func (u User) MailAddress() mail.Address {
	return mail.Address{Name: u.Name, Email: u.Email}
}

// TwoFactorAccount is the name of the account in the user's authenticator app.
func (u User) TwoFactorAccount() string {
	return u.Email
}

func (u User) TwoFactorCredentials() *auth.TwoFactorCredentials {
	if u.TwoFactor == nil {
		return nil
	}

	return &u.TwoFactor.Value
}
