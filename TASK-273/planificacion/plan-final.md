# Plan final — TASK-273: Reparto en cadenas por persona (módulo reparto)

> Rol único: brainstorm-arquitectura (sin unificador). Código leído en `develop` el 2026-12-28.

## Enfoque propuesto

Duracion estimada: 75 min

Señales: 1 módulo puro nuevo (`reparto.rs`, ~180 líneas de código y ~150 de tests); 6 ficheros extendidos (`solape.rs`, `situacion.rs`, `siguiente.rs`, `panel/datos.rs`, `panel/mod.rs`, `i18n/catalogo/siguiente.rs`) y una línea de `plan/plantillas.rs`; 2 tests de integración (uno nuevo, uno ajustado); diff previsto 550-650 líneas, bajo el umbral de diluvio de 750 (`regla4d/alcance.rs:111`); la `estimacion` de la tarea da [45, 74] min de implementación.

### Qué es la pieza (ADR F11-2 pieza 6; algoritmo y regla de zonas de F1-17 puntos 10 y 11)

Un cálculo único y puro, `reparto::proponer(piezas, n) -> Reparto`, junto a `grafo` y `estimacion`. Lo consumen `tc2 next --personas N` (línea y `--json`) y el contrato del panel (`Panel.reparto`), los dos por la misma función `situacion::reparto(estado, &situacion, n)`: el criterio 3 se cumple por construcción y se comprueba con un test.

### Orden de construcción

1. **Regla de zonas en `solape.rs`** (punto de extensión declarado en `solape.rs:12-13`): `pub fn zonas_solapan(a: &[String], b: &[String]) -> Vec<String>`.
   - Prefijo literal de cada glob: componentes separados por `/` hasta el primero con `*`, `?`, `[` o `{`, sin `./` inicial.
   - Dos zonas solapan si el prefijo de una es prefijo del de la otra **por componentes** (`src/a` no solapa con `src/ab`; `core/*.rs` sí con `core/a/**`).
   - Devuelve las globs que participan, ordenadas.
2. **Módulo nuevo `crates/tc2/src/reparto.rs`** (hoja pura, no lee git):
   - `pub const MINUTOS_POR_DEFECTO: u64 = 55;` (PoC D de F1-17).
   - `pub fn zonas_del_plan(plan: &str) -> Option<Vec<String>>`: sección `## Zonas` con `Cuerpo::leer(plan).seccion(ZONAS)`, un elemento por línea `- \`glob\``. Sin sección, sin elementos o con una glob que no compila con `glob::compilar` → `None` (falla cerrado: choca con todas).
   - `pub struct Pieza { id, dependencias: Vec<String>, minutos: u64, zonas: Option<Vec<String>>, en_marcha: bool }`.
   - `pub fn proponer(piezas: &[Pieza], personas: usize) -> Reparto`: listas con tiempo simulado. Prioridad: en marcha primero; después mayor trabajo restante por el camino más largo en minutos (bottom-level); a igualdad, índice en el orden de trabajo. Una tarea arranca cuando sus dependencias internas han terminado, hay persona libre (la que lleva más tiempo libre; a igualdad, índice menor) y ninguna en ejecución choca con ella (zonas que solapan; sin zona choca con todas).
   - Tipos `Serialize`: `Reparto { personas, cadenas: Vec<Cadena>, esperas: Vec<Espera>, solapes: Vec<SolapeDeZonas>, choca_con_todas: Vec<String>, total_min, camino_critico_min }`; `Cadena { persona (1..=N), tareas, minutos }`; `Espera { tarea, persona, espera_a, de }` (solo dependencias entre cadenas distintas); `SolapeDeZonas { tareas: [a, b], personas: [p, q], zonas }` (pares de cadenas distintas cuyas zonas solapan).
   - `impl Reparto { pub fn con_claves(&self, Informe) -> Informe }`: siempre `personas=N`, `cadena-1=…`…`cadena-N=…`, `total-min=`, `camino-critico-min=`; solo si no vacías `esperas=A>B`, `solapes=A:B`, `choca-con-todas=…`.
   - `pub fn avisos(&self) -> Vec<Mensaje>`: aviso «choca con todas» con IDs saneados (`tablero::sanear`).
