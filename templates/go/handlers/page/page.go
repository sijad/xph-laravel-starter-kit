// Package page renders the pages in resources/xph, which xph compiles into the views package.
package page

//go:generate npx xph build ../../xph.config.ts

import (
	"net/http"
	"strings"
	"unicode/utf8"

	xph "github.com/sijad/xph/packages/xph-go"
	"go.laravel.com/web"

	"app/models"
	"app/views"
)

// Assets serves the CSS and JavaScript of the pages, which are embedded in the binary.
var Assets = http.StripPrefix("/xph/", views.Manifest.Handler())

// Render renders a page to a response.
func Render[P any](r *web.Request, component xph.Component[P], props P) *web.Response {
	renderer := xph.NewRenderer(views.Manifest)
	if err := renderer.Prepare(component.ID); err != nil {
		return web.Fail(err)
	}
	body, err := component.RenderWithContext(r, renderer, props)
	if err != nil {
		return web.Fail(err)
	}

	html := strings.Replace(string(body), "</head>", renderer.Styles()+renderer.Scripts()+"</head>", 1)

	// Pages have the user's data and CSRF token in them, so no shared cache may keep them.
	return web.HTML(html).WithHeader("Cache-Control", "no-cache, private")
}

// Errors returns the messages of a form's invalid fields. The form that has no bag of its own is "".
func Errors(r *web.Request, bag string) xph.Map[[]string] {
	errors := xph.Map[[]string]{}
	for field, messages := range r.Session().Errors(bag).All() {
		errors = append(errors, xph.Pair[[]string]{Key: field, Value: messages})
	}

	return errors
}

// Old returns what the user typed into the fields of a form that was invalid.
func Old(r *web.Request, fields ...string) xph.Map[string] {
	old := xph.Map[string]{}
	for _, field := range fields {
		value, ok := r.Session().OldInput(field)
		if !ok {
			continue
		}
		// An empty field is flashed as nil.
		text, _ := value.(string)
		old = append(old, xph.Pair[string]{Key: field, Value: text})
	}

	return old
}

// Status returns the flashed status, or nil.
func Status(r *web.Request) *string {
	if status, ok := r.Session().Value[string]("status"); ok {
		return &status
	}

	return nil
}

// User returns what pages show of the logged-in user.
func User(r *web.Request) views.User {
	user := r.User[models.User]()

	return views.User{
		Name:     user.Name,
		Email:    user.Email,
		Initials: initials(user.Name),
		Verified: user.HasVerifiedEmail(),
	}
}

func initials(name string) string {
	names := strings.Fields(name)
	if len(names) > 1 {
		names = []string{names[0], names[len(names)-1]}
	}

	var letters strings.Builder
	for _, name := range names {
		letter, _ := utf8.DecodeRuneInString(name)
		letters.WriteRune(letter)
	}

	return strings.ToUpper(letters.String())
}

// Respond redirects a browser, and answers a client that wants JSON with an empty response, as
// Laravel Fortify does.
func Respond(r *web.Request, status int, redirect *web.Response) *web.Response {
	if !r.WantsJSON() {
		return redirect
	}
	if status == http.StatusNoContent {
		return web.NoContent()
	}

	return web.JSON("").WithStatus(status)
}

// Message redirects a browser with a flashed status, and gives a client that wants JSON the message.
func Message(r *web.Request, message string, redirect *web.Response) *web.Response {
	if r.WantsJSON() {
		return web.JSON(map[string]string{"message": message})
	}

	return redirect.With("status", message)
}
