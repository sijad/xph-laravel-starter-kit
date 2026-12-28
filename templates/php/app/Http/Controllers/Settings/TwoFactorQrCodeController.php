<?php

namespace App\Http\Controllers\Settings;

use Illuminate\Http\Request;
use Laravel\Fortify\Http\Controllers\TwoFactorQrCodeController as Controller;

class TwoFactorQrCodeController extends Controller
{
    /**
     * Get the QR code, which is only available during setup.
     */
    public function show(Request $request)
    {
        if (! $request->user()->two_factor_secret || $request->user()->hasEnabledTwoFactorAuthentication()) {
            return [];
        }

        return parent::show($request)->header('Cache-Control', 'no-store, private');
    }
}
