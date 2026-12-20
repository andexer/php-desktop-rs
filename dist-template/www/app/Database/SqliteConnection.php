<?php

declare(strict_types=1);

namespace App\Database;

use App\Config\DatabaseConfig;
use PDO;
use RuntimeException;
use Throwable;

final class SqliteConnection implements ConnectionInterface
{
    private ?PDO $pdo = null;

    public function __construct(
        private readonly DatabaseConfig $config,
    ) {}

    public function pdo(): PDO
    {
        if ($this->pdo instanceof PDO) {
            return $this->pdo;
        }

        if (!in_array('sqlite', PDO::getAvailableDrivers(), true)) {
            throw new RuntimeException('El driver PDO sqlite no está disponible en este runtime PHP.');
        }

        $path = $this->config->databasePath;
        if ($path !== ':memory:') {
            $directory = dirname($path);
            if (!is_dir($directory) && !mkdir($directory, 0775, true) && !is_dir($directory)) {
                throw new RuntimeException(sprintf('No se pudo crear el directorio de base de datos: %s', $directory));
            }
        }

        $pdo = new PDO('sqlite:' . $path, null, null, [
            PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
            PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
            PDO::ATTR_EMULATE_PREPARES => false,
        ]);

        $pdo->exec('PRAGMA foreign_keys = ON;');
        if ($path !== ':memory:') {
            $pdo->exec('PRAGMA journal_mode = WAL;');
        }

        $this->pdo = $pdo;

        return $this->pdo;
    }

    public function driver(): string
    {
        return 'sqlite';
    }

    public function databasePath(): string
    {
        return $this->config->databasePath;
    }

    public function isHealthy(): bool
    {
        try {
            $stmt = $this->pdo()->query('SELECT 1');
            return $stmt !== false && (int) $stmt->fetchColumn() === 1;
        } catch (Throwable) {
            return false;
        }
    }
}
