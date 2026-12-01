# Plan — TASK-058: F8-1 metricas: tiempo por fase, rondas, hallazgos, tokens y minutos

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 60 min (parte a del troceo; la tarea entera estimaba 60 min)

Senales: solo la parte a del troceo (ver «## Troceo»); nucleo puro y orden en el crate conocido; dos dependencias cerradas (TASK-042, TASK-051) que esta parte no toca; paridad con un fixture generado una vez (como `tests/estimacion.rs`). F8-1 completo no cabe en 60 min.

**La «medicion de la 0.16»** es `docs/auditoria/EFECTO-016-2026-11-13.md` (citada en la cabecera de `PLAN-TASKCODE-2.md`). Cifras a reproducir, por proyecto (ToolsaWeb, OpenDockTrading) y version de cierre (0.12, 0.13, 0.14, 0.16): n.º de tareas, mediana plan→finish (min), rondas medias, media de tokens de implementacion y de revision (M). Ademas «a la primera» (0 % en 0.16, 4–5 % en 0.14) y «≈15 min de 44 repetidos» en TASK-403 (partes b y c).

De donde salen (`versiones-metricas.ts` y `metricas.ts` del plugin 0.20.0, `src/core/`):
- **version**: columna `version` del ultimo `finish` de `## Transiciones`;
- **plan→finish**: del primer `plan` al ultimo `finish`, sin pausas y sin tope, en calendario;
- **rondas**: el mayor N de `revision/informe-revision-N[-revisor].md`; media solo sobre tareas con informes;
- **tokens**: `tokens_implementacion` y `tokens_revision` del frontmatter (null = sin dato, no 0);
- **minutos repetidos**: `.estado/verificar-*.txt` y `.git/taskcode/puertas.log` de ToolsaWeb, no `tarea.md` (parte c).

Los datos viven en `tareas/0N-*/TASK-NNN/` de los repos locales `C:\Users\nullcad2025\Documents\sources\Personal\ToolsaWeb` y `...\OpenDockTrading` (comprobado que existen).

**Que se crea y en que orden:**
1. `crates/tc2/src/metricas/fila.rs` (puro): `Fila { proyecto, id, estado, version_cierre, total_min, diseno_min, curso_min, revision_min, rondas: Option<u32>, tokens: [Option<u64>;3] }`; `fila(doc: &Documento, informes: &[&str]) -> Fila` sobre `Cuerpo::transiciones()` (ya trae `version`).
2. `metricas/agregado.rs` (puro): `por_version(&[Fila]) -> Vec<GrupoVersion>` con n, mediana de `total`, media de rondas y medias de tokens con su n; versiones en orden semver; sin version en grupo aparte (nunca deducida por fecha, como en la 0.16).
3. `metricas/fuente.rs`: un `Estado` sobre la `Vista` de un commit (`develop`) que mapea `tareas/0N-x/TASK-NNN/...` a `TASK-NNN/...` para reutilizar `estado::tareas` y `es_tarea_md`; es la fuente cuando no hay rama de estado; en un repo de la 2.0, `estado::leer`.
4. `metricas/mod.rs`: orden `tc2 metricas [--por-version] [--hasta AAAA-MM-DD] [--repo DIR]... [--json]`; `--hasta` filtra por la fecha del `finish` (el grupo 0.16 crecio tras el 13-11). Registro en `lib.rs` como `estimacion::NOMBRE` (`fn orden_metricas` con `tablero::carpeta_actual`); `USO_METRICAS` al catalogo i18n.
5. API publica para TASK-087 y F8-7: `metricas::{fila, por_version, Fila, GrupoVersion}`, sin E/S.

## Reutilizacion (Regla 4D)

- `tarea::Cuerpo::transiciones()` y `FilaTransicion.version` (`cuerpo.rs:227`): las filas con version, sin parser nuevo.
- `estimacion::real::ventanas_pausa` (`real.rs:155`): la misma regla de pausa que la 0.16 (su union); no se escribe otra.
- `estimacion::mediana` (`estimar.rs:107`).
- `estado::tareas` y `Leida` (`tareas.rs:27`), `estado::leer`, `Vista::nueva`, `git::estado::{listar_arbol, leer_blobs}`: lectura en bloque de un commit.
- `tabla_md::{tabla, celda}` (unico lector de tablas Markdown, 4D-60), si hace falta para `## Coste`.
- `Tarea.tokens_*` (`modelo.rs:388`).
- Patron de orden de `orden_estimar`/`orden_tablero` en `lib.rs`, `contrato::Informe` y `--json` via `con_json`.

**No se reutiliza, y por que:**
- `estimacion::Real` y `tramo`: topan cada hueco a 45 min y miden desde `start`; la cifra de la 0.16 es calendario desde `plan` sin tope. Reutilizarlos daria otra cifra con el mismo nombre (Disfraz). Se anade `sin_pausas(ini, fin, &ventanas)` (~5 lineas) junto a `ventanas_pausa` en `real.rs`, para que la regla de pausa viva en un solo sitio.
- `hallazgos::veredicto` (F6-5): valida JSON de la 2.0, no las tablas Markdown de la 0.16 → parte b.
- Cache por arbol (F5-2): su contrato para F8-1 son las lineas `arbol=… ejecutada|reutilizada de <commit>` (`docs/ci/verificacion-reutilizable.md:243`), leidas por la API → parte c.

## Lo que el rol no cubrio

- Criterio 1: la forma y la fuente si; no se han abierto aun los `tarea.md` de ToolsaWeb y OpenDockTrading (pueden haber cambiado desde el 13-11; lo acota `--hasta`).
- Criterio 2: RF-63 pide hallazgos, verificaciones y minutos de CI repetidos desde la API; esta parte no los da (partes b y c). Hasta cerrarlas, el criterio 2 queda parcial.
- Casos limite (rol de riesgos) no revisados: precision de dia en transiciones antiguas, tareas troceadas, `finish` sin version.
- Reglas de negocio (rol de dominio) no verificadas: definicion de «rondas» y redondeo de M (resueltas abajo).

## Riesgos aceptados y que los contiene

- **Precision de dia en la 0.16** (arquitectura): una tarea con alguna marca de solo dia da `total_min = None` y va a `sin-dato`, no a la mediana; si 0.12/0.13 no cuadran por esto, se dice en el Resultado.
- **El grupo 0.16 crecio desde el 13-11** (arquitectura): `--hasta`; los grupos 0.12–0.14 ya no cambian (la version se fija en el `finish`).
- **Repos privados** (arquitectura): la evidencia guarda solo cifras agregadas en la carpeta de la tarea, sin copiar `tarea.md`; el fixture de paridad es sintetico.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

**Criterio 1 — Reproduce las cifras de la medicion de la 0.16.**
- `paridad_con_taskctl_metricas`: fixture de 8–10 `tarea.md` sinteticos de la 0.16 con nombres de informes, y la salida de `taskctl metricas --json --por-version` guardada al generarlo (script `-I -B` como `generar-paridad.py`): `total`, `rondas`, `versionCierre` y tokens por fila exactos, y las medias por version. Mutacion: tomar el primer `finish` en vez del ultimo para la version.
- `plan_a_finish_sin_pausas_sin_tope`: hueco de 3 h y pausa de 1 h → 120 min mas el resto, no 45. Mutacion: usar `tramo` en vez de `sin_pausas`.
- Evidencia manual: `tc2 metricas --por-version --repo <ToolsaWeb> --repo <OpenDockTrading> --hasta 2026-11-13` reproduce las 6 filas de la tabla de EFECTO, con la diferencia anotada si la hay.

**Criterio 2 — F8-1 en la parte que cubre.**
- `fuente_016_mapea_rutas`: `Vista` sobre `tareas/04-terminadas/TASK-001/tarea.md` y `.../revision/informe-revision-2-x.md` da `rondas = 2`. Mutacion: no quitar el prefijo `tareas/0N-*/`.
- `orden_metricas_uso_y_json`: argumentos de mas dan `uso` (2) en los dos idiomas; `--json` en una linea. Mutacion: no registrar la orden en `ejecutar_en`.

Ninguno pesado.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Decididas con la opcion recomendada (consigna de Carlos para la cadena 088 → 058 → 087):
- Datos de la evidencia: los repos locales ToolsaWeb y OpenDockTrading (rutas arriba), solo lectura.
- «Rondas» = mayor N de los informes, como la 0.16 (en la 2.0 se leera del check en F8-1b).
- Tokens en M con un decimal, como la tabla de EFECTO.

Pendiente de la persona: aceptar o no el troceo de abajo.

## Troceo

### Parte a: nucleo metricas, fuente de la 0.16 y orden

Duracion estimada: 60 min

Esta tarea (60 min): `fila` y `por_version`, fuente de la 0.16, orden `tc2 metricas`. Reproduce la tabla de EFECTO.

- [ ] `tc2 metricas --por-version --hasta 2026-11-13` sobre ToolsaWeb y OpenDockTrading reproduce n, mediana plan→finish, rondas medias y tokens medios de la tabla de docs/auditoria/EFECTO-016-2026-11-13.md (diferencias anotadas con su causa)
- [ ] Paridad exacta por fila y por version con `taskctl metricas --json --por-version` sobre un fixture sintetico
- [ ] API publica sin E/S `metricas::{fila, por_version, Fila, GrupoVersion}` para TASK-087 y F8-7

### Parte b: hallazgos por severidad y «a la primera»

Duracion estimada: 45 min

~45 min: desde las tablas de `revision/informe-revision-*.md` de la 0.16 y las anotaciones del check `revision-ia` de la 2.0 (F6-5, ya en `hallazgos`). Reproduce el 0 % y el 4–5 %.

- [ ] `tc2 metricas` da hallazgos por severidad y el porcentaje «a la primera» por version y repo, desde las tablas de informes de la 0.16 y las anotaciones del check `revision-ia` de la 2.0
- [ ] Reproduce el 0 % de la 0.16 y el 4–5 % de la 0.14 de docs/auditoria/EFECTO-016-2026-11-13.md

### Parte c: minutos de CI repetidos por la API

Duracion estimada: 60 min

~60 min: (arbol, perfil) con mas de un `ejecutada` en las lineas de F5-2, por tarea (PR) y por repo, via el puerto `Plataforma`. La cifra de 15 de 44 de TASK-403 sale de ficheros locales de ToolsaWeb y no se reproduce por la API: se dice asi, no se finge.

- [ ] `tc2 metricas` da los minutos de CI repetidos por tarea (PR) y por repo desde las lineas `arbol=… ejecutada|reutilizada` de F5-2 leidas por el puerto `Plataforma`
- [ ] La salida documenta que la cifra de TASK-403 (15 de 44) no es reproducible por la API y por que

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-01: TASK-058a, TASK-058b, TASK-058c, todas en la misma rama. Este plan es el de TASK-058a; las demas partes se planifican al empezarlas.
