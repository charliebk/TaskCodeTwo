---
formato: 2
id: "TASK-180a"
titulo: "tc2 carril y workflow que publica el check carril (parte a de TASK-180)"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-180-publicar-el-check-carril-en-ci"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 11142793
tokens_revision: 5896011
creado: "2026-12-02"
actualizado: "2026-12-09"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-180 (publicar el check carril en CI), partes TASK-180a, TASK-180b en la rama fix/task-180-publicar-el-check-carril-en-ci.

Orden `tc2 carril --rutas <f> [--nul] [--tarea <id>] [--json]` que da el
carril efectivo con `carril::minimo` (rutas y politica de la base) y el carril
de la tarea (`seleccion::orden::de_tarea`), con la linea `carril carril=<c>
minimo=<m> declarado=<d>`; una politica de la base invalida falla cerrado.
Workflow reutilizable `.github/workflows/carril.yml` (llamado desde
`pull_request_target`, saca la base, nunca ejecuta el head: lo trae como
dato para el diff) que compila tc2 a la version del workflow, corre la orden
y publica el check-run `carril` con `GITHUB_TOKEN` (App de Actions, como
espera `puertas.rs`): `success` con el carril en el resumen, `failure` si la
orden falla. Uso documentado en la cabecera del workflow y en la guia.

Objetivo de la tarea entera:

> main y develop exigen el check carril pero ningun workflow lo publica: tc2 finish y tc2 release se quedan en esperando (aviso de TASK-056).

## Criterios de aceptacion

- [x] un workflow publica el check carril en cada PR contra develop y main
- [x] tc2 finish de un PR con el carril verde no se queda en esperando por ese check

## Resultado

Hecho: orden `tc2 carril [--json] --rutas <f|-> [--nul] [--tarea TASK-NNN]` (`seleccion/carril.rs`). Da el carril efectivo: el mayor entre el minimo por las rutas (`carril::minimo` con la politica de `origin/develop`) y el de la tarea (`de_tarea`; de una tarea troceada, el mayor de sus partes, que comparten su rama). Sin nada, funcionalidad. Una politica de la base que no vale, o una ruta con `..`, fallan cerrado (`rechazada`). La lectura de rutas y de la tarea se extrajo de `revisoras` (`rutas_de`, `tarea_de_estado`) en vez de copiarla.

El workflow reutilizable `.github/workflows/carril.yml` tiene dos jobs:
- `calcular`: solo lectura; saca la base y tc2, el head solo como dato, y corre `tc2 carril`.
- `publicar`: `checks: write`, sin checkout. Publica el check-run `carril` con `GITHUB_TOKEN`, la App de Actions que espera `puertas.rs`. Sale en verde con el carril en el titulo, o en rojo si no hay carril, si `calcular` cae o si la rama nombra una tarea que no se lee.

Hay perfil de lint `CARRIL` y tests que ejecutan los `run:` con `git`, `tc2` y `gh` de pega. La guia es `docs/ci/carril.md` e incluye el llamador `pull_request_target`. C2: `carril` verde de la App 15368 deja `estado-puertas` en ok, y sin el, `falta=carril`.

Decisiones de Carlos (2026-12-09):
- TASK-180 se trocea: 180a publica el check y 180b impondra las puertas del carril.
- El llamador de TaskCodeTwo va con la migracion de su config a la 2.0, porque hoy tc2 la rechaza y `develop` no tiene rulesets. El criterio C1 queda cubierto por el reutilizable que llaman los proyectos. Anotado en TASK-180b.

Revision:
- Ronda 1 (rust-wasm y code-quality), con cambios.
  - Corregidos: el test solo miraba la forma (mutantes de rojo y verde vivos) y el lint no vetaba `needs.` ni `steps.` en `run:`.
  - Menores corregidos: delimitador aleatorio en `GITHUB_OUTPUT`, una tarea de la rama sin leer da rojo, test de usos y la politica de `origin/develop` documentada.
  - Aceptados: el llamador de este repo (IMP, por decision de Carlos), la copia del paso que resuelve la version del reutilizable (el lint no admite acciones compuestas) y el parseo corto de tres opciones compartido con `revisoras`.
