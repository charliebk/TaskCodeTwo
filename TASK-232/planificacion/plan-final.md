# Plan — TASK-232: fricciones parte b: rondas locales y linea 4D de la autorrevision (troceo de TASK-225)

(Respuesta del único rol, arquitectura, publicada con tc2 plan guardar; sin unificador: el plan señala lo que el rol no cubrió.)

## Enfoque propuesto

Duracion estimada: 75 min (de la rama abierta al cierre con merge; señales: dos zonas independientes — el lector de la línea 4D y la ronda local —, ~6 ficheros de código, una opción nueva en `tc2 hallazgos ronda`, una guarda en `review --informe`, la viñeta de la skill `auto` y la referencia regenerada)

Fricciones 13 y 15 de la lista de TASK-225. Sin módulos ni formatos nuevos.

### A. Línea 4D con detalle y error que dice el formato (fricción 13, criterio 1)

Lo verificado: la regla única es `leer_linea_4d` (`crates/tc2/src/tarea/cuerpo.rs:514-539`), que usan a la vez `tc2 autorrevision` (`crates/tc2/src/ciclo/autorrevision.rs:71-77`, vía `linea_4d`, `cuerpo.rs:509`) y la puerta de `review` (`cuerpo.rs:312`). Ya admite paréntesis en el detalle (test `autorrevision_4d_lee_las_formas_reales`, `cuerpo.rs:933-962`, y la línea aceptada de TASK-040b), pero rechaza `N tests mutados` pegado a un paréntesis: exige que lo anterior a N acabe en espacio (`cuerpo.rs:529-533`), así que `... (3 tests mutados)` o `...: (3 tests mutados, los 3 en rojo)` dan `linea-4d-invalida`. Y el error es siempre el mismo texto fijo (`crates/tc2/src/i18n/catalogo/ciclo.rs:62-65`), sin decir qué parte falla.

Cambio, en la misma función (no una segunda regla):
1. `leer_linea_4d` pasa a devolver `Result<Autorrevision4d, Parte4d>`, con `Parte4d` = `cabecera` (lo que va entre `- 4D` y la raya), `raya` (falta ` — `), `sha` (no es hex minúsculas de 7 a 64), `tests-mutados` (falta `N tests mutados` o `1 test mutado`) o `numero` (N con signo, decimal o pegado a una letra). `linea_4d` y `autorrevision_4d` conservan su firma (`Option`/`Result<Option<_>, String>`) con `.ok()`, así que `review` no cambia.
2. N vale también detrás de `(`: la condición de `cuerpo.rs:531` admite `previo` vacío, acabado en espacio **o en `(`**. Nada más se relaja: N con signo, decimal o pegado a letra sigue rechazado.
3. `autorrevision` rechaza con `linea-4d-invalida parte=<parte>` y el diagnóstico `LINEA_4D_INVALIDA` gana `{parte}` y un ejemplo completo: «falla la parte {parte}; la forma es `- 4D — <sha>: <detalle libre, con paréntesis si quieres> N tests mutados`, p. ej. `- 4D — e4dd026f: usos buscados (helper X), 2 tests mutados`». Las constantes de formato (`LINEA_4D`, `GUION_4D`, `TESTS_MUTADOS`, `cuerpo.rs:474-481`) siguen siendo la única fuente.

### B. Ronda local que cuenta y abiertos sin CI (fricción 15, criterio 2)

Lo verificado: en modo local la ronda sale del título del `check.json` que escribe `tc2 hallazgos veredicto` (`crates/tc2/src/hallazgos/orden.rs:350-404`) y que `review --informe` lee (`crates/tc2/src/revision/mod.rs:342-379`, `informe_de` en `mod.rs:665-675`). Sin `--ronda <ronda.json>`, el veredicto es ronda 1; y `ronda.json` solo lo sabe hacer `tc2 hallazgos ronda` a partir de los check-runs de la CI (`orden.rs:615-699`, `--check-runs`/`--anotaciones`, como en `.github/workflows/revision-ia.yml:330`). Sin CI no hay check-runs: la segunda revisión vuelve a ser ronda 1 y los abiertos no llegan al prompt.

Lo que ya existe y sirve tal cual: el informe guardado en la rama de estado (`TASK-NNN/revision/revision-ia-<sha12>.json`, `crates/tc2/src/revision/guardar.rs:82-84`) es un `InformeTarea` (`crates/tc2/src/hallazgos/mod.rs:2000-2025`) con `ronda`, `sha`, `veredicto`, `aceptados` (cada uno con su `abierto()`) y `origen: local`. Es exactamente lo que `ronda::anterior` saca de un check (`crates/tc2/src/hallazgos/ronda.rs:196-222`).

