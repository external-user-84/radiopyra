<?php

declare(strict_types=1);

// PHP's built-in server (preview): let it send existing files itself
if (PHP_SAPI === 'cli-server' && is_file(__DIR__ . parse_url($_SERVER['REQUEST_URI'], PHP_URL_PATH))) {
    return false;
}

require dirname(__DIR__) . '/site/app.php';
