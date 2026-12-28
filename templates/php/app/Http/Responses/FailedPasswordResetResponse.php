<?php

namespace App\Http\Responses;

use Illuminate\Support\Facades\Password;
use Illuminate\Validation\ValidationException;
use Laravel\Fortify\Contracts\FailedPasswordResetResponse as FailedPasswordResetResponseContract;
use Symfony\Component\HttpFoundation\Response;

/**
 * The same for an unknown address as for an invalid token, so that it doesn't tell who has an account.
 */
class FailedPasswordResetResponse implements FailedPasswordResetResponseContract
{
    /**
     * Create an HTTP response that represents the object.
     */
    public function toResponse($request): Response
    {
        $errors = ['email' => __(Password::INVALID_TOKEN)];

        if ($request->wantsJson()) {
            throw ValidationException::withMessages($errors);
        }

        return back()->withInput($request->only('email'))->withErrors($errors);
    }
}
