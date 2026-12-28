<?php

namespace App\View;

use App\Models\User;
use Illuminate\Http\Response;
use Illuminate\Support\Str;
use Illuminate\Support\ViewErrorBag;
use Xph\Laravel\Renderer;

/**
 * Renders the pages in resources/views/xph.
 */
class Page
{
    /**
     * Render a page to a response.
     *
     * @param  array<string, mixed>  $props
     */
    public static function render(string $component, array $props = []): Response
    {
        return response(app(Renderer::class)->render($component, $props))->withHeaders([
            // Other sites may not show the pages in a frame, to trick users into clicking.
            'X-Frame-Options' => 'SAMEORIGIN',
            'X-Content-Type-Options' => 'nosniff',
        ]);
    }

    /**
     * The props of a page with a form: its errors, old input and status.
     *
     * @return array{errors: array<string, list<string>>, old: array<string, string>, status: ?string}
     */
    public static function form(string ...$fields): array
    {
        $old = [];

        foreach ($fields as $field) {
            // An empty field is flashed as null.
            if (session()->hasOldInput() && is_string($value = old($field) ?? '')) {
                $old[$field] = $value;
            }
        }

        return ['errors' => self::errors(), 'old' => $old, 'status' => session('status')];
    }

    /**
     * The errors of a form.
     *
     * @return array<string, list<string>>
     */
    public static function errors(string $bag = 'default'): array
    {
        $errors = session('errors');

        return $errors instanceof ViewErrorBag ? $errors->getBag($bag)->messages() : [];
    }

    /**
     * What pages show of a user.
     *
     * @return array{name: string, email: string, initials: string, verified: bool}
     */
    public static function user(User $user): array
    {
        $names = Str::of($user->name)->squish()->explode(' ');
        $initials = $names->count() > 1 ? [$names->first(), $names->last()] : [$names->first()];

        return [
            'name' => $user->name,
            'email' => $user->email,
            'initials' => implode('', array_map(fn (string $name) => Str::upper(Str::substr($name, 0, 1)), $initials)),
            'verified' => $user->hasVerifiedEmail(),
        ];
    }
}