Cambio:
1. `tc2 hallazgos ronda --tarea TASK-NNN --local [--rutas <nul>] --salida <dir>`: con `--local` no se leen check-runs; la ronda anterior es el informe guardado de la tarea con la ronda más alta entre los de `origen: local` (y los de la CI, que en modo local también valen: `admitido`, `guardar.rs:117-122`). Se saca de la rama de estado leyendo como `informes_de_ultima_ronda` (`guardar.rs:151-187`), cuyo recorrido se extrae a una función compartida `informes_de_la_tarea(estado, id, modo) -> Vec<(ruta, InformeTarea)>` que usan las dos (no se copia). De ese informe, `Anterior::de_informe` (junto a `ronda::anterior`, misma regla: solo `rojo`/`verde`, sha válido, solo los abiertos). Sin `--rutas`, los ficheros cambiados se calculan con `git::ficheros_de_rama(g, dir, op, <sha anterior>, <rama de la tarea>)` (`crates/tc2/src/git/diff.rs:27`), con el mismo `desde_incremental` que la CI (`orden.rs:711-750`) para no contar lo que entró de la base. Después todo es lo de siempre: `ronda::decidir` (`ronda.rs:239`), `ronda.json`, `tc2 hallazgos abiertos --ronda` (`orden.rs:944`, que ya escribe `abiertos-<i>.md` para `prompt --abiertos`) y `veredicto --ronda`, que ya pone `ronda=2` en el título.
2. Guarda en `review --informe` (`revision/mod.rs:432-434`): si la ronda del título es menor o igual que la más alta ya guardada de otro commit y el resumen no es de una ronda `ligera` (`ronda::modo_de_resumen`), `rechazada motivo=ronda-repetida arreglo=tc2 hallazgos ronda --tarea TASK-NNN --local`. Así la segunda revisión local no puede volver a guardarse como ronda 1 aunque se olvide el paso.
3. La viñeta `delegar=local` de `plugin/skills/auto/SKILL.md:37-48` gana los dos pasos (`hallazgos ronda --local` y `hallazgos abiertos`, y `--abiertos`/`--ronda` en `validar`/`veredicto`); el test `skill_auto_delega_la_revision_local` (`crates/tc2/src/auto/mod.rs:491`) exige el nuevo texto.
4. `USO_HALLAZGOS` del catálogo gana `--local`, y se regeneran `docs/referencia.md` y `docs/referencia.en.md` (salen del catálogo, `crates/tc2/src/referencia.rs:66`).

Orden: A (independiente y corta), después B.1, B.2, B.3-4.

## Reutilizacion (Regla 4D)

- `leer_linea_4d` — `crates/tc2/src/tarea/cuerpo.rs:514` (usos: `linea_4d` `cuerpo.rs:509` → `ciclo/autorrevision.rs:71`; `autorrevision_4d` `cuerpo.rs:312` → `revision/operacion.rs:139`, `revision/mod.rs:442`): se amplía en su sitio; ninguna segunda regex.
- Constantes `LINEA_4D`, `GUION_4D`, `TESTS_MUTADOS`, `MENORES_4D` — `cuerpo.rs:474-481`: la única fuente del formato, también para el ejemplo del error.
- `InformeTarea` — `crates/tc2/src/hallazgos/mod.rs:2000` y su ruta `revision/guardar.rs:82`: la ronda anterior local; no se crea `abiertos.json` nuevo.
- `informes_de_ultima_ronda` — `crates/tc2/src/revision/guardar.rs:151` (uso: `ciclo/operacion.rs:371`): su recorrido se extrae y se comparte con la ronda local.
- `ronda::anterior`, `ronda::decidir`, `ronda::Decision` — `crates/tc2/src/hallazgos/ronda.rs:196-288`: la misma decisión de ronda que la CI.
- `tc2 hallazgos abiertos` y `prompt --abiertos` — `hallazgos/orden.rs:944`, `hallazgos/prompt.rs`: los abiertos al prompt, sin cambios.
- `git::ficheros_de_rama` — `crates/tc2/src/git/diff.rs:27` y `desde_incremental` — `hallazgos/orden.rs:711`: los cambiados desde la ronda anterior.
- Nuevo: `Parte4d` (el motivo del rechazo, que hoy no existe), la opción `--local`, `Anterior::de_informe` y la guarda `ronda-repetida`. Ningún módulo ni formato de fichero.

## Lo que el rol no cubrio

