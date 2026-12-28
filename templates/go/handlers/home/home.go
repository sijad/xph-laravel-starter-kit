package home

import (
	"go.laravel.com/web"

	"app/handlers/page"
	"app/models"
	"app/views"
)

func Show(r *web.Request) *web.Response {
	return page.Render(r, views.Welcome, views.WelcomeProps{
		Authenticated: r.User[models.User]() != nil,
		Docs:          "https://laravel.com/go/docs",
	})
}
