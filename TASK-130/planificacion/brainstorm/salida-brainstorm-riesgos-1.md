# Salida del rol de riesgos — TASK-130 (ronda 1)

## Modos de fallo, ordenados por gravedad

- **«Persona que la cerro» sacada del autor git del commit de cierre: identidad falsa y fuga de datos personales.** El agente cierra con el mismo `git config` que la persona, asi que todas salen cerradas por la persona (0.16 `chore(ID): tarea terminada`; 2.0 commit de la rama de estado). El autor git es texto libre y lleva email; el ADR prohibe sacar identidades (`docs/adr/F11-1-panel-web.md`:111, 193-197) y define persona como `@login` (:92). Mitigacion: en 2.0, el login de la anotacion `finish|ID|cuenta|login|ahora` (la que lee Topoplanet, `Topoplanet/herramientas/panel/src/lectura.rs`:81-84); en 0.16, `null` o heredado. Nunca el email.
- **Proyecto con rama de estado y restos de carpetas 0.16 pierde tareas en silencio.** `metricas::fuente::abrir` vuelve con la rama de estado en cuanto la lee y no mira las carpetas (`crates/tc2/src/metricas/fuente.rs`:106-115); Topoplanet cuenta el arbol mixto y avisa (`lectura.rs`:16-18, 52-53). Mitigacion: detectar `tareas/0N-*` en `develop` cuando hay rama de estado y emitir `avisos[]` (o leer las dos fuentes si dominio decide que «tanto» significa eso).
- **Datos que no salen de la misma foto.** `situacion::calcular` y `filas` leen la rama de estado una vez; la fecha y el autor del cierre necesitan otro `git log`; la lectura no toma `estado.lock` (ADR :168). Un `finish` entre las dos lecturas da una `terminada` sin cierre o un cierre de una tarea aun en revision. Mitigacion: fijar el sha al empezar y lanzar todo contra ese sha; `generado` lleva ese sha (ADR :90).
- **Fecha de cierre de dos fuentes que no coinciden.** `Fila::dia_cierre` toma la fila `finish` de `## Transiciones` en UTC cortando 10 caracteres (`crates/tc2/src/metricas/fila.rs`:278-284); Topoplanet usa la fecha del commit en dia local (RM0-19, `lectura.rs`:619-622). Un cierre entre 21:00 y 24:00 en UTC-3 cae en dias distintos y rompe `por_dia` y la paridad. Calcularla con `git log` en `panel::datos` duplica la de `Fila` (4D Duplicacion). Mitigacion: un unico dueno de la fecha de cierre y declarar el huso.
- **Hitos sin titulo y en otro orden en la 0.16.** `Fuente016` no mapea `tareas/ROADMAP.md` (prueba de `fuente.rs`:216 y :223-230), asi que `situacion::calcular` no lo encuentra (`crates/tc2/src/estado/mod.rs`:64) y usa `zona::POR_DEFECTO` (`crates/tc2/src/situacion.rs`:178-181); Topoplanet si lo lee (`lectura.rs`:131). Mitigacion: mapear el ROADMAP en `Fuente016`, o aviso `roadmap_roto`/«sin roadmap».
- **Datos ausentes en la 0.16 rellenados con valores inventados.** Solo tres fases de tokens (`fila.rs`:150-155); tareas antiguas sin `## Transiciones` (sin inicio ni cierre); `creado` es solo fecha. Riesgo: `0` o `T00:00:00Z` en vez de `null` (contra ADR :108). Mitigacion: `Option` de punta a punta; si solo hay fecha, sale fecha.
- **Ampliar `situacion` con `falta` cambia `tc2 next` y `tc2 roadmap`**, que coinciden por construccion (`situacion.rs`:1-3) y las usan cadenas automaticas. Mitigacion: campo solo aditivo, sin tocar `orden` ni `listas`.

## Estados intermedios y fallos parciales

- `--json` no escribe: el riesgo real es la foto incoherente.
- `git log` que falla o clon superficial (`fetch-depth 1` en CI): `null` con aviso por tarea, como Topoplanet (`lectura.rs`:118-121), sin fallar la orden.
- `tarea.md` ilegible ya va a `ilegibles` (`situacion.rs`:164-169); evitar que `panel::datos` lo descarte por otro camino y no cuadren `situacion` (los nombra) y `filas` (los cuenta).

## Compatibilidad hacia atras

- Tareas cerradas con la 0.16 y migradas a la 2.0 (TaskCodeTwo desde la TASK-040b): su cierre esta en `develop` (`chore(ID)...`), no en la rama de estado; buscando solo en la rama de estado salen sin persona ni fecha.
- Mismo ID en dos carpetas 0.16: gana la primera por nombre en tc2 (`fuente.rs`:35-41) y Topoplanet (`lectura.rs`:20-21). No verificado: una tarea con etiqueta `descartada` y `estado: terminada`; tc2 la trata como descartada (`crates/tc2/src/grafo.rs`:62-69, 615-637) y Topoplanet solo filtra `estado` (`lectura.rs`:342).

## Vuelta atras

- Reversible entero: `--json` y `panel::datos` son nuevos y no escriben; se deshace con un revert.
- Punto casi sin retorno: los nombres de campo del contrato v1; cuando la pagina de la F11-4 o un script los consuma, renombrar obliga a subir `version` y servir dos versiones (ADR :80-82). Fijarlos aqui con cuidado.
- La ampliacion de `situacion` se revierte con lo demas, pero arrastra a `next` y `roadmap`.

## El riesgo que mas preocupa

La persona que cerro sacada del autor git: atribuye a la persona cierres que hizo el agente (justo lo que RR-04 distingue) y saca su email. Es un Disfraz (Regla 4D): parece dato de auditoria y no lo es.

## Descartado a proposito

Dos paneles leyendo a la vez (solo leen); disco lleno (`--json` no escribe); rendimiento de `git log` en historiales grandes (arquitectura; la cache ya esta decidida, ADR :74).

## Desacuerdos previstos

- Con dominio: no «autor del commit» literal; login del trailer o `null`.
- Con arquitectura: `abrir` tal cual pierde los proyectos mixtos; la fecha de cierre no se calcula en `panel::datos`.
- Con testing: comparar contra una copia viva de Topoplanet no es determinista (Topoplanet lee el disco, `lectura.rs`:111; tc2 lee refs); hace falta una copia congelada en un sha con el arbol limpio.

## Suposiciones no verificadas

- Que el worktree `tareas/` de Topoplanet este al dia con el ref `taskcodetwo/tareas`.
- Que autor git ponen hoy los commits de `finish` en la rama de estado (mirar `crates/tc2/src/estado/transaccion.rs`).
- Que la 0.16 escribiera la fila `finish` en `## Transiciones` en todas sus versiones.
