<?php

declare(strict_types=1);

namespace App\Config;

final readonly class DatabaseConfig
{
    public function __construct(
        public string $driver,
        public string $databasePath,
    ) {}

    public static function fromEnvironment(string $defaultStorageDir): self
    {
        $driver = strtolower(trim((string) (getenv('DB_CONNECTION') ?: 'sqlite')));
        $envPath = trim((string) (getenv('DB_DATABASE') ?: ''));

        if ($envPath === '') {
            $envPath = rtrim($defaultStorageDir, DIRECTORY_SEPARATOR) . DIRECTORY_SEPARATOR . 'database.sqlite';
        }

        return new self(
            driver: $driver === '' ? 'sqlite' : $driver,
            databasePath: $envPath,
        );
    }
}
