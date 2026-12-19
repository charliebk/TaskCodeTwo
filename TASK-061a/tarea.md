---
formato: 2
id: "TASK-061a"
titulo: "operación espejo-tablero en el puerto y adaptador GitHub (parte a de TASK-061)"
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
tokens_diseno: 1561839
tokens_implementacion: 15195427
tokens_revision: 3074644
creado: "2026-11-14"
actualizado: "2026-12-08"
dependencias: ["TASK-032"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-061 (F8-4 Espejo opcional en issues de GitHub o GitLab), partes TASK-061a, TASK-061b, TASK-061c en la rama feature/task-061-f8-4-espejo-opcional-en-issues-de-github.

Método del trait con defecto `no-soportada`; `EscribeEspejo` y `espejo` en `operaciones.rs`; endpoints en `github.rs`; `Parcial`/`Doble` con `espejo_tablero`; adenda F1-13.

Objetivo de la tarea entera:

> Espejo opcional en issues de GitHub o GitLab de la rama de estado
>
> Tarea F8-4 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F3-5.

## Criterios de aceptacion

- [x] `operaciones::espejo` crea el issue si no hay, da `sin-cambios issue=N` con el mismo cuerpo y `ok issue=N actualizado=si` si cambia, sin un segundo `crear` (test `espejo_idempotente`)
- [x] El adaptador GitHub contra `Mock` da esa línea, sin el token en la salida, y sin persona no hace ninguna llamada (test `sin_persona_no_llama`)
- [x] `Parcial::espejo_tablero` es `inesperada`: ninguna otra orden la llama; adenda «F8-4, TASK-061» en F1-13; `cargo test` y `cargo clippy -- -D warnings` en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T11:25:12Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T11:51:00Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T11:51:01Z | start | automatico | persona | 0.22.0 |
| 2026-12-08T12:27:44Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T12:57:46Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-08T11:31:01Z | diseno | agente:aa804019a2009a128 | 46 | 103389 | 1438803 | 19601 | 36 | 1561839 | - | - |
| 2026-12-08T12:27:44Z | implementacion | sesion:f763db95-cdcd-4fb1-bf24-798fd92b9e5b | 132 | 229539 | 14928375 | 37381 | 22 | 15195427 | - | - |
| 2026-12-08T12:36:40Z | revision | agente:a403bce5e04d4f206 | 28 | 100823 | 1180247 | 7889 | 2 | 1288987 | 1 | rust-wasm-reviewer |
| 2026-12-08T12:36:40Z | revision | agente:aa31be33b7a59159a | 36 | 110941 | 1666012 | 8668 | 6 | 1785657 | 1 | code-quality-reviewer |

## Autorrevision

- code-quality-reviewer — aa081af3
- 4D — aa081af3: helper buscado (abrir_pr/AbrePr como forma, Conexion::leer_paginas/pedir/traducir/exigir_persona, Usuario::es_persona, uso, TITULO_NO_VALIDO), usos buscados (Metodo en http.rs, github.rs y gitlab.rs; Parcial/Doble), criterios citados (F8-4, RR-10, F1-1 alt. C, F1-6 tabla 2, F1-13), 10 tests mutados
- 4D menores — 3383a833: usos buscados (PERMISO_LEER_ISSUES y PERMISO_ESCRIBIR_ISSUES en github.rs; leer_paginas en el espejo), 1 test mutado (permiso de lectura cambiado: rojo)

## Verificacion ligera

- 2026-12-08T12:39:13Z: ronda 1; commit revisado 755991ab40c6ded3c2980dbe2a289655f08b8d9c; commit verificado 3383a833d47a1df835ddc2da4caf03af8e91811d; ficheros: crates/tc2/src/plataforma/operaciones.rs, crates/tc2/tests/plataforma.rs, docs/adr/F1-13-adaptador-de-plataforma.md; corregidos: MEN-1, MEN-2, MEN-3, MEN-4, MEN-5, MEN-6, MEN-2, MEN-3; pendientes: MEN-1

## Resultado

Implementado (48cff130, aa081af3, 3383a833):
- `Plataforma::espejo_tablero` con defecto `rechazada motivo=no-soportada` y texto es/en.
- `operaciones::espejo` y `EscribeEspejo`: valida sin llamar (titulo, marca `<!-- tc2:espejo-tablero -->`), exige la persona, solo cuentan issues con la marca y autor de `personas.yml`; crea (`ok issue=N`), `sin-cambios` (cuerpo igual salvo CRLF y blancos finales) o reescribe el de numero menor (`ok issue=N actualizado=si`), con `duplicados=M`.
- Adaptador GitHub: `GET /issues` paginado sin los PR, `POST /issues`, `PATCH /issues/{n}`, todo con el token de la persona (`issues:read`/`issues:write`); `Metodo::Patch` en el transporte.
- Dobles `Parcial`/`Doble` con `espejo_tablero` inesperada; adenda F8-4 en F1-13.
- Tests: 3 unitarios en `operaciones.rs` y 3 de integracion en `tests/plataforma.rs`; 11 mutantes propios en rojo; verificacion completa en verde (aa081af3).

Revision ronda 1 (rust-wasm-reviewer y code-quality-reviewer): aprobada con correcciones, 9 MENORES y ningun CRITICO ni IMPORTANTE.
- Corregidos: test de paginacion, `user: null` y 403 al leer y crear con su permiso; comentario de `abiertos`; adenda con la normalizacion CRLF.
- Aceptados y documentados en la adenda: la marca se busca como subcadena (un issue de una persona de la lista que la cite podria tomarse por el espejo) y un espejo cerrado a mano no se reabre, se crea otro.
- No corregido (backlog `revision/menores-pendientes.md`): MEN-1 de rust-wasm, ningun test fija la etiqueta `PATCH` de `Metodo::nombre` (solo etiqueta el registro; el transporte real si esta cubierto).
- La autorrevision de la ronda 1 no incluyo la linea de rust-wasm-reviewer (el clasificador lo anadio al pedir la revision).

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 67 min
- Paso de la hora: 67 min reales frente a 55 estimados
- Cierre (finish): 1083 s, de 2026-12-08T12:39:43Z a 2026-12-08T12:57:46Z
