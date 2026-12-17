# Plan — TASK-211: Inventario sin perdida de TaskCode 0.16/0.2x hacia la 2.0

(Lo consolida el agente unificador a partir de 2 roles de brainstorm
lanzados en paralelo: arquitectura, riesgos.
Los desacuerdos entre roles se senalan, no se promedian.)

## Enfoque propuesto

Duracion estimada: 150 min (de la rama abierta al cierre con merge; senales: 0 ficheros de codigo, 1 documento (adenda de F1-12), 3 criterios, inventario sobre 2 repos más 2 `.git/taskcode/` locales y revisión por pares)
Solo documentación (arquitectura): adenda «TASK-211» al final de `docs/adr/F1-12-actualizacion-entre-versiones.md`, tras las de TASK-171 y TASK-069a; sin ADR nuevo.
Orden (arquitectura): inventario bruto de `80a9f67^1` de Topoplanet, de su `.git/taskcode/` y de TaskCodeTwo → cruce con `CLAVES_V1`, `CLAVES_016` y la tabla `campos-tarea` de F1-9 → tabla (origen / ruta o clave / dueño / destino 2.0 / tipo traducido|legado / cómo se comprueba / seguimiento) → sección de recuperación de Topoplanet → lista de lo encontrado.
Toda fila que exija código apunta a TASK-212 (actualizar) o TASK-093 (desinstalación); el paso 5 de arquitectura («dar de alta tareas de seguimiento») se cae porque ya existen.
Hasta que se cierren 212 y 093 las pérdidas actuales siguen, nombradas en la adenda (arquitectura).

## Reutilizacion (Regla 4D)
- `CLAVES_V1` — `crates/tc2/src/tarea/modelo.rs:122`; también la usan `migrar/adopcion.rs:111,121,416` y `modelo.rs:1012,1141` — fuente única de claves de tarea para las filas del frontmatter (arquitectura).
- `CLAVES_016` — `crates/tc2/src/config/claves.rs:45`; la usan `migrar/formato2.rs:41`, `config/validar.rs:188` y `config/mod.rs:468` (aviso `ARREGLO_CLAVES_016`) — una fila por clave (riesgos); arquitectura solo nombró formato2.
- `formato2::Destino` — `migrar/formato2.rs:28`, consumido en `formato2.rs:197` y también en `migrar.rs:412` (`Retirar` → acción «retirar»), que arquitectura no nombró: sustituir `Retirar` por `Legado` en TASK-212 toca los dos sitios y los avisos de `config/`.
- Nuevo: tabla de inventario en la adenda — la tabla `campos-tarea` de F1-9 solo cubre el frontmatter; la nueva la cita y no repite sus filas (arquitectura). `Tarea::claves_desconocidas` está en `modelo.rs:733`, no en `formato2.rs:481` como escribió riesgos.

## Desacuerdos entre roles, y como se resuelven
- BOARD, INDEX y CHANGELOG — arquitectura: destino «regenerado», no hace falta conservarlos (supuesto) / riesgos: nombrar la ruta real (`docs/BOARD.md`, `docs/INDEX.md`, `CHANGELOG.md` en raíz) y la rama de destino, porque la 2.0 escribe su propio `CHANGELOG.md` (`estado/mod.rs:63-65`) y hay choque — gana riesgos — la decisión de Carlos (conservar todo) y el criterio 1 de TASK-212 exigen «traducido o legado»; «regenerado» solo vale si se demuestra mismo contenido.
- Alcance de «sin pérdida» — arquitectura: inventaría `.git/taskcode/` y recupera con `git show 80a9f67^1:<ruta>` / riesgos (verificado): `.git/taskcode/*` no está en ningún commit y es distinto por clon; solo es «sin pérdida si sigue en disco» — gana riesgos — `git show` no puede devolver lo no versionado; la adenda lo escribe así y manda copiarlo fuera del repo antes de cualquier desinstalación (TASK-093).
- Cómo se aplica lo recuperado — arquitectura: `git show 80a9f67^1:<ruta>` sin decir cómo se aplica / riesgos: tarea a tarea por `id`, solo añadiendo las claves que faltan, sin reemplazar ficheros, «solo tareas existentes en <sha>» — gana riesgos — copiar el fichero entero pisa el trabajo posterior a la 069a (H9).
- Lo no inventariado — arquitectura: tabla cerrada sobre Topoplanet y TaskCodeTwo / riesgos: hace falta una regla por defecto (lo no listado va al legado y se avisa), porque 0.17–0.20, OpenDockTrading y ToolsaWeb no están en la muestra — gana riesgos — sin regla, «ninguna fila sin destino» se cumple en papel y la próxima migración descarta en silencio.
- Forma del legado en la tarea — arquitectura: mapa `legado:` explícito, con `desconocidas` como alternativa / riesgos: el legado en frontmatter puede dejar ilegible la tarea; fijar sitio y comprobar que `tc2` la lee antes de declarar destino — gana arquitectura con la condición de riesgos como columna «cómo se comprueba» — TASK-212 ya fija «bloque legado en el frontmatter» y `legado:` evita el aviso de claves desconocidas de `doctor`.
- Recuperar re-ejecutando `tc2 actualizar` — desacuerdo previsto por riesgos (con `formato: 2` el plan sale vacío, `ya_migrado`) — no se da: arquitectura no lo propone; queda como prohibición explícita en la adenda.

