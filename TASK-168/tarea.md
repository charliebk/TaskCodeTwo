---
formato: 2
id: "TASK-168"
titulo: "Regla 4D: Menores de codigo"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-168-regla-4d-menores-de-codigo"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 3016017
tokens_implementacion: 16496927
tokens_revision: 7430780
creado: "2026-11-26"
actualizado: "2026-11-29"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

cabeceras y esquema de hallazgos, envoltorios que reenvían, ayudantes ya existentes en inventario y lib, --json en cualquier posición y ExitCode desde Resultado. (docs/auditoria-4d-2026-11-25.md, ola 18)

## Criterios de aceptacion
- [x] 4D-95 (Desviacion MENOR, crates/tc2/src/hallazgos/mod.rs:11) corregido y comprobado contra el informe: Caso A2-07, abierto. La cabecera sigue diciendo versión 2 (el esquema crates/tc2/esquemas/hallazgos.schema.json:3 es la 3), eso es de F6-6 y la línea de veredicto sin tope
- [x] 4D-96 (Desviacion MENOR, crates/tc2/src/hallazgos/mod.rs:949) corregido y comprobado contra el informe: Caso A2-08, abierto. El esquema exige hallazgos y validar_con acepta una respuesta solo con cierres
- [x] 4D-97 (Diluvio MENOR, crates/tc2/src/hallazgos/orden.rs:255) corregido y comprobado contra el informe: Caso A2-09, abierto. Siete brazos idénticos
- [x] 4D-98 (Diluvio MENOR, crates/tc2/src/alta.rs:545) corregido y comprobado contra el informe: Caso A3-09, abierto. Envoltorio que solo reenvía a estado::tareas
- [x] 4D-99 (Desviacion MENOR, crates/tc2/src/recursos.rs:13) corregido y comprobado contra el informe: Caso A5-05, abierto. La cabecera dice que init, start y seleccionar usan evaluar_recursos; solo lo llama doctor y Momento::Init no se construye
- [x] 4D-100 (Diluvio MENOR, crates/tc2/src/inventario.rs:1196) corregido y comprobado contra el informe: Caso A5-14, abierto. Cuatro bloques en línea iguales al ayudante incidencias (:1403-1405)
- [x] 4D-101 (Diluvio MENOR, crates/tc2/src/solape.rs:405) corregido y comprobado contra el informe: Caso A6-08, abierto. Función que solo reenvía a tablero::sanear
- [x] 4D-102 (Diluvio MENOR, crates/tc2/src/lib.rs:360) corregido y comprobado contra el informe: Caso A8-14, abierto. Siete bloques current_dir aunque existe tablero::carpeta_actual (tablero.rs:811-816)
- [x] 4D-103 (Diluvio MENOR, crates/tc2/src/lib.rs:140) corregido y comprobado contra el informe: Caso A8-21, abierto. 25 veces con_json(resto); además --json solo se acepta primero en lib.rs:124-134 y con_json lo acepta en cualquier posición
- [x] 4D-104 (Desviacion MENOR, crates/tc2/src/main.rs:34) corregido y comprobado contra el informe: Caso A11-05, abierto. ExitCode escritos a mano en :34 y :75 en vez de Resultado::codigo

## Resultado

Que se hizo, por ID, en el orden del plan (95 y 99; 98, 100 y 101; 96 y 97;
102, 103 y 104), un commit por grupo y 102, 103 y 104 por separado; D1..D4 = A:

- **4D-95 - `125cc25`.** `hallazgos/mod.rs`: la cabecera enlaza la version
  del contrato a [`VERSION`] (3, como el esquema) y «eso es de F6-6» pasa a
  «no la ejecuta nadie (F1-8 decision 3, revisada el 2026-11-22)».
  `hallazgos/orden.rs:27`: `veredicto=<rojo|verde|incompleta|tope>`. Test
  nuevo `cabecera_nombra_todos_los_dictamenes` (modulo de tests nuevo en
  `orden.rs`; enumera los cuatro `Dictamen`, no hay lista de variantes).
