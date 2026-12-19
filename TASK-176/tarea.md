---
formato: 2
id: "TASK-176"
titulo: "avisos de desviacion y diluvio de la Regla 4D"
tipo: "feature"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-176-avisos-de-desviacion-y-diluvio-de-la-reg"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 5486507
tokens_revision: 8633620
creado: "2026-12-02"
actualizado: "2026-12-10"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte 4 de TASK-170, apartada por Carlos: desviacion y diluvio solo como aviso, sin bloquear.

## Criterios de aceptacion
- [x] tc2 review avisa, sin bloquear, de un diff que se desvia del plan aprobado
- [x] tc2 review avisa, sin bloquear, de un diff que pasa del umbral de diluvio
- [x] ningun aviso cambia el codigo de salida

## Resultado

Hecho: con el plan aprobado, `tc2 review` añade a sus avisos (linea y `roles.revision`) la desviacion y el diluvio de la Regla 4D, sin rechazar ni cambiar el codigo de salida:
- `desviacion:<ruta>` por cada fichero del diff que el `plan-final.md` no cita (como mucho 5, mas `desviacion-mas:<n>`), o `plan-sin-rutas`. Casan la ruta exacta, el sufijo y la carpeta, con `/` final o sin el. No cuentan tareas, tests, CHANGELOG, Cargo.lock ni la referencia generada.
- `diluvio:<lineas>/<umbral>` si las lineas de codigo (sin docs, tests ni tareas) pasan de 10 por minuto de la `Duracion estimada`, o de 600 sin ella.
- `plan-no-leido` o `numstat-no-leido` si falta el dato.

El modulo puro es `regla4d/alcance.rs`. El parseo de `--numstat -z` se extrajo de `diff-tarea` a `git::numstat`, que ahora comparten.

Decisiones de Carlos (2026-12-09):
- Umbral de diluvio de 10 por minuto, medido en las 9 tareas anteriores: entre 1 y 7 lineas por minuto, y 11 la 180a.
- Desviacion contra las rutas citadas en el plan.
- Tarea entera.

Revision (rust-wasm):
- Ronda 1. Corregidos: el IMPORTANTE de las carpetas citadas sin `/` final, que daban desviacion en todos sus ficheros; la lectura de rutas del plan, que tomaba por rutas anclas, globs, barras invertidas y versiones como `v1.2`; y el test del renombrado en `numstat`. Aceptado: `duracion_estimada` solo entiende el formato de la plantilla.
- Ronda 2 (acotada), aprobada con correcciones: IMPORTANTE verificado. Corregido el test del prefijo suelto, que no lo ejercitaba. Aceptado que el literal `--no-renames` de `avisos_4d` no tenga mutante propio.

Limites:
- El casado por sufijo es laxo: `lib.rs` citado casa con cualquier `lib.rs`.
- Un acento grave suelto en el plan desplaza la lectura de rutas.
- Sin plan aprobado no hay avisos 4D.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T23:17:33Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T23:20:46Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T23:20:48Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T23:52:35Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T00:16:06Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T01:22:18Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — a171b939
- 4D — a171b939: helper buscado (numstat de diff_paso extraido a git::numstat; avisos por sel.avisos; Vista::leer y ruta_plan_final), usos buscados (numstat solo en diff_paso; Duracion estimada sin parser previo), criterios citados (C1-C3 en el plan), 8 tests mutados (8 mutantes muertos)
- rust-wasm-reviewer — 5498a328
- 4D ronda 1 — 5498a328: usos buscados (casa y rutas_del_plan solo en alcance.rs; numstat en diff_paso y avisos_4d), 2 tests nuevos mutados (5 mutantes muertos)
- 4D menores — bc61534b: usos buscados (casa solo en desviadas), 1 test mutado (1 mutante muerto)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T23:52:35Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 56 | 32544 | 5434299 | 19608 | 3 | 5486507 | - | - |
| 2026-12-10T00:15:52Z | revision | agente:ad6a63e61becfda9c | 38 | 108071 | 1722121 | 16655 | 1 | 1846885 | 1 | rust-wasm-reviewer |
| 2026-12-10T00:58:23Z | revision | agente:a6a98d04f5bfd8ce4 | 112 | 166786 | 6568381 | 51456 | 11 | 6786735 | 2 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-12-10T00:58:33Z: ronda 2; commit revisado b6a2686ef3da11f3ae65f6315e2f452322baa528; commit verificado bc61534bbc2a2f6e1ebcbebdcc555afe7f4fe039; ficheros: crates/tc2/src/regla4d/alcance.rs; corregidos: MEN-4; pendientes: ninguno

## Duracion

- Estimada: 75 min
- Real (de la rama abierta al cierre con merge, sin pausas): 122 min
- Paso de la hora: 122 min reales frente a 75 estimados
- Cierre (finish): 1411 s, de 2026-12-10T00:58:47Z a 2026-12-10T01:22:18Z
