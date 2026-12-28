<?php

namespace Tests\Feature\Auth;

use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\CreatesTwoFactorUsers;
use Tests\TestCase;

class TwoFactorChallengeTest extends TestCase
{
    use CreatesTwoFactorUsers, RefreshDatabase;

    public function test_two_factor_challenge_redirects_to_login_when_not_authenticated(): void
    {
        $response = $this->get(route('two-factor.login'));

        $response->assertRedirect(route('login'));
    }

    public function test_two_factor_challenge_can_be_rendered(): void
    {
        $user = $this->userWithTwoFactor();

        $this->post(route('login'), [
            'email' => $user->email,
            'password' => 'password',
        ]);

        $this->get(route('two-factor.login'))
            ->assertOk()
            ->assertSee('authentication code');
    }

    public function test_users_can_log_in_with_a_code_only_once(): void
    {
        $user = $this->userWithTwoFactor();
        $code = $this->currentCode($user);

        $this->challenge($user);
        $this->post('/two-factor-challenge', ['code' => '000000'])
            ->assertRedirect('/two-factor-challenge')
            ->assertSessionHasErrors('code');
        $this->assertGuest();

        $this->post('/two-factor-challenge', ['code' => $code])->assertRedirect('/dashboard');
        $this->assertAuthenticatedAs($user);

        $this->post('/logout');
        $this->challenge($user);
        $this->post('/two-factor-challenge', ['code' => $code])->assertSessionHasErrors('code');
        $this->assertGuest();
    }

    public function test_users_can_log_in_with_a_recovery_code_only_once(): void
    {
        $user = $this->userWithTwoFactor();
        $code = $user->recoveryCodes()[0];

        $this->challenge($user);
        $this->post('/two-factor-challenge', ['recovery_code' => 'wrong-code'])->assertSessionHasErrors('recovery_code');
        $this->post('/two-factor-challenge', ['recovery_code' => $code])->assertRedirect('/dashboard');
        $this->assertAuthenticatedAs($user);

        $this->post('/logout');
        $this->challenge($user);
        $this->post('/two-factor-challenge', ['recovery_code' => $code])->assertSessionHasErrors('recovery_code');
        $this->assertGuest();
    }

    public function test_the_password_alone_does_not_log_in(): void
    {
        $this->challenge($this->userWithTwoFactor());

        $this->assertGuest();
        $this->get('/dashboard')->assertRedirect('/login');
    }

    public function test_code_guesses_are_limited(): void
    {
        $this->challenge($this->userWithTwoFactor());

        for ($i = 0; $i < 5; $i++) {
            $this->post('/two-factor-challenge', ['code' => '000000']);
        }

        $this->post('/two-factor-challenge', ['code' => '000000'])->assertTooManyRequests();
    }

    private function challenge(User $user): void
    {
        $this->post('/login', ['email' => $user->email, 'password' => 'password'])
            ->assertRedirect('/two-factor-challenge');
    }
}
