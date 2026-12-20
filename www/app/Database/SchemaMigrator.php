<?php

declare(strict_types=1);

namespace App\Database;

final readonly class SchemaMigrator
{
    public function __construct(
        private ConnectionInterface $connection,
    ) {}

    public function migrate(): void
    {
        $pdo = $this->connection->pdo();

        $pdo->exec(
            'CREATE TABLE IF NOT EXISTS notes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                content TEXT NOT NULL DEFAULT "",
                completed INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            )'
        );

        $count = (int) $pdo->query('SELECT COUNT(*) FROM notes')->fetchColumn();
        if ($count === 0) {
            $stmt = $pdo->prepare(
                'INSERT INTO notes (title, content, completed, created_at) VALUES (:title, :content, :completed, :created_at)'
            );
            $stmt->execute([
                ':title' => 'SQLite activo en PHP Desktop RS',
                ':content' => 'Registro inicial creado automáticamente mediante migración PDO SQLite (Mini-MVC SOLID).',
                ':completed' => 0,
                ':created_at' => gmdate('Y-m-d H:i:s'),
            ]);
        }
    }
}
