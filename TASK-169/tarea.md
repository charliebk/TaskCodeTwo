---
formato: 2
id: "TASK-169"
titulo: "Regla 4D: Menores de documentacion, tests y fixtures"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-169-regla-4d-menores-de-documentacion-tests"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 5228246
tokens_implementacion: 14121218
tokens_revision: 4147935
creado: "2026-11-26"
actualizado: "2026-11-29"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

textos que citan la 0.16 o fases viejas, tests en su sitio y sin bloques repetidos, dos cierres simplificados y fixtures recortados a lo que se lee. (docs/auditoria-4d-2026-11-25.md, ola 19)

## Criterios de aceptacion
- [x] 4D-105 (Desviacion MENOR, .github/workflows/ci.yml:3) corregido y comprobado contra el informe: Caso A11-06, abierto. La cabecera dice que la CI de verdad llega con F5-1
- [x] 4D-106 (Desviacion MENOR, CHANGELOG.md:67) corregido y comprobado contra el informe: Caso A11-07, abierto. Sigue poniendo F2-12 taskctl actualizar --cli
- [x] 4D-107 (Desviacion MENOR, crates/tc2/src/i18n/catalogo/plataforma.rs:208) corregido y comprobado contra el informe: ARREGLO_RAMA_PROTEGIDA_GITLAB remite a taskctl setup (0.16) en vez de tc2 init --aplicar-puertas
- [x] 4D-108 (Desviacion MENOR, crates/tc2/src/ciclo/mod.rs:524) corregido y comprobado contra el informe: El test de config::de_base_o_suelo vive en ciclo y repite a mano la publicación de config (:543-553 frente a :577-585)
- [x] 4D-109 (Diluvio MENOR, crates/tc2/tests/revision.rs:304) corregido y comprobado contra el informe: El bloque de config con revisor_id está dos veces (:304-311 y :454-461) y los informes van en línea aunque existen rojo() y pendiente() (:426-435)
- [x] 4D-110 (Diluvio MENOR, crates/tc2/tests/hallazgos.rs:107) corregido y comprobado contra el informe: La carga del esquema se repite tres veces (:107-113, :482-488 y :743-749)
- [x] 4D-111 (Diluvio MENOR, crates/tc2/src/tarea/modelo.rs:681) corregido y comprobado contra el informe: El cierre linea se define dos veces, idéntico, en Tarea::escribir (:681-686 y :717-722)
- [x] 4D-112 (Diluvio MENOR, crates/tc2/src/roadmap/mod.rs:434) corregido y comprobado contra el informe: Las ramas Ok(None) y Err(r) construyen el mismo informe y solo cambia el motivo
- [x] 4D-113 (Diluvio MENOR, crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-046/tarea.md:25) corregido y comprobado contra el informe: Los 10 tarea.md del fixture llevan entre el 70 y el 85 por ciento de secciones que seleccion no lee
- [x] 4D-114 (Diluvio MENOR, crates/tc2/tests/fixtures/estimacion/paridad-poc-f1-17.json:209) corregido y comprobado contra el informe: Unos 44 KB son 21 tarea.md casi idénticos y campos (pct, fuente) que el test no lee; bastarían especificaciones compactas

## Resultado

Que se hizo, por ID, en el orden del plan (textos; codigo; tests;
fixtures), un commit por bloque; D1..D3 = A:

- **4D-105 - `29d1c78`.** `ci.yml:1-6`: la cabecera dice que F5-1
  (TASK-041) entrego el reutilizable `verificacion.yml` (check
  `verificacion`, cache por arbol de F5-2) para los proyectos y que este
  repo no lo usa para si mismo: sigue con `cargo xtask verificar` en la
  matriz hasta el relevo. `grep "llega con F5-1" .github/workflows/ci.yml`:
  vacio. Sin test (texto). `ci.yml:8` («con la 0.16 ...») fuera de alcance.
- **4D-106 - `29d1c78` (D1 = A).** Titulo de
  `tareas/04-terminadas/TASK-027/tarea.md:3` y su linea del CHANGELOG
  (`:85`) a «F2-12 tc2 actualizar --cli y aviso de version nueva»; la linea
  sigue siendo el render del titulo. `docs/BOARD.md`, `docs/INDEX.md` y
  `tareas/ROADMAP.md` (generados por taskctl) los regenera el siguiente
  `finish`; no se editan a mano. Sin test.
