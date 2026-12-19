---
formato: 2
id: "TASK-087d"
titulo: "Presupuesto (parte d de TASK-087)"
tipo: "feature"
sprint: 4
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1780973
tokens_implementacion: 11832775
tokens_revision: 4475406
creado: "2026-12-01"
actualizado: "2026-12-01"
dependencias: ["TASK-087c"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte d del troceo de TASK-087 (F4-8 Fallos, presupuesto, reanudacion e informe del lote), partes TASK-087a, TASK-087b, TASK-087c, TASK-087d, TASK-087e en la rama feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in.

Presupuesto de tokens y de tiempo del lote, comprobado antes de reservar cada tarea con lo gastado segun `metricas::fila`.

## Criterios de aceptacion
- [x] `--presupuesto-tokens` y `--presupuesto-tiempo` quedan en `lanzado`; ampliarlos con `--reanudar` deja un evento `presupuesto`, y un diario viejo se sigue leyendo
- [x] Antes de reservar, si lo gastado mas una tarea tipica pasa el presupuesto, el lote para con `presupuesto-de-lote` sin apartar nada
- [x] Lo gastado sale de `metricas::fila` sobre las tareas del lote y del tiempo desde `lanzado`

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T12:23:52Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T12:30:22Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T12:30:24Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T12:56:58Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T13:17:06Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T14:01:11Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T12:30:21Z | diseno | agente:aeaf727353661dd80 | 48 | 107066 | 1650576 | 23283 | 33 | 1780973 | - | - |
| 2026-12-01T12:56:55Z | implementacion | agente:a9df638ccacf3f5a3 | 106 | 212415 | 8728958 | 51667 | 8 | 8993146 | - | - |
| 2026-12-01T12:56:58Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 12 | 12536 | 2824380 | 2701 | 1 | 2839629 | - | - |
| 2026-12-01T13:12:16Z | revision | agente:a466a567f2df17c6a | 50 | 147901 | 3063009 | 17533 | 6 | 3228493 | 1 | rust-wasm-reviewer |
| 2026-12-01T13:23:42Z | revision | agente:a3ccdd6bdb7daa208 | 26 | 114527 | 1121215 | 11145 | 4 | 1246913 | 2 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 4227ef22
- 4D — 4227ef22: helper buscado (metricas::fila, estimacion::mediana, fecha::segundos_de, patron rev() de pr_final), usos buscados (Evento::con_presupuesto en Lanzar y en la ampliacion; Lanzar::nuevo sin cambiar), criterios citados (C1-C3), 4 tests mutados
- rust-wasm-reviewer — a87b1f79
- 4D ronda 1 — a87b1f79: usos buscados (ampliar solo en paso), 1 test mutado (limite solo del pedido, rojo)

## Resultado

**Implementado (F4-8, parte d del troceo aceptado por Carlos).** `tc2 lote --presupuesto-tokens N --presupuesto-tiempo MIN` (enteros > 0; si no, `presupuesto-invalido`), guardado en el evento `lanzado` del diario (`Evento` gana `tokens` y `minutos` opcionales con `skip_serializing_if`: un lote sin presupuesto escribe el mismo diario que antes y un diario viejo se lee; `clave()` los incluye). Puerta pura `paso::sobre_presupuesto` solo antes de reservar: si lo gastado mas una tarea tipica pasa el tope, para con `presupuesto-de-lote` (`tarea= excede= gastado= tipica= presupuesto=`), sin apartar ni anotar `parada` (D-d5) y borrando el progreso; una tarea ya reservada no se corta (D2). Cambiar el presupuesto exige `--reanudar` (se anota `presupuesto`, en la misma transaccion que `reanudado`); sin el, `presupuesto-sin-reanudar` (D-d1). Lo gastado: tokens de las 3 fases de `metricas::fila` sobre las tareas del lote y minutos de calendario desde `lanzado`; tarea tipica = mediana de las integradas, 0 sin ninguna (D-d2).

**Divergencias anotadas (D-d4).** D3: los tokens salen del frontmatter de `tarea.md`, no medidos por el proceso del CLI (decision 9 del ADR F1-16). D-d3: `--presupuesto-tiempo` en minutos, no en horas. Riesgo: ningun codigo de `tc2` escribe aun `tokens_*`, asi que `--presupuesto-tokens` solo para con lo anotado; el tope fiable hoy es `--presupuesto-tiempo`. Los minutos no descuentan paradas.

**Criterios.** C1: `presupuesto_en_lanzado_y_compat`, `anotar_presupuesto_ampliado`, `pedido_y_guarda_de_persona` ampliado, `ampliar_presupuesto`. C2: `paso::tests::sobre_presupuesto`, `tests/lote.rs::presupuesto_para_y_reanuda_ampliado`. C3: `gasto_del_lote`.

**Revision (2 rondas, rust-wasm).** Ronda 1: IMP-1, ningun test cubria una llamada sin flags con el presupuesto ya en el diario (corregido: el test de integracion lo comprueba; mutante «limite solo del pedido» rojo). Ronda 2 (acotada): aprobada.

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 91 min
- Paso de la hora: 91 min reales frente a 60 estimados
- Cierre (finish): 2247 s, de 2026-12-01T13:23:44Z a 2026-12-01T14:01:11Z