## Riesgos aceptados y que los contiene
- `.git/taskcode/*` se pierde sin remedio al desinstalar, limpiar o reclonar — riesgos — adenda: copia fuera del repo antes de TASK-093; punto sin retorno.
- Escribir en la rama de estado de Topoplanet sin copiar antes su ref — riesgos — ensayo en clon y después real (decisión de Carlos), con la ref guardada antes; se ejecuta en TASK-212.
- Pérdidas no nombradas en el enunciado: `rama_base` y demás `Destino::Retirar`, comentarios `#` de la config que salta `plana_016` (`formato2.rs:67`) — riesgos — una fila por clave de `CLAVES_016` y otra para los comentarios.
- `logs/` de Topoplanet (`servidor.log`, `maqueta.log`, `panel.log`) clasificados como de TaskCode — riesgos y arquitectura coinciden — columna «dueño»; si son del proyecto, «del proyecto, no se toca».
- Sin cubrir: hooks y status line — arquitectura supone que basta con citar `init/inventario.rs`; riesgos no encuentra `.claude/` en la raíz de Topoplanet — la adenda mira `.claude/` en `80a9f67^1` y en la configuración del usuario antes de cerrar la fila.
- Sin cubrir: criterio 2 sin comprobación concreta (aviso de `taskctl plan`; ningún rol dio comandos) — se concreta en el plan de pruebas (aporte del unificador por mandato de la petición).
- Suposicion no verificada: que la desinstalación borra `.git/taskcode/` — arquitectura y riesgos (ninguno lo encuentra en `crates/tc2/src/desinstalar/`) — mirar el desinstalador de taskctl 0.16/0.2x.
- Suposicion no verificada: que `80a9f67^1` es el estado previo a la migración y sigue alcanzable — arquitectura y riesgos — `git -C <topoplanet> log --first-parent --oneline -3 80a9f67`.
- Suposicion no verificada: que la 2.0 lee una tarea con bloque legado — riesgos — mirar `crate::tarea::Documento`; la prueba real queda en TASK-212.
- Suposicion no verificada: qué claves o comentarios tenía `.taskcode/config.yml` de Topoplanet — riesgos — `git -C <topoplanet> show 80a9f67^1:.taskcode/config.yml`.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- C1: toda fila de la tabla tiene destino y tipo no vacíos — contra la adenda, con un `Select-String` sobre las filas — vaciar el destino de una fila lo pone rojo — riesgos (ninguna fila sin destino).
- C1: cada clave de `CLAVES_V1` y `CLAVES_016` aparece en la tabla — contra `modelo.rs:122` y `config/claves.rs:45` — borrar la fila de `rama_base` lo pone rojo — riesgos y arquitectura.
- C2: todo fichero de `git -C <topoplanet> ls-tree -r --name-only 80a9f67^1 -- tareas .taskcode docs .claude` y de `Get-ChildItem -Recurse -File <topoplanet>\.git\taskcode` está en la lista de lo encontrado — quitar `progreso-contador` de la lista lo pone rojo — unificador (aviso de `taskctl plan`).
- C2: toda clave de frontmatter de `80a9f67^1` (`git show 80a9f67^1:<tarea.md>`, incluidas archivadas) y de TaskCodeTwo (`tareas/**/tarea.md`, `.taskcode/config.yml`, `.git/taskcode/`) está en la tabla — quitar `revision_codex` lo pone rojo — unificador.
- C3: ensayo en un clon de Topoplanet en `%LOCALAPPDATA%\pruebas-claude\topoplanet\task-211`: el procedimiento de la adenda devuelve `revision_codex` y `ultimo_commit_revisado` de una tarea existente en `80a9f67^1` sin tocar el resto del fichero — usar `80a9f67^2` (la migración) lo pone rojo — riesgos y decisión de Carlos.

## Lo que necesita decision de una persona
- Destino del `CHANGELOG.md` del proyecto frente al de la rama de estado de la 2.0 — riesgos señala el choque y ningún rol propone ruta final; es caro de deshacer.
- Qué clones cuentan para `.git/taskcode/` (es distinto en cada uno) y quién copia los de otras máquinas — riesgos lo plantea; no se resuelve con el repo.
- Confirmar que todo cabe en TASK-212 y TASK-093 (regla de lo no inventariado y `Retirar`→`Legado` en 212; copia de `.git/taskcode/` y hooks/status line en 093) sin alta nueva.
- Aprobar el plan entero con `taskctl approve`: complejidad declarada media frente a heurística simple; nada de esto se implementa sin esa aprobación.

## Decidido por la persona

Carlos, 2026-12-17:
- El `CHANGELOG.md` del proyecto se queda donde esta y no se toca; el de la 2.0 vive solo en la rama de estado. `docs/BOARD.md` y `docs/INDEX.md` de la 0.16 se conservan en legado (rama de estado) antes de que la 2.0 genere los suyos.
- `.git/taskcode/`: se guarda en legado el del clon donde se ejecuta la migracion, antes de desinstalar; la adenda dice que lo de otros clones se pierde salvo que se migre tambien desde ellos.
- Todo el codigo cabe en TASK-212 y TASK-093, sin altas nuevas.
- Aprobada entera. Motivo para no trocear: es un unico documento (la adenda con su tabla y la seccion de recuperacion); trocearlo duplica revisiones sobre la misma tabla.
