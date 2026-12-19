---
formato: 2
id: "TASK-060b"
titulo: "ningún cambio del método sin dato (parte b de TASK-060)"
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
tokens_diseno: 1761821
tokens_implementacion: 9362620
tokens_revision: 7201626
creado: "2026-12-08"
actualizado: "2026-12-08"
dependencias: ["TASK-060a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-060 (F8-3 Ciclo de iteracion), partes TASK-060a, TASK-060b en la rama feature/task-060-f8-3-ciclo-de-iteracion.

Clave `rutas_metodo` (claves, validación, config), subir `ficheros_de_rama` de `seleccion_de` a `paso`, la comprobación pura junto a `exige_autorrevision_4d`, el motivo `metodo-sin-dato` y los tests 1 y 2 del criterio 1. Depende de la parte a solo para que el dato citado tenga de dónde salir.

**Alternativas descartadas:**
- Informe dentro de `tc2 release`: confunde versión del proyecto con versión del método y acopla red y plataforma a `metricas`.
- Orden nueva `tc2 informe`: duplicaría `opciones`, `fuente` y `ci_de_filas`; un flag respeta P8.
- Exigir la cifra en `approve`: en diseño aún no se saben las rutas; en `review` el diff existe.

## Criterios de aceptacion
- [x] Con `rutas_metodo` declarada y un diff que casa, `tc2 review` sin sección `## Dato que lo motiva` (versión `vX.Y.Z` y una cifra) sale `rechazada motivo=metodo-sin-dato` (test de `metodo_con_dato`)
- [x] Con `rutas_metodo` vacía, ruta que no casa o tarea aprobada antes de `METODO_CON_DATO_DESDE`, no se exige nada (test)
- [x] `ficheros_de_rama` se calcula una sola vez en `paso` y se usa `confianza::cierre::compilar_glob`, sin un tercer compilador de globs; `cargo test` y `cargo clippy -- -D warnings` en verde

## Autorrevision

- rust-wasm-reviewer — caaeec3c
- code-quality-reviewer — caaeec3c
- 4D — caaeec3c: helper buscado (la puerta por version de la 4D se generaliza en aprobada_desde, sin copiarla; compilar_glob como carril::minimo, sin tercer compilador; distribucion::version_valida; Regla::Glob y glob_malo para validar), usos buscados (seleccion_de y exige_autorrevision_4d solo en revision/mod.rs y operacion.rs; ficheros_de_rama y la config se leen una vez en paso; el literal de Config solo en Config::suelo), criterios citados (C1 metodo-sin-dato, C2 vacia/no casa/antes del umbral, C3 una sola lectura del diff y compilar_glob), 10 tests mutados (siempre Ok, sin puerta por version, globs vacia casa todo, la version cuenta como cifra, sin exigir la v, sin diff pasa, glob malo no casa, puerta compartida invertida, clave sin Regla::Glob, seccion aceptada solo por existir): los 10 en rojo.
- rust-wasm-reviewer — d3a10e2f
- code-quality-reviewer — d3a10e2f
- 4D ronda 1 — d3a10e2f: helper buscado (Fixture::cambiar_estado y empezada de tests/revision.rs para el test de integracion, sin fixture nuevo), usos buscados (aprobada_desde en sus dos llamadores; dato_que_lo_motiva sin otros usos), criterios citados (IMP-1 de los dos revisores: C1 por tc2 review; MEN-1 rust: ultima fila approve), 2 tests mutados (quitar la llamada a metodo_con_dato en paso; quitar .rev() en aprobada_desde): los 2 en rojo.

## Resultado

Implementado (F8-3, parte b):
- Clave `rutas_metodo` (lista de globs, por defecto vacia), validada con `Regla::Glob` como `rutas_carril`. `TOPE_CLAVES` sube a 14, con el esquema regenerado y una adenda en F1-11.
- `revision::operacion::metodo_con_dato`: si la tarea se aprobo desde `METODO_CON_DATO_DESDE` (2.0.0, el mismo umbral que la 4D) y el diff toca una ruta del metodo, exige `## Dato que lo motiva` con una linea que cite `vX.Y.Z` y otra cifra (`Cuerpo::dato_que_lo_motiva`). Si falta, `rechazada motivo=metodo-sin-dato`; sin diff, `metodo-sin-diff` (falla cerrado). Con la clave vacia no exige nada.
- La puerta por version de la 4D se generaliza en `aprobada_desde(cuerpo, umbral)`, sin copiarla. Los globs se comparan con `confianza::cierre::compilar_glob`; no hay un tercer compilador.
- `paso` lee la config de la base y `ficheros_de_rama` una sola vez y se los pasa a `seleccion_de`; `revisor_id` sale de esa misma config.
- En este repo la regla aun no se activa: `.taskcode/config.yml` sigue en formato 0.16. Las rutas del metodo (`plugin/skills/**`, `plan/plantillas.rs`, `plan/roles.rs`) quedan en la adenda para cuando se migre a `formato: 2`.

Revision:
- Ronda 1 (cambios-solicitados): IMP-1 de los dos revisores, que es el mismo hallazgo: la llamada en `paso` no tenia test de extremo a extremo. Corregido con `review_de_un_cambio_del_metodo_sin_dato_se_rechaza` en `tests/revision.rs`. Corregidos tambien MEN-1 de rust (la ultima fila `approve` manda, con test), MEN-1 de calidad y MEN-2 de rust (documentado en la adenda: con la config ilegible la regla no se comprueba, igual que `revisor_id`) y MEN-4 de calidad (se quita `skip(1)`).
- Ronda 2 (aprobada, los dos revisores): nada abierto. Los mutantes de las dos rondas dan rojo.

Decidido no corregir (MENOR aceptados):
- MEN-2 de calidad y MEN-3 de rust: el dato solo se comprueba por su forma (vale cualquier token con una cifra; un enlace markdown sobre la version no cuenta). El codigo lo documenta; la cifra la comprueba la revision por pares.
- MEN-3 de calidad: la regla no protege este repo hasta migrar la config a `formato: 2`. Esta declarado en la adenda de F1-11.
## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T09:41:07Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T09:52:12Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T09:52:21Z | start | automatico | persona | 0.22.0 |
| 2026-12-08T10:30:17Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T10:48:17Z | review | automatico | persona | 0.22.0 |
| 2026-12-08T11:19:03Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-08T09:47:27Z | diseno | agente:a2f2c96e5facb3f60 | 66 | 72882 | 1669610 | 19263 | 44 | 1761821 | - | - |
| 2026-12-08T10:30:17Z | implementacion | sesion:f763db95-cdcd-4fb1-bf24-798fd92b9e5b | 110 | 91763 | 9239393 | 31354 | 19 | 9362620 | - | - |
| 2026-12-08T10:45:07Z | revision | agente:a6b927d9ccd1668db | 44 | 114674 | 2121012 | 14522 | 3 | 2250252 | 1 | rust-wasm-reviewer |
| 2026-12-08T10:45:07Z | revision | agente:a178c413f1e897246 | 34 | 103191 | 1438978 | 9759 | 2 | 1551962 | 1 | code-quality-reviewer |
| 2026-12-08T10:56:45Z | revision | agente:a91d77e60d2682702 | 42 | 117459 | 1943266 | 22001 | 9 | 2082768 | 2 | rust-wasm-reviewer |
| 2026-12-08T10:56:45Z | revision | agente:a758b65537fcd276c | 30 | 99616 | 1204590 | 12408 | 2 | 1316644 | 2 | code-quality-reviewer |

## Duracion

- Estimada: 70 min
- Real (de la rama abierta al cierre con merge, sin pausas): 87 min
- Paso de la hora: 87 min reales frente a 70 estimados
- Cierre (finish): 1306 s, de 2026-12-08T10:57:17Z a 2026-12-08T11:19:03Z
