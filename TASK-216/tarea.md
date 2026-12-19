---
formato: 2
id: "TASK-216"
titulo: "actualizar --informe tiene en cuenta las recuperaciones del legado"
tipo: "feature"
sprint: 9
etiquetas: ["migracion", "cli"]
complejidad: "media"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-216-actualizar-informe-tiene-en-cuenta-las-r"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 888952
tokens_implementacion: 13549929
tokens_revision: 3820309
creado: "2026-12-18"
actualizado: "2026-12-18"
dependencias: ["TASK-212d"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Seguimiento de TASK-212d por decision de Carlos (2026-12-18): --informe compara con el commit de la migracion y, tras una recuperacion del legado, seguiria contando como perdidas las claves recuperadas.

## Criterios de aceptacion
- [x] Tras tc2 actualizar --desde <sha> --plan en un proyecto ya migrado, tc2 actualizar --informe --desde <sha> da perdidos=0 contando las claves anadidas por la recuperacion, y sigue dando perdidas si la recuperacion no se hizo, con test de git real

## Resultado

Implementado en 394d427f (el informe cuenta el legado de las recuperaciones), db406234 (tests de git real), 1708e111 (uso y referencia es/en) y 2cb4bd2e (estilo pedido por clippy). `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings` y `cargo xtask verificar --perfil rapida` en verde; `actualizar_proyecto` 46/46.

- Decision 1: `historia.rs` gana `RECUPERAR_LEGADO`, `anotacion_recuperacion(base, hash)` (unico sitio que arma la anotacion; `recuperar.rs` pierde su `OPERACION`) y `es_recuperacion(a, base)` (parte por `|`, nombre exacto y base entera). `estado::pendientes::anotacion_de` se reexporta (`pub(crate) use`) sin copiarlo. `informe::migracion` devuelve `(m, ref)`; `informe::recuperaciones` hace `git log --ancestry-path m..<ref>` en esa ref, con `--grep` solo como filtro y la decision en la ultima linea `Operacion:` mas `es_recuperacion`.
- Decision 2: `informe::anadidas(antes, despues)` compara cada `tarea.md` de la recuperacion con su padre (`c^`) y da las claves de `legado:` nuevas con su valor YAML; `campos` recibe `recuperadas` y la clave solo se salva si nombre y valor coinciden (`"1"` frente a `1` sigue siendo perdida). Varias recuperaciones se unen por tarea y clave. Cuerpo, config, ficheros y `.git/taskcode` siguen solo contra `m`.
- Decision 3: proyectos sin trailer `Migrado-desde` fuera de alcance, documentado en la cabecera de `informe.rs` (salen con `sin-migracion`).
- Decision 4: la linea gana `recuperaciones=N` tras `migracion=`; uso es/en y `docs/referencia*.md`.
- C1: `informe_cuenta_las_recuperaciones` (sin recuperar `recuperaciones=0 perdidos=6` con lista a mano; tres commits con anotacion invalida —base abreviada, otra base completa, otra `Operacion:` detras— siguen en 6; tras `--simular`/`--plan --desde`, linea exacta `ok ... migracion={m} recuperaciones=1 ... perdidos=0`) e `informe_no_cuenta_lo_puesto_a_mano` (`recuperaciones=1 perdidos=1 perdido=TASK-001#estado`). Unitarios: `historia::tests::anotacion_de_recuperacion_ida_y_vuelta`, `informe::tests::campos_con_lo_recuperado`, `informe::tests::anadidas_solo_lo_nuevo_del_legado`. Cambia de expectativa: `legado_en_el_mismo_commit_byte_a_byte` (gana `recuperaciones=0`).
- Mutaciones (6, en rojo y restauradas): `es_recuperacion` sin mirar la base; cualquier linea `Operacion:`; `evaluar` sin recuperaciones; `anadidas` sin el padre; lo recuperado sin comparar valor; «antes» leido de `m` en vez de `c^`.

Desviaciones: se leen dos lotes de blobs por recuperacion (commit y padre); la recuperacion de otra base se prueba con commits hechos a mano con esa anotacion, no con una segunda migracion real; sin test propio de quitar `--ancestry-path`.

Pendiente: una ref local desfasada sin fetch puede dar una perdida en falso (nunca un 0 en falso), aceptado en el plan.

Alcance del informe (H2 de calidad, aceptado): certifica lo que escribieron la migracion y la recuperacion, no lo que hay hoy en la punta; una clave recuperada que se edite o borre despues no cuenta como perdida, igual que cuerpo, config y ficheros. `--ancestry-path` sin test propio (H1 de calidad, aceptado).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T15:05:13Z | plan | automatico | persona | 0.22.0 |
| 2026-12-18T15:09:27Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T15:09:28Z | start | automatico | persona | 0.22.0 |
| 2026-12-18T16:03:49Z | review | automatico | persona | 0.22.0 |
| 2026-12-18T16:49:10Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T15:08:59Z | diseno | agente:a516b64670dc77f14,a19a4024d89a82bd9,a4fd383df637f33aa | 50 | 127828 | 739644 | 21430 | 29 | 888952 | - | - |
| 2026-12-18T16:03:49Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 10 | 8856 | 886624 | 4421 | 0 | 899911 | - | - |
| 2026-12-18T16:03:49Z | implementacion | agente:a54bee03009fbbedb | 160 | 199163 | 12404102 | 46593 | 35 | 12650018 | - | - |
| 2026-12-18T16:14:16Z | revision | agente:af24da6d65da76698 | 50 | 119939 | 2272127 | 8755 | 7 | 2400871 | 1 | rust-wasm-reviewer |
| 2026-12-18T16:14:16Z | revision | agente:a847277647ba8104c | 30 | 106576 | 1305148 | 7684 | 5 | 1419438 | 1 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 2cb4bd2e
- code-quality-reviewer — 2cb4bd2e
- 4D — 2cb4bd2e: helper buscado (estado::pendientes::anotacion_de reexportado, frontmatter, ge::leer_blobs, ge::mensaje_de, git::exigir), usos buscados (recuperar-legado solo en recuperar.rs:43, unificado en historia.rs; ningun otro sitio con Operacion: lo toca), criterios citados, 6 tests mutados

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 100 min
- Paso de la hora: 100 min reales frente a 55 estimados
- Cierre (finish): 2089 s, de 2026-12-18T16:14:21Z a 2026-12-18T16:49:10Z
