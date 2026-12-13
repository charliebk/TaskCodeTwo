# Informe de revision — TASK-190 (ronda 2)

- Commit revisado: a02a50260c17d2473f19a9968ba72c99ede09fbb
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/confianza/mod.rs:226 | plan |
| IMP-2 | IMPORTANTE | aceptado | crates/tc2/src/confianza/cierre.rs:132 | plan |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/confianza/cierre.rs:145 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 (corregido, con un residuo que pasa a IMP-2)

La orden de la ronda 1 (`.\chequeo README.md`, sin `confianza_incluye`) ya sale con
`motivo=sin-ejecutable` y no se guarda nada. Reproducido en el clon con `chequeo.bat` y
`README.md` versionados: `confiar` sale 3, `motivo=sin-ejecutable`, y el mensaje pide declarar
en `confianza_incluye`. Tambien se comprobo que `verificar` da `confianza=nunca` y no ejecuta.
La clase de fallo que describia IMP-1 (nombrar un fichero que no es lo que se ejecuta) sigue
abierta por el caso de IMP-2: por eso IMP-1 se da por corregido solo en su reproduccion literal.

### IMP-2: nombrar cualquier script versionado basta para que un modulo ejecutado sin nombrar quede confiado

`nombra_ejecutable` acepta la orden si nombra por ruta **cualquier** script o binario versionado,
aunque no sea lo que la orden ejecuta. Con `python -m chequeo tools\otro.bat` (`tools/otro.bat`
versionado y ajeno a la orden, `chequeo.py` versionado sin nombrar) el cierre queda con
`otro.bat` y `confiar` sale 0 (`ficheros=1`). Despues se cambia `chequeo.py` y se commitea:
`verificar --perfil rapida` da `confianza=confiado`. Es el caso N1 de la auditoria con un
fichero extra nombrado: `python -m x` sigue sin fallar cerrado cuando la orden tiene
cualquier script. El criterio 1 de la tarea pide rechazar la orden con cierre que no cubre lo
que ejecuta; aqui el cierre no lo cubre y se acepta.

Reproduccion: clon `task-190-r2-rust`, sonda temporal en `tests/r2_sonda.rs` (borrada al
terminar), `confiar` y `verificar` con `comun::verificacion::Caso`, salida `SONDA bypass ...`.

Correccion sugerida (no la fija este informe): exigir que el script o binario nombrado sea el que
la orden ejecuta (el primer token ejecutable), o declarar en el mensaje y en la documentacion
que `python -m x` solo queda cubierto si la orden nombra el propio modulo.

### IMP-3: rechazo falso de ordenes legitimas con interprete no incluido en SCRIPT

El diff de la ronda 1 restringe `nombra_ejecutable` a `es_script` (la lista `SCRIPT` de la
ronda 0, sin `.rb`, `.pl`, `.jar`, `.dll`...) mas `.exe`/`.com`. Con la ronda 0 (y sin
`nombra_ejecutable`) estas ordenes se confiaban. Ahora se rechazan:

- `ruby tasks/build.rb` con `tasks/build.rb` versionado: `confiar` sale 3, `motivo=sin-ejecutable`.
- `java -jar tools/x.jar` con `tools/x.jar` versionado: `confiar` sale 3, `motivo=sin-ejecutable`.

Es fallo cerrado, no permite confiar nada que no deba, pero el mensaje dice "no nombra por ruta
ningun script ni binario versionado", que es falso en estos casos. Se puede corregir ampliando
`SCRIPT` o `es_binario`, o cambiando el mensaje para decir que la extension no es de
ejecutable reconocido.

## Regla 4D

- Duplicacion: cumple (`nombra_ejecutable` reutiliza `candidatos` e `Indice::versionado`; no hay copias)
- Desviacion: cumple (sin cambios de firma publica; `estado` y `confiar` usan la misma `insuficiente`)
- Diluvio: cumple (`es_binario` es una funcion de tres lineas, sin tipos nuevos)
- Disfraz: cumple para la suite. Los tests nuevos ejercen el rechazo y el caso legitimo, pero ninguno cubre el caso de IMP-2 ni el de IMP-3, por eso no se ve el fallo.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-190-r2-rust`, rama `fix/task-190-confianza-de-verificar-con-cierre-vacio` (HEAD 6ad1cfa8, codigo igual a a02a5026). El repo original no se toco.
- Build y suite: `cargo test -p tc2 --locked --test verificar --test seguridad` en verde:
  - seguridad: 6 ok.
  - verificar: 19 ok, 1 ignorado (`presupuesto_de_un_segundo_con_un_cierre_como_el_de_toolsaweb`, pesado, solo a mano con `--release`).
  - Con `CARGO_TARGET_DIR` propio dentro del clon.
- Sondas de la ronda 2 (`tests/r2_sonda.rs`, temporal, Windows, shell `cmd`):
  - `.\chequeo README.md`, sin incluye: `sin-ejecutable` (IMP-1 corregido).
  - `scripts\v.bat` con `scripts/v.bat`: sale 0, `ficheros=1` (legitimo, sin regresion).
  - `./v.bat` con `v.bat`: sale 0, `ficheros=1` (legitimo, sin regresion).
  - `ruby tasks/build.rb`: `sin-ejecutable` (IMP-3).
  - `java -jar tools/x.jar`: `sin-ejecutable` (IMP-3).
  - `python -m chequeo tools\otro.bat` con cambio en `chequeo.py`: `confiado` (IMP-2).
- No se ejecutaron `cargo fmt --check`, `cargo clippy` ni la suite completa del workspace (alcance acotado por la peticion).
- Clon borrado al terminar; no tenia commits propios.

## Revisado sin hallazgos

- Rechazo en `confiar` antes de `guardar`: no deja entrada (ronda 1, sin cambios).
- Ordenes legitimas con separador de barra invertida y con `./`: se confian bien (sondas 2 y 3).
- Entrada antigua con cierre vacio: `estado` la da por `cambiado` (test `una_confianza_antigua_con_cierre_vacio_ya_no_vale`, verde).
- Catalogo i18n: el texto nuevo de CIERRE_VACIO tiene es y en; no se reviso el wording mas alla de lo que IMP-3 afecta.

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/r2_sonda.rs` y `crates/tc2/tests/comun/verificacion.rs` (helpers `Caso`, `CLAVE`, `valor`, `volcado`): para escribir y ejecutar las sondas. Sin hallazgos adicionales.
- `crates/tc2/src/confianza/cierre.rs` completo (lista `SCRIPT`, `candidatos`, `calcular`): para entender por que `.\chequeo` y `./v.bat` se resuelven y por que `ruby` y `.jar` no. Sin hallazgos adicionales.
