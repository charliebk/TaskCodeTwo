---
formato: 2
id: "TASK-060a"
titulo: "informe por versión frente a la anterior y auditorías (parte a de TASK-060)"
tipo: "feature"
sprint: 8
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-060-f8-3-ciclo-de-iteracion"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1449814
tokens_implementacion: 7127584
tokens_revision: 4833773
creado: "2026-11-14"
actualizado: "2026-12-08"
dependencias: ["TASK-058a", "TASK-058b", "TASK-058c"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-060 (F8-3 Ciclo de iteracion), partes TASK-060a, TASK-060b en la rama feature/task-060-f8-3-ciclo-de-iteracion.

`Fila::carril`, `metricas/informe.rs`, flag `--informe vX.Y.Z` (texto y JSON), catálogo i18n y los tests 1 a 3 del criterio 2. Entregable sola.

Objetivo de la tarea entera:

> Ciclo de iteración: informe por versión frente a la anterior y auditoría externa por versión mayor (RR-05)
>
> Tarea F8-3 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F8-1.

## Criterios de aceptacion

- [x] `tc2 metricas --informe vX.Y.Z` da la línea `version=X anterior=Y|ninguna auditoria-interna=... auditoria-externa=...` y una tabla Cifra / anterior / actual / Δ con tokens por fase, mediana de tiempo total y por carril, rondas, % a la primera, hallazgos por severidad y verificaciones repetidas; con `--json`, el hermano `informe`
- [x] Una cifra sin dato en un lado sale `—`, nunca 0; el grupo sin versión nunca es la anterior (test de `informe::frente_a_anterior`)
- [x] La auditoría externa solo aplica si sube el primer número semver; sin fichero en `docs/auditoria/` sale `pendiente` y el exit sigue siendo 0 (test)
- [x] Reutiliza `por_version`, `distribucion::comparar` y los formatos de `tabla_versiones`; `cargo test` y `cargo clippy -- -D warnings` en verde

## Resultado

Implementado (F8-3, parte a):
- `tc2 metricas --informe vX.Y.Z` (`crates/tc2/src/metricas/informe.rs`, puro, y `mod.rs`): la version del metodo (la del ultimo `finish`) frente a la anterior en semver. La linea lleva `version=`, `anterior=`, `auditoria-interna=` y `auditoria-externa=`; detras va una tabla Cifra / anterior / actual / diferencia por proyecto, y con `--json` el hermano `informe`.
- Cifras: tareas, tareas con tabla de hallazgos, mediana de plan a finish (total y por carril), rondas medias, % a la primera, hallazgos por severidad y por tarea con tabla, media de tokens por cada una de las 5 fases y `ci_repetidas` (suma por PR distinto). Sin dato: `—`, nunca 0.
- Auditorias por nombre en `docs/auditoria/`: `AUDITORIA-vX.Y.Z[-AAAA-MM-DD].md`; la externa (`AUDITORIA-EXTERNA-...`) solo si sube el primer numero (`distribucion::sube_mayor`, sobre el mismo `partes_version` que `comparar`). Una pendiente avisa y el exit sigue en 0. Una version sin tareas sale `rechazada motivo=version-sin-tareas` (exit 3).
- `Fila::carril` se lee del frontmatter 2.0; las tareas de la 0.16 salen en `sin_carril`.
- Reutiliza `por_version` (y con el `distribucion::comparar` para el orden), `agregado::redondeo`, `celda` y `decimal` de las tablas, `con_lista` y `git::prueba::carpeta` en el test.
- Prueba real en este repo: `--informe v0.22.0` → `anterior=0.20.0 auditoria-interna=pendiente auditoria-externa=no-aplica`.

Revision:
- Ronda 1 (cambios-solicitados): 3 IMPORTANTES corregidos. IMP-1: la CI parcial se daba como completa. IMP-2: los hallazgos en total no se pueden comparar entre versiones; ahora van por tarea. IMP-3: la salida y la lectura de `docs/auditoria/` no tenian tests. Corregidos tambien MEN-1, MEN-2 y MEN-4.
- Ronda 2 (aprobada-con-correcciones): nada abierto. Mutantes de las dos rondas en rojo.

Decidido no corregir:
- MEN-3 (ronda 1): `--informe` repetido da `argumento-desconocido`, igual que `--por-version` repetido.
- M10 (ronda 1): mutante equivalente (solo las terminadas tienen grupo de version).
- Notas de la ronda 2: el comentario de `redondeo` dice «Math.round» y con negativos redondea la mitad hacia fuera de cero (preexistente). `ci_repetidas` sale `—` en cuanto una sola tarea de la version no tiene PR leido, por la regla «sin dato nunca 0».
- Preexistente, fuera de alcance: en `--por-version` la cabecera tiene 10 columnas y las filas 12.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-07T23:46:37Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T00:41:46Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-08T00:41:55Z | start | automatico | persona | 0.22.0 |
| 2026-12-08T01:57:08Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T02:31:59Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T02:52:36Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-07T23:52:27Z | diseno | agente:aa6467ce63219fc41 | 50 | 82708 | 1347484 | 19572 | 41 | 1449814 | - | - |
| 2026-12-08T01:57:08Z | implementacion | sesion:b3805090-7457-4fd2-8468-f21704344a72 | 100 | 84208 | 7012327 | 30949 | 12 | 7127584 | - | - |
| 2026-12-08T02:08:41Z | revision | agente:ae2ccb10a8bdbb4b1 | 50 | 131434 | 2783061 | 19663 | 4 | 2934208 | 1 | rust-wasm-reviewer |
| 2026-12-08T02:36:57Z | revision | agente:af1828e017ff68be5 | 36 | 128590 | 1749432 | 21507 | 9 | 1899565 | 2 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 42187fd6

- 4D — e7e7c5ce, 42187fd6: helper buscado (por_version, distribucion::comparar, celda/decimal, con_lista, fecha::ms_de_iso; el mayor semver va a distribucion::sube_mayor sobre partes_version, sin segundo parser), usos buscados (constructores de Fila en fila.rs, agregado.rs y lote/informe.rs), criterios citados (cifras y auditorias de P9/RR-05, «—» nunca 0, externa solo si sube el primer numero), 7 tests mutados (anterior i+1, delta con 0, CI sin dedupe por PR, CI parcial, nombre de auditoria cualquiera, segundo componente semver, carril no copiado): los 7 en rojo.
- Prueba real: `tc2 metricas --informe v0.22.0` en este repo da `anterior=0.20.0 auditoria-interna=pendiente auditoria-externa=no-aplica` y la tabla; `--informe 9.9.9` sale `rechazada motivo=version-sin-tareas` (exit 3).
- Fuera de alcance, preexistente: en `--por-version` la cabecera tiene 10 columnas y las filas 12 (tokens de 5 fases frente a 3 en la cabecera).
- rust-wasm-reviewer — 7edc2d4c
- 4D ronda 1 — 7edc2d4c: helper buscado (agregado::redondeo, ya existente, reutilizado en delta, severidad y tabla; git::prueba::carpeta para el test), usos buscados (redondeo de dos decimales en informe.rs y mod.rs), criterios citados (IMP-1..3, MEN-1, MEN-2, MEN-4), 6 tests mutados (M8 columnas, M9 carpeta, M11 trunca, IMP-1 salta, IMP-2 suma, nota pegada): los 6 en rojo.

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 131 min
- Paso de la hora: 131 min reales frente a 60 estimados
- Cierre (finish): 913 s, de 2026-12-08T02:37:23Z a 2026-12-08T02:52:36Z
