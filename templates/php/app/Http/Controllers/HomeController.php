<?php

namespace App\Http\Controllers;

use App\View\Page;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

class HomeController extends Controller
{
    /**
     * Display the welcome page.
     */
    public function __invoke(Request $request): Response
    {
        return Page::render('Welcome', [
            'authenticated' => $request->user() !== null,
            'docs' => 'https://laravel.com/docs',
        ]);
    }
}