- **4D-107 - `29d1c78`.** `ARREGLO_RAMA_PROTEGIDA_GITLAB` (es y en): «tc2
  init --aplicar-puertas la protege / protects it». Ningun test ni doc fijaba
  el texto viejo (grep de «taskctl setup» en crates: solo el catalogo). Test
  nuevo en `i18n/mod.rs`: `catalogo_sin_ordenes_de_taskctl` (ningun texto
  del catalogo nombra taskctl y la entrada nombra `tc2 init
  --aplicar-puertas`).
- **4D-111 - `8c51d9a`.** `Tarea::escribir`: una sola `fn linea(s: &mut
  String, clave, valor: &str)` anidada en lugar de las dos clausuras; salida
  igual (la red de `escribir` sigue verde). `roles:` y `estimacion` siguen
  con `push_str` (otro formato).
- **4D-112 - `8c51d9a`.** `roadmap/mod.rs`: helper privado
  `informe_roto(donde, motivo)` (envuelve `roto()` con `.informe(NOMBRE)` y
  `roto=`) usado por `zona_rota` (le anade su `commit`) y por `editado_en`,
  cuyo `match` solo da el motivo (`Ok(None)` -> `sin-zona`, `Err(r)` ->
  `r.motivo()`) con un unico `map_err(..)?`. El uso de `:227` devuelve un
  `Fallo`, no un `Informe`, y sigue con `roto()`. Test nuevo en
  `tests/roadmap.rs`: `roadmap_sin_zona_se_rechaza_sin_zona` (ROADMAP sin
  marcas: codigo 3, `roadmap rechazada motivo=roadmap-roto roto=sin-zona`,
  stderr con la ruta y nada publicado).
- **4D-108 - `657f9e3`.** `config_de_la_base_o_suelo_a_nombre_de_la_orden`
  sale de `ciclo/mod.rs` y pasa a `tests/config.rs` como
  `de_base_o_suelo_a_nombre_de_la_orden`, junto a
  `de_base_o_suelo_con_aviso_...`, con `Fixture::remoto_y_clon`,
  `Fixture::subir_a_develop` y `fetch`; sin publicacion a mano. En `ciclo`
  queda la clausura `publicar` del test del umbral, ya sin copia; `grep
  "de_base_o_suelo(" ciclo/mod.rs`: solo la llamada de produccion (`:167`).
- **4D-109 - `657f9e3`.** La mitad de config ya la resolvio TASK-160
  (`CONFIG_REVISOR`). Los dos informes en linea de
  `review_guarda_el_informe_de_la_revision_ia` usan `pendiente()` y
  `rojo()`; ya no queda ningun `Informe::nuevo("estado-puertas", ...)` en
  linea salvo el `Ok` de `:519` (otro informe). El JSON de `aceptado` en
  linea se queda (necesita `"falta | algo"`).
- **4D-110 - `657f9e3`.** `fn esquema() -> Value` en `tests/hallazgos.rs`
  sustituye las cuatro cargas de `hallazgos.schema.json` (la auditoria
  contaba tres). Solo ese fichero carga el esquema: no va a `comun`.
- **4D-113 - `267185f` (D3 = A).** Los 10 `tarea.md` de
  `seleccion-taskcodetwo` conservan frontmatter, `## Objetivo` y `##
  Criterios de aceptacion`; se borra el resto (de 3,3-10,3 KB a 0,9-3,5 KB;
  574 lineas menos). Comprobado sobre los blobs del commit: cada recorte es
  prefijo exacto, byte a byte, del original (`cmp` de `git show
  HEAD~1:<ruta> | head -c <tam>` con `git show HEAD:<ruta>`, los 10 ok);
  LF como en el indice. `git diff` de `tabla.md`, `rutas.txt` y
  `estratos.txt`: vacio. La cabecera de `tests/seleccion.rs` dice que se
  conserva y que los originales estan en `tareas/04-terminadas/` (los 10
  existen).
