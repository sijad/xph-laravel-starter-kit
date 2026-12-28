<?php

namespace App\Providers;

use App\Actions\Fortify\CreateNewUser;
use App\Actions\Fortify\ResetUserPassword;
use App\Http\Controllers\Settings;
use App\Http\Responses\FailedPasswordResetResponse;
use App\Http\Responses\PasswordResetLinkResponse;
use App\View\Page;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\RateLimiter;
use Illuminate\Support\ServiceProvider;
use Laravel\Fortify\Contracts\FailedPasswordResetLinkRequestResponse;
use Laravel\Fortify\Contracts\FailedPasswordResetResponse as FailedPasswordResetResponseContract;
use Laravel\Fortify\Contracts\SuccessfulPasswordResetLinkRequestResponse;
use Laravel\Fortify\Fortify;
use Laravel\Fortify\Http\Controllers\RecoveryCodeController;
use Laravel\Fortify\Http\Controllers\TwoFactorQrCodeController;
use Laravel\Fortify\Http\Controllers\TwoFactorSecretKeyController;

class FortifyServiceProvider extends ServiceProvider
{
    /**
     * Register any application services.
     */
    public function register(): void
    {
        $this->app->bind(SuccessfulPasswordResetLinkRequestResponse::class, PasswordResetLinkResponse::class);
        $this->app->bind(FailedPasswordResetLinkRequestResponse::class, PasswordResetLinkResponse::class);
        $this->app->bind(FailedPasswordResetResponseContract::class, FailedPasswordResetResponse::class);
        $this->app->bind(TwoFactorQrCodeController::class, Settings\TwoFactorQrCodeController::class);
        $this->app->bind(TwoFactorSecretKeyController::class, Settings\TwoFactorSecretKeyController::class);
        $this->app->bind(RecoveryCodeController::class, Settings\RecoveryCodeController::class);
    }

    /**
     * Bootstrap any application services.
     */
    public function boot(): void
    {
        $this->configureActions();
        $this->configureViews();
        $this->configureRateLimiting();
    }

    /**
     * Configure Fortify actions.
     */
    private function configureActions(): void
    {
        Fortify::resetUserPasswordsUsing(ResetUserPassword::class);
        Fortify::createUsersUsing(CreateNewUser::class);
    }

    /**
     * Configure Fortify views.
     */
    private function configureViews(): void
    {
        Fortify::loginView(fn () => Page::render('auth/Login', Page::form('email')));

        Fortify::registerView(fn () => Page::render('auth/Register', Page::form('name', 'email')));

        Fortify::requestPasswordResetLinkView(fn () => Page::render('auth/ForgotPassword', Page::form('email')));

        Fortify::resetPasswordView(fn (Request $request) => Page::render('auth/ResetPassword', [
            'token' => $request->route('token'),
            'email' => is_string($email = $request->query('email')) ? $email : '',
            ...Page::form('email'),
        ]));

        Fortify::verifyEmailView(fn () => Page::render('auth/VerifyEmail', ['status' => session('status')]));

        Fortify::confirmPasswordView(fn () => Page::render('auth/ConfirmPassword', Page::form()));

        Fortify::twoFactorChallengeView(fn () => Page::render('auth/TwoFactorChallenge', Page::form()));
    }

    /**
     * Configure rate limiting.
     */
    private function configureRateLimiting(): void
    {
        RateLimiter::for('two-factor', function (Request $request) {
            return Limit::perMinute(5)->by($request->session()->get('login.id'));
        });

        // Every form that checks the password shares this, so that a stolen session can't guess it.
        RateLimiter::for('password-check', function (Request $request) {
            return Limit::perMinute(6)->by($request->user()?->getAuthIdentifier() ?: $request->ip());
        });
    }
}
