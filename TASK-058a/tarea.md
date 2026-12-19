---
formato: 2
id: "TASK-058a"
titulo: "nucleo metricas, fuente de la 0.16 y orden (parte a de TASK-058)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2375428
tokens_implementacion: 23040476
tokens_revision: 16258941
creado: "2026-11-14"
actualizado: "2026-12-01"
dependencias: ["TASK-042", "TASK-051"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-058 (F8-1 metricas: tiempo por fase, rondas, hallazgos, tokens y minutos), partes TASK-058a, TASK-058b, TASK-058c en la rama feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal.

Esta tarea (60 min): `fila` y `por_version`, fuente de la 0.16, orden `tc2 metricas`. Reproduce la tabla de EFECTO.

Objetivo de la tarea entera:

> `metricas`: tiempo por fase, rondas, hallazgos, tokens y minutos de CI repetidos, por tarea, versión y repo
>
> Tarea F8-1 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F5-2, F6-5.

## Criterios de aceptacion

- [x] `tc2 metricas --por-version --hasta 2026-11-13` sobre ToolsaWeb y OpenDockTrading reproduce n, mediana plan→finish, rondas medias y tokens medios de la tabla de docs/auditoria/EFECTO-016-2026-11-13.md (diferencias anotadas con su causa)
- [x] Paridad exacta por fila y por version con `taskctl metricas --json --por-version` sobre un fixture sintetico
- [x] API publica sin E/S `metricas::{fila, por_version, Fila, GrupoVersion}` para TASK-087 y F8-7

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T01:48:17Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T07:27:25Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T07:27:26Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T07:49:16Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T08:10:02Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T08:20:13Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T08:48:13Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T01:54:50Z | diseno | agente:a98e5b1d5784aa986 | 52 | 150643 | 2206377 | 18356 | 47 | 2375428 | - | - |
| 2026-12-01T07:49:05Z | implementacion | agente:a5623b399b0151e06 | 184 | 306692 | 20587486 | 82022 | 14 | 20976384 | - | - |
| 2026-12-01T07:49:16Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 14 | 12420 | 2047619 | 4039 | 1 | 2064092 | - | - |
| 2026-12-01T08:03:23Z | revision | agente:a0914197b2ab25412 | 64 | 166066 | 4504065 | 20400 | 9 | 4690595 | 1 | rust-wasm-reviewer |
| 2026-12-01T08:03:23Z | revision | agente:ae983cb77d138c562 | 70 | 214001 | 5827815 | 27941 | 19 | 6069827 | 1 | code-quality-reviewer |
| 2026-12-01T08:20:11Z | revision | agente:a9d03d28836b9c4af | 34 | 130834 | 1815270 | 21905 | 11 | 1968043 | 2 | code-quality-reviewer |
| 2026-12-01T08:20:11Z | revision | agente:ac0a9312e31e17579 | 40 | 138928 | 2250627 | 24021 | 3 | 2413616 | 2 | rust-wasm-reviewer |
| 2026-12-01T08:23:19Z | revision | agente:ad1c7ac22640f313c | 22 | 74351 | 1030064 | 12423 | 4 | 1116860 | 3 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 51401e4f
- code-quality-reviewer — 51401e4f
- 4D — 51401e4f: helper buscado (ventanas_pausa, tramo, mediana, tabla_md, transiciones), usos buscados (sin_pausas solo en metricas::fila; texto_fecha en lector unico de transiciones), criterios citados (parte a: C1 evidencia, C2 paridad, C3 API), 2 tests mutados (primer finish, tramo)
- rust-wasm-reviewer — 85ba6568
- code-quality-reviewer — 85ba6568
- 4D ronda 1 — 85ba6568: usos buscados (proyecto_de eliminado, localizar_principal en fuente::abrir, etiquetas), 4 tests mutados (hasta <, sin retain, finish del fichero, media por mediana)

- 4D ronda 2 — 8d357c64: usos buscados (hasta_el_dia solo en orden y su test), 1 test mutado (orden con hasta None, rojo)

## Rondas extra

- Ronda 3: orquestador con la consigna de Carlos (opcion recomendada); IMP-1 de la ronda 2 (cableado de --hasta) corregido en 8d357c64 con un test de binario, sin verificar por un revisor

## Resultado

**Implementado (F8-1, parte a del troceo aceptado por Carlos).** Orden `tc2 metricas [--json] [--por-version] [--hasta AAAA-MM-DD] [--repo DIR]...` con nucleo puro `metricas::{fila, por_version, Fila, GrupoVersion}` (API sin E/S para TASK-087 y F8-7): version del ultimo `finish`, plan→finish sin pausas ni tope (`estimacion::real::sin_pausas` junto a `ventanas_pausa`), rondas = mayor N de los informes, tokens con null como sin dato, grupos en orden semver y «sin version» aparte. `Fuente016` lee los repos de la 0.16 desde el commit de `develop` sin rama de estado; el proyecto se identifica por la raiz del repo (`localizar_principal`), con `--repo` repetidos deduplicados y homonimos desambiguados por ruta. `FilaTransicion.texto_fecha` en el lector unico de transiciones para las filas de solo dia.

**Criterios.** C1 (reproduce la medicion de la 0.16): `evidencia-efecto.md` — sobre ToolsaWeb y OpenDockTrading (solo lectura) coinciden n, rondas y tokens en las 6 filas de EFECTO-016 y la mediana en 4; las 2 medianas de la 0.14 (134→133, 75→72) difieren porque EFECTO no descontaba pausas (sin descontarlas salen exactas), y OpenDockTrading 0.16 incluye TASK-069, cerrada el 13-11 a las 23:01 tras la medicion (`--hasta` es por dia; sin ella, exacta). Paridad exacta por fila y por version con `taskctl metricas` sobre un fixture sintetico (`paridad_con_taskctl_metricas`). C2 y C3: orden, fuente y API con sus tests.

**Revision (2 rondas + 1 extra acotada).**
- Ronda 1 (rust y calidad, cambios solicitados): IMP-1 `--hasta` sin test (corregido: `hasta_el_dia` y su test), IMP-2 calidad mediana no discriminada de la media (corregido), IMP-2 rust identidad del proyecto por la carpeta actual (corregido), MEN-1 calidad repos repetidos (corregido), MEN-1 rust `ilegibles`, subcarpeta de informes y redondeo de tokens sin test (corregido).
- Ronda 2: calidad aprueba; rust IMP-1 el cableado de `--hasta` en `orden()` seguia sin test (corregido con `orden_metricas_filtra_por_hasta`; mutante `hasta_el_dia(filas, None)` rojo).
- Ronda 3 (rust, acotada): IMP-1 verificado.
- Nota de proceso: en la ronda 1 se escribio por error `aprobada-con-correcciones` con IMPORTANTE abiertos y se rectifico a `cambios-solicitados`.

**No corregido / para despues.** Partes b (hallazgos y «a la primera») y c (minutos de CI repetidos por la API) en TASK-058b y TASK-058c. Sin respaldo de `git log` para tareas sin transiciones (caen en «sin version»). `--hasta` por dia, no por hora. MENOR de ronda 2 sin tabla: etiqueta de homonimos con barras mixtas en Windows (no reproducido).

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 81 min
- Paso de la hora: 81 min reales frente a 60 estimados
- Cierre (finish): 1485 s, de 2026-12-01T08:23:28Z a 2026-12-01T08:48:13Z
