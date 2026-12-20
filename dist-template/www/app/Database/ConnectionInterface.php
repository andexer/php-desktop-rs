<?php

declare(strict_types=1);

namespace App\Database;

use PDO;

interface ConnectionInterface
{
    public function pdo(): PDO;

    public function driver(): string;

    public function databasePath(): string;

    public function isHealthy(): bool;
}
