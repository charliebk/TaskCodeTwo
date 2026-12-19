---
formato: 2
id: "TASK-183"
titulo: "unificar los comparadores de globs"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-183-unificar-los-comparadores-de-globs"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 1139981
tokens_revision: 6477655
creado: "2026-12-02"
actualizado: "2026-12-10"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

seleccion, carril y confianza tienen cada uno su comparador de globs.

## Criterios de aceptacion
- [x] un unico comparador de globs lo usan seleccion, carril y confianza
- [x] los tests de los tres modulos siguen en verde

## Resultado

- `crate::glob` es el unico comparador de globs:
  - `compilar(glob, Mayusculas)`: quita los `./`, `*` no cruza `/`, y las mayusculas siguen el sistema o se ignoran siempre;
  - `casa_alguno`: un glob que no compila casa con todo (falla cerrado).
- Quien lo usa:
  - confianza, `config::validar`, carril y `revision::operacion`, con `SegunSistema`, como antes;
  - seleccion, con `Iguales` (F1-15 decision 3). Su `GlobSet` propio desaparece.
- `confianza::cierre::compilar_glob` se movio al modulo, y la closure repetida de carril y operacion paso a `casa_alguno`.
- Unica diferencia de comportamiento, declarada en el plan: un patron de revisora con `./` delante ahora casa.

Revision (una ronda, aprobada):
- Sin CRITICOS ni IMPORTANTES.
- Comparacion entre binarios: con el catalogo real, identica en 40 rutas de 40; con un catalogo sintetico, solo cambian los dos casos del `./` declarado.
- MENORES:
  - MEN-1 (faltaba el test del glob invalido de `rutas_carril`): corregido, con su mutante muerto.
  - MEN-2: aceptado, el hueco en `dominios` es anterior a esta tarea.
  - MEN-3: aceptado, el `./` lo fija el test del comparador comun.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T10:24:51Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T10:25:40Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T10:25:42Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T11:07:04Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T12:38:34Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 0870972e
- 4D — 0870972e: helper buscado (confianza::cierre::compilar_glob movido a crate::glob::compilar, no copiado), usos buscados (compilar_glob, GlobBuilder, GlobSet e is_none_or de globs en src y tests: confianza, validar, carril, revision::operacion y seleccion con dominios), criterios citados (TASK-183), 4 tests mutados
- 4D menores — 4688e787: helper buscado (crate::glob::casa_alguno, sin cambios), usos buscados (minimo de carril), criterios citados (MEN-1 de la ronda 1), 1 test mutado (M9 muere)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T11:07:04Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 10 | 9277 | 1124674 | 6020 | 0 | 1139981 | - | - |
| 2026-12-10T12:13:41Z | revision | agente:a9738cc928fc7ec77 | 112 | 144452 | 6305505 | 27586 | 12 | 6477655 | 1 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-12-10T12:13:42Z: ronda 1; commit revisado 1cc7d20706b83e4bd231011965b2e5827dbc3d1a; commit verificado 4688e787be0f07b8a3f04c58a0e915e60982c58c; ficheros: crates/tc2/src/carril.rs; corregidos: MEN-1; pendientes: ninguno

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 133 min
- Paso de la hora: 133 min reales frente a 45 estimados
- Cierre (finish): 1464 s, de 2026-12-10T12:14:10Z a 2026-12-10T12:38:34Z
