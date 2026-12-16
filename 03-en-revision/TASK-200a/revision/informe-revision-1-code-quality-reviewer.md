# Informe de revision — TASK-200a (ronda 1)

- Commit revisado: c889cd3ba8cbbb63f1f57eab622a6addc8920a26
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H-1 | IMPORTANTE | corregido | crates/tc2/tests/actualizar_proyecto.rs | implementacion |
| H-2 | MENOR | corregido | crates/tc2/src/migrar/deshacer.rs | implementacion |
| H-3 | MENOR | corregido | crates/tc2/tests/actualizar_proyecto.rs | implementacion |
| H-4 | MENOR | aceptado | crates/tc2/src/migrar/deshacer.rs | implementacion |
| H-5 | MENOR | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs | implementacion |

- H-1: el camino principal (merge en `origin/<rama>`) no tiene test en positivo; mutacion `refs/remotes/orig/{}` sigue en verde.
- H-2: `completa: true` con `formato2: None` sin test; quitar `&& m.formato2.is_some()` sigue en verde (y sin la guarda saldria un `sin-merge` enganoso).
- H-3: `deshacer_sin_merge_no_toca_nada` arma dos escenarios en uno; cada uno aserta lo suyo, pero el nombre solo describe el primero.
- H-4: `--first-parent` y `--merges` sin escenario que los proteja (mutacion sobrevive). Aceptado: el caso (merge de la migracion en una rama lateral) es raro y el diagnostico es seguro.
- H-5: `SIN_MIGRACION` no cubre el caso `completa` sin `formato2`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: H-1 (el camino remoto sin proteccion real)

## Reproduccion

Clon propio en 95be8d14: `--test actualizar_proyecto` 30 ok. Mutaciones propias (sobreviven): rama remota mal escrita, sin `formato2.is_some()`, sin `--first-parent`. Textos es/en claros; el transitorio `sin-implementar` dice que no se toco nada; ayuda regenerada alineada.

## Lecturas fuera del contexto permitido

- `migrar/deshacer.rs`, `marcador.rs`, `migrar.rs`, `aplicar.rs`, catalogo, `tests/actualizar_proyecto.rs`, `actualizar_cli.rs` (la peticion solo embebia docs).