- **4D-99 - `125cc25`.** `recursos.rs`: la cabecera dice que hoy solo lo
  llama `doctor --recursos` ([`Momento::Doctor`]) y que `Init` y `Start` son
  los momentos de F1-14 punto 8 aun sin conectar (adenda F4-6 de F1-15,
  punto 7); el doc de `Nivel::Obligatorio` igual. `Momento::Init` no se
  borra (A5-05). Sin test (documentacion); grep de «seleccionar` lo usan»,
  «version 2» y «eso es de F6-6» en `recursos.rs` y `hallazgos/mod.rs`:
  vacio (exit 1).
- **4D-98 - `65a6dce`.** Borrado `alta::leidas`; `alta.rs` (alta) e
  `importar/mod.rs:123` llaman a `crate::estado::tareas`; la parte util del
  comentario va a la llamada de `alta.rs` y el doc de `de_formato2` ya no
  nombra `leidas`. `grep -n "fn leidas" alta.rs`: vacio.
- **4D-100 - `65a6dce`.** Los cuatro bloques `format!("{} {}", i.id,
  i.motivo)` de los tests de `inventario.rs` usan el ayudante
  `incidencias`; el de `ruta` (tres campos) se queda. Quedan 2 apariciones
  de `i.id, i.motivo`: el ayudante y el de `ruta`.
- **4D-101 - `65a6dce`.** Borrado `fn sanear` de `solape.rs`;
  `use crate::tablero::sanear;` (cinco llamadas). `grep -n "fn sanear"
  solape.rs`: vacio.
- **4D-96 - `c42b3f5`.** `esquemas/hallazgos.schema.json`: la variante
  objeto de `$defs/respuesta` ya no lleva `"required": ["hallazgos"]` (el
  esquema se ajusta al codigo, D3 = A; MEN-4 de TASK-052) y su descripcion
  lo dice; `version` sigue en 3. Test nuevo en `tests/hallazgos.rs`:
  `respuesta_solo_con_cierres_cumple_el_esquema_y_se_acepta`
  (`{"cierres":[cierre]}` cumple `$defs/respuesta` con `validar_esquema` y
  `validar_con` da un cierre y cero rechazos).
- **4D-97 - `c42b3f5` y `b78e5bb`.** `hallazgos/orden.rs`: tabla
  `const SUBORDENES: [(&str, Suborden); 7]` (alias `type Suborden`, por
  `clippy::type_complexity`) y un unico brazo `[s, resto @ ..]` que la
  busca; `instrucciones`, `[]` y `suborden-desconocida` igual. Test nuevo
  `cada_suborden_despacha_a_la_suya`: cada suborden con unos argumentos que
  rechaza con un motivo propio (`sin-respuesta`, `sin-salida`,
  `origen-invalido`, `sin-rutas`, `faltan-argumentos`, `sha-invalido`,
  `numero-invalido`) da ese motivo, y la tabla tiene 7 entradas.
- **4D-102 - `6787bbd`.** Los siete `match std::env::current_dir()` de
  `lib.rs` (`orden_git`, `orden_identidad`, `de_una_tarea`,
  `orden_revisoras`, `orden_seleccion`, `orden_estimar`, `orden_new`) usan
  `tablero::carpeta_actual(nombre)`. `grep -c "current_dir()"
  crates/tc2/src/lib.rs` = 0. Sin test (mismo informe, `Resultado::Error` y
  `CARPETA_ACTUAL` que antes).
- **4D-103 - `66173e7` y `b78e5bb`.** `ejecutar_en`: tras los brazos
  exactos (`estado --stdin`, `--version`), `split_first` (sin orden ->
  uso), `con_json(resto)` una sola vez y `match orden.as_str()` con un
  brazo por orden; `guardar`, `actualizar-rama` y `new` entran por el mismo
  camino (desaparecen los dos `match` de solo-primero). Sin orden y orden
  desconocida salen por `uso_de_tc2`. El comentario de `con_json` deja el
  contrato y la decision 4 del ADR F1-4 gana una adenda de una linea (D2 =
  A). Tests nuevos en `lib.rs`: `json_detras_en_guardar_actualizar_rama_y_new`,
  `json_en_cualquier_posicion_se_quita_de_los_argumentos` y
  `sin_orden_o_desconocida_es_uso_con_su_mensaje` (sustituye a
  `sin_orden_falla`, que solo miraba el codigo; ahora mira codigo, stdout
  vacio y el mensaje exacto con el uso global para `[]`, `["nada"]` y
  `["--json"]`).
- **4D-104 - `382edb2` (y `66173e7` en `lib.rs`).** `main.rs`:
  `ExitCode::from(Resultado::Uso.codigo())` (argumento no UTF-8) y
  `ExitCode::from(Resultado::Error.codigo())` (stdout cerrado). En
  `lib.rs`, los dos `codigo: 2` de falta de orden y orden desconocida son
  `Resultado::Uso.codigo()` dentro de `uso_de_tc2` (van en el commit de
  4D-103, que reescribe esos brazos). Los `codigo: 0` de `--version` y de
  salidas de texto plano no son un `Resultado` y se quedan. Test nuevo en
  `tests/cli.rs`: `argumento_no_utf8_sale_con_el_codigo_de_uso` (byte
  `0xff` en Unix, sustituto UTF-16 suelto en Windows; codigo 2, stdout
  vacio y el mensaje). La rama de `:75` (stdout cerrado) no tiene test: la
  mira la revision.

**Comprobacion previa de 4D-103 (scripts que llaman con `--json` detras):**
`git grep` de `guardar`, `actualizar-rama` y `tc2 ... new` en `.github`,
`xtask`, `plantillas`, `instalar`, `.claude` y `.taskcode`: **ninguna
llamada** (el plugin de la 2.0 no esta en el repo). En `docs/` solo salen las
trazas de `taskctl guardar` de la PoC de F1-4 y menciones en ADR/CHANGELOG,
sin `--json`. En los tests, `--json` solo va delante (`tests/alta.rs:147`,
`:462`, `tests/git_binario.rs:56`, `lib.rs`), que no cambian de resultado.
Ningun script cambia de resultado.

**Divergencias con el plan:**

1. 4D-104: los `codigo: 2` de `lib.rs` van en el commit de 4D-103 (el
   brazo se reescribe ahi como `uso_de_tc2`), no en el de 4D-104.
2. 4D-103 test 3: ademas de `[]` y `["nada"]`, `["--json"]` (sigue siendo
   orden desconocida «--json»); sustituye a `sin_orden_falla` en vez de
   sumarse (era un subconjunto).
3. 4D-97: alias `type Suborden` por clippy; el test usa argumentos que dan
   un motivo distinto por suborden para que cruzar dos entradas se vea
   (sin argumentos, `abiertos`, `desde` y `prompt` comparten
   `faltan-argumentos`).
4. `b78e5bb`: arreglo de los avisos de clippy de los tests nuevos
   (`panic!`/`expect` en tests de la lib y `type_complexity`), en un commit
   aparte tras ver clippy en rojo.
5. Las ediciones por script en Windows comen alguna barra invertida; se vio
   en el test de 4D-96 (`\n` del `format!`) y se corrigio antes del commit.
   En HEAD ya habia literales con salto de linea real en vez de `\n`
   (`--version`, los dos mensajes de uso de `ejecutar_en`); los de
   `ejecutar_en` quedan con `\n` al reescribirse.

**Visto fuera del plan (sin tocar):**

- `USO_GUARDAR` (`tc2 guardar "<mensaje>" <rutas...>`) no lleva `[--json]`,
  aunque `guardar` lo aceptaba ya delante y ahora en cualquier posicion; el
  plan daba por hecho que todos los `USO_*` lo ponen.
- MENOR pendiente (D4 = A): el bloque `current_dir` -> `CARPETA_ACTUAL`
  sigue duplicado fuera de `lib.rs` en `importar/mod.rs:261`,
  `roadmap/mod.rs:265`, `confianza/mod.rs:323`, `siguiente.rs:43` y
  `verificacion/ejecutar.rs:68` (`roadmap` -> `tablero` cerraria un ciclo,
  `tablero.rs:435`). `hallazgos/orden.rs:450` (`NO_SE_LEE`) y
  `progreso/mod.rs:361` (`.ok()`) son otro comportamiento.
- `docs/auditoria-4d.md:6078` cita el esquema viejo con `required`; es el
  informe historico de la primera auditoria y no se toca.

**Evidencias locales (`CARGO_TARGET_DIR` fuera del repo, en
`%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-168-impl`):**

- `cargo fmt --all --check` sin cambios; `cargo clippy --workspace
  --all-targets --locked -- -D warnings` sin avisos (tras `b78e5bb`);
  `cargo test --workspace --locked --no-fail-fast`: **950 pasados, 0
  fallidos, 13 ignorados** (51 suites).
- Comprobaciones con grep del plan: `grep -c "current_dir()"
  crates/tc2/src/lib.rs` = 0; `fn leidas` en `alta.rs`, `fn sanear` en
  `solape.rs` y las frases viejas de las cabeceras: vacio.

**CI:** push de `b78e5bb`: `ci` 46227840091 y `release` 46227840115
(en curso al anotarlo). Por el fallo conocido de los workflows (sin jobs
desde TASK-167), no se esperan ni se relanzan: NO VERIFICADO en CI.

## Autorrevision

- 4D — b78e5bb: helper buscado (`tablero::carpeta_actual`,
  `tablero::sanear`, `crate::estado::tareas`, `Resultado::codigo`,
  `con_json`, `incidencias` de los tests de `inventario.rs`, `VERSION` de
  `hallazgos`, `validar_esquema` de `tests/hallazgos.rs`; nuevos solo la
  tabla `SUBORDENES` con su alias `Suborden` y `uso_de_tc2`, que junta los
  dos brazos de uso de `ejecutar_en`; no habia otra tabla de subordenes),
  usos buscados (2 llamadas a `alta::leidas`, 5 a `sanear` en `solape.rs`,
  4 bloques `format!` en `inventario.rs`, 7 `current_dir()` en `lib.rs`,
  llamadas a `guardar`/`new`/`actualizar-rama` en scripts = 0), criterios
  citados (4D-95 a 4D-104), 6 tests nuevos mutados (y 1 mutante de control
  sobre el ayudante de 4D-100)
  - M1 (4D-95): quitar `|tope` de la cabecera de `hallazgos/orden.rs`.
    ROJO: `cabecera_nombra_todos_los_dictamenes` («falta tope en
    veredicto=<rojo|verde|incompleta>»). Restaurado.
  - M2 (4D-100, control): `incidencias` con `format!("{}:{}", ...)` en
    `inventario.rs`. ROJO: 5 tests (`plugins_ilegibles_no_cuentan`,
    `entrada_de_plugin_que_no_es_lista`,
    `nombres_y_rutas_que_saldrian_de_su_carpeta`,
    `lee_lo_instalado_y_habilitado`, `sincronizados_desde_claude_ai`).
    Restaurado.
  - M3 (4D-96): volver a poner `"required": ["hallazgos"]` en
    `hallazgos.schema.json`. ROJO:
    `respuesta_solo_con_cierres_cumple_el_esquema_y_se_acepta` («oneOf casa
    con 0»). Restaurado.
  - M4 (4D-97): cruzar `validar` y `veredicto` en `SUBORDENES`. ROJO:
    `cada_suborden_despacha_a_la_suya` (`sin-salida` frente a
    `sin-respuesta`). Restaurado.
  - M5 (4D-97): quitar la entrada `ronda` (tabla de 6). ROJO: el mismo test
    (7 frente a 6). Restaurado.
  - M6 (4D-103 test 1): solo-primero para `guardar`, `actualizar-rama` y
    `new` en `ejecutar_en` (`lib.rs`). ROJO:
    `json_detras_en_guardar_actualizar_rama_y_new`. Restaurado.
  - M7 (4D-103 test 2): `con_json` que solo mira la primera posicion. ROJO:
    `json_en_cualquier_posicion_se_quita_de_los_argumentos` y
    `json_detras_en_guardar_actualizar_rama_y_new`. Restaurado.
  - M8 (4D-103 test 3): sin orden sale como orden desconocida «»
    (se pierde el caso `[]`). ROJO:
    `sin_orden_o_desconocida_es_uso_con_su_mensaje`. Restaurado.
  - M9 (4D-104): `ExitCode::from(1)` para el argumento no UTF-8 en
    `main.rs`. ROJO: `argumento_no_utf8_sale_con_el_codigo_de_uso` (Some(1)
    frente a Some(2)). Restaurado.
  - Cada mutante se aplico sobre una copia guardada del fichero y se
    restauro desde esa copia (`cmp` igual) con `touch` para recompilar;
    M6 y M7 se repitieron sobre el codigo final de los tests (tras
    `b78e5bb`) con el mismo ROJO.
- 4D ronda 1 — 2e23f2b: MEN-1 de code-quality, usos buscados (`USO_GUARDAR` en el catalogo, los dos tests que fijan su texto: `tests/git_binario.rs` y `contrato.rs`; los otros 29 `USO_*` ya llevan `[--json]`), 0 tests nuevos (los dos existentes fijan el texto nuevo; con el texto viejo caen); tc2 lib 475 ok, git_binario 2 ok, clippy limpio.
- 4D ronda 2 — b65ed26: IMP-1, usos buscados (`grep -rn "paths...>"` en crates y docs: solo quedaba `tests/cli.rs:67`; el ejemplo historico de `docs/adr/F1-4...:222` es una traza de la PoC y no se toca), 0 tests nuevos; suite completa del workspace 950 ok, 13 ignorados, clippy y fmt limpios.

## Rondas extra

- Ronda 3: la decide el orquestador con la consigna de Carlos «si necesitas respuestas usa la opcion recomendada» (2026-11-26): el IMP-1 de la ronda 2 es una linea de test (`tests/cli.rs:67`) ya corregida con la suite completa en verde; una ronda acotada mas cuesta poco y cierra con revision.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T04:21:05Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T04:29:40Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T04:29:42Z | start | automatico | persona | 0.20.0 |
| 2026-11-29T05:19:09Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T06:01:06Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T06:23:40Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T06:43:23Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T04:29:40Z | diseno | agente:a23f25bf8bfa5c998 | 86 | 106143 | 2880488 | 29300 | 67 | 3016017 | - | - |
| 2026-11-29T05:19:09Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 12 | 5831 | 878583 | 2010 | 0 | 886436 | - | - |
| 2026-11-29T05:19:09Z | implementacion | agente:afd9375acb7b7280f | 228 | 411244 | 15136662 | 62357 | 22 | 15610491 | - | - |
| 2026-11-29T06:01:05Z | revision | agente:a2aed3dd9d5c7aa6b | 76 | 342531 | 3316181 | 14007 | 3 | 3672795 | 1 | rust-wasm-reviewer |
| 2026-11-29T06:01:06Z | revision | agente:a2ee500244cf73982 | 36 | 102754 | 1458291 | 10042 | 15 | 1571123 | 1 | code-quality-reviewer |
| 2026-11-29T06:23:31Z | revision | agente:a69d82d880d907fc6 | 28 | 90327 | 1008128 | 10693 | 2 | 1109176 | 2 | rust-wasm-reviewer |
| 2026-11-29T06:27:10Z | revision | agente:a0bf2b175ddb868e9 | 28 | 85731 | 983731 | 8196 | 5 | 1077686 | 3 | rust-wasm-reviewer |

## Revisores no relanzados

- ronda 2: code-quality-reviewer - solo tenia hallazgos MENOR pendientes y la correccion no toca sus ficheros

## Duracion

- Estimada: 180 min
- Real (de la rama abierta al cierre con merge, sin pausas): 134 min
- Paso de la hora: 134 min reales frente a 180 estimados
- Cierre (finish): 967 s, de 2026-11-29T06:27:16Z a 2026-11-29T06:43:23Z
