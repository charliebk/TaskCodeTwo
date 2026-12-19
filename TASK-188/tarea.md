---
formato: 2
id: "TASK-188"
titulo: "variantes reales GitLab y limite F2-13 (parte b de TASK-066d)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-188-variantes-reales-gitlab-y-limite-f2-13-p"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 786974
tokens_implementacion: 5243169
tokens_revision: 1242788
creado: "2026-12-13"
actualizado: "2026-12-13"
dependencias: ["TASK-066d"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Segunda mitad del troceo de TASK-066d (decision de Carlos 2026-12-13; taskctl no trocea una parte): agente_servicio en plataforma_gitlab_e2e.rs y el test equipo_real_contra_gitlab sobre el recorrido agente_git::equipo de TASK-066d; ## Resultado con el limite de F2-13. Plan de referencia: tareas de TASK-066d, planificacion/plan-final.md, Parte b.

## Criterios de aceptacion
- [x] cargo test -p tc2 --test plataforma_gitlab_e2e -- --ignored equipo_real_contra_gitlab: tres new simultaneos a la rama de estado de GitLab acaban con 3 IDs distintos publicados y la carrera observada
- [x] Identidad real en GitLab: asignado_a con el id y login de la persona del token; decidido_por agente y el commit de estado de la cuenta de servicio
- [x] El ## Resultado declara que F2-13 con tres usuarios reales de plataforma no queda probado (limite aceptado por Carlos)

## Resultado

Implementado (commit e2aa108d, solo tests): `plataforma_gitlab_e2e::equipo_real_contra_gitlab` (`#[ignore]`) sobre el recorrido `agente_git::equipo` de la TASK-066d, con la cuenta de servicio de GitLab como agente. Al arrancar borra `taskcodetwo/tareas` y asegura `.taskcode/personas.yml` en `develop`, que se escribio una vez el 2026-12-13 en `taskcodetwo-e2e/taskcodetwo-e2e-gitlab`. Arreglos 4D: `agente_servicio` sale de las dos copias, `Arnes::usuario` pasa a `Arnes::persona` (id y login) y `Arnes::commit` recibe el mensaje. `es_contencion` no hizo falta tocarlo: GitLab rechaza con mensajes que ya reconoce.

Verificacion:
- E2E real contra GitLab: `equipo_real_contra_gitlab` en verde dos de dos (51 s); el revisor lo repitio (50 s). Los otros cuatro E2E de GitLab (`persona_aprueba_mr_del_agente`, `review_abre_el_mr_del_agente_contra_develop`, `recorrido_contra_gitlab`, `puertas_reales_contra_gitlab`) pasaron con red. Dos de ellos chocaron primero con el limite de peticiones de gitlab.com (429) y pasaron al repetirlos 90 s despues.
- Suite local: `tc2` completa en verde (57 binarios) y clippy `--all-targets -D warnings` limpio.
- Mutaciones contra GitLab real, las dos en rojo:
  - Rechazo del push sin reintento: `new denegada`. Prueba que GitLab rechaza de verdad un push de la carrera.
  - Agente tomado como persona (la hizo el revisor): rojo en la fila `start`.
- Para lanzarlo: el token OAuth de persona de `glab` caduca; se refresca con `glab api user` antes de leerlo con `glab config get token`.

**Limite declarado (aceptado por Carlos en la TASK-066): F2-13 con tres usuarios reales de plataforma no queda probado.**
- Contra GitHub y GitLab reales hay una sola persona real; los tres clones empujan como el mismo agente.
- La logica con tres personas distintas la cubre `tests/equipo.rs`, con identidades de cache contra un remoto local.

Revision (ronda 1, aprobada con correcciones): MEN-1 aceptado. El literal del mensaje de `Arnes::commit` se repite en cuatro llamadas antiguas; es duplicacion sin efecto y el plan pedia el parametro.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T05:03:40Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T05:07:12Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T05:07:13Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T06:20:26Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T06:47:31Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T05:07:08Z | diseno | agente:a7ac672938708c228 | 34 | 63363 | 710190 | 13387 | 21 | 786974 | - | - |
| 2026-12-13T06:20:26Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 38 | 21457 | 5210354 | 11320 | 2 | 5243169 | - | - |
| 2026-12-13T06:25:38Z | revision | agente:aeccc0049f2372e27 | 28 | 99680 | 1135902 | 7178 | 2 | 1242788 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — e2aa108d
- 4D — e2aa108d: helper buscado (`agente_servicio` sale de las dos copias; `Arnes::usuario` pasa a `Arnes::persona`; `recorrido` y `EquipoReal` de la 066d reutilizados), usos buscados (los tres llamadores de `usuario`, los cinco de `Arnes::commit`, los dos de `TC2_E2E_GITLAB_TOKEN_AGENTE`), criterios citados (tres altas simultaneas, identidad real, limite F2-13), 1 test mutado contra GitLab real (rechazo sin reintento: rojo con `new denegada`)

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 100 min
- Paso de la hora: 100 min reales frente a 60 estimados
- Cierre (finish): 1309 s, de 2026-12-13T06:25:42Z a 2026-12-13T06:47:31Z
