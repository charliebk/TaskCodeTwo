# Informe de revision — TASK-200a (ronda 1)

- Commit revisado: c889cd3ba8cbbb63f1f57eab622a6addc8920a26
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H-1 | IMPORTANTE | corregido | crates/tc2/tests/actualizar_proyecto.rs | implementacion |
| H-2 | MENOR | corregido | crates/tc2/src/migrar/deshacer.rs | implementacion |
| H-3 | MENOR | aceptado | crates/tc2/src/migrar/deshacer.rs | plan |
| H-4 | MENOR | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs | implementacion |

- H-1: ningun test cubre el merge solo en `origin/<rama>` (caso normal tras el merge del PR y `git fetch`, con la local atras): quitar `refs/remotes/origin/{rama}` de las puntas de `localizar_merge` sigue en verde.
- H-2: `--first-parent` y `^<m.sha>` sin test que los distinga (mutaciones sobreviven); `^<m.sha>` solo acota el coste (un merge con segundo padre en la punta de formato 2 es siempre posterior a `m.sha`): documentarlo.
- H-3: el merge se identifica por segundo padre exacto; si la rama del PR se actualiza antes de mergear («Update branch») sale `sin-merge` (seguro, remite a revertir a mano). Aceptado: decision de diseno del plan; no reproducido.
- H-4: `completa` sin `formato2` sale `sin-migracion` y el texto («no existe o no dice completa») no lo describe.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Reproduccion

Clon propio en 95be8d14: `--lib migrar` 43 ok, `--test actualizar_proyecto` 30 ok, clippy y fmt limpios. Mutaciones propias (sobreviven): sin la punta `origin`, sin `--first-parent`, sin `^<m.sha>`. Extracciones `desmontar`, `abrir_clon`, `planificar_orden`/`simulado` sin cambio de comportamiento; `--deshacer` no escribe nada en ningun camino; `localizar_merge` sin `unwrap`/`panic`, refs ausentes saltadas, salida mal formada ignorada, CRLF tolerado.

## Lecturas fuera del contexto permitido

- Ninguna fuera de los ficheros del diff.
