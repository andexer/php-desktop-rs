<?php

declare(strict_types=1);

namespace App\Domain\DTO;

use InvalidArgumentException;

final readonly class CreateNoteDTO
{
    public function __construct(
        public string $title,
        public string $content,
    ) {}

    /**
     * @param array<string, mixed> $input
     */
    public static function fromArray(array $input): self
    {
        $title = trim((string) ($input['title'] ?? ''));
        $content = trim((string) ($input['content'] ?? ''));

        if ($title === '') {
            throw new InvalidArgumentException('El título de la nota es obligatorio.');
        }

        if (mb_strlen($title) > 120) {
            throw new InvalidArgumentException('El título no puede superar los 120 caracteres.');
        }

        if (mb_strlen($content) > 1000) {
            throw new InvalidArgumentException('El contenido no puede superar los 1000 caracteres.');
        }

        return new self(
            title: $title,
            content: $content,
        );
    }
}
