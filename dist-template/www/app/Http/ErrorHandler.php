<?php

declare(strict_types=1);

namespace App\Http;

use App\View\ViewRendererInterface;
use Throwable;

final readonly class ErrorHandler
{
    public function __construct(
        private ViewRendererInterface $view,
        private bool $debug,
        private string $locale,
    ) {}

    public static function isDebugEnabled(): bool
    {
        $raw = strtolower(trim((string) (getenv('APP_DEBUG') ?: 'false')));
        return in_array($raw, ['1', 'true', 'yes', 'on'], true);
    }

    public function notFound(Request $request): Response
    {
        if (str_starts_with($request->path, '/api/')) {
            return Response::json([
                'error' => 'Not Found',
                'path' => $request->path,
            ], 404);
        }

        $html = $this->view->render('errors/404', [
            'locale' => $this->locale,
            'path' => $request->path,
            'method' => $request->method,
            'debug' => $this->debug,
        ]);

        return Response::html($html, 404);
    }

    public function serverError(Request $request, Throwable $exception): Response
    {
        if (str_starts_with($request->path, '/api/')) {
            $payload = ['error' => 'Internal Server Error'];
            if ($this->debug) {
                $payload['exception'] = $exception::class;
                $payload['message'] = $exception->getMessage();
                $payload['file'] = $exception->getFile() . ':' . $exception->getLine();
            }
            return Response::json($payload, 500);
        }

        $html = $this->view->render('errors/500', [
            'locale' => $this->locale,
            'path' => $request->path,
            'debug' => $this->debug,
            'exceptionClass' => $exception::class,
            'message' => $exception->getMessage(),
            'location' => $exception->getFile() . ':' . $exception->getLine(),
            'trace' => $exception->getTraceAsString(),
        ]);

        return Response::html($html, 500);
    }
}