3. **`situacion.rs`**: `Ficha` gana `minutos: Option<u64>` (mediana de `estimacion.total` vía `Estimacion::leer`). Nueva `pub fn reparto(estado: &dyn Estado, s: &Situacion, n: usize) -> Result<Reparto, Fallo>`: piezas = tareas de `s.orden.orden` vivas y sin terminar, fuera las atascadas y las que esperan a una dependencia de fuera (descartada o ilegible); **un solo** `leer_varios` de `ruta_plan_final(id)` para zonas y, si falta `estimacion`, `Duracion estimada`; llama a `reparto::proponer`.
4. **`siguiente.rs`**: `--personas N` (1..=20; motivos de uso `personas-sin-valor`, `personas-invalidas`, `argumentos-de-mas`). Con N, `Calculo::informe` añade `Reparto::con_claves`; con `--json`, `Salida::con_hermano_json("reparto", …)`; avisos a stderr (o `avisos_persona`) junto al de frescura. Sin `--personas`, salida idéntica byte a byte.
5. **Contrato del panel**: `Panel.reparto: Reparto`, campo aditivo de la v1 (como `pendiente_de_ti`). `panel_de` lo calcula con `situacion::reparto(a.estado, &s, n)`, `n = max(1, personas.entradas().len())`.
6. **Petición del plan**: una línea más en `que_trae` (`plan/plantillas.rs:291`) que pide `## Zonas`. El esqueleto de `plan-final.md` no cambia (no tocar `es_esqueleto`).

### Formato de las zonas y compatibilidad

Sección opcional del `plan-final.md`, una glob por línea entre comillas invertidas (`**` cruza carpetas, `*` no, como `glob.rs`):

