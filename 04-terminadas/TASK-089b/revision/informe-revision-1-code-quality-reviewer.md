# Informe de revision — TASK-089b (ronda 1)

- Commit revisado: 3fa980d9d577661f2c95d03ff62bdbb2ba81dd50
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

Veredicto propuesto por el revisor: aprobada-con-correcciones.

## Hallazgos

| ID | Severidad | Clase | Origen | fichero:linea | Descripcion | Estado |
|----|-----------|-------|--------|---------------|-------------|--------|
| IMP-1 | IMPORTANTE | correccion | plan | metricas/mod.rs (`salida_acierto`), metricas/acierto.rs (`muestras_de`) | Las tareas no terminadas entran en la medicion. Una tarea en revision con el informe aun en plantilla (`Some([])`) cuenta como 0 puntos, «sin defectos». Reproducido: con la `revision/` de TASK-089b, n=93 e indice 213 267 704; sin ella, n=92 e indice 217 092 749. Sesga hacia «mejor de lo real». | corregido |
| IMP-2 | IMPORTANTE | test que seguiria verde con el comportamiento revertido | implementacion | acierto.rs (dimensiones agente, skill, revisora), mod.rs (`peor_de`) | Sobreviven M1 (revisora sin filtrar), M3 (sin skills), M4 (sin agentes) y M5 (`comparados` a false). `peor_de` con `clara` y con `sin-diferencia-clara` sin test. | corregido |
| MEN-1 | MENOR | duplicacion | implementacion | mod.rs (`salida_acierto`) | Redondeo en linea en vez de `agregado::redondeo`; el indice sale sin formato (`213267704`) mientras los tokens van en `millones`. | corregido |
| MEN-2 | MENOR | presentacion | plan | mod.rs (`peor=` y JSON) | `peor=dimension:valor:rol:estrato` es ambiguo si el valor lleva `:`; el JSON expone floats sin redondear. | aceptado |

## Estado de los hallazgos

- IMP-1: corregido en 8cc91e43 (`medir` y `escapados_de` solo con terminadas, la nota lo dice; IMP1 mutado en rojo)
- IMP-2: corregido en 8cc91e43 (tests de agente, skill, revisora y `peor_de_nombra_solo_diferencias_claras`; M1, M3, M4 y M5 en rojo)
- MEN-1: corregido en 8cc91e43 (`agregado::redondeo` y el indice en `millones`)
- MEN-2: aceptado (MENOR): el JSON separa dimension, valor, rol y estrato; la linea es para leer

## Evidencia ejecutada

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-089b-r1-cq` con `CARGO_TARGET_DIR` propio; borrado al terminar.
- Tests: `acierto` 4 pasan, `--test metricas` 6 pasan, `--lib metricas` 40 pasan.
- `tc2 metricas --acierto` sobre el clon: codigo 0, `peor=revisora:rust-wasm-reviewer:revision:016/fix/- escapados=0`; tablas y nota «no el usado». Con `--json`: `acierto` (24 conjuntos), `ci`, `claves.peor`.
- Combinaciones:
  - `--por-version`: codigo 2, `acierto-y-por-version`.
  - `--informe 0.14.0`: codigo 2, `acierto-e-informe`.
  - `--acierto` repetido: codigo 2.
  - `--hasta 2026-12-01`: codigo 0, 132 tareas.
  - `--repo /nonexistent`: codigo 3.
- Criterios:
  - 1 cumple en la mecanica, pero las dimensiones agente, skill y revisora no tienen test (IMP-2).
  - 2 cumple.
  - 3 cumple.
- Formula revisada a mano sin hallazgo: banda `>=` 1,5, desempate, minimo de los elegibles, `sin-contraste` y `sin-datos-suficientes`.

## Regla 4D

- Duplicacion: los candidatos `Grupo`/`CierreAceptado` y `Conjunto`/`Rechazo` son falsos positivos; la unica duplicacion real es el redondeo de MEN-1.
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: ver IMP-2.

## Lecturas fuera del contexto permitido

`metricas/acierto.rs`, `metricas/mod.rs`, `metricas/fila.rs`, `i18n/catalogo/metricas.rs` y `tests/metricas.rs`: el diff de su dominio solo traia la documentacion, y los criterios exigian reproducir contra el codigo y el binario.