- Testing: los tests de abajo los propone arquitectura; no se revisó con el rol de testing si hay más tests de `hallazgos` que dependan de que `ronda` exija `--check-runs`.
- Riesgos: sin rol; no se analizó a fondo la concurrencia de dos revisiones locales del mismo commit (cada `sha12` tiene su ruta, `guardar.rs:82`; la guarda B.2 compara contra otros commits).
- Dominio: la regla «ligera no sube la ronda» se toma del código (`ronda.rs:230-233`), no de un rol de dominio.
- Contra los criterios: el criterio 1 se cubre con A; el 2 con B.1-B.2 (B.3-B.4 son para que se use). Queda sin cubrir que la CI y la revisión local se mezclen en una misma tarea (un informe de la CI y otro local): se resuelve con `admitido`, sin test propio.

## Riesgos aceptados y que los contiene

- Relajar el lector 4D cambia también lo que acepta `review` y la Regla 4D de `finish` — es la misma regla a propósito; solo se añade `(` antes de N, y los rechazos de `autorrevision_4d_lee_las_formas_reales` siguen en rojo.
- Un `InformeTarea` ilegible o de otra tarea — se lee por la ruta de la tarea (`TASK-NNN/revision/`), y uno que no se lee no cuenta (`de_json`, `guardar.rs:88`); sin ninguno, ronda 1, como hoy.
- El sha anterior ya no es ancestro (rebase) — `desde_incremental` ya lo trata (vuelve al diff completo); el modo sale `incremental` con todo el diff.
- `review --informe` rechaza un informe que antes guardaba — solo si repite o baja ronda sin ser `ligera`, que es justo el fallo de la fricción; el arreglo va en la línea.
- La skill cambia de pasos — lo fija el test de la viñeta.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1 (línea 4D con detalle y error con formato):
  1. Unitario en `crates/tc2/src/tarea/cuerpo.rs`: acepta `- 4D — e4dd026f: usos buscados (helper X: reutilizado), (3 tests mutados, los 3 en rojo)` con `mutados=3`; `-3`, `1.5`, `x5` y `(-3 tests mutados)` siguen rechazados. Mutación: quitar la `(` de la condición → rojo.
  2. Unitario en `crates/tc2/src/ciclo/autorrevision.rs`: cada línea mala da `linea-4d-invalida` con su `parte=` (`raya`, `sha`, `tests-mutados`) y el diagnóstico en es y en contiene el ejemplo. Mutación: devolver siempre la misma parte → rojo.
- Criterio 2 (ronda=2 y abiertos sin CI):
  1. Integración en `crates/tc2/tests/hallazgos.rs` (repo temporal, modo local): con un informe local de ronda 1 rojo guardado en la rama de estado (un IMPORTANTE abierto), `hallazgos ronda --tarea TASK-001 --local --salida d` escribe `ronda.json` con `ronda=2`, `modo=incremental` y el abierto; `hallazgos abiertos` lo pone en `abiertos-0.md`.
  2. Integración en `crates/tc2/tests/revision.rs`: la segunda `review --informe` con `veredicto --ronda` guarda `ronda=2`; sin `--ronda` (título ronda 1) sale `rechazada motivo=ronda-repetida`. Mutación: quitar la guarda → guarda ronda 1 y el test falla.
  3. Unitario en `revision/guardar.rs`: la función extraída da lo mismo que antes a `informes_de_ultima_ronda` (el test existente `ultima_ronda_por_ronda_no_por_nombre` sigue verde) y ordena por ronda los informes locales.

## Lo que necesita decision de una persona

- Aprobar que `review --informe` rechace (`ronda-repetida`) una revisión local que repite ronda sin ser `ligera`.
- El plan entero, con `tc2 approve`.

## Troceo

Pasa de 60 min (75) y no se trocea: A son ~20 min y B ~55; separar A dejaría una tarea de 20 min con su propio ciclo completo de plan, revisión y cierre, que cuesta más que lo que ahorra, y Carlos pidió no volver a trocear.

## Decisiones de la persona

- Resuelta en automático con la opción más segura: la línea 4D solo se relaja en N detrás de `(`; la cabecera, la raya ` — ` y el sha siguen igual de estrictos (no se aceptan guiones ASCII en lugar de la raya).
- Resuelta en automático: la ronda anterior local sale del `InformeTarea` ya guardado en la rama de estado; no se crea un `abiertos.json` nuevo ni otro formato.
- Resuelta en automático: `review --informe` rechaza la ronda repetida (falla cerrado) en vez de corregirla sola, para no guardar un número que el veredicto no calculó.
