# Informe de revision — TASK-187e (ronda 1)

- Commit revisado: 3b7a54b2d67b467a8db323afec2a3c0b4891913e
- Revisor: rust-wasm-reviewer (agente independiente, reproduccion en clon temporal)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/migrar.rs (`planificar_sobre` con `comprobar_arbol=false` en `orden`); crates/tc2/tests/actualizar_proyecto.rs | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**MEN-1. Al reanudar con HEAD aun en la rama previa (en `m.sha`) se omiten las precondiciones del arbol de trabajo.** El plan justifica saltarlas porque el arbol «ya es el de la migracion», pero eso solo vale con HEAD ya en `actualizar/formato-2`. Si la migracion se corto tras `fijar` y antes del switch, el arbol sigue siendo el de la base, y `arbol_sucio`, `sueltos_en_tareas` y `head-desacoplado` dejan de protegerlo.

Reproducido con un test temporal en el clon: corte con `packed-refs.lock` (marcador con los SHA y HEAD en `develop`), se quita el lock, se ensucia el arbol y se ejecuta `--plan`:
- Con un fichero suelto sin seguimiento `tareas/suelto-r1.md` sale `rechazada motivo=tareas-ocupada vuelta-atras=hecha` (3), y el fichero se conserva.
- Con `tareas/notas.md`, seguido por git y modificado, sale `error git=switch vuelta-atras=hecha` (1). El fichero se conserva y `status` da ` M tareas/notas.md`. El mensaje es el crudo de `git switch` en vez de una precondicion con nombre.

No se pierden datos: los protegen `montar` y `git switch`, no la logica de reanudacion. El fallo es de diagnostico. Propuesta: comprobar el arbol salvo con HEAD en `formato-2`.

Sin hallazgos CRITICO ni IMPORTANTE.

### Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\187e-r1-rust\repo` en 3b7a54b2, con `CARGO_TARGET_DIR` propio.
- Linea base: `cargo test -p tc2 --lib migrar` da 35 ok; `cargo test -p tc2 --test actualizar_proyecto` da 25 ok; `cargo fmt --check -p tc2` limpio. El diff no toca el limite WASM: no se hizo el build `wasm32`.
- Mutantes propios, los 5 detectados:
  - `raiz` sin la comprobacion de la raiz: lo detecta `raiz_relee_la_historia`.
  - `ya_cambiada` forzado a false: lo detectan `reanuda_sin_construir_ni_duplicar` y `reanuda_con_head_en_formato_2`.
  - Sin la guarda `m.plan != esperado`: lo detecta `marcador_con_los_sha_y_paro`.
  - Planificar sobre HEAD al reanudar: lo detecta `reanuda_con_head_en_formato_2`.
  - Repeticion de M2 a nivel de orden: lo detecta `reanuda_con_head_en_formato_2`.
- Carpeta temporal borrada; antes se comprobo que no habia nada que conservar.

### Revisado sin hallazgos

- `clasificar`: el orden y los casos NoReanudable (rama en otro SHA, objeto podado, sin SHA).
- `historia::raiz`: compara la raiz y no la punta; tiene casos negativos y no llama a subtree.
- `fijar`: la tolerancia esta protegida por `sin_ramas_previas`.
- `cambiar_y_montar`: con commits encima sale `head-movido`, y la vuelta atras CAS no pierde commits.
- `completa`: lleva `serde(default)` y tiene test con el JSON viejo.
- No hay `unwrap`/`expect`/`panic!` en produccion.
- El submodulo tiene test unitario y test de la orden.

## Regla 4D

- Duplicacion: cumple (`objeto_de` generaliza `commit_de`; `planificar_sobre` es una extraccion; `ensayo` y `montar` son colas comunes; los homonimos son de otros dominios)
- Desviacion: cumple (sigue las 4 decisiones de Carlos)
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

ninguna
