# Informe de revision — TASK-168 (ronda 1)

- Commit revisado: bcb1f3d066a133ce780184a7bcd43cd1e090789a (HEAD actual; solo anade la peticion sobre 36dfe52, el codigo de mi parte es el mismo)
- Revisor: code-quality-reviewer (dominio generico: esquema JSON, ADR y cabeceras; sin Rust)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/i18n/catalogo/cli.rs:29 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**MEN-1.** `USO_GUARDAR` (`uso: guardar "<mensaje>" <rutas...>`) es el unico de los 30 `USO_*` del
catalogo que no muestra `[--json]` (`grep` de `es: "uso: ` sin `--json`: solo esa linea; los otros 29
lo llevan, incluido `USO_ACTUALIZAR_RAMA`, que comparte brazo con `guardar` en `lib.rs:137`).
Tras 4D-103 `guardar` acepta `--json` en cualquier posicion, asi que el uso que ve la persona
(diagnostico de `guardar` en `git/guardar.rs:24` y uso global de `tc2` en `lib.rs:uso_global`)
documenta un contrato mas estrecho que el real. Incoherencia concreta: la adenda del ADR F1-4 dice
«`--json` en todas» y el catalogo omite justo la que cambio de comportamiento. Antes del cambio ya
faltaba (guardar aceptaba `--json` solo en primer lugar y tampoco se anunciaba), por eso es MENOR y
no un fallo de esta tarea; corregirlo es una linea (`guardar [--json] "<mensaje>" <rutas...>`, es y
en) y de paso el ejemplo `new` de `TITULO_ENTRE_COMILLAS` ya lo lleva como referencia. Si se
corrige, ojo con tests que comparen el texto del uso de `guardar` (no los busque: es del revisor
Rust). No verificado: que ningun test fije el texto actual.

## Regla 4D

