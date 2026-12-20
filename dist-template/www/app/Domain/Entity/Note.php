<?php

declare(strict_types=1);

namespace App\Domain\Entity;

final readonly class Note
{
    public function __construct(
        public int $id,
        public string $title,
        public string $content,
        public bool $completed,
        public string $createdAt,
    ) {}

    /**
     * @param array<string, mixed> $row
     */
    public static function fromRow(array $row): self
    {
        return new self(
            id: (int) ($row['id'] ?? 0),
            title: (string) ($row['title'] ?? ''),
            content: (string) ($row['content'] ?? ''),
            completed: ((int) ($row['completed'] ?? 0)) === 1,
            createdAt: (string) ($row['created_at'] ?? ''),
        );
    }
}
