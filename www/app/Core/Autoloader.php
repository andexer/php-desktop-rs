<?php

declare(strict_types=1);

namespace App\Core;

final class Autoloader
{
    public function __construct(
        private readonly string $prefix,
        private readonly string $baseDir,
    ) {}

    public function register(): void
    {
        spl_autoload_register([$this, 'loadClass']);
    }

    public function loadClass(string $class): void
    {
        if (!str_starts_with($class, $this->prefix)) {
            return;
        }

        $relativeClass = substr($class, strlen($this->prefix));
        $file = rtrim($this->baseDir, DIRECTORY_SEPARATOR)
            . DIRECTORY_SEPARATOR
            . str_replace('\\', DIRECTORY_SEPARATOR, $relativeClass)
            . '.php';

        if (is_file($file)) {
            require_once $file;
        }
    }
}
