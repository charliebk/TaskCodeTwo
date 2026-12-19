# Plan final — TASK-065 (F9-3): actualizaciones entre versiones de la 2.x

Duracion estimada: 120 min

Rol unico: arquitectura (`brainstorm-arquitectura`), sin unificador. No cubre en profundidad pruebas finas, riesgos ni reglas de negocio (ver «Lo que este plan no cubre»).

## Que pide F9-3 (concretado)

Fuente: `docs/plan/PLAN-TASKCODE-2.md:428` («Actualizaciones entre versiones de la 2.x (migraciones encadenadas)», criterio «2.0 → 2.1 de prueba sin intervencion», dependencia F9-2). El ADR `docs/adr/F1-12-actualizacion-entre-versiones.md:837` remite las migraciones 2.x a F9-3.

- C1: cadena ordenada de pasos `N → N+1` sobre el `formato` de la config; un proyecto en `formato: N` llega a la version actual aplicando todos los pasos intermedios, sin preguntas.
- C2: una version «2.1 de prueba»; un proyecto en `formato: 2` llega a ella con una sola orden, sin intervencion.
- C3: `--simular` informa de los pasos sin escribir nada; hash estable entre dos llamadas, como en F9-1.
- C4: la aplicacion lleva el hash del plan simulado y se puede deshacer, como en F9-2.
- C5: idempotente; en la version actual dice «nada que hacer» y no escribe.
- C6: un `formato` mayor que el que entiende el binario sigue rechazandose sin tocar nada (`config/mod.rs:519`).
- C7: un proyecto en formato 1 o 0.16 sigue la ruta 0.16→2.0 de F9-2.

## Enfoque

El numero de version de los datos ya existe: `formato` en `config/mod.rs` (`leer` exige `formato == 2` y da `FormatoNuevo` si es mayor, l. 518-525; `migrar.rs:16`: con `formato: 2` el plan sale vacio). Se crea un registro ordenado de pasos puros (`desde`, `hasta`, funcion sobre el texto de la config y las tareas) y un ejecutor que lo encadena. `actualizar` de proyecto gana un modo para proyectos en formato 2 o superior con los mismos `--simular`, `--plan <hash>` y deshacer, el mismo cerrojo y la misma transaccion. Un paso solo transforma datos.

## Reutilizacion (Regla 4D)

- `migrar.rs`: `orden` (l.1035), `es_de_proyecto` (l.1300; uso en `lib.rs:178`), `Accion`/`Plan` (l.86, l.137), hash del plan (l.8-10), `simulado` (l.1119).
- `migrar/aplicar.rs`, `migrar/deshacer.rs`, `migrar/marcador.rs`: aplicacion con hash, vuelta atras y cerrojo; `marcador::VERSION` no se toca.
- `migrar/recuperar.rs`: patron de escritura por la transaccion que toma el cerrojo.
- `config/mod.rs:510-538`: lectura de `formato`; una sola constante de version actual.
- `i18n/catalogo/actualizar.rs`: textos nuevos.
- `tests/actualizar_proyecto.rs`, `tests/comun/migrado.rs`: helpers de pruebas.
- Nuevo: `migrar/cadena.rs` (registro y ejecutor; `formato2.rs`/`historia.rs` son el salto unico 0.16→2.0, no pasos parametrizables) y `config::FORMATO_ACTUAL` (sustituye el `2` literal de `config/mod.rs:352, 518, 519, 488`). Antes de tocar: `rg "formato"` para decidir que otros literales (`ciclo/mod.rs:1033,1044` en pruebas; `alta.rs:828`; `config/claves.rs:395,702`) pasan a la constante.

## Piezas y limites

