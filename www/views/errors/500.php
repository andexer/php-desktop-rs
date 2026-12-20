<?php

declare(strict_types=1);

/**
 * @var string $locale
 * @var string $path
 * @var bool $debug
 * @var string $exceptionClass
 * @var string $message
 * @var string $location
 * @var string $trace
 * @var callable(string): string $e
 */
?>
<!doctype html>
<html lang="<?php echo $e($locale); ?>">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>500 - Error interno</title>
  <style>
    * { box-sizing: border-box; }
    body { margin: 0; min-height: 100vh; display: grid; place-items: center; font-family: system-ui, -apple-system, Segoe UI, Roboto, sans-serif; background: #f8fafc; color: #1e293b; padding: 24px; }
    .box { max-width: 760px; width: 100%; background: #ffffff; border: 1px solid #fecaca; border-radius: 12px; padding: 28px; box-shadow: 0 4px 16px rgba(15, 23, 42, .06); }
    .code { font-size: 2.5rem; font-weight: 800; color: #dc2626; margin: 0 0 8px; }
    h1 { margin: 0 0 10px; font-size: 1.35rem; }
    p { margin: 0 0 12px; color: #475569; }
    code, pre { background: #f1f5f9; border-radius: 6px; font-size: 0.86rem; }
    code { padding: 2px 6px; }
    pre { padding: 12px; overflow: auto; max-height: 320px; border: 1px solid #e2e8f0; }
    a.btn { display: inline-block; margin-top: 8px; padding: 9px 16px; border-radius: 8px; background: #2563eb; color: #ffffff; text-decoration: none; font-weight: 600; }
    a.btn:hover { background: #1d4ed8; }
  </style>
</head>
<body>
  <main class="box">
    <div class="code">500</div>
    <h1>Error interno de la aplicación</h1>
    <?php if ($debug): ?>
      <p><strong><?php echo $e($exceptionClass); ?>:</strong> <?php echo $e($message); ?></p>
      <p><strong>Ubicación:</strong> <code><?php echo $e($location); ?></code> · <strong>Ruta:</strong> <code><?php echo $e($path); ?></code></p>
      <pre><?php echo $e($trace); ?></pre>
    <?php else: ?>
      <p>Ocurrió un error inesperado al procesar la solicitud. Activa <code>app.debug: true</code> en <code>config.json</code> para ver detalles técnicos.</p>
    <?php endif; ?>
    <a class="btn" href="/">Volver al inicio</a>
  </main>
</body>
</html>
