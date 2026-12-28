<?php

namespace Tests;

use App\Models\User;
use Laravel\Fortify\Actions\EnableTwoFactorAuthentication;
use Laravel\Fortify\Fortify;
use PragmaRX\Google2FA\Google2FA;

trait CreatesTwoFactorUsers
{
    protected function userWithTwoFactor(): User
    {
        $user = User::factory()->create();

        app(EnableTwoFactorAuthentication::class)($user);
        $user->forceFill(['two_factor_confirmed_at' => now()])->save();

        return $user;
    }

    /**
     * The code that the user's authenticator app shows.
     */
    protected function currentCode(User $user): string
    {
        return app(Google2FA::class)->getCurrentOtp(Fortify::currentEncrypter()->decrypt($user->two_factor_secret));
    }
}
