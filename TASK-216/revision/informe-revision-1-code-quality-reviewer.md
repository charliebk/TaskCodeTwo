# Informe de revision — TASK-216 (ronda 1)

- Commit revisado: 3547948055fcc67658ddfd0123f6414c0665fd18
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, clon propio en b799f6db, ya borrado)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | MENOR | aceptado | crates/tc2/src/migrar/informe.rs:294 | implementacion |
| H2 | MENOR | aceptado | crates/tc2/src/migrar/informe.rs:365 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE (codigo en 35479480).

### H1 — Ningun test protege `--ancestry-path`

Quitando `"--ancestry-path",` de `recuperaciones`, `cargo test -p tc2 --test actualizar_proyecto informe_` da 4 de 4 en verde. Falta un caso de git real con una recuperacion valida que no descienda de `m` (rama lateral fusionada o migracion rehecha), que deberia dar `recuperaciones=0`. Sin la opcion, `m..rama` ya excluye los antepasados de `m`, asi que en los casos habituales el comportamiento es el mismo.

### H2 — Una clave recuperada cuenta aunque se edite o borre despues

Coherente con la decision (b) y con el destino `m` (el mismo criterio que cuerpo, config y ficheros), pero ni el plan ni la doc dicen que el informe certifica «lo que escribieron la migracion y la recuperacion», no «lo que hay hoy en la punta».

### Comprobado sin hallazgo

Destino `m`; `campos` solo usa `recuperadas` para `legado.<k>`; `es_recuperacion` exige nombre exacto y base completa con `estado::anotacion_de` reexportada (`estado/mod.rs:45`), sin copia; escritura y lectura de la anotacion en `historia.rs` con `RECUPERAR_LEGADO`; `anadidas` por `!previo.contains_key`; valor distinto y clave a mano siguen siendo perdida; `recuperaciones=N` aditivo; sin trailer fuera de alcance y documentado; `--end-of-options` y `--fixed-strings`; referencia es/en igual al catalogo.

### Reproduccion

- `cargo test -p tc2 --lib informe`: 39/39. `cargo test -p tc2 --lib historia`: 13/13. `cargo test -p tc2 --test actualizar_proyecto`: 46/46 (171 s).
- Mutacion: sin `--ancestry-path`, ningun test en rojo (H1).

Resolucion: H1 y H2 aceptados (ciclo corto). H1: sin `--ancestry-path` el rango `m..rama` ya excluye lo anterior a `m`; el caso de linaje lateral queda sin test. H2: es la decision (b) de Carlos; el `## Resultado` deja dicho que el informe certifica lo escrito por la migracion y la recuperacion, no la punta.

## Regla 4D

- Duplicacion: cumple (`es_recuperacion` y `Recuperacion` son cosas distintas; parseo de `Operacion:` en un solo sitio)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (los tests aseveran la linea entera)

## Lecturas fuera del contexto permitido

- `migrar/informe.rs`, `historia.rs`, `recuperar.rs`, `estado/mod.rs`, `estado/pendientes.rs` y `tests/actualizar_proyecto.rs` via `git diff origin/develop..HEAD`; Grep de `migracion=` en `docs/`.
