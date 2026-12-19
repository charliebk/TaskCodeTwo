---
formato: 2
id: "TASK-057b"
titulo: "hotfix, convergencia y adendas de ADR (parte b de TASK-057)"
tipo: "feature"
sprint: 7
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-057-f7-4-changelog-generado-al-publicar-no-e"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 948539
tokens_implementacion: 14139195
tokens_revision: 9203904
creado: "2026-12-02"
actualizado: "2026-12-02"
dependencias: ["TASK-057a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-057 (F7-4 CHANGELOG generado al publicar, no en cada cierre), partes TASK-057a, TASK-057b en la rama feature/task-057-f7-4-changelog-generado-al-publicar-no-e.

Entrega: la llamada a `changelog::publicar` en la etapa b del hotfix de `finish`, la escritura en la convergencia del paso 2 de `release` y las adendas en F1-1 y F1-4 que nombran `CHANGELOG.md` en la rama de estado.


Suposiciones no verificadas: que `estado::transaccion` acepta una operacion sin `TASK-NNN` que escribe en la raiz otra ruta distinta de `ROADMAP.md` (mirar `config/validar.rs:382`, que reserva `ROADMAP.md`); que el lector de tareas (`estado/tareas.rs:291`) ignora `CHANGELOG.md` como ignora `ROADMAP.md`; que en el paso 2 `<c>^2` es el `develop` mergeado.

## Criterios de aceptacion
- [x] Tras el hotfix `v0.1.1`, su seccion, con la linea del PR del hotfix, queda encima de `v0.1.0` en el `CHANGELOG.md` de la rama de estado
- [x] Tras `release v0.2.0` despues del hotfix, su seccion queda encima, sin la vuelta del hotfix, y las de `v0.1.1` y `v0.1.0` siguen intactas byte a byte
- [x] Con el tag de la release ya puesto sobre el merge y sin seccion en el CHANGELOG, `tc2 release` sale `ok` y la escribe
- [x] Las adendas de 2026-12-02 en `docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md` y `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md` nombran `CHANGELOG.md` en la rama de estado y TASK-057
- [x] `cargo xtask verificar --perfil rapida` en verde

## Resultado

- Hecho: el `finish` de un hotfix publica su seccion en el `CHANGELOG.md` de la rama de estado entre el tag y la vuelta (un fallo sale antes de abrir la vuelta; repetir no duplica), con `changelog=` en la linea; `release::changelog::publicar` devuelve escrito/sin-cambios desde un solo sitio; la convergencia de `release` con el tag ya puesto y sin seccion sale `ok` con `changelog=escrito`. Adendas de 2026-12-02 en F1-1 (la rama de estado gana CHANGELOG.md), F1-4 (fila notas-release y vineta) y F1-11 (`tareas/CHANGELOG.md` en `derivados[].escribe`, MEN-1 de calidad de 057a).
- Evidencia: T1-T3 en `ciclo_release_hotfix_release_reproducible` (secciones literales byte a byte) y T4 `release_con_el_tag_a_mano_y_sin_seccion_la_escribe` en `tests/terminar.rs`; `cargo xtask verificar --perfil rapida` en verde sin bloqueos del antivirus; 11 mutantes del implementador y 3 del revisor en rojo.
- Revision ronda 1: aprobada por las dos revisoras. Aceptados sin corregir: Rust MEN-1 (la promocion a ok compara con una constante de texto en vez de un tipo) y calidad MEN-1 a MEN-3 (redaccion de los ADR: la fila notas-release mezcla «sin fichero» con el CHANGELOG, la adenda de F1-4 cita los pasos 2 y 5 de release, la de F1-1 repite el contrato de salida).
- Nota de entorno: con mutantes que hacian fallar un test, el binario de `tests/terminar.rs` del revisor dejaba un `git-upload-pack` vivo; sin mutar no ocurre.

## Autorrevision

- rust-wasm-reviewer — e60363c9
- code-quality-reviewer — e60363c9
- 4D — e60363c9: helper buscado (release::changelog::publicar y PublicarChangelog, terminar::tag_sobre_merge, con de hotfix.rs; fixtures repo, merge_en_develop, mergear, lanzar con Nada, release_en_verde, notas_de, changelog_de); usos buscados (correspondencia escrito/sin-cambios solo en changelog.rs con la constante ESCRITO; unico llamador previo de publicar); criterios citados (C1 a C5 de la parte b); 11 tests mutados, los 11 en rojo (M4a y M7 en aserciones previas del mismo test; M4b dirigida para T2)
- Divergencias: se expone changelog::ESCRITO para no repetir el literal en release/mod.rs; el paso 2 de release sale ok cuando escribe la seccion (D2).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T16:55:27Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T17:00:21Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T17:00:23Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T17:54:34Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T18:39:16Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T17:00:20Z | diseno | agente:a0c0673aebcc08ba9 | 34 | 80772 | 849666 | 18067 | 31 | 948539 | - | - |
| 2026-12-02T17:54:34Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 24 | 19101 | 7754761 | 6096 | 0 | 7779982 | - | - |
| 2026-12-02T17:54:34Z | implementacion | agente:adc837a45ed6ef8ce | 94 | 170564 | 6158947 | 29608 | 8 | 6359213 | - | - |
| 2026-12-02T18:04:34Z | revision | agente:aa5646667f7eeb5cb | 138 | 144477 | 8331528 | 19781 | 17 | 8495924 | 1 | rust-wasm-reviewer |
| 2026-12-02T18:04:34Z | revision | agente:a51aea29a7ef38d84 | 14 | 113471 | 587626 | 6869 | 3 | 707980 | 1 | code-quality-reviewer |

## Duracion

- Estimada: 70 min
- Real (de la rama abierta al cierre con merge, sin pausas): 99 min
- Paso de la hora: 99 min reales frente a 70 estimados
- Cierre (finish): 2065 s, de 2026-12-02T18:04:51Z a 2026-12-02T18:39:16Z
