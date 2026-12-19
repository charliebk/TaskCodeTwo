---
formato: 2
id: "TASK-062a"
titulo: "referencia generada y ayuda en el terminal (parte a de TASK-062)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 3238301
tokens_implementacion: 9681648
tokens_revision: 5919971
creado: "2026-11-14"
actualizado: "2026-12-08"
dependencias: ["TASK-028", "TASK-029", "TASK-030", "TASK-031", "TASK-032", "TASK-033", "TASK-034", "TASK-035", "TASK-054a", "TASK-054b", "TASK-055a", "TASK-055b", "TASK-055c", "TASK-056a", "TASK-056b", "TASK-056c", "TASK-057a", "TASK-057b", "TASK-079", "TASK-080", "TASK-081", "TASK-082", "TASK-083", "TASK-084"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-062 (F8-5 Guia de una pagina y referencia generada desde el codigo), partes TASK-062a, TASK-062b en la rama feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen.

Pasos 1 a 3 del enfoque, con los tests 3 a 5.

Objetivo de la tarea entera:

> Guía de una página y referencia generada desde el código
>
> Tarea F8-5 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F3-*, F7-*.

## Criterios de aceptacion

- [x] Cada `USO_*` del catalogo tiene su `QUE_*` en es y en, y la invariante de pareja lo comprueba
- [x] `docs/referencia.md` y `docs/referencia.en.md` coinciden byte a byte con `tc2::referencia::markdown` y un test de `cargo test` falla si derivan
- [x] Cada orden que lista la referencia existe en el binario (no da `ORDEN_DESCONOCIDA`)
- [x] `tc2 --help`, `tc2 -h` y `tc2 ayuda <orden>` salen con codigo 0 y muestran el texto generado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T17:53:17Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T18:11:57Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T18:12:06Z | start | automatico | persona | 0.22.0 |
| 2026-12-08T18:57:33Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T19:05:59Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T19:30:47Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-08T18:04:41Z | diseno | agente:aa41383e676ce0603,a2774394d528c08ce,a4a9856c1b8e485f1,aaf365eec527551a6,a73cdc7aa84b7c22f | 150 | 296291 | 2894808 | 47052 | 116 | 3238301 | - | - |
| 2026-12-08T18:57:33Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 112 | 83361 | 9565903 | 32272 | 3 | 9681648 | - | - |
| 2026-12-08T19:03:43Z | revision | agente:aead016240279b128 | 24 | 125467 | 1213030 | 8639 | 3 | 1347160 | 1 | rust-wasm-reviewer |
| 2026-12-08T19:03:43Z | revision | agente:a716c37d05122f35d | 34 | 120647 | 1660368 | 9376 | 3 | 1790425 | 1 | code-quality-reviewer |
| 2026-12-08T19:11:27Z | revision | agente:adb69046ba6b2617c | 32 | 98212 | 1300581 | 12713 | 2 | 1411538 | 2 | code-quality-reviewer |
| 2026-12-08T19:11:27Z | revision | agente:afd4f03888c0535bc | 32 | 96413 | 1264991 | 9412 | 2 | 1370848 | 2 | rust-wasm-reviewer |

## Autorrevision

- 4D — c161a40b: helper buscado (`catalogo::usos()` y `uso_global`, que pasa a usar `referencia::entradas`; no hay otro generador de ayuda), usos buscados (`catalogo::usos()` solo lo usaban `uso_global` y el test `usos_con_prefijo_y_sin_huecos`), criterios citados (QUE_* = criterio 1; deriva = criterio 2; orden existe = criterio 3; --help/-h/ayuda = criterio 4), 4 tests mutados (USO_GUARDAR cambiado sin regenerar, brazo `identidad` quitado del match, alias `--help` quitado, QUE_START borrado: los cuatro en rojo).
- Hueco aceptado por escrito (decision 4 del plan): no se comprueba que cada brazo del `match` de `ejecutar_en` tenga su `USO_*`; si el sentido referencia -> binario. Fuera de la referencia queda `estado --stdin` (entrada interna de la status line).
- Los textos del catalogo siguen la convencion ASCII sin tildes del resto del catalogo, tambien en `docs/referencia*.md`.
- La referencia no enlaza todavia a la guia: `docs/guia.md` llega en TASK-062b, y un enlace roto lo pararia `comprobar-repo.sh`.
- rust-wasm-reviewer — 25020ee7
- code-quality-reviewer — 25020ee7
- rust-wasm-reviewer — f75fd4a3
- code-quality-reviewer — f75fd4a3
- 4D ronda 2 — f75fd4a3: helper buscado (la lista sigue saliendo de `referencia::lista`; el test la contrasta con `entradas()` y una linea literal), usos buscados (el texto `USO` del catalogo `cli` solo lo usa `uso_global`; los tests que miran su prefijo siguen valiendo), criterios citados (IMP-1 y MEN-1 de calidad = criterio 4; MEN-2 y MEN-3 de rust = criterio 4), 2 tests mutados (`lista` con `x.uso` y `[nombre, ..]`: los dos en rojo).

## Resultado

- Implementado: un `QUE_*` (es y en) por cada uno de los 36 `USO_*` del catalogo, mas `USO_AYUDA`/`QUE_AYUDA`; `tc2::referencia` (funcion pura) genera `docs/referencia.md` y `docs/referencia.en.md` (37 ordenes), la lista de `tc2 ayuda` y el uso global; `tc2 ayuda [orden]` con `--help` y `-h` como alias; `eol=lf` en `.gitattributes` para los documentos generados.
- Evidencia: `cargo xtask verificar --perfil completa` en verde sobre c161a40b (build reproducible incluida); tras las correcciones, clippy, `--lib` (648), `--test cli` (6) y `--test referencia` (4) en verde. Criterio 1: test unitario `cada_uso_tiene_su_que_y_nombre_unico`; criterio 2: `referencia_publicada_es_la_generada`; criterio 3: `cada_orden_de_la_referencia_existe_en_el_binario`; criterio 4: `help_h_y_ayuda_dan_la_referencia`. Todos mutados en rojo.
- Revision: ronda 1, calidad pidio cambios (IMP-1, test de la lista tautologico) y 2 MENOR; rust aprobo con 3 MENOR. Corregidos IMP-1 y tres MENOR en f75fd4a3; ronda 2 (verificacion acotada) aprobada por los dos.
- Aceptado sin corregir: `tc2 <orden> --help` (p. ej. `tc2 plan --help`) no es ayuda; solo `tc2 --help`/`-h` y `tc2 ayuda <orden>` (criterio 4). `tc2 ayuda plan guardar` da uso: la ayuda explica la orden de primer nivel, y su uso ya muestra la subforma `plan guardar`.
- La comparacion de deriva normaliza `\r\n` antes de comparar, como el precedente del esquema; `.gitattributes` fija `eol=lf` para `docs/referencia*.md`.

## Duracion

- Estimada: 125 min
- Real (de la rama abierta al cierre con merge, sin pausas): 79 min
- Paso de la hora: 79 min reales frente a 125 estimados
- Cierre (finish): 1135 s, de 2026-12-08T19:11:52Z a 2026-12-08T19:30:47Z
