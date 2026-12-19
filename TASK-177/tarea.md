---
formato: 2
id: "TASK-177"
titulo: "medicion de la Regla 4D entre auditorias"
tipo: "feature"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-177-medicion-de-la-regla-4d-entre-auditorias"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 7481568
tokens_revision: 17714985
creado: "2026-12-02"
actualizado: "2026-12-10"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Criterio 8 de TASK-170, apartado: medir la evolucion de los hallazgos 4D entre auditorias.

## Criterios de aceptacion
- [x] una orden compara dos auditorias 4D y da por D los hallazgos nuevos, cerrados y abiertos
- [x] la salida tiene forma de linea y --json

## Resultado

- `tc2 hallazgos auditorias --anterior <md> --nueva <md>` compara dos auditorias 4D. Lee la primera tabla con columnas de ID, D (o Regla) y fichero, en los dos formatos reales. Da `nuevos`, `cerrados` y `abiertos`, en total y por D, en linea y con `--json`; si un fichero no tiene tabla, sale `rechazada motivo=sin-tabla`. El codigo esta en `crates/tc2/src/regla4d/auditoria.rs`.
- Emparejamiento (decision de Carlos): primero por ID citado. Una fila nueva que cita IDs anteriores los deja todos abiertos; su propio ID no cuenta como cita. Despues, por D y fichero sin linea.
- `abiertos` cuenta los hallazgos anteriores que siguen, asi que cerrados + abiertos = anterior.
- Con las dos auditorias reales: `anterior=116 nueva=114 nuevos=63 cerrados=63 abiertos=53`. Por D, nuevos/cerrados/abiertos: duplicacion 41/40/21, desviacion 8/2/12, diluvio 10/1/15, disfraz 4/20/5.

Revision:
- Ronda 1:
  - IMPORTANTES corregidos: una fila que cita varios IDs solo emparejaba uno (calidad), y el ID propio contaba como cita (rust).
  - MENORES corregidos: BOM, rutas `./` y de Windows, tests de uno a uno, D en el emparejamiento, fin de tabla, y fixture con nuevos distinto de cerrados.
  - Aceptados: no se adivinan las D mal escritas, y no se tiene en cuenta una `|` dentro de una celda (documentado).
- Ronda 2 (rust aprobada con correcciones; calidad aprobada):
  - corregidos: la ruta con texto tras la linea y el ID vacio;
  - aceptados: la ayuda no explica `abiertos` (lo explica el doc de `comparar`), y el emparejamiento voraz por orden cuando dos filas citan el mismo anterior (no pasa con los datos reales).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T01:22:41Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T01:23:35Z | approve | automatico | persona | 0.22.0 |
| 2026-12-10T01:23:36Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T01:55:57Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T02:15:20Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T03:15:45Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 59cb2ac6
- code-quality-reviewer — 59cb2ac6
- 4D — f055ffa6: el motivo de uso propio sigue el test de despacho 4D-97 (cada suborden con el suyo)
- 4D — 59cb2ac6: helper buscado (opciones, leer_entrada, uso y SUBORDENES de hallazgos/orden.rs; ninguna lectura previa de tablas de auditoria), usos buscados (informe::leer es el JSON del revisor, no sirve), criterios citados (C1-C2 en el plan), 6 tests mutados (6 mutantes muertos)
- rust-wasm-reviewer — 13355c93
- code-quality-reviewer — 13355c93
- 4D ronda 1 — 13355c93: usos buscados (comparar, leer y cita solo en auditoria.rs y la suborden auditorias), 4 tests nuevos y fixture ampliado, mutados (10 mutantes muertos)
- 4D menores — sha: e1f936b6: ruta_sin_linea y el ID vacio solo en leer, 2 tests mutados

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T01:55:57Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 52 | 29431 | 7433808 | 18277 | 1 | 7481568 | - | - |
| 2026-12-10T02:15:19Z | revision | agente:a72ba1353de0b58d3 | 122 | 144255 | 5835231 | 39436 | 13 | 6019044 | 1 | rust-wasm-reviewer |
| 2026-12-10T02:15:19Z | revision | agente:aedb2fe84c03c2182 | 32 | 96827 | 1273655 | 9067 | 3 | 1379581 | 1 | code-quality-reviewer |
| 2026-12-10T02:50:55Z | revision | agente:a1eb7e04addf26029 | 126 | 154329 | 7748858 | 42728 | 19 | 7946041 | 2 | rust-wasm-reviewer |
| 2026-12-10T02:50:55Z | revision | agente:a6037a998c84ffd4d | 46 | 124005 | 2217127 | 29141 | 1 | 2370319 | 2 | code-quality-reviewer |

## Verificacion ligera

- 2026-12-10T02:51:01Z: ronda 2; commit revisado aea55fd1ca8835635da2cce19dd0cb61fd569961; commit verificado e1f936b6db604fa700960f72f998795e6f66c409; ficheros: crates/tc2/src/regla4d/auditoria.rs; corregidos: MEN-8, MEN-1; pendientes: ninguno

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 112 min
- Paso de la hora: 112 min reales frente a 60 estimados
- Cierre (finish): 1469 s, de 2026-12-10T02:51:16Z a 2026-12-10T03:15:45Z
