<?php

declare(strict_types=1);

namespace App\Http;

use Closure;

final class Router
{
    /**
     * @var array<string, array<string, Closure(Request): Response>>
     */
    private array $routes = [];

    /**
     * @var ?Closure(Request): Response
     */
    private ?Closure $notFoundHandler = null;

    /**
     * @param Closure(Request): Response $handler
     */
    public function setNotFoundHandler(Closure $handler): self
    {
        $this->notFoundHandler = $handler;
        return $this;
    }

    /**
     * @param Closure(Request): Response $handler
     */
    public function get(string $path, Closure $handler): self
    {
        $this->routes['GET'][$this->normalizePath($path)] = $handler;
        return $this;
    }

    /**
     * @param Closure(Request): Response $handler
     */
    public function post(string $path, Closure $handler): self
    {
        $this->routes['POST'][$this->normalizePath($path)] = $handler;
        return $this;
    }

    public function dispatch(Request $request): Response
    {
        $path = $this->normalizePath($request->path);
        $handler = $this->routes[$request->method][$path] ?? null;

        if ($handler === null) {
            if ($this->notFoundHandler !== null) {
                return ($this->notFoundHandler)($request);
            }
            return Response::html('<h1>404 - Ruta no encontrada</h1>', 404);
        }

        return $handler($request);
    }

    private function normalizePath(string $path): string
    {
        $normalized = '/' . ltrim($path, '/');
        return $normalized === '/' ? '/' : rtrim($normalized, '/');
    }
}
