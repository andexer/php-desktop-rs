<?php

declare(strict_types=1);

namespace App\Domain\Repository;

use App\Domain\DTO\CreateNoteDTO;
use App\Domain\Entity\Note;

interface NoteRepositoryInterface
{
    /**
     * @return list<Note>
     */
    public function findAll(): array;

    public function findById(int $id): ?Note;

    public function create(CreateNoteDTO $dto): Note;

    public function toggleCompleted(int $id): bool;

    public function delete(int $id): bool;
}