- Duplicacion: cumple (la adenda no repite la regla de `--json`: la ADR remite a un unico `con_json`, definido una vez en `lib.rs:268`)
- Desviacion: cumple (el esquema y el ADR solo cambian lo que pide 4D-96/4D-103; las cabeceras de 4D-95/4D-99 solo corrigen enunciados falsos)
- Diluvio: cumple (una linea menos en el esquema y cuatro de adenda; sin capas nuevas)
- Disfraz: cumple (no hay tests en mi parte; la adenda describe comportamiento que el codigo tiene)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/lib.rs` (`ejecutar_en`, `con_json`, `uso_global`) y `crates/tc2/src/i18n/catalogo/cli.rs`: para comprobar la adenda del ADR y la coherencia de los `USO_*`.
- `crates/tc2/src/hallazgos/mod.rs` (cabecera, lineas 936-975 `validar_con`, `VERSION`) y `crates/tc2/src/recursos.rs` (cabecera, `Momento`) y `doctor/recursos.rs`: para contrastar la relajacion del esquema con el validador real y las cabeceras de 4D-95/4D-99 (son ficheros Rust pero lo pedia el encargo; solo lectura de comentarios y de quien llama).
- `docs/adr/F1-8-*.md` (decision 3, linea 849), `F1-15-*.md` (punto 7 de la adenda F4-6, linea 958) y `F1-14-*.md` (punto 8, adendas de lineas 8-9): para verificar las citas de las cabeceras.

## Alcance

Esquema `crates/tc2/esquemas/hallazgos.schema.json`, adenda del ADR `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:441-444`, y, a peticion, las cabeceras de `hallazgos/mod.rs`, `hallazgos/orden.rs` y `recursos.rs` y los `USO_*`. No compile Rust ni corri la suite (la hace el otro revisor).

## Reproduccion

Todo en solo lectura sobre el repo original (sin clon: no hizo falta ejecutar nada del proyecto; el validador de esquemas corrio desde un script temporal fuera del repo, ya borrado).

1. **Esquema valido y relajacion minima.** `jsonschema.Draft202012Validator.check_schema` sobre el esquema completo: valido. Validando `$defs/respuesta` (envuelta en un esquema que solo hace `$ref`): `{}` valido, `[]` valido, `{"hallazgos":[]}` valido, `{"cierres":[]}` valido, `{"x":1}` invalido (`additionalProperties:false` sigue), `{"hallazgos":3}` invalido. Es exactamente lo que hace `validar_con` en `hallazgos/mod.rs:939-962`: la clave que falta es lista vacia, una clave desconocida o un tipo distinto de lista es `json-invalido`. Solo se quito `required`; `oneOf` sigue exclusivo (array frente a objeto), asi que `{}` no es ambiguo. La descripcion nueva («las dos claves son opcionales: sin hallazgos es una lista vacia, MEN-4 de TASK-052») es cierta: el test `hallazgos/mod.rs:2455` y el MEN-4 de `TASK-052/tarea.md:58` lo avalan. El esquema se incluye con `include_str!` en `hallazgos/mod.rs:1908` y en `tests/hallazgos.rs`; ninguna otra clave del esquema cambia, sin incoherencias con la `version` const 3 ni con el texto de `instrucciones`.
2. **Adenda del ADR contra el codigo.** `ejecutar_en` (`lib.rs:115-205`): solo `progreso::ESTADO --stdin` y `--version`/`-V` se resuelven antes y devuelven sin pasar por `con_json` (son formas especiales sin `--json`, no «ordenes» con salida estructurada; antes igual). Todo lo demas pasa por `split_first` + `con_json(resto)` una vez, y los 30 brazos reciben `json` ya extraido: «en cualquier posicion tras la orden, en todas» es cierto. `con_json` (`lib.rs:268-274`) filtra todas las apariciones de `--json`: un valor literal `--json` no se puede pasar, y la ADR lo dice con el escape `./--json` correcto para rutas (para un titulo o mensaje no hay escape; la adenda menciona solo rutas, ver nota). No contradice F1-4 decision 4 (que ya decia `--json` opcional) ni F1-2 (`--json` no es un nombre de operacion git); la linea 344 del ADR («`--json` decidido, no implementado en la PoC») es historica y anterior a las adendas de F3, no se toca en esta tarea.
3. **Cabeceras corregidas.** 4D-95: `pub const VERSION: u32 = 3` (`hallazgos/mod.rs:50`) y el enlace `[`VERSION`]` sustituye al «version 2» obsoleto; la cita «F1-8 decision 3, revisada el 2026-11-22» existe literal en `F1-8-*.md:849-851` («F6-6 no la ejecuta»). 4D-99: `evaluar_recursos` solo la llama `doctor/recursos.rs:245` con `Momento::Doctor`; `Momento::Init` y `Momento::Start` solo aparecen dentro de `recursos.rs`; la cita «adenda F4-6 de F1-15, punto 7» existe (`F1-15-*.md:891` y `:958`, «`start` que para por recursos ... quedan pendientes») y la de F1-14 punto 8 con su adenda de TASK-028 («`init` la llamara cuando exista») tambien. Las dos cabeceras dicen la verdad.
4. **`USO_*` y `[--json]`.** Ver MEN-1.

Nota (sin severidad, no se registra como hallazgo): la adenda dice «una ruta asi va como `./--json`», pero tambien un mensaje de `guardar` o un titulo de `new` literal `--json` quedan inexpresables y no tienen escape; es una consecuencia aceptada del filtro global y la propia adenda declara el contrato («un valor literal `--json` no se puede pasar»), por lo que no se reporta.

## Revisado sin hallazgos

- Relajacion de `$defs/respuesta` (minima, alineada con el validador).
- Adenda del ADR F1-4 (cierta contra `lib.rs`, no contradice otras decisiones).
- Cabeceras de 4D-95 y 4D-99 (ciertas, con citas que existen).
