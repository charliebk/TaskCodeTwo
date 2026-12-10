# Plan — TASK-185: modelo usado por cada agente para medir el acierto

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado y de la decision de
Carlos del 2026-12-10.)

## Decision de Carlos (2026-12-10): seccion aparte, no columna

El plugin (`taskctl` 0.22, `leerCostes` de `core/coste-registro.ts`) descarta toda fila de `## Coste` que no tenga 9 u 11 columnas. Una fila de 12 escrita por tc2 seria invisible para el: su `yaAnotado` no la veria y el coste se sumaria dos veces. Ademas, las filas de los agentes las escribe el plugin, no tc2.

Carlos eligio la opcion recomendada: la tabla de 11 columnas no cambia y el modelo va en una seccion aparte, `## Modelos` (`| fuente | modelo |`), que el plugin no lee. El criterio 1 se lee asi: «el modelo de cada fila de `## Coste` queda registrado en `## Modelos`».

## Enfoque propuesto

Duracion estimada: 100 min (de la rama abierta al cierre con merge; senales: 6 ficheros de codigo previstos (`tarea/modelos.rs` nuevo, `tarea/mod.rs`, la orden en `metricas/` o un modulo nuevo, `transcripcion.rs`, `metricas/acierto.rs`, `metricas/fila.rs`) mas el catalogo i18n y las referencias regeneradas, 2 capas (tarea y CLI), 3 criterios)

1. **`## Modelos` en `tarea.md`.** Tabla `| fuente | modelo |`: una fila por fuente de `## Coste` (`agente:<id>` o `sesion:<id>`) con el modelo que uso.
   - Si una fuente uso varios modelos, va el de mas tokens de salida.
   - Se lee por cabecera, como `## Coste`.
   - Sin la seccion, o con una fuente sin fila, el modelo queda «sin dato»; nunca se inventa.
2. **Orden `tc2 modelos TASK-NNN`.** Para cada fuente de `## Coste` sin fila en `## Modelos`, busca su transcripcion en la carpeta de Claude Code y anota el modelo:
   - un agente esta en `projects/<proyecto>/<sesion>/subagents/agent-<id>.jsonl`;
   - una sesion esta donde la encuentra `transcripcion::ruta_de_sesion`.
   
   Si no encuentra la transcripcion, la fuente queda sin fila y la salida la nombra (`sin-transcripcion`). Es idempotente: no reescribe las filas que ya existen.
3. **`tc2 metricas --acierto`.**
   - El modelo de cada rol es el usado: el de mas tokens entre las filas de `## Coste` de su fase que tienen modelo en `## Modelos`.
   - Si no hay ninguno, usa el anotado (`roles` o `modelo_sugerido`).
   - La salida dice de donde sale (`modelo-usado` o `modelo-anotado`); el aviso de la 089a solo sale cuando se usa el anotado.

## Troceo

Pasa de 60 min. Se propone partirla en dos, en la misma rama:

### Parte a: `## Modelos` y la orden `tc2 modelos`

Duracion estimada: 55 min

Lectura y escritura de la seccion (puro), la orden que la rellena desde las transcripciones, el catalogo y las referencias. Cubre el criterio 1 y los tests de lectura con y sin la seccion del criterio 3. Unos 55 min.

- [ ] `## Modelos` (`| fuente | modelo |`) se lee por cabecera y se escribe sin reescribir filas; sin seccion o sin fila, el modelo queda sin dato, nunca inventado
- [ ] `tc2 modelos TASK-NNN` anota el modelo de cada fuente de `## Coste` (agente o sesion) desde su transcripcion, nombra las que no encuentra y es idempotente
- [ ] Tests de lectura con y sin la seccion y de la orden con transcripciones sinteticas

### Parte b: `metricas --acierto` con el modelo usado

Duracion estimada: 45 min

El modelo de cada rol sale de `## Modelos` y, si falta, del anotado, con su fuente en la salida. Cubre el criterio 2 y el test de acierto con un modelo usado distinto del anotado. Unos 45 min.

- [ ] `tc2 metricas --acierto` usa el modelo de `## Modelos` cuando lo hay y el anotado solo cuando falta, y la salida dice de donde sale
- [ ] Test del acierto con un modelo usado distinto del anotado

## Reutilizacion (Regla 4D)

- `tabla_md::{tabla, celda}` y `Cuerpo::anadir_fila`, como `## Coste`.
- `transcripcion::ruta_de_sesion` para las sesiones.
- `FilaCoste` para las fuentes.
- `acierto::eleccion` como respaldo del modelo anotado.

## Riesgos aceptados y que los contiene

- Claude Code borra las transcripciones viejas: una fuente cuya transcripcion ya no existe queda sin modelo, y el acierto usa el anotado diciendolo. Lo contiene `tc2 modelos`, que se lanza en cada tarea mientras las transcripciones existen.
- Una fuente `agente:a,b` con varios ids: una fila por id.
- Rendimiento de la busqueda de `agent-<id>.jsonl`: se recorre solo la carpeta del proyecto, como en `ruta_de_sesion`.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1:
  - leer y escribir `## Modelos`, con y sin la seccion;
  - `tc2 modelos` sobre transcripciones sinteticas, con un agente y con una sesion encontrados y una fuente sin transcripcion.
- Criterio 2: el acierto con el modelo usado y con el anotado, con la fuente en la salida.
- Criterio 3: lo cubren los tests de arriba, incluido un modelo usado distinto del anotado.
- Ninguno es pesado.

## Lo que necesita decision de una persona

- Seccion aparte en lugar de columna: decidido por Carlos el 2026-12-10.
- Troceo en a y b: se pregunta (regla de una hora).

## Troceo aceptado

Troceo aceptado por Carlos el 2026-12-10: TASK-185a (seccion ## Modelos y tc2 modelos) y TASK-185b (metricas --acierto con el modelo usado), en la misma rama.
