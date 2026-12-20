<?php

declare(strict_types=1);

/**
 * @var string $locale
 * @var string $path
 * @var string $method
 * @var bool $debug
 * @var callable(string): string $e
 */
?>
<!doctype html>
<html lang="<?php echo $e($locale); ?>">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>404 - Página no encontrada</title>
  <style>
    * { box-sizing: border-box; }
    body { margin: 0; min-height: 100vh; display: grid; place-items: center; font-family: system-ui, -apple-system, Segoe UI, Roboto, sans-serif; background: #f8fafc; color: #1e293b; padding: 24px; }
    .box { max-width: 520px; width: 100%; background: #ffffff; border: 1px solid #e2e8f0; border-radius: 12px; padding: 28px; box-shadow: 0 4px 16px rgba(15, 23, 42, .06); }
    .code { font-size: 2.5rem; font-weight: 800; color: #2563eb; margin: 0 0 8px; }
    h1 { margin: 0 0 10px; font-size: 1.35rem; }
    p { margin: 0 0 14px; color: #475569; }
    code { background: #f1f5f9; padding: 2px 6px; border-radius: 6px; font-size: 0.9rem; }
    a.btn { display: inline-block; margin-top: 8px; padding: 9px 16px; border-radius: 8px; background: #2563eb; color: #ffffff; text-decoration: none; font-weight: 600; }
    a.btn:hover { background: #1d4ed8; }
  </style>
</head>
<body>
  <main class="box">
    <div class="code">404</div>
    <h1>Página no encontrada</h1>
    <p>La ruta solicitada <code><?php echo $e($method); ?> <?php echo $e($path); ?></code> no existe en esta aplicación.</p>
    <?php if ($debug): ?>
      <p><strong>Modo debug activo:</strong> verifica las rutas registradas en <code>www/app/Core/Application.php</code>.</p>
    <?php endif; ?>
    <a class="btn" href="/">Volver al inicio</a>
  </main>
</body>
</html>
