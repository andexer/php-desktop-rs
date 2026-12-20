<?php

declare(strict_types=1);

namespace App\Application\Service;

use App\Database\ConnectionInterface;
use PDO;

final readonly class DiagnosticsService
{
    public function __construct(
        private ConnectionInterface $connection,
    ) {}

    /**
     * @return array{
     *     phpVersion: string,
     *     phpSapi: string,
     *     locale: string,
     *     pdoDrivers: list<string>,
     *     dbDriver: string,
     *     dbPath: string,
     *     dbHealthy: bool,
     *     sqliteVersion: string,
     *     env: array<string, ?string>
     * }
     */
    public function snapshot(): array
    {
        $pdoDrivers = class_exists(PDO::class) ? array_values(PDO::getAvailableDrivers()) : [];
        $envKeys = ['APP_ENV', 'APP_DEBUG', 'APP_LOCALE', 'DB_CONNECTION', 'DB_DATABASE'];
        $env = [];
        foreach ($envKeys as $key) {
            $value = getenv($key);
            $env[$key] = $value !== false ? (string) $value : null;
        }

        $healthy = $this->connection->isHealthy();
        $sqliteVersion = 'N/A';
        if ($healthy) {
            $stmt = $this->connection->pdo()->query('SELECT sqlite_version()');
            if ($stmt !== false) {
                $sqliteVersion = (string) $stmt->fetchColumn();
            }
        }

        $locale = trim((string) (getenv('APP_LOCALE') ?: 'es'));
        if ($locale === '') {
            $locale = 'es';
        }

        return [
            'phpVersion' => PHP_VERSION,
            'phpSapi' => PHP_SAPI,
            'locale' => $locale,
            'pdoDrivers' => $pdoDrivers,
            'dbDriver' => $this->connection->driver(),
            'dbPath' => $this->connection->databasePath(),
            'dbHealthy' => $healthy,
            'sqliteVersion' => $sqliteVersion,
            'env' => $env,
        ];
    }
}
