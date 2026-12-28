<?php

namespace Tests\Feature\Settings;

use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Hash;
use PHPUnit\Framework\Attributes\TestWith;
use Tests\CreatesTwoFactorUsers;
use Tests\TestCase;

class SecurityTest extends TestCase
{
    use CreatesTwoFactorUsers, RefreshDatabase;

    public function test_security_page_is_displayed()
    {
        $user = User::factory()->create();

        $this->actingAs($user)
            ->withSession(['auth.password_confirmed_at' => time()])
            ->get(route('security.edit'))
            ->assertOk()
            ->assertSee('Enable 2FA')
            ->assertHeader('Cache-Control', 'no-store, private');
    }

    public function test_security_page_requires_password_confirmation_when_enabled()
    {
        $user = User::factory()->create();

        $response = $this->actingAs($user)
            ->get(route('security.edit'));

        $response->assertRedirect(route('password.confirm'));
    }

    public function test_password_can_be_updated()
    {
        $user = User::factory()->create();

        $response = $this
            ->actingAs($user)
            ->from(route('security.edit'))
            ->put(route('user-password.update'), [
                'current_password' => 'password',
                'password' => 'new-password',
                'password_confirmation' => 'new-password',
            ]);

        $response
            ->assertSessionHasNoErrors()
            ->assertRedirect(route('security.edit'));

        $this->assertTrue(Hash::check('new-password', $user->refresh()->password));
    }

    public function test_correct_password_must_be_provided_to_update_password()
    {
        $user = User::factory()->create();

        $response = $this
            ->actingAs($user)
            ->from(route('security.edit'))
            ->put(route('user-password.update'), [
                'current_password' => 'wrong-password',
                'password' => 'new-password',
                'password_confirmation' => 'new-password',
            ]);

        $response
            ->assertSessionHasErrors('current_password')
            ->assertRedirect(route('security.edit'));
    }

    public function test_two_factor_authentication_can_be_enabled_and_disabled(): void
    {
        $user = User::factory()->create();
        $this->actingAs($user)->withSession(['auth.password_confirmed_at' => time()]);

        $this->get('/settings/security');
        $this->from('/settings/security')->post('/user/two-factor-authentication')
            ->assertRedirect('/settings/security')
            ->assertSessionHas('status', 'two-factor-authentication-enabled');
        $this->get('/settings/security')->assertSee('<svg', false)->assertSee('Continue setup');

        $this->from('/settings/security')->post('/user/confirmed-two-factor-authentication', ['code' => '000000'])
            ->assertSessionHasErrors('code', null, 'confirmTwoFactorAuthentication');
        $this->assertFalse($user->refresh()->hasEnabledTwoFactorAuthentication());

        $this->from('/settings/security')->post('/user/confirmed-two-factor-authentication', ['code' => $this->currentCode($user)])
            ->assertSessionHas('status', 'two-factor-authentication-confirmed');
        $this->assertTrue($user->refresh()->hasEnabledTwoFactorAuthentication());
        $codes = $user->recoveryCodes();
        $this->get('/settings/security')->assertSee($codes[0])->assertSee('Disable 2FA');

        $this->from('/settings/security')->post('/user/two-factor-recovery-codes')
            ->assertSessionHas('status', 'recovery-codes-generated');
        $this->assertNotContains($codes[0], $user->refresh()->recoveryCodes());

        $this->from('/settings/security')->delete('/user/two-factor-authentication')
            ->assertSessionHas('status', 'two-factor-authentication-disabled');
        $this->assertFalse($user->refresh()->hasEnabledTwoFactorAuthentication());
    }

    public function test_two_factor_settings_require_password_confirmation(): void
    {
        $this->actingAs($this->userWithTwoFactor());

        $this->delete('/user/two-factor-authentication')->assertRedirect('/user/confirm-password');
        $this->getJson('/user/two-factor-recovery-codes')->assertStatus(423);
    }

    public function test_setup_and_recovery_codes_are_only_available_when_needed(): void
    {
        $user = User::factory()->create();
        $this->actingAs($user)->withSession(['auth.password_confirmed_at' => time()]);

        $this->postJson('/user/two-factor-authentication')->assertOk();
        $this->getJson('/user/two-factor-qr-code')->assertJsonStructure(['svg', 'url']);
        $this->getJson('/user/two-factor-secret-key')->assertJsonStructure(['secretKey']);
        $this->getJson('/user/two-factor-recovery-codes')->assertExactJson([]);

        $user->refresh()->forceFill(['two_factor_confirmed_at' => now()])->save();

        $this->getJson('/user/two-factor-qr-code')->assertExactJson([]);
        $this->getJson('/user/two-factor-secret-key')->assertNotFound();
        $this->getJson('/user/two-factor-recovery-codes')->assertJsonCount(8)
            ->assertHeader('Cache-Control', 'no-store, private');
    }

    #[TestWith(['post', '/user/confirm-password'])]
    #[TestWith(['put', '/settings/password'])]
    #[TestWith(['delete', '/settings/profile'])]
    public function test_password_guesses_are_limited(string $method, string $uri): void
    {
        $this->actingAs(User::factory()->create());

        for ($i = 0; $i < 6; $i++) {
            $this->{$method}($uri, ['password' => 'wrong-password'])->assertRedirect();
        }

        $this->{$method}($uri, ['password' => 'wrong-password'])->assertTooManyRequests();
    }

    public function test_a_new_password_ends_other_sessions(): void
    {
        $user = User::factory()->create();

        $this->post('/login', ['email' => $user->email, 'password' => 'password']);
        $this->get('/dashboard')->assertOk();

        // As if it was changed on another device.
        $user->forceFill(['password' => 'new-password'])->save();
        $this->app['auth']->forgetGuards();

        $this->get('/dashboard')->assertRedirect('/login');
    }

    public function test_pages_are_not_kept_by_shared_caches(): void
    {
        $this->get('/login')->assertHeader('Cache-Control', 'no-cache, private');
    }

    public function test_pages_can_not_be_framed_by_other_sites(): void
    {
        $this->get('/login')->assertHeader('X-Frame-Options', 'SAMEORIGIN');
    }
}
