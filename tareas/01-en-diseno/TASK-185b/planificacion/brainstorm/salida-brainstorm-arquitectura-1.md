# Brainstorm — TASK-185b, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a81060f432d492532

## Enfoque

El modelo usado se resuelve al construir la fila, en `crates/tc2/src/metricas/fila.rs::fila()`, justo despues de `eleccion(doc)`: ahi se tiene el `Cuerpo` (`## Coste` y `## Modelos`).

- `Eleccion` gana un campo `fuente_modelo` (usado, anotado o ninguna) junto al `modelo` que ya tiene.
- `medir()`, `Grupo` y la salida solo cambian para propagar y mostrar ese origen.

## Piezas y limites

- **`acierto.rs::Eleccion` y `eleccion()`:** se anade `fuente_modelo`. `medir()` no cambia de logica, porque lee `e.modelo`.
- **Modelo usado por rol:** funcion pura nueva, `modelo_usado(&Cuerpo) -> [Option<String>; 3]`.
  - Recorre `cuerpo.costes()` (fase y fuente) y cruza cada fuente con `Cuerpo::modelos()`.
  - El troceo de `agente:a,b` en ids esta hoy dentro de `fuentes_de_coste` (`tarea/modelos.rs:60`): se extrae y se reutiliza, sin copiarlo (Regla 4D).
- **`fila.rs::fila()`:** tras `eleccion(doc)`, sustituye `modelo` por el usado cuando lo hay. `medir()` sigue puro.
- **Agrupacion (`muestras_de`, `acierto.rs:249`):** la clave no cambia. Separar los grupos por origen partiria un mismo modelo en dos y bajaria su `n` por debajo de `N_MIN=3`. El origen va aparte, como contadores `n_usado` y `n_anotado` en `Grupo`.
- **`metricas/mod.rs::bloque_acierto` (`:618`):**
  - JSON: en cada grupo de la dimension `modelo`, `"fuente_modelo": {"usado": n, "anotado": m}`.
  - Texto: una columna nueva. Las cabeceras estan en `i18n/catalogo/metricas.rs`, en es y en.
- **Frontera:** `tarea/modelos.rs` solo cambia por la extraccion del troceo. `metricas` ya depende de `tarea`.

## Orden de construccion

1. Extraer el troceo de fuentes en `tarea/modelos.rs`, sin cambiar el comportamiento de `fuentes_de_coste`.
2. `modelo_usado` y `fuente_modelo` en `acierto.rs`; conectarlos en `fila()`.
3. Contadores en `Grupo` desde `medir()`.
4. `bloque_acierto` (JSON y tabla), catalogo es/en y `NOTA_ACIERTO`.
5. Test con un modelo usado distinto del anotado.

## Alternativa descartada

- Resolver en `medir()` pasandole el `Cuerpo`: rompe su pureza y la firma publica `medir(&[Fila])`.
- Separar grupos por origen: parte `n` sin que el problema lo pida.

## Desacuerdos previstos

- Dominio, sobre un rol con varias fuentes con modelos distintos. Propone que cada modelo sea un valor de la dimension, como ya hace `muestras_de` con agentes y skills (`BTreeSet`).
- Riesgos, sobre la comparabilidad: contar los origenes en el grupo, no separarlo.

## Suposiciones no verificadas

- Que `Eleccion.modelo` solo lo consuman `muestras_de` y los tests.
- Que una fila de `## Coste` con fase `revision` y fuente `sesion:` pertenezca al rol de revision.
- Que en el formato 1 (0.16) el `Cuerpo` tambien pueda tener `## Modelos`.
