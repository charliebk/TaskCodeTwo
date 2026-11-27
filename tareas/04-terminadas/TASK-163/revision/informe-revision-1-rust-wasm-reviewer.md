# Informe de revision — TASK-163 (ronda 1)

- Commit revisado: 781a577710f11198874b3eda21f4228c5fc322c2
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/confianza/mod.rs:296 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/i18n/catalogo/cli.rs:41 | especificacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Recomendacion de veredicto: `aprobada-con-correcciones` (ningun CRITICO ni IMPORTANTE; dos MENOR documentados).

### MENOR-1 — El texto final del uso de `confiar` queda sin ningun test tras partir `USO_CONFIAR`
- Donde: crates/tc2/src/confianza/mod.rs:296 (con `i18n/catalogo/verificacion.rs:5-11`)
- Que pasa: 4D-67 parte `USO_CONFIAR` en `USO_CONFIAR` (sin hueco) y `CLAVES_CONFIABLES` (`{uso} (se pueden confiar: {claves})`) y `confianza::orden` los compone. El `## Resultado` afirma que «el texto final no cambia», pero ningun test comprueba ese texto, ni antes ni ahora.
- Reproduccion: en el clon, mutante `.con("claves", CLAVES.join(", "))` -> `.con("claves", "x")` en `confianza::orden` (uso). `cargo test -p tc2 --lib confianza`: `4 passed; 0 failed`. `cargo test -p tc2 --test verificar`: `16 passed; 0 failed; 1 ignored`. El mutante sobrevive. A mano, el binario compilado da `uso: confiar [--json] <clave> (se pueden confiar: verificacion.comando)`, igual que antes: el codigo es correcto, lo que falta es la red.
- Impacto: un cambio futuro en la composicion (hueco `{uso}` o `{claves}` mal puesto) saldria en verde. `usos_con_prefijo_y_sin_huecos` solo mira `USO_CONFIAR`, no la frase compuesta. Sin efecto hoy.
- Sugerencia: una asercion en un test de `confianza` (o del CLI sin argumentos) que compare el diagnostico de `confiar` sin clave con `USO_CONFIAR.es` + ` (se pueden confiar: ` + `CLAVES.join(", ")` + `)`, en los dos idiomas.

### MENOR-2 — `TITULO_ENTRE_COMILLAS` sigue repitiendo a mano el uso de `new` tras unificar sus dos usos (D1)
- Donde: crates/tc2/src/i18n/catalogo/cli.rs:41
- Que pasa: D1 borra `USO_NEW` y deja `USO_NEW_CAMPOS` como unico uso de `new`, pero `TITULO_ENTRE_COMILLAS` lleva escrito `new [--json] "<titulo>"` (y su version en ingles) dentro de su frase. Es una tercera copia, abreviada a proposito (sin `[campos]`), que ya no sale de ninguna fuente. El implementador la anoto en «Visto fuera del plan» y no la toco.
- Reproduccion: `tc2 new a b` (dos titulos sin comillas) -> diagnostico `argumentos-de-mas` con `pon el titulo entre comillas: new [--json] "<titulo>"`; buscado con Grep `new \[--json\]` en `crates/tc2/src`: el unico otro sitio con ese texto es `USO_NEW_CAMPOS` (`importar.rs`). No hay test que ate las dos.
- Impacto: si cambia la sintaxis de `new` (por ejemplo el orden de `--json`), esta ayuda queda desactualizada sin aviso. Se clasifica MENOR y no IMPORTANTE porque es un ejemplo dentro de una frase de ayuda, no una regla que pueda divergir en comportamiento, y queda fuera del alcance escrito de 4D-67 (el USO global).
- Sugerencia: pasar a otra tarea o aceptarlo con ese motivo; si se corrige, que la frase lleve el uso por hueco (`{uso}`) con `USO_NEW_CAMPOS`, o un test que compruebe que ambas contienen `new [--json] "<titulo>"`.

## Regla 4D