- **4D-114 - `267185f` (D2 = A).** `"fuente"` sale del JSON y su texto
  pasa a la cabecera de `tests/estimacion.rs`; `"pct"` se comprueba contra
  `estimacion::P80` (como `n_min` contra `N_MIN`). `git diff` del JSON:
  solo la linea de `"fuente"`; ninguna cifra esperada cambia. Los 21
  `tarea.md` (~44 KB) se quedan por D2 = A: son el unico registro de lo que
  leyo la PoC y la estimacion los lee casi enteros.

**Divergencias con el plan:**

1. 4D-112: el test nuevo va en el commit de codigo (`8c51d9a`), con el
   cambio que cubre, no en el de tests.
2. 4D-113, mutante: el del plan (quitar un criterio de TASK-046) **no** pone
   rojo nada (sigue `simple`, sin dominio); tampoco quitar todos los
   criterios de TASK-046 ni de TASK-118 (cuyo dominio sale de las
   etiquetas y la complejidad es declarada). Se usa TASK-077 (complejidad
   heuristica `media` por sus 9 criterios): ver M8. La tabla dorada solo es
   sensible al texto en parte de las 10 tareas.
3. 4D-110, mutante: el `required` de `$defs/respuesta` ya no existe
   (TASK-168); se mutan `required` de `$defs/cierre` y el `required` de
   primer nivel (M6, M7).
4. 4D-106: el `## Objetivo` de TASK-027 (`:27`) y las peticiones de
   revision historicas de su carpeta siguen citando `taskctl actualizar
   --cli`: el objetivo copia el texto de F2-12 de `PLAN-TASKCODE-2.md:191`
   (fuera de los 10 criterios, como dice el plan) y las peticiones son
   registro historico. El grep del plan se cumple para el titulo y el
   CHANGELOG.

**Visto fuera del plan (sin tocar):** `PLAN-TASKCODE-2.md:191` (`taskctl
actualizar --cli`) y `ci.yml:8` (anotados ya en el plan).

**Evidencias locales (`CARGO_TARGET_DIR` fuera del repo, en
`%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-169-impl`), sobre
`267185f`:**

- `cargo fmt --all --check`: sin cambios; `cargo clippy --workspace
  --all-targets --locked -- -D warnings`: sin avisos; `cargo test
  --workspace --locked --no-fail-fast`: **952 pasados, 0 fallidos, 13
  ignorados** (51 suites; 950 en TASK-168 mas los 2 tests nuevos; el de
  config se traslada).

**CI:** push de `267185f`: `ci` 46238130065 (en curso al anotarlo). No se
espera: NO VERIFICADO en CI.

## Autorrevision

