# Informe de revision — TASK-190 (ronda 1)

- Commit revisado: 3d8bdd748fa219587c7a5e5ee8795f17e967b19d
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/confianza/mod.rs:226 | plan |
| MEN-1 | MENOR | corregido | crates/tc2/src/confianza/mod.rs:226 | implementacion |

### IMP-1: basta nombrar cualquier fichero versionado para que el cierre no este vacio y la orden siga `confiado` con el codigo cambiado

La regla solo mira `cierre.ficheros.is_empty()`. Una orden que ademas de su codigo real nombra un fichero cualquiera (README.md, Cargo.toml, un test) pasa la comprobacion y reabre N1.

Reproduccion (clon propio, test temporal en tests/verificar.rs, descartado): script `chequeo` sin extension (en Windows `chequeo.bat`) y `README.md` versionados, orden `sh chequeo README.md` (en Windows `.\chequeo README.md`), sin `confianza_incluye`.
1. `tc2 confiar verificacion.comando` sale 0: `ficheros=1 hasheados=5` (solo README.md).
2. Se cambia `chequeo` y se commitea.
3. `tc2 verificar --perfil rapida` da `confianza=confiado` y ejecuta el script cambiado (testigo creado).

Casos reales equivalentes: `python -m pytest tests/x.py`, `cargo xtask build Cargo.toml`, `npm test -- package.json`. El codigo que se carga por nombre de modulo sigue sin hashearse. El plan decidio fallar cerrado solo con el cierre vacio, asi que el criterio 1 se cumple al pie de la letra pero la garantia de N1 queda parcial. Opciones: aceptarlo y documentarlo como limite explicito (la confianza protege lo que la orden nombra, el resto va en `confianza_incluye`), o exigir que algun fichero del cierre sea script/ejecutable, o avisar en la salida de `confiar` cuando la orden contiene un interprete/lanzador sin script en el cierre.

### MEN-1: el mensaje CIERRE_VACIO no distingue el caso "el glob de confianza_incluye no casa con nada"

Si `confianza_incluye` existe pero no casa (o casa solo con ficheros borrados del arbol), el rechazo dice igualmente "declara en confianza_incluye ..." sin senalar que el glob declarado no casa. Reproducible con `confianza_incluye: ['xtask/**']` sin ese directorio: `motivo=cierre-vacio` y `globs_vacios` no aparece en el informe de error. Es solo orientacion al usuario, el fallo cerrado es correcto.

## Regla 4D

- Duplicacion: cumple (`script` delega en `versionado`; sin copias)
- Desviacion: cumple (no cambia firmas publicas; `estado` y `confiar` son los dos puntos de entrada y ambos cubiertos)
- Diluvio: cumple
- Disfraz: cumple (los tests nuevos ejercen la promesa; ver mutacion)

## Alcance

Ficheros del diff: crates/tc2/src/confianza/cierre.rs, crates/tc2/src/confianza/mod.rs, crates/tc2/src/i18n/catalogo/verificacion.rs, y tests verificar.rs y seguridad.rs. Sin limite JS-WASM (crate nativo, sin `#[wasm_bindgen]`).

## Reproduccion

- Clon en %LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-190-rev-rust, rama de la tarea, `CARGO_TARGET_DIR` propio en esa carpeta; sin tocar el repo original.
- `cargo test -p tc2 --locked --test verificar --test seguridad`: verificar 19 ok, 1 ignorado; seguridad 6 ok.
- No se ejecutaron fmt, clippy ni la suite completa (alcance acotado por el encargo).
- Mutacion: quitar la regla `Some(_) if c.cierre.ficheros.is_empty() => Estado::Cambiado` de `estado`: `una_confianza_antigua_con_cierre_vacio_ya_no_vale` se pone roja. La red existe.
- Casos borde: orden con ruta a fichero versionado pero borrado del arbol, o glob que solo casa con borrados: el cierre queda vacio y se rechaza (correcto, `continue` en metadata). Mayusculas: `clave_busqueda` pasa a minusculas en Windows/macOS al buscar, sin hallazgo. Entradas antiguas con cierre vacio: `estado` da `cambiado` (probado). Glob que no casa con otro fichero en el cierre: no falla, se informa en `globs-sin-ficheros` (comportamiento previo).

## Revisado sin hallazgos

- `Indice::versionado` / `script`: la orden hashea cualquier extension; los scripts solo siguen scripts.
- Orden de las comprobaciones en `confiar`: rechaza antes de `guardar`, no deja entrada.
- Catalogo i18n: claves es y en presentes.

## Lecturas fuera del contexto permitido

- crates/tc2/tests/comun/verificacion.rs (helpers `verificar`, `confiar`, `se_ejecuto`) para escribir el caso de IMP-1: sin hallazgos.
