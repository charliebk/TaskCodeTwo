---
formato: 2
id: "TASK-120"
titulo: "Seguimiento de F3-2: menores aceptados de tc2 import"
tipo: "fix"
sprint: 0
etiquetas: ["importar", "tests"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-120-seguimiento-de-f3-2-menores-aceptados-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 646317
tokens_implementacion: 16063843
tokens_revision: null
creado: "2026-11-17"
actualizado: "2026-11-29"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cerrar los MENORES aceptados en TASK-029.

## Criterios de aceptacion
- [x] Una cabecera con --- y espacio final o con linea en blanco previa se reconoce o se avisa (test en importar/fichero.rs)
- [x] Sin cabecera, el lote no depende solo del slug del nombre del fichero o se avisa de ello; renombrar no duplica (test)
- [x] Un tarea.md ilegible no hace que un import repetido la vuelva a crear (test)
- [x] Una dependencia a una tarea descartada avisa; el error de TASK-NNN externa lleva referencia= y linea=; sprint 0 sin cabecera ni --sprint avisa (tests)

## Resultado

Un commit de codigo, `56820e2`; D1 = a, D2 = a, D3 = a, D4 = a, D5 = b, sin
trocear.

- **C1 (D1 = a).** `importar/fichero.rs::cabecera` salta las lineas en
  blanco iniciales y reconoce apertura y cierre con `es_raya`
  (`l.trim_end() == "---"`); `linea=` sale del indice original (tambien en
  `cabecera-invalida` y `cabecera-sin-cerrar`, cuyo texto ya no dice «linea
  1» fijo sino `{linea}`). Test `cabecera_tolerante_a_espacio_final_y_blancos_previos`
  (`--- ` con espacio: A1 en la 5; dos blancos delante: A1 en la 6; CRLF con
  `---\t`; errores con la linea del fichero).
- **C2 (D2 = a).** `Importar::sin_cabecera()` (lo pone `importar_en` si el
  fichero no trae `lote:`): ademas del prefijo `<lote>/`, una tarea de
  cualquier lote cuyo `lote` acabe en `/<clave>` y con titulo
  `Parecido::Duplicado` cuenta como importada (y no sale como parecida).
  Tests `renombrar_sin_cabecera_no_duplica` (`lote/A1` importado como
  `lote-copia` -> `creadas=0 existentes=[TASK-001]`) y
  `la_segunda_via_exige_titulo_y_solo_sin_cabecera` (titulo editado, con
  cabecera, otra clave: se crea; una dependencia a la reconocida apunta a
  `TASK-001`). Adenda F3-2 del ADR F1-9 con la regla y la recomendacion de
  `lote:`; tambien en la documentacion del formato (`fichero.rs`).
- **C3 (D3 = a).** `Importar::aplicar`, antes de `de_formato2`: un `Leida`
  con `Err` en carpeta numerada (`alta::numero`, ahora `pub(crate)`) da
  `rechazada motivo=tarea-ilegible` con la ruta en el diagnostico (el mismo
  motivo que `doctor`). Test `tarea_ilegible_rechaza_el_import` (formato 1
  real de la 0.16 y carpeta `TASK-001a` no rechazan).
- **C4 (D4 = a, D5 = b).** `alta::descartadas` y `alta::aviso_descartadas`
  (compartidos por `new` e `import`); `Plan::descartadas` y
  `Alta::descartadas()`. La externa inexistente guarda `(referencia, linea)`
  en `Importar::rechazo` y `con_rechazo` anade `linea=` y `referencia=`
  (real y `--simular`), con `linea` tambien en el diagnostico.
  `aviso_sprint_cero` (pura). Los avisos van a stderr con codigo 0 por
  `lib.rs::con_aviso`, que ahora recibe `avisos: &[Mensaje]` ademas de las
  parecidas. Tests `dependencia_descartada_avisa`,
  `externa_inexistente_lleva_referencia_y_linea` (`import uso
  motivo=referencia-inexistente linea=5 referencia=TASK-099`),
  `sprint_cero_sin_cabecera_ni_opcion_avisa`, `alta::new_con_dependencia_descartada_avisa`;
  y en `tests/importar.rs::c2_...` la externa da `linea=1 referencia=TASK-099`
  y un import sin sprint sale con codigo 0 y el aviso en stderr.
- **Suposiciones del plan.** El fichero 0.16 de C8 empieza por `### F1-19`
  (sin blancos ni `---`) y `c8_fichero_016_de_la_ampliacion_se_importa_sin_tocarlo`
  pasa. Ninguna otra orden bloquea por un `tarea.md` ilegible: `next` lo
  cuenta, `doctor` lo marca `tarea-ilegible`, `new` lo salta (doc de
  `estado/tareas.rs` actualizada).

**Verificacion local (Windows 11, `CARGO_TARGET_DIR` propio):** `cargo fmt
--all --check` ok; `cargo clippy --workspace --all-targets --locked -- -D
warnings` ok; `cargo test --workspace --locked --no-fail-fast`: 51 suites,
988 pasados, 0 fallidos, 13 ignorados (980 de TASK-119 + 8 nuevos).

**CI `ci`** run 46309226163 sobre `56820e2`: `codigo (windows-latest)`,
`codigo (ubuntu-latest)`, `codigo (macos-latest)` y `comprobar-repo` success.

## Autorrevision

- 4D — 56820e2: helper buscado, usos buscados, criterios citados, 8 tests mutados
- 4D ronda 1 — cb08b44: helper buscado, usos buscados, criterios citados, 2 tests mutados
- 4D ronda 2 — 79dc7f1: usos buscados, 1 tests mutados
- **Detalle 4D:** helper buscado (`tarea::texto::parecido`/`Parecido::Duplicado`,
  `tarea::DESCARTADA`, `alta::numero`, `alta::referencia_a_uso`,
  `REFERENCIA_INEXISTENTE`, patron `RefCell` de `plan`/`parecidas`, canal
  `con_aviso`, `estado::prueba`), usos buscados (`con_aviso` solo en `new` e
  `import`; `importar::orden` solo en `lib.rs`; `CABECERA_SIN_CERRAR` y
  `EXTERNA_INEXISTENTE` solo en `importar`; `numero` en `alta.rs`; ningun
  test exige stderr vacio en `import`), criterios citados (C1-C4, D1-D5),
  8 tests mutados.
- **Mutantes** (copia en el scratchpad, aplicar, test concreto, restaurar y
  `cmp` ok; 14, todos ROJO): C1 sin `trim_end`, sin saltar blancos, `linea`
  desde el recorte, `cabecera-sin-cerrar` en la 1; C2 sin segunda via, sin
  comparar titulos, segunda via tambien con cabecera; C3 sin la
  comprobacion, formato 1 como ilegible; C4a sin rellenar, comparar con
  `ABIERTOS`; C4b sin claves; C4c condicion invertida; D5 `new` sin
  rellenar.
- **4D.** Duplicacion: ninguna; la regla de la descartada vive en un solo
  helper para `new` e `import`. Desviacion: `con_aviso` cubre parecidas y
  avisos (sin una segunda funcion). Diluvio: un campo y un constructor en
  `Importar`, dos funciones privadas (`con_rechazo`, `aviso_sprint_cero`),
  dos en `alta`, tres mensajes. Disfraz: ninguno.
- **No verificado:** el aviso de descartada de `new` y de `import` solo con
  unitarios (no se ha descartado una tarea real y luego importado); el
  rechazo `tarea-ilegible` no se ha provocado con git real; los avisos en
  ingles solo por el catalogo; C2 sigue duplicando si se edita el titulo y
  se renombra el fichero a la vez (riesgo aceptado); la ayuda de `import`
  (`USO_IMPORT`) no se toco para no cambiar el uso global: la recomendacion
  de `lote:` esta en el ADR y en la documentacion del formato.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:34Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T20:19:09Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T20:19:11Z | start | automatico | persona | 0.20.0 |
| 2026-11-29T21:38:52Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T22:30:35Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T23:15:07Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T23:58:31Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T18:30:59Z | diseno | agente:a19be0ff7f8582876 | 28 | 64669 | 565471 | 16149 | 22 | 646317 | - | - |
| 2026-11-29T21:38:52Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 10 | 54628 | 1097963 | 2223 | 0 | 1154824 | - | - |
| 2026-11-29T21:38:52Z | implementacion | agente:a8f451911dad4ab52 | 194 | 176375 | 14675981 | 56469 | 17 | 14909019 | - | - |

## Rondas extra

- Ronda 3: la decide el orquestador con la consigna de Carlos «tenemos que terminar estas tareas» y el ciclo corto (2026-11-29): el IMP-2 de la ronda 2 es de cobertura de test (titulo plegado en la segunda via), ya corregido en 79dc7f1; una ronda acotada con un solo revisor cierra con revision.

## Revisores no relanzados

- ronda 3: code-quality-reviewer - solo tenia hallazgos MENOR pendientes y la correccion no toca sus ficheros

## Duracion

- Estimada: 110 min
- Real (de la rama abierta al cierre con merge, sin pausas): 219 min
- Paso de la hora: 219 min reales frente a 110 estimados
- Cierre (finish): 1411 s, de 2026-11-29T23:35:00Z a 2026-11-29T23:58:31Z
