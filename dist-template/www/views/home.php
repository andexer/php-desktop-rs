<?php

declare(strict_types=1);

/**
 * @var array{
 *     phpVersion: string,
 *     phpSapi: string,
 *     locale: string,
 *     pdoDrivers: list<string>,
 *     dbDriver: string,
 *     dbPath: string,
 *     dbHealthy: bool,
 *     sqliteVersion: string,
 *     env: array<string, ?string>
 * } $diagnostics
 * @var list<\App\Domain\Entity\Note> $notes
 * @var string $error
 * @var string $status
 * @var callable(string): string $e
 */
?>
<!doctype html>
<html lang="<?php echo $e($diagnostics['locale']); ?>">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>php-desktop-rs - Mini MVC SQLite</title>
  <style>
    :root { color-scheme: light; }
    * { box-sizing: border-box; }
    body { font-family: system-ui, -apple-system, Segoe UI, Roboto, sans-serif; margin: 24px; color: #1f2937; background: #f8fafc; line-height: 1.45; }
    h1 { margin: 0 0 6px; font-size: 1.65rem; }
    h2 { margin: 0 0 12px; font-size: 1.15rem; }
    .subtitle { margin: 0 0 20px; color: #64748b; }
    .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 16px; }
    .card { background: #ffffff; border: 1px solid #e2e8f0; border-radius: 10px; padding: 16px; box-shadow: 0 1px 2px rgba(0,0,0,.04); }
    .card-wide { grid-column: 1 / -1; }
    .badge { display: inline-block; padding: 2px 8px; border-radius: 999px; font-size: 0.78rem; font-weight: 600; }
    .badge-ok { background: #dcfce7; color: #166534; }
    .badge-bad { background: #fee2e2; color: #b91c1c; }
    .alert { padding: 10px 12px; border-radius: 8px; margin-bottom: 14px; font-size: 0.92rem; }
    .alert-error { background: #fef2f2; border: 1px solid #fecaca; color: #991b1b; }
    .alert-ok { background: #f0fdf4; border: 1px solid #bbf7d0; color: #166534; }
    form.note-form { display: grid; grid-template-columns: 1fr 2fr auto; gap: 10px; margin-bottom: 16px; }
    @media (max-width: 760px) { form.note-form { grid-template-columns: 1fr; } }
    input[type="text"] { width: 100%; padding: 8px 10px; border: 1px solid #cbd5e1; border-radius: 8px; font: inherit; }
    button { padding: 8px 12px; border-radius: 8px; border: 1px solid #cbd5e1; background: #ffffff; cursor: pointer; font: inherit; }
    button:hover { background: #f1f5f9; }
    button.primary { background: #2563eb; border-color: #2563eb; color: #ffffff; font-weight: 600; }
    button.primary:hover { background: #1d4ed8; }
    button.danger { color: #b91c1c; border-color: #fecaca; }
    button.danger:hover { background: #fef2f2; }
    .notes-list { list-style: none; padding: 0; margin: 0; display: flex; flex-direction: column; gap: 10px; }
    .note-item { display: flex; justify-content: space-between; align-items: flex-start; gap: 12px; padding: 12px; border: 1px solid #e2e8f0; border-radius: 8px; background: #f8fafc; }
    .note-item.done .note-title { text-decoration: line-through; color: #64748b; }
    .note-title { font-weight: 600; margin-bottom: 2px; }
    .note-content { color: #475569; font-size: 0.92rem; }
    .note-meta { color: #94a3b8; font-size: 0.78rem; margin-top: 4px; }
    .note-actions { display: flex; gap: 6px; flex-shrink: 0; }
    code, pre { background: #f1f5f9; border-radius: 6px; padding: 2px 6px; font-size: 0.88rem; }
    pre { padding: 12px; overflow: auto; margin: 8px 0 0; }
    ul.info-list { margin: 0; padding-left: 18px; }
    .muted { color: #64748b; }
    .ok { color: #166534; font-weight: 600; }
    .bad { color: #b91c1c; font-weight: 600; }
  </style>
</head>
<body>
  <h1>php-desktop-rs / Mini MVC SOLID + SQLite</h1>
  <p class="subtitle">Aplicación inicial PHP con arquitectura Mini-MVC SOLID, conexión PDO SQLite activa e internacionalización (<code><?php echo $e($diagnostics['locale']); ?></code>).</p>

  <div class="grid">
    <div class="card card-wide">
      <h2>
        Notas en SQLite
        <span class="badge <?php echo $diagnostics['dbHealthy'] ? 'badge-ok' : 'badge-bad'; ?>">
          <?php echo $diagnostics['dbHealthy'] ? 'SQLite Conectado (' . $e($diagnostics['sqliteVersion']) . ')' : 'SQLite Desconectado'; ?>
        </span>
      </h2>

      <?php if ($error !== ''): ?>
        <div class="alert alert-error"><?php echo $e($error); ?></div>
      <?php elseif ($status === 'created'): ?>
        <div class="alert alert-ok">Nota guardada en SQLite correctamente.</div>
      <?php elseif ($status === 'updated'): ?>
        <div class="alert alert-ok">Estado de la nota actualizado.</div>
      <?php elseif ($status === 'deleted'): ?>
        <div class="alert alert-ok">Nota eliminada de SQLite.</div>
      <?php endif; ?>

      <form class="note-form" method="post" action="/notes">
        <input type="text" name="title" placeholder="Título de la nota..." maxlength="120" required>
        <input type="text" name="content" placeholder="Descripción opcional..." maxlength="1000">
        <button class="primary" type="submit">Guardar en SQLite</button>
      </form>

      <?php if (count($notes) === 0): ?>
        <p class="muted">No hay notas registradas todavía.</p>
      <?php else: ?>
        <ul class="notes-list">
          <?php foreach ($notes as $note): ?>
            <li class="note-item <?php echo $note->completed ? 'done' : ''; ?>">
              <div>
                <div class="note-title"><?php echo $e($note->title); ?></div>
                <?php if ($note->content !== ''): ?>
                  <div class="note-content"><?php echo $e($note->content); ?></div>
                <?php endif; ?>
                <div class="note-meta">ID #<?php echo $e((string) $note->id); ?> · <?php echo $e($note->createdAt); ?> UTC</div>
              </div>
              <div class="note-actions">
                <form method="post" action="/notes/toggle">
                  <input type="hidden" name="id" value="<?php echo $e((string) $note->id); ?>">
                  <button type="submit"><?php echo $note->completed ? 'Reabrir' : 'Completar'; ?></button>
                </form>
                <form method="post" action="/notes/delete">
                  <input type="hidden" name="id" value="<?php echo $e((string) $note->id); ?>">
                  <button class="danger" type="submit">Eliminar</button>
                </form>
              </div>
            </li>
          <?php endforeach; ?>
        </ul>
      <?php endif; ?>
    </div>

    <div class="card">
      <h2>Runtime PHP &amp; Locale</h2>
      <ul class="info-list">
        <li><strong>PHP:</strong> <?php echo $e($diagnostics['phpVersion']); ?> (<?php echo $e($diagnostics['phpSapi']); ?>)</li>
        <li><strong>APP_LOCALE:</strong> <code><?php echo $e($diagnostics['locale']); ?></code></li>
        <li><strong>Base de datos:</strong> <code><?php echo $e($diagnostics['dbDriver']); ?></code></li>
        <li><strong>Archivo SQLite:</strong> <code><?php echo $e($diagnostics['dbPath']); ?></code></li>
      </ul>
    </div>

    <div class="card">
      <h2>Extensiones PDO y Entorno</h2>
      <p><strong>Drivers PDO:</strong>
        <?php foreach ($diagnostics['pdoDrivers'] as $driver): ?>
          <code><?php echo $e($driver); ?></code>
        <?php endforeach; ?>
      </p>
      <pre><?php echo $e((string) json_encode($diagnostics['env'], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE)); ?></pre>
    </div>

    <div class="card">
      <h2>Puente Tauri (get_services_status)</h2>
      <p class="muted">Valida la comunicación entre PHP/WebView y Rust.</p>
      <button id="btn-status" type="button">Consultar estado de servicios</button>
      <p id="bridge-state" class="muted">Sin consultar.</p>
      <pre id="bridge-output">{}</pre>
    </div>
  </div>

  <script>
    const btn = document.getElementById('btn-status');
    const out = document.getElementById('bridge-output');
    const state = document.getElementById('bridge-state');

    async function queryStatus() {
      state.textContent = 'Consultando...';
      try {
        const invoke = window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke;
        if (!invoke) {
          throw new Error('window.__TAURI__.core.invoke no está disponible en este contexto.');
        }
        const result = await invoke('get_services_status');
        out.textContent = JSON.stringify(result, null, 2);
        state.textContent = 'Respuesta recibida.';
        state.className = 'ok';
      } catch (error) {
        out.textContent = JSON.stringify({ error: String(error) }, null, 2);
        state.textContent = 'Error al invocar el comando nativo.';
        state.className = 'bad';
      }
    }

    btn.addEventListener('click', queryStatus);
    window.addEventListener('DOMContentLoaded', queryStatus);
  </script>
</body>
</html>
