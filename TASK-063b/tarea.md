---
formato: 2
id: "TASK-063b"
titulo: "bloques de adopcion (uso, hecho a mano, sin clasificar) (parte b de TASK-063)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-063-f9-1-taskctl-actualizar-simular"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 623419
tokens_implementacion: 10927069
tokens_revision: 9882431
creado: "2026-12-10"
actualizado: "2026-12-10"
dependencias: ["TASK-063a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-063 (F9-1 taskctl actualizar --simular), partes TASK-063a, TASK-063b en la rama feature/task-063-f9-1-taskctl-actualizar-simular.

Los bloques de uso de campos (F1-9), hecho a mano (F1-11) y lo que nombra TaskCode sin clasificar, medidos en la copia de OpenDockTrading. Completa el informe de F9-1. Unos 35 min.

## Criterios de aceptacion
- [x] El informe incluye el bloque «uso»: los campos de F1-9 con tareas fuera del valor por defecto, calculado de las tareas leidas
- [x] El bloque «hecho a mano» lista las practicas con `fichero:lineas` y su `cubierto_por` o su accion segun F1-11, y los ficheros que nombran taskctl o TaskCode sin clasificar
- [x] Las cifras de la copia de OpenDockTrading son comparables a las del ADR: 96 tareas, 2 a `descartada`, 192 claves retiradas, 91/973 con la 2.0.0 prevista (sin la 2.0: 0/1064)

## Resultado

Implementado (`crates/tc2/src/migrar/adopcion.rs`, nuevo; `migrar.rs`; catalogo `actualizar.rs`):
- `tc2 actualizar --simular [--inventario <fichero>]` añade al plan tres bloques.
- **Uso (F1-9):** una linea `clase=uso` por cada uno de los 22 campos, con las tareas de formato 1 fuera del defecto de la 0.16. El criterio es el del PoC; `rama` se compara con la que deriva la 0.16 (`slug_016`, criterio del PoC de F1-9).
- **Hecho a mano (F1-11 y F1-12 punto 8):** sale del inventario YAML fuera del repo (decision de Carlos). Hay una linea por practica con `decision` (sin 2.0) y `con-2.0` (la 2.0.0 prevista), `cubierto-por` y `lineas de total`, mas el resto propio. Sin inventario sale `decision=sin-inventario`. Un inventario que no casa con el commit, o vacio, da `error motivo=inventario`.
- **Sin clasificar:** los ficheros fuera de `tareas/` que nombran `taskctl` (como palabra), `TaskCode` o `taskcode`, sin los del inventario ni la config.
- La linea final añade `retiran`, `quedan`, `retiran-2.0`, `quedan-2.0`, `huecos-bloqueantes`, `nombran` y `sin-clasificar`.

Evidencia (C3), en la copia de OpenDockTrading (8141a08), con el inventario de las 7 practicas del PoC de TASK-013, fuera del repo en `pruebas-claude`:
- **Resultado:** `tareas=96 descartadas=2 claves-retiradas=192 retiran=0 quedan=1064 retiran-2.0=91 quedan-2.0=973 huecos-bloqueantes=76 nombran=18 sin-clasificar=15`, igual que el ADR.
- **Uso:** coincide campo a campo con el log del PoC de F1-12, mas `rama=3` como en F1-9. Hay 8 campos sin uso.
- **Diferencia con la tabla de F1-9:** `tokens_implementacion` y `tokens_revision` dan 42 y 44 frente a 41 y 43. F1-9 se midio sobre otro commit; el PoC de F1-12 da 42 y 44.
- **Copia y tiempos:** la copia no cambia (0 ficheros) y el revisor lo reprodujo. ToolsaWeb, sin inventario: 441 tareas, 25 ficheros que nombran TaskCode y 24 sin clasificar, en 6,9 s (lee todos los ficheros del commit).

Revision, ronda 1. Los dos revisores revisaron 35e815ad. La peticion nombraba 9588526, con la guarda de i18n en rojo, porque lance `review` sin esperar a la verificacion (error mio); no se reviso ese commit.
- Rust: aprobada con correcciones. MEN-1 (CRLF sin test) y MEN-4 (inventario vacio), corregidos. Aceptados: MEN-2 (solapes, paridad con el PoC), MEN-3 (`--inventario --simular`) y MEN-5 (lee todos los ficheros; medido).
- Calidad: aprobada. MEN-1..5 corregidos (tests de sustitucion, errores del inventario, espacios y tramos, `en=`, los 22 campos, y mensajes con la forma correcta). MEN-6 (fixture compleja), aceptado.
- Cierre con `--aceptar-sin-revisar` por decision de Carlos: taskctl veia el cambio de 35e815ad en `migrar.rs` como posterior al commit de la peticion, aunque los revisores lo revisaron. Despues solo hay correcciones de MENORES, con sus mutantes muertos.

No corregido: MEN-2, MEN-3 y MEN-5 de Rust y MEN-6 de calidad (ver arriba).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T18:40:15Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T18:46:49Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T18:46:50Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T19:03:48Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T20:50:04Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T18:46:38Z | diseno | agente:a0daace3068200da5 | 24 | 72729 | 532236 | 18430 | 34 | 623419 | - | - |
| 2026-12-10T19:03:48Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 96 | 87591 | 10798922 | 40460 | 6 | 10927069 | - | - |
| 2026-12-10T20:21:29Z | revision | agente:ac502cc3c5b254e69 | 126 | 323845 | 7664293 | 22563 | 6 | 8010827 | 1 | rust-wasm-reviewer |
| 2026-12-10T20:21:29Z | revision | agente:a51f83afce058c3e1 | 38 | 115633 | 1745216 | 10717 | 2 | 1871604 | 1 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — f82f8908
- code-quality-reviewer — f82f8908
- 4D — f82f8908: helper buscado (Accion/LineaAccion, Vista::leer_varios, yaml::partir, CLAVES_V1, tarea::texto::plegar, crate::yaml::opciones; no habia calculo de uso ni inventario en crates/), usos buscados (planificar y leer_opciones de migrar; slug de la 2.0 no vale para la rama de la 0.16), criterios citados (C1 uso, C2 hecho a mano y sin clasificar, C3 cifras de OpenDockTrading), 13 tests mutados
- 4D menores — 7cbee0f2: helper buscado (catalogo actualizar para INVENTARIO_VACIO; tarea_defecto y repo_adopcion en tests), usos buscados (leer_inventario y hecho_a_mano en migrar), criterios citados (MEN-1 y MEN-4 de rust-wasm; MEN-1..5 de code-quality), 8 tests mutados

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 123 min
- Paso de la hora: 123 min reales frente a 45 estimados
- Cierre (finish): 1312 s, de 2026-12-10T20:28:12Z a 2026-12-10T20:50:04Z

## Codigo integrado sin revisar

- 2026-12-10T20:28:12Z: taskctl finish --aceptar-sin-revisar; integrado sin revisar ni verificacion ligera el codigo de 9588526..feature/task-063-f9-1-taskctl-actualizar-simular (ronda 1): crates/tc2/src/i18n/catalogo/actualizar.rs, crates/tc2/src/migrar.rs, crates/tc2/src/migrar/adopcion.rs, crates/tc2/tests/actualizar_proyecto.rs
