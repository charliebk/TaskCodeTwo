---
formato: 2
id: "TASK-089a"
titulo: "datos de eleccion, hallazgos desglosados y escapados (parte a de TASK-089)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-089-f8-6-medicion-del-acierto-de-skills-agen"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 691919
tokens_implementacion: 13205238
tokens_revision: 2901621
creado: "2026-11-14"
actualizado: "2026-12-08"
dependencias: ["TASK-058a", "TASK-085"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-089 (F8-6 Medicion del acierto de skills, agentes y modelo), partes TASK-089a, TASK-089b, TASK-089c en la rama feature/task-089-f8-6-medicion-del-acierto-de-skills-agen.

Toca `tarea/coste.rs`, `metricas/hallazgos.rs`, `metricas/fila.rs` (+ literales de `Fila` en `lote/informe.rs`, `metricas/agregado.rs`, `metricas/informe.rs`); tests 4 y 5.

Objetivo de la tarea entera:

> Medición del acierto: hallazgos por revisora y por rol, coste y resultado por modelo, en `metricas` y en el informe por versión (RF-15)
>
> Tarea F8-6 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F8-1, F4-6.
>
> Contexto (Carlos, 2026-11-14, RR-17, imprescindible): para cada tarea y cada rol (diseño, implementación, revisión) hay que elegir las skills y los agentes adecuados y el modelo según complejidad y carril, solo entre lo que está instalado en la máquina y el proyecto, anotar la elección en la tarea y medir si acierta (hallazgos por revisora y coste por modelo). En la 0.16 existe con `catalogo-skills.yml`, `skills_recomendados` y `modelo_sugerido`, pero se usó en 21 / 0 / 2 tareas de ToolsaWeb / OpenDockTrading / TaskCode porque el catálogo apenas se configuró: hoy la elección la hace el agente sin criterio registrado. Nada debe decidirlo el modelo «a ojo»: reglas deterministas. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §1–4.

## Criterios de aceptacion

- [x] `Cuerpo::costes()` expone `revisor` y `ronda` de cada fila de `## Coste`, y un test lo comprueba con una tabla real
- [x] Cada `Fila` de `metricas` lleva la eleccion por rol (formato 2: `roles`; formato 1: `modelo_sugerido`, `skills_recomendados`, revisora del informe) y los hallazgos por revisora, clase, severidad y ronda, contados una vez por `(revisora, id)` con la misma clave de dedup que `resumir_20` y `resumir_016` (test `hallazgos::desglose_por_revisora_clase_y_dedup`)
- [x] Los escapados de puertas se cuentan segun F1-15 decision 12 (test `acierto::escapados_de_puertas`)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T21:58:29Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T22:07:25Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T22:07:26Z | start | automatico | persona | 0.22.0 |
| 2026-12-08T22:53:28Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T23:01:40Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T23:21:53Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-08T22:06:29Z | diseno | agente:ab84223063253fb32 | 18 | 117820 | 553767 | 20314 | 29 | 691919 | - | - |
| 2026-12-08T22:53:28Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 104 | 65750 | 13108419 | 30965 | 0 | 13205238 | - | - |
| 2026-12-08T23:01:20Z | revision | agente:aed7bdb5608a06348 | 36 | 126418 | 1845703 | 13812 | 1 | 1985969 | 1 | rust-wasm-reviewer |
| 2026-12-08T23:04:55Z | revision | agente:a7abcbdade52ad8da | 22 | 92702 | 813934 | 8994 | 2 | 915652 | 2 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 121374bc
- 4D — 121374bc: helper buscado (`revisor_de_informe`, `leer_tabla_016`, `indice_columna`, `Cuerpo::costes` y `Clase::TODAS`/`texto` reutilizados; la dedup `(revisora, id)` de `resumir_016`/`resumir_20` se extrae a `unicos_016`/`unicos_20` y la usan el resumen y el desglose, sin copia; no habia nada que agrupara por eleccion, se crea `metricas/acierto.rs`), usos buscados (`FilaCoste` solo se construye en `Cuerpo::costes`; los literales de `Fila` en `lote/informe.rs`, `metricas/agregado.rs` y `metricas/informe.rs` llevan el campo nuevo; `HallazgoLeido` solo lo construye `leer_tabla_016`), criterios citados (`revisor`/`ronda` = criterio 1; eleccion por rol y desglose con dedup compartida = criterio 2; escapados = criterio 3), 7 tests mutados (revisor leido de otra columna, dedup rota en 0.16, columna `Clase` ignorada, avisos ignorados, `brainstorm-riesgos` invertido, skills 0.16 perdidas, clase 2.0 perdida: los siete en rojo).
- rust-wasm-reviewer — 9f366e4d
- 4D ronda 1 — 9f366e4d: usos buscados (`con_hallazgos` y `desglose_20` ya tenian sus llamadas; solo se anaden tests), criterios citados (MEN-1 y MEN-2 = criterio 2), 3 tests mutados (escapados en 0.16, sin desglose 0.16, sin `min`: los tres en rojo).

## Resultado

- Criterio 1: `Cuerpo::costes()` expone `ronda` y `revisor` de cada fila de `## Coste` (test `costes_da_ronda_y_revisora`).
- Criterio 2: cada `Fila` de `metricas` lleva `acierto: DatosAcierto` (`metricas/acierto.rs`): eleccion por rol (0.16: `modelo_sugerido` en los tres roles, skills en implementacion, `agente_revisor` en revision, estrato `016/<tipo>/<complejidad>`; 2.0: `roles` con el `M0x` como estrato), hallazgos unicos por `(revisora, id)` con severidad, clase y primera ronda (la dedup de `resumir_016`/`resumir_20` se extrae a `unicos_016`/`unicos_20` y la comparten el resumen y el desglose; la columna `Clase` de la 0.16 se lee si existe) y tokens de revision por revisora. Tests `desglose_por_revisora_clase_y_dedup` y `fila_lleva_la_eleccion_y_los_escapados`.
- Criterio 3: escapados de `puerta-seguridad` (IMPORTANTE o CRITICO) sin `brainstorm-riesgos` en el diseno o con el aviso `dominio-sin-revisora:puertas-seguridad`; solo en la 2.0 (`None` en la 0.16, que no anota el diseno). Test `escapados_de_puertas`.
- Datos reales de este repo: 155 tareas 0.16, todas con `modelo_sugerido: sonnet` y sin columna `Clase`; hay dos revisoras con hallazgos y coste por revisor en las recientes.
- Revision ronda 1 aprobada: MEN-1 y MEN-2 (huecos de test) corregidos en 9f366e4d; MEN-3 aceptado (filtros defensivos de vacios y dedup del agente singular, sin efecto en los datos reales; los cubrira 089b al usarlos). Los 12 candidatos 4D de `taskctl review` son falsos positivos (homonimos y structs sin relacion).
- Ronda 2 (acotada): `verificar-menores` toma los tests dentro de `fila.rs` y `hallazgos.rs` por codigo de produccion, asi que se abrio una ronda 2 que verifico MEN-1 y MEN-2 (M1, M2 y M9 en rojo): aprobada.
- Divergencias con el plan: ninguna.

## Duracion

- Estimada: 70 min
- Real (de la rama abierta al cierre con merge, sin pausas): 74 min
- Paso de la hora: 74 min reales frente a 70 estimados
- Cierre (finish): 1009 s, de 2026-12-08T23:05:04Z a 2026-12-08T23:21:53Z