- Duplicacion: MEN-2 (los seis IDs de la tarea quedan unificados; solo resta la copia abreviada del uso de `new`, MENOR)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (MEN-1 es falta de red, no un test que aparente cubrir)

## Alcance

Ficheros del diff que casan con `**/*.rs` (16 de 16): `alta.rs`, `confianza/mod.rs`, `config/claves.rs`, `config/mod.rs`, `hallazgos/ronda.rs`, `i18n/catalogo/{cli,mod,verificacion}.rs`, `i18n/mod.rs`, `lib.rs`, `plan/{aprobar,guardar,operacion,plantillas}.rs`, `verificacion/{ejecutar,informe}.rs` (todos bajo `crates/tc2/src/`).

Limite JS-WASM: sin cambios. No hay `#[wasm_bindgen]` en el diff ni tipos exportados; es un CLI nativo. La API publica de `tc2` cambia solo en lo interno del crate: se borran `verificacion::ejecutar::PERFILES` y `cli::USO_NEW`, y se anaden `Perfiles::{NOMBRES, de, RAPIDA..}`, `CheckRun::{es_revision_de, terminado}`, `plantillas::{numero_de_ronda, ronda_de_peticion}` y `catalogo::usos`. Grep en `crates/` y `xtask/`: ningun otro llamador de lo borrado.

## Reproduccion

