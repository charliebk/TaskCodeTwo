---
id: TASK-071a
titulo: "workflow de instalacion limpia y primera tarea en CI (parte a de TASK-071)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 331304
tokens_implementacion: 9645118
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-13
dependencias: [TASK-026, TASK-062b]
---
## Objetivo

Parte a del troceo de TASK-071 (F9-9a Prueba de instalacion en maquinas limpias), partes TASK-071a, TASK-071b en la rama feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas.

Objetivo: un workflow `instalacion-limpia.yml` que instala `tc2` por ejecutable y por la linea de internet en Windows, macOS, Linux y contenedores pelados con el PATH limpio, y un script `primera-tarea.sh` que mide en UTC desde la linea de instalacion hasta `review` contra el repo E2E; ejecutado en GitHub contra la prerelease de prueba, con `docs/distribucion/instalar.md` actualizado con lo verificado.

Objetivo de la tarea entera:

> Prueba de instalación en máquinas limpias (Windows, macOS, Linux) por ejecutable, por la línea de internet y por el marketplace
>
> Tarea F9-9a del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F2-11, F8-5.

## Criterios de aceptacion

- [ ] `.github/workflows/instalacion-limpia.yml` instala por ejecutable (descarga y `SHA256SUMS`) y por la linea de internet en `windows-latest`, `macos-latest`, `ubuntu-latest` y contenedores pelados, con `gh` y `node` fuera del PATH
- [ ] `.github/scripts/primera-tarea.sh` mide desde la linea hasta `review` contra el repo E2E y escribe `primera-tarea ok segundos=N sistema=...`, en rojo si pasa de 900 s
- [ ] `docs/distribucion/instalar.md`, seccion «Como se prueba», dice lo verificado en cada runner y lo que no

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T11:03:56Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T11:14:51Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T11:14:52Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T12:40:23Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T11:14:43Z | diseno | agente:abf679e9a79464fa2 | 16 | 64881 | 250478 | 15929 | 17 | 331304 | - | - |
| 2026-12-13T12:40:23Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 60 | 43101 | 9579779 | 22178 | 10 | 9645118 | - | - |

## Autorrevision

- code-quality-reviewer — 817a808e
- 4D — 817a808e: helper buscado (release-ensayo.sh ensayo_montar/ensayo_servir y los binarios del job build de release.yml: reutilizados en vez de un workflow nuevo que recompilara; probar-instalador.sh ya cubre PATH y redireccion), usos buscados (los 4 jobs de release.yml con matriz de sistemas), criterios citados (1: canales ejecutable y linea; 2: primera-tarea.sh con tope 900 s; 3: instalar.md), 2 mutaciones (PATH sin limpiar en ubuntu-latest: rojo real en el run 49103824766; hash alterado: el canal ejecutable no deja nada)