- `config::FORMATO_ACTUAL`: `leer` acepta de 2 a `FORMATO_ACTUAL`; mayor sigue dando `FormatoNuevo`.
- `migrar/cadena.rs`: `Paso { desde, hasta, aplicar }`, tabla ordenada y `ruta(desde, hasta)`. Sin E/S; no importa nada de `aplicar`.
- `migrar::orden`: con `formato >= 2` en `HEAD`, `planificar` construye las acciones de la cadena en vez de plan vacio.
- Paso de prueba 2→3 solo bajo `cfg(test)` o fixture (la «2.1 de prueba»); la tabla real queda vacia hasta que exista una 2.1.
- Catalogo: «pasos a aplicar», «nada que hacer», «salto no soportado».

## Troceo

Pasa de 60 min: dos partes entregables por separado.

### Parte a: registro, constante y planificacion (60 min)
`FORMATO_ACTUAL` y sustitucion de los literales confirmados; `migrar/cadena.rs` con `Paso`, la tabla y `ruta`; `planificar` devuelve las acciones de la cadena con `--simular`, hash estable (C1, C3, C5, C6, C7). Sin escribir.

### Parte b: aplicacion, deshacer y prueba 2.0→2.1 (60 min)
Aplicar con `--plan <hash>` por la transaccion existente; marcador y deshacer (C4); paso 2→3 de prueba y prueba de extremo a extremo (C2). Depende de la parte a.

## Plan de pruebas

Un test por criterio, sobre repos temporales como los de `tests/actualizar_proyecto.rs`:
- C1: tabla con pasos 2→3 y 3→4 de prueba; un proyecto en 2 llega a 4 por los dos pasos en orden; un hueco en la tabla es error.
- C2: proyecto en `formato: 2`; `actualizar --simular` y `--plan <hash>` sin otra entrada; queda `formato: 3`, tareas e IDs intactos.
- C3: dos `--simular` dan el mismo hash; `git status` y el indice sin cambios.
- C4: deshacer devuelve config y tareas al estado previo, byte a byte.
- C5: segunda aplicacion dice «nada que hacer» y no crea commits.
- C6: `formato` mayor sigue dando `FormatoNuevo` sin modificar nada.
- C7: `tests/fixtures/corpus-016` sigue migrando por 0.16→2.0 igual (regresion).
- Regresion: las pruebas de `config` (`config/mod.rs:723`) siguen en verde con la constante.

## Lo que este plan no cubre

- Riesgos: corte a mitad de la cadena, fallo de un paso tras aplicar el anterior, concurrencia.
- Pruebas finas: lo de arriba es el minimo por criterio.
- Dominio: que cambia en una 2.1 real (no existe; el paso 2→3 es sintetico).

## Riesgos aceptados y que los contiene

- Que el paso de prueba parezca una migracion real: solo `cfg(test)` o fixture, tabla real vacia.
- Literales `formato: 2` no listados: `rg` previo y pruebas de `config`.
- Subir `FORMATO_ACTUAL` antes de tiempo: queda en 2 hasta que exista una 2.1 real.

## Alternativa descartada

- Numero de version en un fichero aparte: ya hay `formato`, validado por `config::leer` y el doctor (`doctor/entorno.rs:99`).
- Migrar al arrancar cualquier orden: escribe sin pedirlo y rompe «simular antes de aplicar» de F1-12.

## Necesita decision de una persona

- Trocear en las partes a y b, o hacerla entera (120 min). Recomendacion: trocear, son dos entregas con valor propio.
- Resuelto con la opcion mas segura: «2.1 de prueba» sintetica bajo `cfg(test)`; fallo a mitad de cadena = todo o nada (se deshace toda la cadena).

## Suposiciones no verificadas

- Los literales de `alta.rs:828`, `config/claves.rs:395,702` y `doctor/entorno.rs:99` leen o escriben `formato` como numero.
- La transaccion de `recuperar.rs` sirve para escribir config y tareas en la rama de estado.
- `planificar` con `formato: 2` devuelve plan vacio (`planificar_sobre`, l.836).
- `Marcador` (version 1) sirve sin ampliar su esquema.
