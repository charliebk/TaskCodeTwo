---
formato: 2
id: "TASK-090b"
titulo: "calibracion en el informe por version (parte b de TASK-090)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1133462
tokens_implementacion: 9308122
tokens_revision: 3795940
creado: "2026-12-09"
actualizado: "2026-12-09"
dependencias: ["TASK-090a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-090 (F8-7 Metricas finales de cada tarea y de cada lote), partes TASK-090a, TASK-090b, TASK-090c en la rama feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de.

Toca `metricas/fila.rs` (`duracion`), `metricas/agregado.rs` e `metricas/informe.rs` (`CIFRAS` de calibracion de F1-17 punto 4); tests del criterio 2.

## Criterios de aceptacion
- [x] `Fila` lee `## Duracion` (`None` en formato 1 o sin la seccion)
- [x] `tc2 metricas --informe X.Y.Z` da la fila `estimacion_error_medio_relativo`, la del agente y las que fije D3, con `—` si la version no tiene tareas con `## Duracion`, nunca 0
- [x] El JSON de `--informe` lleva las mismas cifras en `cifras`

## Resultado

Hecho: `tc2 metricas --informe X.Y.Z` da la calibracion de la estimacion de la version (F8-7; ADR F1-17, punto 4), del modelo (fila `total` de `## Duracion`) y del agente (fila `agente`): n, error medio relativo, mediana, p80, p90 y % dentro de ±50 %, en total 12 filas al final de `CIFRAS`. Sin dato salen `—` en la tabla y `null` en el JSON; nunca 0.

- `Fila` lleva su `## Duracion` (solo formato 2). `agregado::calibracion` es pura y la reutilizara el lote en 090c.
- Decisiones de Carlos: E1a (filas de n), E2a (fraccion con 2 decimales), E3a (±50 % inclusivo) y E4a (`Resumen::de(&Fila)`, una sola lectura de `## Duracion`).
- Los tres helpers de test con el literal `Fila` pasan a `fila_vacia`.
- Revision: ronda 1 aprobada con correcciones. MEN-1 (tres mutantes sobrevivian: el borde superior, los dos decimales y el p80 del agente) y MEN-2 (documentar que ±50 % se mide sobre el relativo ya redondeado) estan corregidos y verificados con `verificar-menores`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T05:36:56Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T08:46:07Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T08:46:08Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T09:15:32Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T09:49:06Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T08:46:06Z | diseno | agente:aa81002c0a5bee362 | 36 | 87672 | 1031987 | 13767 | 29 | 1133462 | - | - |
| 2026-12-09T09:15:32Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 64 | 37573 | 9251347 | 19138 | 3 | 9308122 | - | - |
| 2026-12-09T09:26:18Z | revision | agente:aa287123e19c579ee | 72 | 126617 | 3651328 | 17923 | 9 | 3795940 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — f977277f
- 4D — f977277f: helper buscado (estimacion::mediana/cuantil/P80, agregado::redondeo, duracion::leer, fila_vacia), usos buscados (literales Fila en agregado, informe y lote/informe; lecturas de ## Duracion en terminar y resumen), criterios citados (1-3 en los doc de tests), 9 tests mutados
- rust-wasm-reviewer — 0aaef269
- 4D menores — 0aaef269: usos buscados (calibracion solo en agregado; extractores de CIFRAS del agente), 3 tests mutados

## Verificacion ligera

- 2026-12-09T09:28:54Z: ronda 1; commit revisado 5c833833e86c8d598b58b7725fc33b5f3b89dc24; commit verificado 0aaef269f2d0311f89cc62622f800bed1dfe34b2; ficheros: crates/tc2/src/metricas/agregado.rs, crates/tc2/src/metricas/informe.rs; corregidos: MEN-1, MEN-2; pendientes: ninguno

## Duracion

- Estimada: 75 min
- Real (de la rama abierta al cierre con merge, sin pausas): 63 min
- Paso de la hora: 63 min reales frente a 75 estimados
- Cierre (finish): 1198 s, de 2026-12-09T09:29:08Z a 2026-12-09T09:49:06Z
