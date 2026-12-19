---
formato: 2
id: "TASK-055b"
titulo: "Regla 4D en las instrucciones de la revisora y en el informe (parte b de TASK-055)"
tipo: "feature"
sprint: 7
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1309652
tokens_implementacion: 12637734
tokens_revision: 5758894
creado: "2026-12-02"
actualizado: "2026-12-02"
dependencias: ["TASK-055a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-055 (F7-2 Resultado obligatorio en cada tarea), partes TASK-055a, TASK-055b, TASK-055c en la rama feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea.

Entrega: las instrucciones del revisor IA describen las cuatro D, cada hallazgo puede llevar su D en el contrato `hallazgos` y el informe de la tarea escribe la seccion `## Regla 4D`.

## Criterios de aceptacion
- [x] `tc2 hallazgos instrucciones` (y `prompt::componer`) describe las cuatro D con un ejemplo cada una y clasifica como IMPORTANTE la duplicacion y el disfraz reales (test sobre `instrucciones()` que recorre `Regla4d::TODAS`)
- [x] El hallazgo admite `regla_4d` opcional con los cuatro valores; `esquemas/hallazgos.schema.json` y `EJEMPLO` lo recogen, el test esquema/ejemplo sigue en verde y un valor desconocido se rechaza
- [x] `InformeTarea::markdown()` escribe `## Regla 4D` con una linea por D (`- Duplicacion: <ids abiertos>` o `cumple`), con test de un abierto de duplicacion y un cerrado de disfraz
- [x] `cargo xtask verificar --perfil rapida` en verde

## Resultado

- Hecho: en `crates/tc2/src/hallazgos/mod.rs`, enum `Regla4d` (duplicacion, desviacion, diluvio, disfraz) con el molde de `Clase` y una ficha por D (nombre, definicion, ejemplo, severidad minima: IMPORTANTE duplicacion y disfraz, MENOR desviacion y diluvio); campo opcional `regla_4d` en `Cabecera` y `Aceptado` (valor desconocido = `hallazgo-invalido`); `instrucciones()` (y por tanto `prompt::componer` y `tc2 hallazgos instrucciones`) describe las cuatro D con su ejemplo; EJEMPLO con un H3 IMPORTANTE de duplicacion; `InformeTarea::markdown()` termina con `## Regla 4D` (una linea por D con los ids abiertos escapados por `plano`, o `cumple`) y `regla_4d_completa(seccion)` la valida para TASK-055c. Esquema `crates/tc2/esquemas/hallazgos.schema.json` y `docs/ci/revision-ia.md` al dia; `VERSION` sigue en 3 (campo aditivo y opcional).
- Evidencia: tests `las_instrucciones_describen_la_regla_4d`, `regla_4d_desconocida_se_rechaza`, `el_informe_escribe_la_regla_4d`, extensiones de `las_instrucciones_salen_del_validador`, `el_esquema_y_el_codigo_dicen_lo_mismo` e INY-14 en `tests/inyeccion.rs`; `cargo xtask verificar --perfil rapida` en verde; 12 mutantes del implementador (11 en rojo y 1 equivalente, quitado del codigo) y 3 de la correccion, en rojo.
- Revision: ronda 1 cambios-solicitados (Rust IMP-1: el escape de los ids de la seccion no tenia test; corregido) y aprobada (calidad). Corregidos tambien MEN-1 Rust (separador de varios ids) y MEN-1 calidad (opcionalidad de `regla_4d` en el esquema). Aceptado sin corregir: MEN-2 calidad (`regla_4d: null` se lee como ausente y el esquema solo admite las cuatro cadenas; divergencia declarada). Nota de la ronda 2: el id hostil de INY-14 (`I1|x`) cubre el escape del `|`, no el de `@`, `<` o saltos de linea (los cubre `plano` en otros tests del modulo `dato`).
- Riesgo aceptado: un tc2 local anterior no lee un `raw_details` con `regla_4d` (`deny_unknown_fields`); se resuelve con `tc2 actualizar`.

## Autorrevision

- rust-wasm-reviewer — 5f2fb162
- code-quality-reviewer — 5f2fb162
- 4D — 5f2fb162: helper buscado (molde Clase TODAS/texto, bucle de instrucciones, Severidad::texto, plano, AceptadoDe::abierto, motivo hallazgo-invalido; en tests abierto, EV_BORDE, BORDE, una, diff, ESQUEMA); usos buscados (tests de integracion que dependian del EJEMPLO o del informe: tests/hallazgos.rs aceptados=3 y tests/inyeccion.rs con el titulo `## Regla 4D`); criterios citados (C1 a C5 de la parte b); 12 tests mutados, 11 en rojo y 1 equivalente (serde(default) en Cabecera, quitado del codigo)
- Divergencias: severidad_minima es campo de Ficha4d; Cabecera sin serde(default) (equivalente); H3 anclado en un fichero nuevo del diff (src/promedio.rs) para no mover las lineas fijadas por otro test; `regla_4d: null` se acepta como ausente.

- rust-wasm-reviewer — 517db576
- code-quality-reviewer — 517db576
- 4D ronda 1 — 517db576: usos buscados (todos los consumidores de markdown(): revision/guardar.rs e INY-14; el required del esquema); 3 tests mutados (sin plano, separador de ids, regla_4d obligatoria en el esquema), los 3 en rojo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T04:10:01Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T04:15:06Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T04:15:08Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T04:57:27Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T05:15:59Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T05:47:21Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T04:15:05Z | diseno | agente:a6733d72ed2c228f7 | 48 | 74478 | 1218971 | 16155 | 36 | 1309652 | - | - |
| 2026-12-02T04:57:27Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 18 | 17356 | 3485406 | 4682 | 0 | 3507462 | - | - |
| 2026-12-02T04:57:27Z | implementacion | agente:ac4fbca2ea95b2309 | 120 | 181065 | 8915245 | 33842 | 21 | 9130272 | - | - |
| 2026-12-02T05:07:40Z | revision | agente:a2b5e4dde5e96cd47 | 48 | 143654 | 2825892 | 21399 | 5 | 2990993 | 1 | rust-wasm-reviewer |
| 2026-12-02T05:07:40Z | revision | agente:a6f0452ffc94c879f | 28 | 117827 | 1357801 | 7569 | 5 | 1483225 | 1 | code-quality-reviewer |
| 2026-12-02T05:20:39Z | revision | agente:a76c314d5e951a590 | 26 | 110936 | 1161117 | 12597 | 4 | 1284676 | 2 | rust-wasm-reviewer |

## Revisores no relanzados

- ronda 2: code-quality-reviewer - solo tenia hallazgos MENOR pendientes y la correccion no toca sus ficheros

## Duracion

- Estimada: 100 min
- Real (de la rama abierta al cierre con merge, sin pausas): 92 min
- Paso de la hora: 92 min reales frente a 100 estimados
- Cierre (finish): 1595 s, de 2026-12-02T05:20:46Z a 2026-12-02T05:47:21Z
