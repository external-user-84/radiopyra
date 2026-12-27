<?php

declare(strict_types=1);

// PHP's built-in server (preview): let it send existing files itself
if (PHP_SAPI === 'cli-server' && is_file(__DIR__ . parse_url($_SERVER['REQUEST_URI'], PHP_URL_PATH))) {
    return false;
}

// Whatever breaks further on, the visitor gets a proper page and the details
// go to the server's log. 500.html is a plain file (made by build.mjs from
// src/500.html), so it does not need anything that may just have broken.
function broken(): void
{
    if (headers_sent()) {
        return;
    }
    while (ob_get_level() > 0) {
        ob_end_clean();
    }
    header_remove();
    http_response_code(500);
    header('Content-Type: text/html; charset=utf-8');
    header('Cache-Control: no-store');
    readfile(__DIR__ . '/500.html');
}
set_exception_handler(static function (Throwable $e): void {
    error_log((string) $e);
    broken();
});
register_shutdown_function(static function (): void {
    if ((error_get_last()['type'] ?? 0) & (E_ERROR | E_PARSE | E_CORE_ERROR | E_COMPILE_ERROR)) {
        broken();
    }
});

require dirname(__DIR__) . '/site/app.php';
