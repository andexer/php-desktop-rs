<?php

declare(strict_types=1);

namespace App\View;

use RuntimeException;

final readonly class PhpViewRenderer implements ViewRendererInterface
{
    public function __construct(
        private string $viewsDir,
    ) {}

    /**
     * @param array<string, mixed> $data
     */
    public function render(string $template, array $data = []): string
    {
        $safeTemplate = ltrim(str_replace(['..', '\\'], ['', '/'], $template), '/');
        $file = rtrim($this->viewsDir, DIRECTORY_SEPARATOR) . DIRECTORY_SEPARATOR . $safeTemplate . '.php';

        if (!is_file($file)) {
            throw new RuntimeException(sprintf('Vista no encontrada: %s', $template));
        }

        $e = static fn (string $value): string => htmlspecialchars($value, ENT_QUOTES | ENT_SUBSTITUTE, 'UTF-8');

        extract($data, EXTR_SKIP);

        ob_start();
        require $file;
        $output = ob_get_clean();

        return $output === false ? '' : $output;
    }
}
