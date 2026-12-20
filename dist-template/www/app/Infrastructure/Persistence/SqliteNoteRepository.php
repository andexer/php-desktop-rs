<?php

declare(strict_types=1);

namespace App\Infrastructure\Persistence;

use App\Database\ConnectionInterface;
use App\Domain\DTO\CreateNoteDTO;
use App\Domain\Entity\Note;
use App\Domain\Repository\NoteRepositoryInterface;
use RuntimeException;

final readonly class SqliteNoteRepository implements NoteRepositoryInterface
{
    public function __construct(
        private ConnectionInterface $connection,
    ) {}

    /**
     * @return list<Note>
     */
    public function findAll(): array
    {
        $stmt = $this->connection->pdo()->query(
            'SELECT id, title, content, completed, created_at FROM notes ORDER BY id DESC'
        );

        if ($stmt === false) {
            return [];
        }

        $notes = [];
        /** @var array<string, mixed> $row */
        foreach ($stmt->fetchAll() as $row) {
            $notes[] = Note::fromRow($row);
        }

        return $notes;
    }

    public function findById(int $id): ?Note
    {
        $stmt = $this->connection->pdo()->prepare(
            'SELECT id, title, content, completed, created_at FROM notes WHERE id = :id LIMIT 1'
        );
        $stmt->execute([':id' => $id]);
        $row = $stmt->fetch();

        if (!is_array($row)) {
            return null;
        }

        return Note::fromRow($row);
    }

    public function create(CreateNoteDTO $dto): Note
    {
        $createdAt = gmdate('Y-m-d H:i:s');
        $pdo = $this->connection->pdo();
        $stmt = $pdo->prepare(
            'INSERT INTO notes (title, content, completed, created_at) VALUES (:title, :content, 0, :created_at)'
        );
        $stmt->execute([
            ':title' => $dto->title,
            ':content' => $dto->content,
            ':created_at' => $createdAt,
        ]);

        $id = (int) $pdo->lastInsertId();
        $note = $this->findById($id);
        if (!$note instanceof Note) {
            throw new RuntimeException('No se pudo recuperar la nota recién creada.');
        }

        return $note;
    }

    public function toggleCompleted(int $id): bool
    {
        $stmt = $this->connection->pdo()->prepare(
            'UPDATE notes SET completed = CASE WHEN completed = 1 THEN 0 ELSE 1 END WHERE id = :id'
        );
        $stmt->execute([':id' => $id]);

        return $stmt->rowCount() > 0;
    }

    public function delete(int $id): bool
    {
        $stmt = $this->connection->pdo()->prepare(
            'DELETE FROM notes WHERE id = :id'
        );
        $stmt->execute([':id' => $id]);

        return $stmt->rowCount() > 0;
    }
}
