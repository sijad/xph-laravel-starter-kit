package settings

import (
	"go.laravel.com/web"

	"app/handlers/page"
	"app/views"
)

func Appearance(r *web.Request) *web.Response {
	return page.Render(r, views.Appearance, views.AppearanceProps{User: page.User(r)})
}
