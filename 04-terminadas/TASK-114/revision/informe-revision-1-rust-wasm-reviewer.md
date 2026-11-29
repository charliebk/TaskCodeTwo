# Informe de revision — TASK-114 (ronda 1)

- Commit revisado: 68c163bd8a991a72c346bd3d964eabdfea5797d2 (la rama sigue en e44ae1f, que solo añade la peticion)
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | docs/distribucion/instalar.md:366 | implementacion |
| MEN-2 | MENOR | corregido | xtask/src/instaladores.rs:16 (y xtask/src/workflows.rs:796) | implementacion |
| MEN-3 | MENOR | corregido | plugin/bin/tc2.cmd:14 | implementacion |

### MEN-1 — La doc sigue diciendo que el arreglo de `compatible` es siempre `tc2 actualizar --cli` (4D, Desviacion)

`docs/distribucion/instalar.md:366`: «`compatible` sale con `rechazada` (3), `motivo=protocolo-incompatible` y el
arreglo `tc2 actualizar --cli`». Tras D1 (`2bc6bd5`) eso solo vale para un `tc2` del instalador con protocolo mas
viejo que el rango. Con un `tc2` mas nuevo que el rango, o el de la cache del plugin, el arreglo es
`actualizar-el-plugin`; con un gestor, `actualizar-con-el-gestor gestor=<g>`. Es la doc de la propia funcion que
cambia la tarea y no se tocó (`git grep` de `protocolo-incompatible` fuera de codigo: solo esa linea). Arreglo: una
frase con las tres salidas.

### MEN-2 — Un segundo lector de ficheros del repo en xtask, sin unificar (4D, Duplicacion)

El diff convierte `instaladores::leer` en `leer_del_repo` (pub(crate)) pero `workflows::leer` (workflows.rs:796) es
el mismo cuerpo (`CARGO_MANIFEST_DIR` + `..` + ruta + `read_to_string` + `panic!`) mas `sin_crlf`. Ya existia, pero
la tarea hace publico el helper y deja dos. La diferencia (CRLF) es real: `leer_del_repo` no normaliza, y los
tests de `lanzadores.rs` comparan bytes y exigen `\r` o su ausencia, asi que dependen de `.gitattributes`
(`plugin/bin/*` LF, `*.cmd` CRLF) y no de `core.autocrlf`. Arreglo: `workflows::leer` = `sin_crlf(&leer_del_repo(..))`.
No es IMPORTANTE: son 4 lineas y no hay divergencia de comportamiento hoy.

Tambien se miraron los otros candidatos de la peticion: `leer` ~ `leer_del_repo` (94 %) es una envoltura, no una
copia; `powershell` de xtask frente a `desinstalar/puertos.rs:111` viven en cajas distintas y hacen cosas distintas
(el de xtask ejecuta un script de prueba); `temporal`, `Fallo`/`fallo_sh`, `lanzar` y `rojo` de
`.github/scripts/probar-*.sh` son homonimos de otro dominio (los `.sh` no son de mi parte del diff; que `rojo`
este tres veces con distinto prefijo lo dejo a quien revise CI).

### MEN-3 — Un `cli.lock` con `"` o `&` en `version:` rompe `tc2.cmd` en vez de delegar en `tc2.ps1`

Reproducido en Windows con el `tc2.cmd` del repo y `cli.lock` con `version: "2.0.0" & echo INYECTADO & rem "`:
`cmd.exe /d /c tc2.cmd version` imprime «No se esperaba & en este momento.» y sale con **255**. No hay inyeccion
(`INYECTADO` no se ejecuta: la expansion de `%%~b` ocurre tras el analisis, y la de `%tc2_v%` falla al analizar),
pero el comentario del `.cmd` promete que una version con caracteres fuera de `[0-9A-Za-z.-]` delega en `tc2.ps1`
(que da 3 con arreglo). Con `^` si delega (reproducido). El `cli.lock` lo escribe `cargo xtask cli-lock`, que ya
valida la version (`distribucion::version_valida`), asi que solo se llega con un fichero manipulado y el fallo es
cerrado: por eso MENOR. Arreglo: aceptarlo y ajustar el comentario («salvo `"`, `&`...»), o validar antes de
expandir.

### Nota de cobertura (no es hallazgo)

Mutante propio: quitar `chmod 755 "$ic_tmp" &&` de `instalar_en_cache` (plugin/bin/tc2) deja **verdes los 9 tests de
`lanzadores`**: `la_descarga_solo_deja_en_la_cache_un_binario_comprobado` mira el contenido y el nombre, no el bit de
ejecucion. Lo cubre el job `lanzador-ensayo` de CI (C1: la segunda llamada sin servidor falla si el binario no es
ejecutable), que no he podido reproducir en Linux/macOS desde esta maquina. Añadir `[ -x ]` al test de xtask lo
haria local (en Windows con Git Bash el bit no significa nada, asi que habria que condicionarlo).

## Regla 4D

- Duplicacion: MEN-2
- Desviacion: MEN-1
- Diluvio: cumple (las tres funciones nuevas de `version.rs` son una funcion y un `match`; los lanzadores copian
  los instaladores y un test lo ata byte a byte, sin capas nuevas)
