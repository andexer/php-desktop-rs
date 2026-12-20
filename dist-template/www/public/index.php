<?php

declare(strict_types=1);

use App\Core\Application;
use App\Core\Autoloader;
use App\Http\Request;

$wwwDir = dirname(__DIR__);

require_once $wwwDir . '/app/Core/Autoloader.php';

$autoloader = new Autoloader('App\\', $wwwDir . '/app');
$autoloader->register();

$app = Application::boot($wwwDir);
$response = $app->handle(Request::fromGlobals());
$response->send();
