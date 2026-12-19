---
formato: 2
id: "TASK-061b"
titulo: "adaptador GitLab (parte b de TASK-061)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-061-f8-4-espejo-opcional-en-issues-de-github"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 637983
tokens_implementacion: 6277593
tokens_revision: 1699040
creado: "2026-12-08"
actualizado: "2026-12-08"
dependencias: ["TASK-061a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-061 (F8-4 Espejo opcional en issues de GitHub o GitLab), partes TASK-061a, TASK-061b, TASK-061c en la rama feature/task-061-f8-4-espejo-opcional-en-issues-de-github.

Endpoints en `gitlab.rs` y la batería compartida.

## Criterios de aceptacion
- [x] GitHub y GitLab dan la misma línea byte a byte contra `Mock` en crear, sin cambios y actualizar (test `misma_linea_en_las_dos`)
- [x] Sin persona, GitLab tampoco hace ninguna llamada; `cargo test` y `cargo clippy -- -D warnings` en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T12:59:09Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T13:12:21Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T13:12:22Z | start | automatico | persona | 0.22.0 |
| 2026-12-08T13:41:09Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T14:06:31Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-08T13:06:00Z | diseno | agente:a68fb28a035a73e4a | 26 | 68725 | 555559 | 13673 | 26 | 637983 | - | - |
| 2026-12-08T13:41:09Z | implementacion | sesion:f763db95-cdcd-4fb1-bf24-798fd92b9e5b | 42 | 21378 | 6243504 | 12669 | 6 | 6277593 | - | - |
| 2026-12-08T13:46:16Z | revision | agente:aeffe927bbeffcf77 | 16 | 87845 | 556570 | 5462 | 1 | 649893 | 1 | rust-wasm-reviewer |
| 2026-12-08T13:46:16Z | revision | agente:a856fa338be298910 | 24 | 96584 | 945392 | 7147 | 1 | 1049147 | 1 | code-quality-reviewer |

## Autorrevision

- code-quality-reviewer — 817d013b
- 4D — 817d013b: helper buscado (operaciones::espejo y EscribeEspejo de 061a, UsuarioApi y From de gitlab.rs, Conexion::leer_paginas/pedir/traducir, exigir_persona, PERMISO_LECTURA/ESCRITURA), usos buscados (Endpoint de gitlab.rs, impl EscribeEspejo de github.rs, tests de plataforma_gitlab.rs), criterios citados (F8-4, RR-15, F1-13, decisiones D1-D3 del plan), 7 tests mutados
- 4D menores — e4567d46: usos buscados (PERMISO_ESCRITURA en crear y actualizar de gitlab.rs), 1 test mutado (permiso de lectura en actualizar: rojo)

## Verificacion ligera

- 2026-12-08T13:47:37Z: ronda 1; commit revisado 3eb42de1d0e4bb6afe163e07e2f9a5a156743d94; commit verificado e4567d4649c97445ea3131955ba30589d508cbfd; ficheros: crates/tc2/tests/plataforma_gitlab.rs, docs/adr/F1-13-adaptador-de-plataforma.md; corregidos: MEN-1, MEN-2, MEN-2; pendientes: MEN-1

## Resultado

Implementado (817d013b, e4567d46):
- `impl EscribeEspejo for GitLab`: `GET /projects/:id/issues?state=opened&per_page=100` paginado, `POST /issues` con `title` y `description`, `PUT /issues/:iid` con `description`, todo con el token de la persona; numero = `iid`, cuerpo = `description` (`null` como vacio), autor por `UsuarioApi`.
- `GitLab::espejo_tablero` delega en `operaciones::espejo`: la misma linea que GitHub byte a byte.
- Adenda F8-4 de F1-13: fila de la tabla y vineta GitLab (endpoints comprobados en la documentacion el 2026-12-08, contra el mock y no contra GitLab real).
- Tests en `plataforma_gitlab.rs`: `misma_linea_en_las_dos`, `espejo_tablero_gitlab_pagina_y_errores` (pagina 2, `description: null`, 403 en GET, POST y PUT con su permiso, sin token) y `espejo_tablero_gitlab_sin_persona_no_llama`; 8 mutantes propios en rojo; verificacion completa en verde (817d013b).
- Decisiones de la persona: se conserva el defecto `no-soportada` del trait (D1); se reutiliza `PERMISO_ESCRITURA` (D2); el test cruzado va en `plataforma_gitlab.rs` (D3).

Revision ronda 1 (rust-wasm-reviewer y code-quality-reviewer): aprobada por los dos, 4 MENORES.
- Corregidos: 403 al editar (`PUT`) en el test de errores (la actualizacion ya no depende de un solo test); la adenda dice lo que sigue sin comprobar en GitLab real (rol minimo, limite de tamano, issues confidenciales o de tipo incident/task).
- Aceptado (D2): el permiso de escritura pide `api` y Developer, de mas para issues.
- No corregido (backlog `revision/menores-pendientes.md`): el reformateo de `rustfmt` de dos variantes del enum `Endpoint`; deshacerlo romperia `cargo fmt`.
- La autorrevision no incluyo la linea de rust-wasm-reviewer (el clasificador lo anadio al pedir la revision).

## Duracion

- Estimada: 40 min
- Real (de la rama abierta al cierre con merge, sin pausas): 54 min
- Cierre (finish): 1114 s, de 2026-12-08T13:47:57Z a 2026-12-08T14:06:31Z