- 4D — 267185f: helper buscado (`Fixture::remoto_y_clon`,
  `Fixture::subir_a_develop`, `rojo()`, `pendiente()`, `CONFIG_REVISOR`,
  `roto()`, `catalogo::todos()`, `estimacion::P80`, `esquema()` de
  `tests/config.rs` (lee el esquema generado, no el fichero); nuevos solo
  `esquema()` en `tests/hallazgos.rs`, `linea()` en `modelo.rs` e
  `informe_roto()` en `roadmap`), usos buscados (4 cargas del esquema, 2
  clausuras `linea`, 3 cadenas `roto(..).informe(..).con("roto", ..)` y la
  de `:227` que es `Fallo`, 2 informes en linea de `revision.rs`, textos con
  «taskctl» en el catalogo = 2 lineas de la misma entrada, tests y docs que
  fijaban el texto viejo = 0, titulo de TASK-027 en ficheros no generados =
  CHANGELOG), criterios citados (4D-105 a 4D-114), 2 tests nuevos mutados y
  7 mutantes sobre la red existente
  - M1 (4D-107): volver a «taskctl setup lo propone» en
    `i18n/catalogo/plataforma.rs`. ROJO: `catalogo_sin_ordenes_de_taskctl`
    («ARREGLO_RAMA_PROTEGIDA_GITLAB: remite a taskctl»). Restaurado.
  - M2 (4D-111): `": "` -> `":"` en `linea()` de `tarea/modelo.rs`. ROJO:
    44 tests de la lib y 5 de `tests/tarea.rs`. Restaurado.
  - M3 (4D-112): `Ok(None) => Err("sin-fin")` en `roadmap/mod.rs`. ROJO:
    `roadmap_sin_zona_se_rechaza_sin_zona`. Restaurado.
  - M4 (4D-108): `Err(_) => Ok(Config::suelo())` en
    `config::de_base_o_suelo`. ROJO: `de_base_o_suelo_a_nombre_de_la_orden`
    (`tests/config.rs`). Restaurado.
  - M5 (4D-109): `en("falta")` -> `en("faltan")` en `revision/mod.rs:192`.
    ROJO: `review_guarda_el_informe_de_la_revision_ia` (con `pendiente()`) y
    `review_guarda_el_informe_del_head_anterior_antes_del_push`. Restaurado.
  - M6 (4D-110): `"inexistente"` en el `required` de `$defs/cierre` de
    `hallazgos.schema.json`. ROJO:
    `respuesta_solo_con_cierres_cumple_el_esquema_y_se_acepta`. Restaurado.
  - M7 (4D-110): `"inexistente"` en el `required` de primer nivel del
    esquema. ROJO: `sin_evidencia_o_fuera_del_diff_se_rechaza` y
    `la_ronda_siguiente_mide_nuevos_y_cerrados`. Restaurado.
  - M8 (4D-113): TASK-077 del fixture sin `## Criterios de aceptacion`.
    ROJO: `diez_tareas_de_taskcodetwo` (la tabla no casa con la dorada); el
    test del tope sigue verde. Restaurado. (Quitar un criterio o todos de
    TASK-046, o los de TASK-118: verde; ver divergencia 2.)
  - M9 (4D-114): `"pct": 0.9` en `paridad-poc-f1-17.json`. ROJO:
    `c2_paridad_exacta_con_la_poc` (0.9 frente a 0.8). Restaurado.
  - Cada mutante se aplico sobre una copia guardada del fichero y se
    restauro desde esa copia (`cmp` igual) con `touch` para recompilar.
- 4D menores — bcdc4be: usos buscados (`ARREGLO_RAMA_PROTEGIDA_GITLAB`: un uso en `gitlab.rs` G01; ningun test fija su texto, `catalogo_sin_ordenes_de_taskctl` sigue exigiendo `tc2 init --aplicar-puertas`), 0 tests nuevos; suite completa del workspace sin fallos, clippy y fmt limpios. MEN-2 aceptado (Objetivo historico de TASK-027, copia de PLAN:191).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T06:43:38Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T06:53:23Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T06:53:25Z | start | automatico | persona | 0.20.0 |
| 2026-11-29T07:43:28Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T08:38:51Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T06:53:23Z | diseno | agente:a87892bb1567c0ff1 | 128 | 138917 | 5057586 | 31615 | 78 | 5228246 | - | - |
| 2026-11-29T07:43:28Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 12 | 5546 | 1092274 | 2037 | 0 | 1099869 | - | - |
| 2026-11-29T07:43:28Z | implementacion | agente:a495741e8823d12b8 | 204 | 363509 | 12608538 | 49098 | 50 | 13021349 | - | - |
| 2026-11-29T08:22:47Z | revision | agente:a1f48996718d842cc | 62 | 198855 | 2341835 | 13243 | 2 | 2553995 | 1 | rust-wasm-reviewer |
| 2026-11-29T08:22:47Z | revision | agente:afcc3a944032a87a4 | 38 | 102324 | 1480309 | 11269 | 13 | 1593940 | 1 | code-quality-reviewer |

## Verificacion ligera

- 2026-11-29T08:22:46Z: ronda 1; commit revisado 1a65fcc427f7df776d7028248866ff862bd2aef8; commit verificado bcdc4becc97e641a5d0c45c7edec217e7b27d511; ficheros: crates/tc2/src/i18n/catalogo/plataforma.rs; corregidos: MEN-1; pendientes: ninguno

## Duracion

- Estimada: 90 min
- Real (de la rama abierta al cierre con merge, sin pausas): 105 min
- Paso de la hora: 105 min reales frente a 90 estimados
- Cierre (finish): 959 s, de 2026-11-29T08:22:52Z a 2026-11-29T08:38:51Z