- Disfraz: cumple (los 10 tests nuevos comprueban resultados; el mutante de arriba es el unico que sobrevive y no
  es un test que descarte el resultado)

## Alcance

Ficheros del diff que casan con los patrones de Rust: `crates/tc2/src/{grafo,inventario,lib,version}.rs`,
`crates/tc2/src/plataforma/github.rs`, `crates/tc2/src/i18n/catalogo/actualizar.rs`, `crates/tc2/tests/{init,soporte}.rs`,
`xtask/src/{instaladores,lanzadores,main,workflows}.rs`. Leidos además los tres lanzadores (`plugin/bin/tc2`,
`tc2.cmd`, `tc2.ps1`), que son el objeto de los tests de xtask.

Limite JS-WASM: sin cambios. El diff no toca ninguna firma `#[wasm_bindgen]` ni tipo que cruce el limite; el
crate no se compila a `wasm32` en esta tarea. No hay `unsafe` nuevo, ni `unwrap`/`expect` nuevos fuera de tests
(en `xtask/src/lanzadores.rs` es modulo `#[cfg(test)]` con `#![allow(clippy::panic)]` y motivo).

## Reproduccion

- Clon del repo local en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-114-r1-rust`, rama de la tarea,
  `CARGO_TARGET_DIR` dentro del clon. Windows 11, Git Bash. Carpeta borrada al terminar.
- `cargo fmt --all --check`: OK.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: OK, sin avisos.
- `cargo test --workspace --locked --no-fail-fast`: salio 0; **962 pasados, 0 fallidos, 13 ignorados** en 51
  suites (misma cifra que la autorrevision). Incluye `version::tests::el_arreglo_depende_de_la_direccion_y_del_modo`,
  `tests::compatible_fuera_de_rango_es_rechazada_con_el_arreglo` y los 9 de `lanzadores` (con PowerShell 5.1/pwsh
  reales y bash de Git).
- Mutacion: `chmod 755` fuera de `instalar_en_cache` -> `cargo test -p xtask lanzadores` 9/9 verde (ver nota de
  cobertura). Restaurado con `git checkout`. No repeti los 15 mutantes de la autorrevision.
- MEN-3: ejecucion directa de `tc2.cmd` con `cli.lock` manipulado (arriba).
- No ejecutado por mi: `probar-lanzador.sh` ni los jobs de CI (macOS, Linux, win-arm64); me apoyo en los
  resultados que cita la tarea (CI `release` 46246375508), sin verificarlos. No se compila a `wasm32`.

## Revisado sin hallazgos

- `version.rs` / `lib.rs` D1: `PROTOCOLO > b` decide la direccion bien (`leer_rango` garantiza a <= b); los
  cuatro casos y el caso sin `current_exe` (cae a `Instalador`) estan cubiertos; los dos textos nuevos tienen es y
  en. Ojo menor, sin hallazgo: el test de `lib.rs:742` depende del `current_exe` real (falla si el `target` cuelga de
  una ruta tipo `node_modules/` o `/opt/homebrew/`); no es alcanzable en un uso normal.
- `plugin/bin/tc2` (sh): lectura de `cli.lock` sin procesos con CRLF, regla de version (atada a Rust caso a caso),
  descarga a temporal con pid + sha256 de 64 hex + `mv`, `trap` de limpieza, anti-bucle con
  `TC2_LANZADOR_APARTE` y exclusion de la carpeta propia, status line sin descarga. Sin defecto demostrable.
- `tc2.ps1`: mismo flujo; `$ErrorActionPreference` se restaura en `Use-Aparte` salvo si el exe no arranca (cae al
  catch general con 3 en vez de seguir; caso de borde, no hallazgo).
- `bash()` de `workflows.rs` por `eval "$XTASK_SCRIPT"`: el resto de tests de xtask pasan.
- Los cambios fuera del plan (`grafo.rs`, `github.rs` con `#[path]` fuera de `mod tests`, `inventario.rs` ignorado
  en macOS con motivo, `init.rs`, `soporte.rs`): mecanicos y con motivo; `#[allow]` con comentario.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/instalacion.rs` (`Modo`, `detectar_modo`, `Entorno::modo`): para comprobar los casos del match de
  D1 y la dependencia de `current_exe` del test de `lib.rs`.
- `crates/tc2/src/lib.rs:725-752` (test de `compatible`) y `crates/tc2/src/actualizar_cli.rs:227`: ver quien mas
  produce `actualizar-el-plugin`.
- `docs/distribucion/instalar.md:355-370`: MEN-1.
- `plugin/bin/tc2`, `tc2.cmd`, `tc2.ps1` y `.github/scripts/probar-lanzador.sh` (cabecera): son lo que prueban los
  tests de xtask; no se podia juzgar `lanzadores.rs` sin ellos.
- `xtask/src/main.rs:640-655`: descartar un tercer lector de ficheros del repo (no lo es).

## Estado de los hallazgos (ronda 1)

- MEN-1: corregido (ea573cc)
- MEN-2: corregido (ea573cc)
- MEN-3: corregido (ea573cc)
