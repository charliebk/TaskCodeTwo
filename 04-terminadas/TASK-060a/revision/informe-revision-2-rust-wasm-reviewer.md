# Informe de revision — TASK-060a (ronda 2)

- Commit revisado: c188f2c4698019e03dd66d0b08709edd2b07ac6d
- Revisor: rust-wasm-reviewer (agente independiente general-purpose, haiku; verificacion acotada)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/informe.rs (ci_de_version) | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/metricas/informe.rs (CIFRAS, hallazgos_*) | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs (informes_de, salida_informe, tabla_informe, informe_json) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin hallazgos nuevos: ni CRITICO ni IMPORTANTE, y la correccion no abre ningun fallo.

Verificacion de cada pendiente:
- IMP-1: `ci_de_version` da `None` si alguna terminada no tiene PR o repetidas leidas. M1 (saltar en silencio) → `carril_y_ci_por_version` en rojo.
- IMP-2: media por tarea con tabla, con numerador y denominador sobre el mismo conjunto. M2 (volver a la suma) → `hallazgos_por_tarea_con_tabla` en rojo.
- IMP-3: `informe_de_punta_a_punta` cubre la lectura de `docs/auditoria/`, el texto con la nota separada y el JSON. M3 (quitar el salto antes de la nota) → rojo.
- De paso, MEN-2 y MEN-4: el delta redondea (1,006 → 1,01). M4 (truncar) → rojo.

Notas, que no son hallazgos:
1. `redondeo` lleva la mitad hacia fuera de cero; su comentario dice «como Math.round», que con negativos no coincide (−0,125 da −0,13). El comportamiento ya existia; se sugiere corregir el comentario.
2. Se retiro el caso tautologico de `frente_a_anterior`. La propiedad sigue cubierta por `grupos_en_orden_semver_y_sin_version_aparte` (agregado.rs).
3. `ci_repetidas` sale `—` en cuanto una sola terminada de la version no tiene PR leido. Es lo que pide «sin dato nunca 0», pero en proyectos con tareas antiguas sin PR la cifra casi nunca saldra.

Reproduccion:
- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-060a-r2` (c188f2c4), con `CARGO_TARGET_DIR` propio; ya borrado. Toolchain 1.100.0.
- `cargo fmt --all -- --check`: pasa. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: pasa. `cargo test -p tc2 --lib --locked metricas`: 34 ok.
- Mutantes M1 a M4: todos en rojo.

## Regla 4D

- Duplicacion: cumple (`redondeo` se reutiliza en `delta`, `severidad` y `tabla_informe`)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `task-workflow/revision.md` de la skill: la plantilla y el criterio de veredicto.
- `versiones-metricas.ts` de taskctl 0.23.0 (solo grep): para comprobar la nota 1.
- `rust-toolchain.toml` del repo principal. Incidente: el revisor dejo un rato el repo principal en HEAD desligado (`git checkout c188f2c4`), sin escribir nada, y lo devolvio a la rama. Quien orquesta comprobo despues la rama, el HEAD (8740cfe7) y `git status` limpio.
