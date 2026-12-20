<?php

declare(strict_types=1);

namespace App\Http\Controller;

use App\Application\Service\DiagnosticsService;
use App\Application\Service\NoteService;
use App\Http\Request;
use App\Http\Response;
use App\View\ViewRendererInterface;

final readonly class HomeController
{
    public function __construct(
        private NoteService $noteService,
        private DiagnosticsService $diagnosticsService,
        private ViewRendererInterface $view,
    ) {}

    public function index(Request $request): Response
    {
        $html = $this->view->render('home', [
            'diagnostics' => $this->diagnosticsService->snapshot(),
            'notes' => $this->noteService->listAll(),
            'error' => $request->queryString('error'),
            'status' => $request->queryString('status'),
        ]);

        return Response::html($html);
    }

    public function health(Request $request): Response
    {
        $snapshot = $this->diagnosticsService->snapshot();

        return Response::json([
            'ok' => $snapshot['dbHealthy'],
            'locale' => $snapshot['locale'],
            'database' => [
                'driver' => $snapshot['dbDriver'],
                'sqlite_version' => $snapshot['sqliteVersion'],
                'path' => $snapshot['dbPath'],
            ],
            'notes_count' => count($this->noteService->listAll()),
        ]);
    }
}
