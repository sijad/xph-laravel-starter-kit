package dashboard

import (
	"go.laravel.com/web"

	"app/handlers/page"
	"app/views"
)

func Show(r *web.Request) *web.Response {
	return page.Render(r, views.Dashboard, views.DashboardProps{User: page.User(r)})
}
