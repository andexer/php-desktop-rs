<?php

declare(strict_types=1);

namespace App\Core;

use App\Application\Service\DiagnosticsService;
use App\Application\Service\NoteService;
use App\Config\DatabaseConfig;
use App\Database\SchemaMigrator;
use App\Database\SqliteConnection;
use App\Http\Controller\HomeController;
use App\Http\Controller\NoteController;
use App\Http\ErrorHandler;
use App\Http\Request;
use App\Http\Response;
use App\Http\Router;
use App\Infrastructure\Persistence\SqliteNoteRepository;
use App\View\PhpViewRenderer;
use Throwable;

final readonly class Application
{
    public function __construct(
        private Router $router,
        private ErrorHandler $errorHandler,
    ) {}

    public static function boot(string $wwwDir): self
    {
        $dbConfig = DatabaseConfig::fromEnvironment($wwwDir . DIRECTORY_SEPARATOR . 'storage');
        $connection = new SqliteConnection($dbConfig);

        $migrator = new SchemaMigrator($connection);
        $migrator->migrate();

        $noteRepository = new SqliteNoteRepository($connection);
        $noteService = new NoteService($noteRepository);
        $diagnosticsService = new DiagnosticsService($connection);
        $viewRenderer = new PhpViewRenderer($wwwDir . DIRECTORY_SEPARATOR . 'views');

        $locale = trim((string) (getenv('APP_LOCALE') ?: 'es'));
        $errorHandler = new ErrorHandler(
            view: $viewRenderer,
            debug: ErrorHandler::isDebugEnabled(),
            locale: $locale === '' ? 'es' : $locale,
        );

        $homeController = new HomeController($noteService, $diagnosticsService, $viewRenderer);
        $noteController = new NoteController($noteService);

        $router = (new Router())
            ->setNotFoundHandler(fn (Request $request): Response => $errorHandler->notFound($request))
            ->get('/', fn (Request $request): Response => $homeController->index($request))
            ->get('/index.php', fn (Request $request): Response => $homeController->index($request))
            ->get('/api/health', fn (Request $request): Response => $homeController->health($request))
            ->post('/notes', fn (Request $request): Response => $noteController->store($request))
            ->post('/notes/toggle', fn (Request $request): Response => $noteController->toggle($request))
            ->post('/notes/delete', fn (Request $request): Response => $noteController->delete($request));

        return new self($router, $errorHandler);
    }

    public function handle(Request $request): Response
    {
        try {
            return $this->router->dispatch($request);
        } catch (Throwable $e) {
            return $this->errorHandler->serverError($request, $e);
        }
    }
}