- Ronda 2 (verificacion acotada): aprobada.
  - Menores corregidos: mutacion del veto de `steps.`, test del delimitador aleatorio y mensaje obsoleto.
  - Corregido tambien: una tarea troceada daba rojo, porque sus partes comparten la rama del padre.

Limites:
- Sin E2E en GitHub real: tests locales, el mock de la API y los `run:` ejecutados con dobles.
- GitLab queda fuera.
- El veto del lint es por texto (`toJSON(needs)` lo esquivaria).
- Las opciones del `git diff` y `fetch-depth` solo se ven contra un repo real.

Tropiezo durante la tarea: un `git checkout` de los mutantes deshizo cambios sin commitear y un commit intermedio quedo con el test en rojo. Se detecto y se reaplico; desde entonces se commitea antes de mutar.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T20:39:48Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T20:42:13Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T20:42:14Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T21:16:00Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T22:18:55Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T23:04:14Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — b19216a4
- code-quality-reviewer — b19216a4
- 4D — b19216a4: helper buscado (carril::minimo y efectivo, seleccion::orden::de_tarea; la lectura de rutas y de la tarea de revisoras extraida a rutas_de y tarea_de_estado en vez de copiarla; config::de_base_o_suelo para fallar cerrado; el patron de revision-ia.yml para el workflow), usos buscados (revisoras usa los dos helpers extraidos; el check carril lo exige puertas.rs con la App 15368, la que publica GITHUB_TOKEN), criterios citados (C1 en tests/carril.rs y el lint de carril.yml, C2 en carril_verde_de_actions_no_deja_esperando), 3 tests mutados (8 mutantes muertos)
- rust-wasm-reviewer — 3e879095
- code-quality-reviewer — 3e879095
- 4D ronda 1 — 3e879095: usos buscados (el veto de needs./steps. en run vale para todo perfil con sin_head: revision-ia y carril siguen pasando el lint; run_del_paso y bash ya existian para ejecutar run: en tests; los usos de tc2 carril), 3 tests mutados (7 mutantes muertos)
- 4D menores — fbd4a2ca: usos buscados (declarado_de solo lo usa paso de carril; el troceo comparte rama en taskctl trocear; el veto de steps. vale para todo perfil con sin_head), 2 tests mutados (5 mutantes muertos)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T21:16:00Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 94 | 68507 | 11040587 | 33605 | 1 | 11142793 | - | - |
| 2026-12-09T22:17:48Z | revision | agente:adbf2ed8fb726a8e2 | 32 | 120702 | 1550926 | 13488 | 5 | 1685148 | 1 | rust-wasm-reviewer |
| 2026-12-09T22:17:48Z | revision | agente:a5b3895bc3954403a | 46 | 113743 | 2110738 | 17188 | 2 | 2241715 | 1 | code-quality-reviewer |
| 2026-12-09T22:39:21Z | revision | agente:a4bb2b6dac7554d30 | 26 | 95392 | 1026282 | 8118 | 1 | 1129818 | 2 | rust-wasm-reviewer |
| 2026-12-09T22:39:21Z | revision | agente:a3d7e2ec1e8b4074f | 20 | 93116 | 739573 | 6621 | 1 | 839330 | 2 | code-quality-reviewer |

## Verificacion ligera

- 2026-12-09T22:39:31Z: ronda 2; commit revisado 717b79c0aa019978c61b0d8126fc8960ea8b03bd; commit verificado fbd4a2ca69ce98a803f9fb075e1e13629bebc72a; ficheros: .github/workflows/carril.yml, crates/tc2/src/seleccion/carril.rs, crates/tc2/tests/carril.rs, xtask/src/workflows.rs; corregidos: MEN-N1, MEN-N2, MEN-N3, MEN-1, MEN-2; pendientes: ninguno

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 142 min
- Paso de la hora: 142 min reales frente a 60 estimados
- Cierre (finish): 1455 s, de 2026-12-09T22:39:59Z a 2026-12-09T23:04:14Z
