<?php

declare(strict_types=1);

namespace App\Application\Service;

use App\Domain\DTO\CreateNoteDTO;
use App\Domain\Entity\Note;
use App\Domain\Repository\NoteRepositoryInterface;

final readonly class NoteService
{
    public function __construct(
        private NoteRepositoryInterface $repository,
    ) {}

    /**
     * @return list<Note>
     */
    public function listAll(): array
    {
        return $this->repository->findAll();
    }

    public function create(CreateNoteDTO $dto): Note
    {
        return $this->repository->create($dto);
    }

    public function toggle(int $id): bool
    {
        if ($id <= 0) {
            return false;
        }

        return $this->repository->toggleCompleted($id);
    }

    public function delete(int $id): bool
    {
        if ($id <= 0) {
            return false;
        }

        return $this->repository->delete($id);
    }
}
