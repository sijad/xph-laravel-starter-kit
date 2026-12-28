// Package settings shows and changes the settings of the logged-in user.
package settings

import (
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"app/handlers/page"
	"app/models"
	"app/views"
)

func Profile(r *web.Request) *web.Response {
	return page.Render(r, views.Profile, views.ProfileProps{
		User:           page.User(r),
		Errors:         page.Errors(r, ""),
		DeletionErrors: page.Errors(r, "userDeletion"),
		Old:            page.Old(r, "name", "email"),
		Status:         page.Status(r),
	})
}

type UpdateProfile struct {
	Name  string `json:"name"`
	Email string `json:"email" transform:"lowercase"`
}

func (f *UpdateProfile) Rules(r *web.Request) (validation.Rules, error) {
	return validation.For(f,
		rule.Field(&f.Name, rule.Required, rule.Max(255)),
		rule.Field(&f.Email,
			rule.Required,
			rule.Email,
			rule.Max(255),
			model.Unique[models.User]().Ignore(r.User[models.User]()),
		),
	), nil
}

func UpdateProfileInformation(r *web.Request) *web.Response {
	form, err := r.Validate[UpdateProfile]()
	if err != nil {
		return web.Fail(err)
	}

	user := r.User[models.User]()
	values := db.Values{"name": form.Name, "email": form.Email}
	if form.Email != user.Email {
		values["email_verified_at"] = nil
	}
	if err := model.Update(r, user, values); err != nil {
		return web.Fail(err)
	}

	return web.RedirectRoute("profile.edit").With("status", "profile-updated")
}

type DeleteAccount struct {
	Password string `json:"password"`
}

func (DeleteAccount) Authorize(r *web.Request) error {
	return auth.Authenticated(r)
}

func (f *DeleteAccount) Rules() validation.Rules {
	return validation.For(f, rule.Field(&f.Password, rule.Required, auth.CurrentPassword))
}

func Destroy(r *web.Request) *web.Response {
	if _, err := r.ValidateIn[DeleteAccount]("userDeletion"); err != nil {
		return web.Fail(err)
	}

	user := r.User[models.User]()
	if err := auth.Logout(r); err != nil {
		return web.Fail(err)
	}
	if err := model.Delete(r, user); err != nil {
		return web.Fail(err)
	}

	return web.Redirect("/")
}
