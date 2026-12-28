<?php

namespace App\Http\Controllers\Settings;

use App\Http\Controllers\Controller;
use App\Http\Requests\Settings\PasswordUpdateRequest;
use App\Http\Requests\Settings\TwoFactorAuthenticationRequest;
use App\View\Page;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Response;
use Laravel\Fortify\Fortify;

class SecurityController extends Controller
{
    /**
     * Show the user's security settings page.
     */
    public function edit(TwoFactorAuthenticationRequest $request): Response
    {
        // Cancels a setup that was left unfinished.
        $request->ensureStateIsValid();

        $user = $request->user();
        $enabled = $user->hasEnabledTwoFactorAuthentication();

        return Page::render('settings/Security', [
            'user' => Page::user($user),
            'errors' => Page::errors(),
            'status' => session('status'),
            'setup' => $user->two_factor_secret && ! $enabled ? [
                'qrCode' => $user->twoFactorQrCodeSvg(),
                'key' => Fortify::currentEncrypter()->decrypt($user->two_factor_secret),
            ] : null,
            'setupErrors' => Page::errors('confirmTwoFactorAuthentication'),
            'recoveryCodes' => $enabled ? $user->recoveryCodes() : null,
        ])->header('Cache-Control', 'no-store, private');
    }

    /**
     * Update the user's password.
     */
    public function update(PasswordUpdateRequest $request): RedirectResponse
    {
        $request->user()->update(['password' => $request->password]);

        return back()->with('status', 'password-updated');
    }
}