```
## Zonas

- `crates/tc2/src/reparto.rs`
- `crates/tc2/src/panel/**`
```

Plan sin `## Zonas` o tarea sin `plan-final.md` (en diseño, o de la 0.16) = sin zona: choca con todas y va en serie (D4a de F1-17). No se rompe ninguna lectura (`plan-final.md` lo leen `approve`, `review` con `rutas_del_plan`, que descarta lo que lleva `*` en `alcance.rs:42`, y `auto`). La clave `zonas:` del frontmatter de `tarea.md` sigue siendo desconocida y conservada (`tarea/modelo.rs:124`); el reparto la ignora.

### Ficheros a tocar

| Fichero | Dónde | Qué |
|---|---|---|
| `crates/tc2/src/reparto.rs` | nuevo | `proponer`, `zonas_del_plan`, tipos, `con_claves`, `avisos`, tests |
| `crates/tc2/src/lib.rs` | `:75-77` | `pub mod reparto;` |
| `crates/tc2/src/solape.rs` | doc `:12-13`; tras `cruzar` (`:141`) | `zonas_solapan` y su test |
| `crates/tc2/src/situacion.rs` | `Ficha` `:22-39`, `Ficha::de` `:52-80`; tras `calcular` (`:210`) | `minutos` y `reparto` |
| `crates/tc2/src/siguiente.rs` | `:37-59`, `:68-80`, `:83-114` | `--personas N`, claves, JSON, avisos |
| `crates/tc2/src/panel/datos.rs` | `Entrada` `:58-89`, `Panel` `:93-123`, `componer` `:533-556` | campo `reparto` |
| `crates/tc2/src/panel/mod.rs` | `:79`, `:93-107` | calcula `reparto` con N = personas |
| `crates/tc2/src/i18n/catalogo/siguiente.rs` | `:4-7` | `USO_NEXT` con `[--personas N]`, `AVISO_CHOCA_CON_TODAS` (es/en) |
| `crates/tc2/src/plan/plantillas.rs` | `:291`, junto a `:361` | constante `ZONAS` y línea en `que_trae` |
| `crates/tc2/tests/siguiente.rs` | nuevo test | criterio 3 |
| `crates/tc2/tests/panel.rs` | `:433-438` | la raíz gana `reparto` |
| `docs/referencia.md` | generada | se regenera por `USO_NEXT` si deriva del catálogo |

## Zonas

- `crates/tc2/src/reparto.rs`
- `crates/tc2/src/lib.rs`
- `crates/tc2/src/solape.rs`
- `crates/tc2/src/situacion.rs`
- `crates/tc2/src/siguiente.rs`
- `crates/tc2/src/panel/datos.rs`
- `crates/tc2/src/panel/mod.rs`
- `crates/tc2/src/i18n/catalogo/siguiente.rs`
- `crates/tc2/src/plan/plantillas.rs`
- `crates/tc2/tests/siguiente.rs`
- `crates/tc2/tests/panel.rs`
- `docs/referencia.md`

## Reutilizacion (Regla 4D)

**Se reutiliza:**

- `grafo::orden_de_trabajo` (`crates/tc2/src/grafo.rs:233`) vía `Situacion.orden` (`situacion.rs:188`): orden de trabajo y desempate; lo usan `next`, `roadmap` y el panel. No hay segundo Kahn.
- `grafo::dependencia_cumplida` y `grafo::faltan` (`grafo.rs:319`, `:345`) vía `Situacion.falta` (`situacion.rs:142`): qué tareas quedan fuera.
- `situacion::calcular` (`situacion.rs:153`) y `Ficha::de` (`situacion.rs:54`): lectura común de `next`, `roadmap` y panel; `Ficha` gana un campo.
- `Estado::leer_varios` (`estado/lectura.rs:24`, `:121`): un solo `cat-file --batch` para los planes, como `situacion.rs:160`.
- `plan::plantillas::ruta_plan_final` (`plan/plantillas.rs:124`), ya usada por `aprobar`, `auto` y `presencia`.
- `tarea::Cuerpo::leer` y `Cuerpo::seccion` (`tarea/cuerpo.rs:107`, `:199`): el mismo lector que `plan/aprobar.rs:139` usa para `## Reutilizacion`; respeta las cercas de código.
- `glob::compilar` (`glob.rs:17`): valida cada zona; falla cerrado como `glob::casa_alguno` (`glob.rs:36`).
- `estimacion::Estimacion::leer` (`estimacion/forma.rs:67`) y `Tarea::estimacion()` (`tarea/modelo.rs:807`): mediana del total, como `estimacion/mod.rs:107` y `:338`.
- `regla4d::alcance::duracion_estimada` (`regla4d/alcance.rs:96`): respaldo de la duración, ya usado por `review`.
- `solape.rs` (`:12-13`): la regla de prefijo entra en su punto de extensión. `zonas_solapan` (zona con zona) y `solape::cruzar` (`solape.rs:119`, fichero con fichero del diff) son dos reglas distintas de F1-17 punto 11, no duplicación.
- `Salida::con_hermano_json` (`lib.rs:135`), ya usado por `metricas/resumen.rs:148`; no se copia el `raiz.insert` de `panel/mod.rs:217-223`.
- `Informe::con_lista` e `Informe::con` (`contrato.rs:115`, `:123`), con el patrón de `Solape::con_claves` (`solape.rs:297`).
- `tablero::sanear` (usado en `solape.rs:29`, `:359`).
- `roadmap::personas_y_aviso` (`panel/mod.rs:79`) y `Personas::entradas` (`plataforma/personas.rs:259`): N del panel sin otra lectura.
- Patrón de campo aditivo del contrato v1: `pendiente_de_ti` (`panel/datos.rs:122`) y `contrato_v1_solo_crece_de_forma_aditiva` (`tests/panel.rs:409`).
- Tests: `estado::prueba::EnMemoria` (`siguiente.rs:130`), `crate::prueba::cadenas`, `comun::Fixture`.

**Se crea nuevo, y por qué:**

- `reparto.rs` con `proponer`: no existe reparto de tareas por personas con tiempo y camino crítico (`grafo` ordena sin personas ni duraciones; `hallazgos::ronda::repartir` en `hallazgos/ronda.rs:370`, `git::guardar::repartir` en `git/guardar.rs:330` y `Traida::repartir` en `estado/frescura.rs:75` son otra cosa). Se llama `proponer` (decisión 10 de F11-2) para no hacer homónimo.
- `SolapeDeZonas` y no `Solape`, para no chocar con `solape::Solape` (`solape.rs:168`); el campo del contrato `solapes[]` lo fija el ADR.
- `situacion::reparto`: único sitio impuro que lee los planes, compartido por `next` y el panel.

## Decisiones

| # | Decisión | Alternativas | Elegida y motivo |
|---|---|---|---|
| A1 | Dónde va la regla de prefijo | `reparto.rs`; `solape.rs` | `solape.rs`: punto de extensión declarado; `start` la reutilizará |
| A2 | Cómo comparten cálculo `next` y panel | Cada uno el suyo; función común | `situacion::reparto`: garantiza el criterio 3 y una sola lectura |
| A3 | Reparto en el JSON de `next` | Claves planas; objeto hermano | Las dos: claves planas en la línea (`contrato.rs:81` solo admite `Texto` y `Lista`) y objeto `reparto` hermano con `--json`, idéntico al del panel |
| A4 | Algoritmo | Turnos sin tiempo; listas con tiempo | Listas con tiempo (F1-17 punto 10); con 1 persona da la suma |
| A5 | Solapes entre tareas sin zona | Todos los pares; lista aparte | `choca_con_todas: [ids]`: evita O(n²) entradas vacías de información |

Decisiones de persona, tomadas con lo recomendado (revisables al aprobar):

- **D1** Zonas en sección `## Zonas` del `plan-final.md` (queda sellada por el `Plan-Blob` del approve; sin escritor nuevo). Divergencia de forma con F1-17 punto 11 («campo»): se anota como adenda al cerrar.
- **D2** N del panel = `max(1, entradas de personas.yml)`; `reparto.personas` dice qué N se usó.
- **D3** Duración: mediana de `estimacion.total`; si no, `Duracion estimada` del plan; si no, 55 min. Una tarea en curso cuenta entera.
- **D4** Entran las vivas sin terminar del orden de trabajo, en marcha primero; en pausa entran; fuera atascadas y bloqueadas por descartada o ilegible.
- **D5** Pedir zonas con una línea en `que_trae`, sin tocar el esqueleto (`es_esqueleto`, `plan/aprobar.rs:120-133`).
- **D6** `--personas` de 1 a 20.

## Riesgos

- **Coste de lectura del panel**: un `cat-file --batch` más por refresco; un solo proceso, y `next` sin `--personas` no lee planes.
- **Planes sin zonas** (hoy ninguno): todo en serie con cualquier N (D4a de F1-17), con aviso; D5 hace que los nuevos las pidan.
- **Glob inválida o sección vacía**: falla cerrado a «sin zona»; el aviso nombra la tarea sin decir por qué. Aceptado.
- **Mayúsculas**: prefijos exactos; en Windows `Src/` y `src/` no solaparían. Aceptado.
- **Contrato v1**: aditivo, vigilado por `contrato_v1_solo_crece_de_forma_aditiva`.
- **Línea larga** con muchas tareas: como hoy `listas=`; el tope `MAX_LISTA` (`solape.rs:149`) iría en otra tarea.
- **Proyectos 0.16**: sus planes no están en el `Estado`; van en serie con aviso.

## Lo que el rol no cubrió

Sin rol de testing, riesgos ni dominio. Reglas que se dan por hechas: una espera es solo por dependencia, nunca por zona (una zona compartida sale en `solapes[]` aunque el planificador ya la serialice); glob inválida = sin zona. Fuera de alcance: pintar el reparto en Vue (TASK-134, N11), asignaciones reales (personas anónimas 1..N; N11 con `reasignar`), cruce zona contra diff en `start`/`review` (F1-17 S8 y S9), restante de las tareas en curso.

## Plan de pruebas

**Criterio 1 — esperas cruzadas y solapes por zonas** (3 tests)

1. `solape::tests::zonas_solapan_por_prefijo_de_componentes`: `core/a/**`~`core/a/x/**` sí; `core/*.rs`~`core/a/**` sí; `web/**`~`core/**` no; `src/a/**`~`src/ab/**` no; `**` con cualquiera sí. Mutación: prefijo de caracteres (falla `src/a`/`src/ab`) o globs enteras (falla `core/a/**`/`core/a/x/**`).
2. `reparto::tests::esperas_cruzadas_y_solapes_por_zonas` (N=2): B larga (`web/**`), A (`core/a/**`), C depende de B en `core/a/x/**`, D (`web/api/**`) sin dependencias. `Reparto` exacto: C cae en la persona de A → `Espera{C, espera_a: B}` entre personas distintas; D no corre a la vez que B y sale en `solapes` si queda en otra cadena; A y C (misma cadena) no salen como solape. Mutación: quitar el filtro «persona distinta» o no comprobar choques al arrancar (cambia `total_min`).
3. `reparto::tests::zonas_del_plan_lee_la_seccion`: lee la lista con comillas invertidas; ignora texto sin comillas; `None` sin sección, vacía o con glob inválida (`src/[`); no lee `## Zonas` dentro de una cerca. Mutación: no validar con `glob::compilar` o partir secciones a mano.

**Criterio 2 — sin zonas avisa de que choca con todas** (2 tests)

1. `reparto::tests::sin_zonas_choca_con_todas_y_va_en_serie`: tres independientes sin zona, N=3 → `choca_con_todas` las tres, `total_min` = suma, `solapes` vacío; una con zona y otra sin zona nunca corren a la vez. Mutación: «sin zona» como «no choca» (total = máximo).
2. `siguiente::tests::personas_sin_zonas_avisa` (`EnMemoria`, sin `plan-final.md`): línea con `personas=2 cadena-1=… cadena-2=… choca-con-todas=TASK-001,TASK-002` y texto del aviso es/en. Mutación: no llamar a `Reparto::avisos` o no poner la clave.
   - Se amplía `argumentos_de_mas_es_uso` (`siguiente.rs:225`) con `--personas`, `--personas 0` y `--personas x` (ampliación, no test nuevo).

**Criterio 3 — misma salida en `next --personas N` y en el contrato** (1 test)

1. `tests/siguiente.rs::reparto_igual_en_next_y_en_el_panel` (binario real): clon con remoto y rama de estado publicada, tareas con dependencias, dos `plan-final.md` con zonas que solapan y uno sin zonas, `personas.yml` con dos personas. `next --personas 2 --json` y `panel --json`: `j["reparto"] == p["panel"]["reparto"]`, misma foto (`commit` igual al prefijo de `generado.rama_estado`) y reparto no trivial (2 cadenas y alguna espera o solape). Mutación: `panel_de` con `n = 1`; el panel sin zonas; `next` ordena por ID.

**Ajuste**: `contrato_v1_solo_crece_de_forma_aditiva` (`tests/panel.rs:437`): claves nuevas de la raíz `["coste", "pendiente_de_ti", "reparto"]` y las de `reparto`.

Total: 6 tests nuevos.

## Troceo

Recomendación: **no trocear** (decisión por defecto tomada).

### Parte a: zonas, reparto::proponer y next --personas N
Criterios 1 y 2 (~55 min).

### Parte b: campo reparto del contrato y test de igualdad
Criterio 3 (~20 min).

**Motivo para no trocear**: la parte b es demasiado pequeña para un ciclo propio (cierre de 37-64 min según la estimación) y el criterio 3 solo se comprueba con las dos piezas juntas: trocear duplica el coste fijo y deja la parte a sin el test que vigila que `next` y el panel no diverjan.
