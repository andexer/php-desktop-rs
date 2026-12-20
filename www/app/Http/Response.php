<?php

declare(strict_types=1);

namespace App\Http;

final readonly class Response
{
    /**
     * @param array<string, string> $headers
     */
    public function __construct(
        public int $statusCode,
        public string $body,
        public array $headers = ['Content-Type' => 'text/html; charset=UTF-8'],
    ) {}

    public static function html(string $content, int $statusCode = 200): self
    {
        return new self(
            statusCode: $statusCode,
            body: $content,
            headers: ['Content-Type' => 'text/html; charset=UTF-8'],
        );
    }

    public static function redirect(string $location, int $statusCode = 303): self
    {
        return new self(
            statusCode: $statusCode,
            body: '',
            headers: ['Location' => $location],
        );
    }

    /**
     * @param array<string, mixed> $payload
     */
    public static function json(array $payload, int $statusCode = 200): self
    {
        return new self(
            statusCode: $statusCode,
            body: (string) json_encode($payload, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES),
            headers: ['Content-Type' => 'application/json; charset=UTF-8'],
        );
    }

    public function send(): void
    {
        http_response_code($this->statusCode);
        foreach ($this->headers as $name => $value) {
            header($name . ': ' . $value);
        }
        echo $this->body;
    }
}
