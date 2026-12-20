<?php

declare(strict_types=1);

namespace App\Http;

final readonly class Request
{
    /**
     * @param array<string, mixed> $query
     * @param array<string, mixed> $body
     */
    public function __construct(
        public string $method,
        public string $path,
        public array $query,
        public array $body,
    ) {}

    public static function fromGlobals(): self
    {
        $method = strtoupper((string) ($_SERVER['REQUEST_METHOD'] ?? 'GET'));
        $rawUri = (string) ($_SERVER['REQUEST_URI'] ?? '/');
        $parsedPath = (string) (parse_url($rawUri, PHP_URL_PATH) ?: '/');
        $normalizedPath = '/' . ltrim($parsedPath, '/');
        if ($normalizedPath !== '/') {
            $normalizedPath = rtrim($normalizedPath, '/');
        }

        return new self(
            method: $method,
            path: $normalizedPath,
            query: $_GET,
            body: $_POST,
        );
    }

    public function queryString(string $key, string $default = ''): string
    {
        $val = $this->query[$key] ?? null;
        return is_scalar($val) ? (string) $val : $default;
    }

    public function postInt(string $key, int $default = 0): int
    {
        $val = $this->body[$key] ?? null;
        return is_numeric($val) ? (int) $val : $default;
    }
}
