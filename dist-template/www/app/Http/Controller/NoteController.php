<?php

declare(strict_types=1);

namespace App\Http\Controller;

use App\Application\Service\NoteService;
use App\Domain\DTO\CreateNoteDTO;
use App\Http\Request;
use App\Http\Response;
use InvalidArgumentException;

final readonly class NoteController
{
    public function __construct(
        private NoteService $noteService,
    ) {}

    public function store(Request $request): Response
    {
        try {
            $dto = CreateNoteDTO::fromArray($request->body);
            $this->noteService->create($dto);

            return Response::redirect('/?status=created');
        } catch (InvalidArgumentException $e) {
            return Response::redirect('/?error=' . rawurlencode($e->getMessage()));
        }
    }

    public function toggle(Request $request): Response
    {
        $id = $request->postInt('id');
        $this->noteService->toggle($id);

        return Response::redirect('/?status=updated');
    }

    public function delete(Request $request): Response
    {
        $id = $request->postInt('id');
        $this->noteService->delete($id);

        return Response::redirect('/?status=deleted');
    }
}
