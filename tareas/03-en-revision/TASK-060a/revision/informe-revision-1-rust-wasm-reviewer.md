# Informe de revision — TASK-060a (ronda 1)

- Commit revisado: 39144636f2dda25368789876373b04b9fa29d552
- Revisor: rust-wasm-reviewer (agente independiente general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/informe.rs (ci_de_version) | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/metricas/informe.rs (CIFRAS, hallazgos_*) | plan |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs (informes_de, salida_informe, tabla_informe, informe_json) | plan |
| MEN-1 | MENOR | corregido | crates/tc2/src/metricas/informe.rs (frente_a_anterior) | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/metricas/mod.rs (tabla_informe) | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/metricas/mod.rs (opciones, --informe repetido) | implementacion |
| MEN-4 | MENOR | corregido | crates/tc2/src/metricas/informe.rs (ci_de_version TERMINADA, redondeo del delta) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

- **IMP-1** — `ci_repetidas` da como completa una suma parcial: una tarea sin PR o sin leer se salta en `if let (Some(pr), Some(n))`. El plan decia que una tarea sin leer deja la cifra de su version en `None`. Sonda (test temporal): version 1.0.0 con A (PR 7, repetidas 2) y B (`pr: None`) da `Some(2.0)`; deberia ser `None`. `carril_y_ci_por_version` no cubre el caso mixto.
- **IMP-2** — `hallazgos_critico/importante/menor` son sumas absolutas comparadas entre versiones de tamano muy distinto, y la columna diferencia lo presenta como mejora. Real: `--informe v0.22.0` da `hallazgos_importante 35 → 2 (-33)` y `hallazgos_menor 105 → 3 (-102)`. Correccion: normalizar por tarea con tabla, o anadir `n` y etiquetar «total».
- **IMP-3** — La capa de salida e IO no tiene tests (`informes_de` con `docs/auditoria/`, `salida_informe`, `tabla_informe`, `informe_json`, el rechazo `version-sin-tareas`). Sobreviven: M8 (intercambiar las columnas anterior y actual de la tabla), M9 (leer `docs/auditoriaX`) y M11 (truncar el delta en vez de redondear).
- **MEN-1** — En `frente_a_anterior`, `.filter(|g| g.version.is_some())` no actua nunca: `por_version` deja el grupo `None` al final. El caso del test que lo cubre es tautologico (M2 sobrevive).
- **MEN-2** — La nota va pegada a la ultima fila de la tabla, sin linea en blanco (GFM la toma como una fila mas), y con varios proyectos las tablas van seguidas.
- **MEN-3** — `--informe` repetido da `argumento-desconocido` en vez de un motivo claro.
- **MEN-4** — Sobreviven M10 (quitar `estado == TERMINADA` en `ci_de_version`, probablemente equivalente) y M11 (el redondeo del delta solo se prueba con el valor exacto −19,5).

Reproduccion:
- Clon temporal en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-060a-r1` (903e5c15) con `CARGO_TARGET_DIR` propio; ya borrado.
- `cargo test --locked -p tc2 --lib metricas`: 32 ok. `cargo fmt --check`: limpio. `cargo clippy --locked -p tc2 -p distribucion --all-targets -- -D warnings`: limpio. `cargo test -p distribucion`: ok.
- Binario real: `--informe v0.22.0` (linea y tabla), `--informe 0.20.0 --json` (hermano `informe` con `delta`; `null` sin dato), `--informe 9.9.9` (rechazada, exit 3), `pendiente` con exit 0.
- 12 mutantes: mueren M1, M3, M4, M5, M6, M7 y M12; sobreviven M2, M8, M9, M10 y M11.
- No hay limite JS-WASM en el diff: sin `unwrap` ni `expect` sobre datos de entrada; `&grupos[i]` sale de `position`.

## Regla 4D

- Duplicacion: cumple (los candidatos son homonimos sin cuerpo equivalente o falsos positivos de structs planos; el constructor de `Fila` a mano ya existia)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-1

## Lecturas fuera del contexto permitido

- Funciones auxiliares de `crates/tc2/src/metricas/mod.rs` fuera del diff (`ci_de_filas`, `celda`, `decimal`) y `agregado.rs` (`GrupoVersion`, `por_version`): para entender `parcial`, `sin_leer` y que `hallazgos_por_severidad` es una suma (IMP-1 e IMP-2).
- Ejecucion del binario sobre el `tareas/` del clon.
- Nota del revisor: una sonda temporal escribio por error en `informe.rs` del repo principal; la revirtio con `git checkout` de ese fichero. Quien orquesta comprobo despues `git status` limpio.

## Correcciones (ronda 1 → 7edc2d4c)

- IMP-1: `ci_de_version` devuelve `None` si alguna terminada de la version no tiene PR y repetidas leidas; test del caso mixto.
- IMP-2: hallazgos por tarea con tabla (`hallazgos_*_por_tarea`), mas las filas `tareas` y `tareas_con_tabla_hallazgos`; test nuevo.
- IMP-3: test `informe_de_punta_a_punta` (carpeta temporal con `docs/auditoria/`, texto, JSON y rechazo); mata M8 y M9.
- MEN-1: quitado el filtro muerto; el invariante va documentado en `frente_a_anterior`.
- MEN-2: linea en blanco antes de cada tabla y antes de la nota.
- MEN-3: aceptado; `--por-version` repetido ya da el mismo `argumento-desconocido`, y se mantiene igual.
- MEN-4: el redondeo del delta usa `agregado::redondeo`, con test de 1,006 → 1,01 (mata M11). M10 se acepta como equivalente: solo las terminadas tienen grupo de version.

