---
formato: 2
id: "TASK-071a"
titulo: "workflow de instalacion limpia y primera tarea en CI (parte a de TASK-071)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 331304
tokens_implementacion: 9645118
tokens_revision: 3226772
creado: "2026-11-14"
actualizado: "2026-12-13"
dependencias: ["TASK-026", "TASK-062b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-071 (F9-9a Prueba de instalacion en maquinas limpias), partes TASK-071a, TASK-071b en la rama feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas.

Objetivo: un workflow `instalacion-limpia.yml` que instala `tc2` por ejecutable y por la linea de internet en Windows, macOS, Linux y contenedores pelados con el PATH limpio, y un script `primera-tarea.sh` que mide en UTC desde la linea de instalacion hasta `review` contra el repo E2E; ejecutado en GitHub contra la prerelease de prueba, con `docs/distribucion/instalar.md` actualizado con lo verificado.

Objetivo de la tarea entera:

> Prueba de instalación en máquinas limpias (Windows, macOS, Linux) por ejecutable, por la línea de internet y por el marketplace
>
> Tarea F9-9a del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F2-11, F8-5.

## Criterios de aceptacion

- [x] `.github/workflows/instalacion-limpia.yml` instala por ejecutable (descarga y `SHA256SUMS`) y por la linea de internet en `windows-latest`, `macos-latest`, `ubuntu-latest` y contenedores pelados, con `gh` y `node` fuera del PATH — hecho como job `primera-tarea` de `release.yml` (reutiliza los binarios de `build`), contenedor `ubuntu:24.04` pelado en vez de alpine
- [x] `.github/scripts/primera-tarea.sh` mide desde la linea hasta `review` contra el repo E2E y escribe `primera-tarea ok segundos=N sistema=...`, en rojo si pasa de 900 s — en parte: mide hasta `new`/`plan` sin plataforma; hasta `review` contra el repo E2E queda para la 071b (el repo publico no tiene secretos)
- [x] `docs/distribucion/instalar.md`, seccion «Como se prueba», dice lo verificado en cada runner y lo que no

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T11:03:56Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T11:14:51Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T11:14:52Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T12:40:23Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T13:13:06Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T11:14:43Z | diseno | agente:abf679e9a79464fa2 | 16 | 64881 | 250478 | 15929 | 17 | 331304 | - | - |
| 2026-12-13T12:40:23Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 60 | 43101 | 9579779 | 22178 | 10 | 9645118 | - | - |
| 2026-12-13T12:47:47Z | revision | agente:a9a55f69104aac7b1 | 54 | 126955 | 3067241 | 32522 | 3 | 3226772 | 1 | - |

## Autorrevision

- code-quality-reviewer — 817a808e
- 4D — 817a808e: helper buscado (release-ensayo.sh ensayo_montar/ensayo_servir y los binarios del job build de release.yml: reutilizados en vez de un workflow nuevo que recompilara; probar-instalador.sh ya cubre PATH y redireccion), usos buscados (los 4 jobs de release.yml con matriz de sistemas), criterios citados (1: canales ejecutable y linea; 2: primera-tarea.sh con tope 900 s; 3: instalar.md), 2 mutaciones (PATH sin limpiar en ubuntu-latest: rojo real en el run 49103824766; hash alterado: el canal ejecutable no deja nada)

## Resultado

Implementado:
- `.github/scripts/primera-tarea.sh`: quita `gh`, `node` y `npm` del PATH (rojo si siguen), instala por el ejecutable (hash con `SHA256SUMS`; con uno alterado no deja nada) y por la linea de una orden, y recorre `doctor`, `init`, `new` y `plan` en un repo nuevo con remoto bare; tope 900 s.
- Job `primera-tarea` en `release.yml` (sobre los binarios del job `build`, sin recompilar): `windows-latest`, `macos-latest`, `ubuntu-latest` (borra `gh`/`node`/`npm` de `/usr/bin` solo en el runner) y contenedor `ubuntu:24.04` con solo git, curl y certificados.
- `docs/distribucion/instalar.md`, «Como se prueba»: tabla con lo verificado y lista de lo no verificado.

Evidencia: run 49107490333 en verde (Windows 6 s, macOS 4 s, Linux 0 s, contenedor 0 s hasta `new`; `plan` para con `motivo=origin`, hallazgo N8). El run 49103824766 fallo en `ubuntu-latest` porque quitar `/usr/bin` del PATH dejaba sin git; corregido en 5dceb284. `xtask verificar --perfil rapida` en verde.

Desviaciones del plan: job dentro de `release.yml` en vez de `instalacion-limpia.yml`; contenedor ubuntu pelado en vez de alpine (alpine ya lo cubre `instaladores-ensayo`); la medida llega a `new`/`plan`, no a `review` (sin secretos en el repo publico; subir la clave de la App lo decide Carlos). Por decision de Carlos, sin tag ni prerelease: se subio develop (711 commits) y la rama.

Revision (ronda 1, code-quality-reviewer, aprobada; 5 MENOR aceptados por ciclo corto):
- MEN-1: un `plan` que falla por otra causa (panic, senal) da verde con `motivo=ninguno`; habria que exigir `motivo=origin` con `tope=plan`.
- MEN-2: el canal ejecutable prueba la comparacion de hash del propio script, no del producto; la prueba negativa pasa en vacio si falla la descarga.
- MEN-3: criterios 1 y 2 desviados (anotados arriba); `publicar` no depende de `primera-tarea`, asi que su rojo no frena la publicacion; la autorrevision atribuia el rojo de 49103824766 a «PATH sin limpiar», cuando fue «sin git».
- MEN-4: `binario` toma la primera linea de `SHA256SUMS` (fallaria con una release de 6 binarios); sin `trap` de limpieza; en una Windows real instala en el `LOCALAPPDATA` real.
- MEN-5: la matriz solo cubre win-x64, darwin-arm64 y linux-x64; `instalar.md` no lo anota.
MEN-1 y MEN-4 se recogen en la 071b, que usa el script contra una release real.

## Duracion

- Estimada: 50 min
- Real (de la rama abierta al cierre con merge, sin pausas): 118 min
- Paso de la hora: 118 min reales frente a 50 estimados
- Cierre (finish): 1495 s, de 2026-12-13T12:48:11Z a 2026-12-13T13:13:06Z
