# Informe de revision — TASK-062a (ronda 1)

- Commit revisado: f98f83c986daa5161b534129c780e83a1cf6f3d2
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, independiente)
- Veredicto: cambios-solicitados

Valoracion del revisor: aprobado con observaciones (sin CRITICO; 1 IMPORTANTE que conviene cerrar con un test; 2 MENOR).

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/referencia.rs (help_h_y_ayuda_dan_la_referencia) | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/i18n/catalogo/referencia.rs (INTRO) | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/lib.rs (`<orden> --help`) | plan |

### Reproduccion realizada

Clon temporal en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-062a-r1-calidad`, con `CARGO_TARGET_DIR` propio.
- `cargo test -p tc2 --test referencia`: 4 passed, 0 failed.
- `cargo test -p tc2 --lib`: 648 passed, 0 failed, 2 ignored.
- `cargo test -p tc2 --test cli`: 6 passed.
- `.github/scripts/comprobar-repo.sh`: "Tareas: 189; enlaces relativos: 233; fallos: 0".
- `git check-attr`: `docs/referencia.md` y `docs/referencia.en.md` con `text: set` y `eol: lf`; 0 caracteres `\r`.

Binario real en una carpeta vacia:
- `tc2 --help`, `-h`, `ayuda`, `-h plan`, `ayuda --json`, `ayuda --json plan` y `-h --json` salen con 0 y texto coherente con la referencia.
- `ayuda nada` y `ayuda a b` salen con 2 y su `USO_AYUDA`.
- `tc2 ayuda estado` da 2, coherente con el hueco aceptado (decision 4 del plan).
- El uso global sin orden sale igual que antes, con el mismo orden de catalogo.
- Las 37 ordenes tienen nombre valido y no hay repetidas.

Mutantes:
1. `lista()` usando `x.uso` en vez de `x.que`: sobrevivio (las 4 de integracion y las unitarias de `referencia` en verde). Ver IMP-1.
2. Los mutantes declarados en la autorrevision no se reprodujeron; se verifico por lectura que los tests apuntan a esos casos.

### IMP-1
El criterio 4 («muestran el texto generado») no se comprueba de verdad para la lista de `tc2 --help`, `-h` y `ayuda`: el test compara `stdout.ends_with(&referencia::lista(Es))`, la salida de `lista()` contra la propia `lista()` (tautologico). Ningun test fija el contenido ni el formato de `lista`. Arreglo propuesto: aseverar una linea literal (p. ej. `"  start            Toma una tarea y abre su rama.\n"`) o que cada entrada aparezca con su `que`.

### MEN-1
`docs/referencia*.md` escribe `tc2 ayuda <orden>` / `<command>` en texto plano en la introduccion; los renderizadores de Markdown lo toman como etiqueta HTML y lo ocultan. Fuente: `INTRO` del catalogo `referencia`. Se corrige con acentos graves.

### MEN-2
`tc2 plan --help` (y cualquier `<orden> --help`) sigue dando 2 con `motivo=id-invalido`. El criterio 4 solo exige `tc2 --help`/`-h`, asi que no incumple; queda sin cubrir ni anotado en el `## Resultado`.

Nota sin severidad: la comparacion de deriva normaliza `\r\n` antes de comparar (coherente con `eol=lf` y con el precedente del esquema); conviene dejarlo escrito en el `## Resultado`.

## Regla 4D

- Duplicacion: cumple (`uso_global` pasa a usar `referencia::entradas`; se quita un recorrido duplicado)
- Desviacion: cumple
- Diluvio: cumple (sin registro central de ordenes, conforme al plan)
- Disfraz: IMP-1

## Lecturas fuera del contexto permitido

- `crates/tc2/src/referencia.rs`, `crates/tc2/tests/referencia.rs` y el diff de `lib.rs`, del catalogo i18n y de `i18n/mod.rs`: necesarios para los mutantes.
- `.github/scripts/comprobar-repo.sh`: ejecutado para comprobar los enlaces de `docs/`.

Corregidos en f75fd4a3; los aceptados, con su motivo en el ## Resultado de tarea.md.
