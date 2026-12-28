<?php

namespace App\Http\Controllers\Settings;

use Illuminate\Http\Request;
use Laravel\Fortify\Http\Controllers\TwoFactorSecretKeyController as Controller;

class TwoFactorSecretKeyController extends Controller
{
    /**
     * Get the setup key, which is only available during setup.
     */
    public function show(Request $request)
    {
        abort_if(
            $request->user()->hasEnabledTwoFactorAuthentication(),
            404,
            'Two factor authentication has not been enabled.',
        );

        return parent::show($request)->header('Cache-Control', 'no-store, private');
    }
}
