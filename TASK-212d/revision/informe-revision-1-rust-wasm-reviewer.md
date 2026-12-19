# Informe de revision — TASK-212d (ronda 1)

- Commit revisado: 90cba37b452baef9ec9b396b6a5645ef62132e50
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, clon propio en a8f0991c; codigo de 90cba37b)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | MENOR | aceptado | crates/tc2/src/migrar/recuperar.rs:177 | implementacion |
| H2 | MENOR | aceptado | crates/tc2/src/estado/transaccion.rs:369 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

### H1 — Un U+FFFD legitimo se confunde con un blob no UTF-8

`por_anadir` (`if texto.contains('\u{FFFD}')` da `no-utf8`): una tarea UTF-8 valida con un U+FFFD escrito a proposito se rechaza. Falla cerrado (no escribe). Por lectura, sin reproducir. Distinguirlo exige leer bytes crudos o documentar el limite.

### H2 — Sin test unitario de `exacta` en `transaccion.rs`

El aborto estricto solo se prueba desde `tests/actualizar_proyecto.rs`. Las mutaciones lo ven (abajo); falta un test que fije el contrato de `exacta` aislado de `migrar`, util si otra orden lo usa.

### Reproduccion

- `cargo test -p tc2 --lib --locked -- recuperar modelo transaccion migrar`: 87 passed.
- `cargo test -p tc2 --locked --test actualizar_proyecto`: 44 passed.
- `cargo test -p tc2 --lib --locked -- estado::`: 40 passed (regresion de las demas ordenes sobre la transaccion).
- `cargo fmt --check -p tc2` y `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: salida 0.
- Mutaciones en `transaccion.rs` (restauradas): sin el aborto (`false`), rojo en `recuperar_con_la_ref_movida_aborta`; sin `&& c.exacta.is_none()`, rojo en `recuperar_anade_solo_las_claves_que_faltan`.
- `exacta` solo se asigna en `recuperar.rs:373`; `Contexto::nuevo` la deja en `None`; el aborto se evalua con el cerrojo tomado y lo suelta igual que los demas resultados.
- Sin hallazgos: `Tarea::anadir_legado`, `sin_legado`/`intacta` (misma regla de continuacion que `yaml::partir`), punta vacia sin rama de estado, `plan_distinto` unificado, `leer_opciones`.

Resolucion: H1 y H2 aceptados (ciclo corto). H1 falla cerrado y esta documentado en las desviaciones del Resultado; H2 queda cubierto por la integracion y se anade si otra orden usa `exacta`.

## Regla 4D

- Duplicacion: cumple (`claves`~`yaml`, `plan_distinto`, `Origen`/`origen`, `acciones`/`evaluar` son falsos positivos; el diff quita dos duplicaciones)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/tarea/yaml.rs` 20-130: candidato `claves`~`yaml` y regla de continuacion.
- `crates/tc2/src/estado/lectura.rs` (`leer`, `leer_fresco`): de que ref sale `punta`.
- Busqueda de `exacta` en `crates/tc2/src`.
