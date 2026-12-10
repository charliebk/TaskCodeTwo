# Plan — TASK-185b: `metricas --acierto` con el modelo usado (parte b de TASK-185)

(Lo consolida el agente unificador a partir de 2 roles de brainstorm
lanzados en paralelo: arquitectura, riesgos.
Los desacuerdos entre roles se senalan, no se promedian.)
Por que 2 roles: complejidad declarada media, heuristica simple (2 puntos); se lanza el mayor de los dos numeros.

## Enfoque propuesto

Duracion estimada: 50 min (de la rama abierta al cierre con merge; senales: 3-4 ficheros de codigo (`tarea/modelos.rs`, `metricas/acierto.rs`, `metricas/fila.rs`, `metricas/mod.rs` + catalogo i18n), 2 capas, 2 criterios; el enunciado dice ~45)
- Orden (rol arquitectura): 1) extraer el troceo de `agente:a,b` de `fuentes_de_coste` sin cambiar su comportamiento; 2) `modelo_usado(&Cuerpo)` y `fuente_modelo` en `Eleccion`, conectados en `fila()`; 3) contadores `n_usado`/`n_anotado` en `Grupo`; 4) `bloque_acierto` (JSON y texto), catalogo es/en y `NOTA_ACIERTO`; 5) tests.
- Regla por rol: el modelo usado sale de cruzar `## Coste` (fase, fuente) con `## Modelos`; sin seccion, cabecera o fila se usa el anotado (nunca queda vacio).
- Solo se anaden campos y una linea nueva; no se renombra nada del JSON existente ni se toca `CABECERA_ACIERTO`.
- `NOTA_ACIERTO` y los tests que comprueban «no el usado» (`crates/tc2/tests/metricas.rs:372` y `:386`) cambian A PROPOSITO: la nota pasa a ser falsa y se reescribe (es y en) junto con sus tests.

## Reutilizacion (Regla 4D)

- `fuentes_de_coste` — `crates/tc2/src/tarea/modelos.rs:60` — su troceo de `agente:a,b` se extrae y se reutiliza, sin copiarlo (arquitectura).
- `Cuerpo::costes()` y `Cuerpo::modelos()` — `tarea` — fuente de fase/fuente y de `## Modelos`.
- `eleccion()`, `medir()`, `muestras_de`, `Grupo`, `bloque_acierto` — `metricas/acierto.rs`, `metricas/mod.rs:618` — se extienden, la clave de agrupacion no cambia.
- Tests existentes de `crates/tc2/tests/metricas.rs` — se actualizan los de la nota; el informe `--informe X.Y.Z` comparte `bloque_acierto` y tiene su test (riesgos).
- Nuevo: `modelo_usado` — nada existente cruza costes con modelos por rol.
- Nota del unificador: no se verifico en el repo la lista completa de usos de `Eleccion.modelo` (ninguno de los roles la dio); ver suposiciones.

## Desacuerdos entre roles, y como se resuelven

- Rol con varias fuentes de modelos distintos — arquitectura: cada modelo es un valor de la dimension (como agentes y skills con `BTreeSet`) / riesgos: no repartir tokens no desglosados; elegir el de mas tokens o un grupo «mixto» — gana riesgos, variante «mixto» — arquitectura cuenta los mismos tokens enteros para cada modelo y duplica datos; «el de mas tokens» exige un desglose por fuente que el propio rol de riesgos dice que no existe. «mixto» es honesto y es un valor de `Eleccion.modelo` (`Option<String>`), cambio minimo.
- Procedencia: separa grupos o se cuenta — arquitectura: contar (`n_usado`, `n_anotado`), separar parte `n` bajo `N_MIN=3` / riesgos: contar por grupo, no dentro del valor — gana contar — coinciden en lo esencial; el unico matiz es que la procedencia va en campo aparte y no en el valor (`opus (usado)`), para no romper `valor` ni la clave de `culpable()` (riesgos).
- Forma de la salida — arquitectura: JSON `"fuente_modelo": {"usado": n, "anotado": m}` por grupo de la dimension `modelo` y columna nueva en el texto / riesgos: columna nueva rompe a quien parsee la tabla, solo campos nuevos — gana riesgos en el texto: JSON con el campo nuevo (arquitectura) y, en vez de columna, una linea nueva por grupo de `modelo` bajo la tabla (catalogo es/en). Preferencia del proyecto: cambio minimo sin romper el JSON existente.

## Riesgos aceptados y que los contiene

- Fase con varios modelos atribuida a uno solo, culpable falso en `peor=` — riesgos — grupo «mixto» y test.
- Mezcla de datos medidos y declarados en un grupo — riesgos — contadores `n_usado`/`n_anotado` visibles.
- «Solo cuando falte» aplicado por rol, no por tarea — riesgos — cruce por (fase, fuente); si no es univoco, se dice «anotado».
- «mixto» puede salir como culpable en `peor=` — unificador (consecuencia de la eleccion) — aceptado; se prueba que no rompe `culpable()`.
- `## Modelos` con fuente duplicada: gana la primera sin avisar — riesgos — aceptado.
- Cambia tambien `--informe X.Y.Z` — riesgos — test de ambos caminos.
- Suposicion no verificada: `Eleccion.modelo` solo lo consumen `muestras_de` y tests — arquitectura — buscar todos los usos antes de tocar.
- Suposicion no verificada: fila de `## Coste` con fase `revision` y fuente `sesion:` es del rol de revision — arquitectura — mirar un `## Coste` real.
- Suposicion no verificada: el formato 1 (0.16) puede traer `## Modelos`; el plugin no consume el JSON de `--acierto`; las tareas recientes traen `## Modelos` — arquitectura y riesgos — comprobar con tareas reales.
- Sin cubrir: ningun rol midio el efecto en tareas reales ni el contenido de i18n existente — se ve al implementar.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- Criterio 1: con `## Modelos` el grupo usa ese modelo y la salida (texto y JSON) dice `usado`; sin el, usa el anotado y dice `anotado` — fixture de tarea con y sin `## Modelos` — mutacion: invertir la preferencia o no propagar `fuente_modelo` — arquitectura/riesgos.
- Criterio 1: por rol, `## Modelos` incompleto (implementacion con modelo, revision sin) mezcla usado y anotado en la misma tarea — fixture mixto — mutacion: decidir por tarea en vez de por rol — riesgos.
- Criterio 1: fase con fuentes de modelos distintos da «mixto» — fixture `agente:a,b` — mutacion: quedarse con el primer modelo — riesgos.
- Criterio 2: acierto con modelo usado distinto del anotado cae en el grupo del usado — fixture con anotado A y usado B — mutacion: leer `modelo_sugerido` — enunciado.
- Compatibilidad: el JSON conserva los campos anteriores y la nota nueva sustituye a «no el usado» (tests de `:372`/`:386` reescritos) — salida actual — mutacion: renombrar un campo o dejar la nota vieja — riesgos.
- `--informe X.Y.Z` sigue funcionando con el bloque nuevo — test existente de informe ampliado — mutacion: romper `bloque_acierto` para el informe — riesgos.

## Lo que necesita decision de una persona

- Nada abierto: los tres desacuerdos se resuelven con criterio (arriba). Queda el checkpoint obligatorio: el plan no vale hasta que una persona lo apruebe con `taskctl approve`.
