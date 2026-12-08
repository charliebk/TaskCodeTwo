# Informe de revision — TASK-060b (ronda 1)

- Commit revisado: 799fd6ae5279fcb38018ea9b5dc5562cfaea3207
- Revisor: code-quality-reviewer (agente general-purpose independiente, modelo sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido (d3a10e2f) | crates/tc2/src/revision/mod.rs (paso, llamada a metodo_con_dato) | implementacion |
| MEN-1 | MENOR | corregido (d3a10e2f, documentado en la adenda) | crates/tc2/src/config/mod.rs:588-593 (config ilegible = suelo) | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/tarea/cuerpo.rs (linea_con_dato) | implementacion |
| MEN-3 | MENOR | aceptado | docs/adr/F1-11-extensiones-declaradas.md (adenda TASK-060b) | plan |
| MEN-4 | MENOR | corregido (d3a10e2f) | crates/tc2/src/tarea/cuerpo.rs (dato_que_lo_motiva, `.skip(1)`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Evidencia ejecutada (clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-060b-r1-calidad`, borrado al terminar; repo principal intacto): `cargo test -p tc2 --lib revision` 23 ok; `--lib tarea` 48 ok; `--test config` 11 ok; `--test revision` 8 ok. Suite completa no repetida (verde sobre caaeec3c).

**IMP-1 — Proteccion nueva sin prueba de integracion.** Mutante M1: borrar en `paso` la llamada `operacion::metodo_con_dato(...)?;` deja en verde los cuatro comandos (23 + 8 + 11). `grep` de `metodo-sin|metodo_sin|rutas_metodo` en `crates/tc2/tests` solo da las 3 lineas de validacion de `config.rs`. El criterio 1 pide que `tc2 review` salga `rechazada motivo=metodo-sin-dato`, y eso no esta probado de extremo a extremo. Correccion: un caso en `tests/revision.rs` con `rutas_metodo: ['x/**']` en la config de la base, tarea aprobada con version >= 2.0.0 y diff que toca `x/` sin la seccion -> `metodo-sin-dato`; con la seccion, pasa; opcionalmente diff ilegible -> `metodo-sin-diff`.

**MEN-1 — Falla abierto con la config ilegible.** `de_base_o_suelo_con_aviso` da `Config::suelo()` con `rutas_metodo` vacia y la regla no se comprueba; solo queda el aviso `config-de-base-no-leida`. La adenda dice «falla cerrado» sin diff, pero no dice nada de la config ilegible. Misma conducta que `revisor_id`. Correccion: documentarlo como decision o devolver `metodo-sin-config`.

**MEN-2 — Comprobacion solo de forma.** Pasan `- v2.0.0 TASK-060`, `- v2.0.0 (2026-12-08)` o `- v2.0.0 vs 0.20.0`. El docstring ya lo reconoce. Aceptable; endurecer seria excluir `TASK-` y fechas.

**MEN-3 — La regla queda inerte en este repo** hasta migrar `.taskcode/config.yml` a `formato: 2` (declarado en el ADR). Conviene una tarea de seguimiento que anada las tres rutas.

**MEN-4 — `.skip(1)` es un mutante equivalente**: el titulo no contiene un token `vX.Y.Z`. Inofensivo; documentar o quitar.

Aviso de la herramienta `aprobada_desde` ~ `exige_autorrevision_4d` (93 %): falso positivo. `exige_autorrevision_4d` ya no existe en la rama (grep vacio en crates, plugin y docs); se renombro y generalizo, y sus dos usos pasan `AUTORREVISION_4D_DESDE`.

Comprobaciones sin hallazgo: `tc2 metricas --informe vX.Y.Z` existe y acepta el prefijo `v`; `compilar_glob` es el unico compilador de globs; `ficheros_de_rama` se calcula una vez en `paso` y `seleccion_de` no tiene otros llamadores; la validacion rechaza `..`, `!` y exige lista; `--no-renames` cuenta como tocado un fichero del metodo movido; el rechazo ocurre antes de empujar.

## Regla 4D

- Duplicacion: cumple (el aviso de la herramienta es falso positivo)
- Desviacion: cumple (el cambio de firma de `seleccion_de` lo pide el criterio 3)
- Diluvio: cumple
- Disfraz: IMP-1 (el cableado en `paso` no esta cubierto; los unitarios si discriminan)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/revision/operacion.rs`, `revision/mod.rs`, `tarea/cuerpo.rs`, `config/mod.rs`, `git/diff.rs`, `confianza/cierre.rs`, `metricas/mod.rs`, `i18n/catalogo/revision.rs`, `tests/config.rs`: el codigo que implementa lo que validan el esquema y el ADR, necesario para reproducir y mutar.
- `crates/tc2/src/i18n/catalogo/metricas.rs`: comprobar que existe la orden que cita el mensaje.
