<?php

use App\Http\Controllers\Settings\ProfileController;
use App\Http\Controllers\Settings\SecurityController;
use App\View\Page;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Route;

Route::middleware(['auth'])->group(function () {
    Route::redirect('settings', '/settings/profile');

    Route::get('settings/profile', [ProfileController::class, 'edit'])->name('profile.edit');
    Route::patch('settings/profile', [ProfileController::class, 'update'])->name('profile.update');
});

Route::middleware(['auth', 'verified'])->group(function () {
    Route::get('dashboard', fn (Request $request) => Page::render('Dashboard', ['user' => Page::user($request->user())]))
        ->name('dashboard');

    Route::delete('settings/profile', [ProfileController::class, 'destroy'])
        ->middleware('throttle:password-check')
        ->name('profile.destroy');

    Route::get('settings/security', [SecurityController::class, 'edit'])
        ->middleware('password.confirm')
        ->name('security.edit');

    Route::put('settings/password', [SecurityController::class, 'update'])
        ->middleware('throttle:password-check')
        ->name('user-password.update');

    Route::get('settings/appearance', fn (Request $request) => Page::render('settings/Appearance', ['user' => Page::user($request->user())]))
        ->name('appearance.edit');
});
