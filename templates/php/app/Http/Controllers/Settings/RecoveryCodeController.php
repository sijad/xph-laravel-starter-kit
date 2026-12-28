<?php

namespace App\Http\Controllers\Settings;

use Illuminate\Http\Request;
use Laravel\Fortify\Http\Controllers\RecoveryCodeController as Controller;

class RecoveryCodeController extends Controller
{
    /**
     * Get the recovery codes, which are only available after setup.
     */
    public function index(Request $request)
    {
        if (! $request->user()->hasEnabledTwoFactorAuthentication()) {
            return [];
        }

        return parent::index($request)->header('Cache-Control', 'no-store, private');
    }
}
