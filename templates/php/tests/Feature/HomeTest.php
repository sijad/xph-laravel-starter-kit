<?php

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

class HomeTest extends TestCase
{
    use RefreshDatabase;

    public function test_guests_see_links_to_log_in_and_register(): void
    {
        $this->get('/')->assertOk()->assertSee('Log in')->assertSee('Register')->assertDontSee('Dashboard');
    }

    public function test_users_see_a_link_to_the_dashboard(): void
    {
        $this->actingAs(User::factory()->create())->get('/')
            ->assertOk()->assertSee('Dashboard')->assertDontSee('Log in')->assertDontSee('Register');
    }
}