- Clon: `git clone --branch fix/task-163-regla-4d-listas-repetidas-en-verificacio` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-163-r1\clon` (fuera del repo), `CARGO_TARGET_DIR` propio. HEAD del clon `707a43e` = `781a577` mas el commit de la peticion (solo fichero de tarea; el codigo es el mismo).
- Build: `cargo test` compila el workspace sin avisos. Solo nativo; el proyecto no compila a `wasm32`.
- `cargo fmt --all --check`: limpio. `cargo clippy --workspace --all-targets --locked -- -D warnings`: sin avisos (salida 0).
- Suite (una vez, sin la peticion con verificacion previa): `cargo test --workspace --no-fail-fast` -> **926 pasados, 0 fallidos, 13 ignorados, 51 suites**. Coincide con lo que anota el implementador.
- Mutantes propios (cada uno aplicado solo en el clon, restaurado con `git checkout`, con el test concreto):
  1. `CheckRun::es_revision_de` sin comprobar la App (`is_some_and(..)` -> `true`): ROJO, `cargo test -p tc2 --lib hallazgos::ronda` 2 fallidos (`una_sola_regla_del_check_revision_ia` y otro).
  2. `Fin::Timeout if perfil == Perfiles::RAPIDA` -> `COMPLETA`: lib en verde (`2 passed`), pero ROJO en `tests/verificar.rs` (`hook_bloquea_con_timeout_fuera_de_rapida_y_resume_15_lineas`, `hook_y_orden_deciden_igual_y_timeout_en_rapida_no_es_rojo`).
  3. `informe::leer` sin comprobar el perfil (`if false`): ROJO, `lo_que_el_contrato_no_admite_es_error`.
  4. `config/claves.rs` con `perfil(Perfiles::RAPIDA, ..)` en lugar de `PESADA`: ROJO, `tests/config.rs` (`esquema_publicado_es_el_generado`, `traduccion_de_toolsaweb_de_f1_11_es_valida`).
  5. `ronda_mayor` sin el testigo de redaccion (`peticion-plan-N`): ROJO, 3 fallidos (`ronda_mayor_y_juegos_coinciden_con_ceros_delante`, `cambios_pedidos_cierran_la_ronda`, `rondas_y_carril`).
  6. `uso_global` uniendo con `" | "` en vez de `" | tc2 "`: ROJO, `uso_global_sale_de_los_uso`.
  7. Uso de `confiar` con `claves` = `"x"`: **VERDE** en `--lib confianza` y `--test verificar` (MEN-1).
- Binario real (`tc2 xx`, `tc2 confiar`, `tc2 new`): el uso global lista `doctor --recursos`, `init --aplicar-puertas`, `status --seguir` y `seleccion`; el de `confiar` conserva su texto exacto; `new` sin titulo da `USO_NEW_CAMPOS`. El uso global pasa de unos 1400 a unos 2960 bytes (es): es el riesgo aceptado en el plan (D2/D4), no un hallazgo.

## Revisado sin hallazgos

- 4D-69 (`i18n/mod.rs`): `recorrer` es equivalente al bucle anterior en `texto` y `huecos` (llave suelta como literal, `{}` y `{A}` no son hueco); las `Literal("")` vacias no cambian la salida. Test con bordes y mutante del implementador (M1) confirmados por lectura.
- 4D-68 (`catalogo/mod.rs`): `modulos!` genera `pub mod` y `todos()` de la misma lista; los 24 modulos coinciden con los de `develop`.
- 4D-67: `usos()` filtra por el ultimo segmento `USO_`; hay 30 entradas `USO_*` y cada orden despachada en `lib.rs` tiene la suya. `FALTA_LA_ORDEN`/`ORDEN_DESCONOCIDA` solo cambian de `con_mensaje` a `con` con el texto ya compuesto. `catalogo_completo` sigue exigiendo los mismos huecos en es y en (`ordenes` en los dos).
- 4D-64: `Perfiles::de` usa las constantes como patron de `match`; `leer_argumentos` y `informe::leer` validan contra `NOMBRES`. Las copias que quedan estan fuera del alcance o atadas por test: `USO_VERIFICAR` (test `perfiles_una_sola_fuente`), el `enum` de `informe-verificacion.schema.json` (test de esquema), `config.schema.json` (test generado), `carril::NOMBRES_PERFIL` (otro concepto: lleva `completa y pesada`, no `pesada`), `xtask` (solo `rapida|completa`, no depende de `tc2`) y el `case` de `.github/workflows/verificacion.yml:148` (shell de CI sin test que lo ate; copia previa a la tarea y fuera de los tres sitios del informe de auditoria).
- 4D-65: `es_revision_de` + `terminado` equivalen punto por punto a los dos predicados anteriores; los otros `revision-ia` del codigo (`puertas.rs`, `revision/mod.rs`, `github.rs`) son otro tipo (`CheckRunApi`, listas de checks), no la regla de «el que cuenta».
- 4D-66: `ronda_mayor`, `juegos_de_rondas` y `guardar::destino_valido` leen ahora con `numero_de_ronda`/`ronda_de_peticion`. `roles::todos()` cubre la escalera y `brainstorm-rendimiento`, asi que ningun nombre que escribe `tc2` queda fuera de `de_r`. Se rechaza `-0` y `-01` en los tres (lo que ya hacia `guardar`); `tc2` no los escribe. La redundancia de `juegos_de_rondas` (agrupar por `u32` y comparar con `nombre_peticion_rol`) es doble defensa, no un fallo.
- Sin `unwrap`/`expect`/`panic` nuevos en codigo de produccion; solo el `debug_assert!` que ya existia. Sin `unsafe`, sin numerica en `f64`, sin cruces JS-WASM.

## Lecturas fuera del contexto permitido

- crates/tc2/src/plan/roles.rs: comprobar que `roles::todos()` incluye todos los roles cuyo nombre escribe `tc2` (4D-66, `ronda_mayor` filtra por escritores).
- crates/tc2/src/carril.rs: `NOMBRES_PERFIL` repite tres de los cuatro nombres de perfil (4D-64); es otro concepto (`completa y pesada`).
- crates/tc2/src/contrato.rs: ver si el cambio de clave del mensaje de `confiar` (`CLAVES_CONFIABLES`) llega al JSON; no llega, solo el texto.
- xtask/Cargo.toml, xtask/src/main.rs: ver si `xtask` comparte la lista de perfiles de F1-7; tiene la suya (`rapida|completa`) y no depende de `tc2`.
- .github/workflows/verificacion.yml: copia de la lista de perfiles en un `case` de shell (4D-64, usos fuera del diff).
- crates/tc2/tests/verificar.rs y crates/tc2/tests/config.rs: confirmar que los mutantes 2 y 4 los rompen un test de integracion.
