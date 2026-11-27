# Plan — TASK-160: Regla 4D: tests/comun, lanzadores y fotos

Plan del rol brainstorm-arquitectura, el único que resolvió `taskctl plan`, a partir del borrador del orquestador y comprobado contra `develop` en d510228, tras la ola 9. No se han lanzado los roles de riesgos, testing ni dominio.

## Enfoque propuesto

Duracion estimada: 110 min

Solo se tocan tests de integración (`crates/tc2/tests/` y `tests/comun/`) y una visibilidad en `src`. Un commit por ID, en este orden: primero las piezas de `comun` y después los sitios que las usan.

1. **4D-49.** Va primero porque desbloquea el resto.
   - En `src/lib.rs:57`, `mod proceso;` pasa a `pub mod proceso;`, y `esperar_con_plazo` (`src/proceso.rs:32`) pasa de `pub(crate)` a `pub`.
   - En `tests/progreso.rs:438-451`, el bucle `try_wait` se sustituye por `tc2::proceso::esperar_con_plazo(&mut hijo.0, limite)`. Se mantiene `Hijo` con su `Drop`.
2. **4D-42 (A5-07).**
   - Se crea `comun::partes(&Output) -> (Option<i32>, String, String)` en `comun/lanzador.rs`, reexportada, y `volcado` la usa.
   - Los lanzadores locales pasan a `partes(&comun::lanzar(dir, entorno, args))`, con su entorno propio como pares. El idioma se escribe `tc2::i18n::VARIABLE`.
   - Sitios: `tablero.rs:27-47`, `siguiente.rs:18-38`, `frescura.rs:31-49`, `progreso.rs:20-23`, `roadmap.rs:22-29`, `estimacion.rs:195-203`, `doctor.rs:132-149` y `recursos.rs:132-161`.
   - Arrastre: `importar.rs:32-41`, `hallazgos.rs:42-57` (con `orden_tc2()` + `partes`), y `aprobar.rs:60-69` y `:509-519`.
   - El código pasa a `Option<i32>` en todos los sitios (decisión 1).
3. **4D-43.** `convivencia_016.rs:137-149` pasa a usar `comun::lanzar` + `volcado`. Arrastre: `siguiente.rs:138`, `estimacion.rs:671` (con `GIT_TRACE` como par) y `progreso.rs:527` (con sus pares).
4. **4D-44.**
   - Se crea `comun::es_hora(h)`, que delega en `tc2::estimacion::real::segundos_de(h).is_some()`.
   - Se borra la de `frescura.rs:58-68`.
   - `tablero.rs:134-143` pasa a `s.get(i..i + 20).is_some_and(es_hora)`.
5. **4D-45.**
   - Se crea `comun::tareas::tarea_con(id, sprint, estado, deps, ajustar)`, con el precedente de `terminada(.., ajustar)`. `tarea()` delega en ella, y la regla de la tarea descartada queda en un solo sitio.
   - Lo usan `recursos.rs:93-104` y `tablero.rs:49-58`.
6. **4D-46.**
   - Se crean `comun::tareas::bloque_estimacion(md)` y `leer2(md)`.
   - Se borran sus copias de `estimacion.rs:214-226`, `toma.rs:538-543` y `tarea.rs:113-118`. `tarea.rs` gana `mod comun;`.
   - `Tarea::estimacion()` no sirve, porque los tests reemplazan el bloque de texto crudo.
7. **4D-47 (residuo de A8-12).**
   - En `comun/mod.rs` se crean `Fixture::refs(dir, patrones)` y `Fixture::worktrees_con(dir, ordenes)`, y `huella` se reescribe encima de ellas.
   - Las fotos de git de `doctor.rs:962-970`, `init.rs:104-116`, `tablero.rs:268-275` y `frescura.rs:254-268` las usan.
   - Arrastre de `refs`: `alta.rs:227`, `:261`, `:302`, `:310`, `:370` y `:421`; `importar.rs:79-81` (se borra su `refs` local), `:374` y `:380`; `convivencia_016.rs:67`, `recursos.rs:416-428` y `roadmap.rs:339`.
   - Carpetas: se borran `huella_carpeta` (`recursos.rs:370-398`), que pasa a `comun::instantanea(dir, &[".git"])`, y `recorrer` (`convivencia_016.rs:78-94`).
8. **4D-48 (A8-16).**
   - `aprobar.rs:533-553` pasa a `f.preparar(&Preparar { .. })`.
   - Arrastre: se crea `Fixture::subir_a_develop(dir, ficheros, mensaje)`. La usan `remoto.rs:88-95` (el propio `preparar`), `tablero.rs:63-67` y `:562-566`, `doctor.rs:26-30`, `recursos.rs:111-115`, `roadmap.rs:321-324` y `convivencia_016.rs:119-124`.
9. **4D-50.** Se borra `iso_formatea_como_github` (`identidades.rs:355-361`), que ya cubre `fecha.rs:51-56`.

**No se trocea**, aunque pase de 60 min. Los 9 IDs tocan los mismos ficheros: dos ramas en serie no ganarían paralelismo y añadirían un merge. El commit por ID ya permite entregar por partes, y la consigna de las cadenas es «sin trocear».

## Reutilizacion (Regla 4D)

- **Se usa:** `comun::lanzar`, `orden_tc2`, `texto`, `volcado` y `salida` (de esta, la convención `Option<i32>`); `comun::instantanea`; `comun::tareas::{tarea, terminada}`; `Fixture::{preparar, Preparar, huella, crudo, remoto_y_clon, clon_github}`; `remoto::{PERSONAS, CONFIG_AUTOMATICO, identificar}`; y del crate, `estimacion::real::segundos_de`, `proceso::esperar_con_plazo` e `i18n::VARIABLE`.
- **Lo nuevo:**
  - `partes`: `salida` exige una sola línea y `volcado` formatea un mensaje, así que ninguna da los tres campos sin más.
  - `es_hora`: una línea que delega en `segundos_de`.
  - `tarea_con`: `tarea` no deja ajustar rama, asignado ni roles.
  - `bloque_estimacion` y `leer2`: no existían en `comun`.
  - `refs`, `worktrees_con` y `subir_a_develop`: salen de dentro de `huella` y de `preparar`, que pasan a usarlas.
- **Mismo concepto que se deja, con motivo:**
  - `convivencia_016.rs:108`: otro formato de `refs`.
  - `init.rs:946` y `desinstalar.rs:492`: parsean worktrees, no hacen una foto.
  - `estado_concurrencia.rs:43`: espera una barrera, no un proceso.
  - `identidad.rs:401-406`: empuja a la ruta del bare.
  - Los lanzadores sin la forma de `lanzar`: `seleccion`, `revisoras`, `hallazgos`, `inyeccion`, `plataforma_e2e` y `git_binario`.
  - `cli.rs:16`.
  - El par `CLAUDE_CONFIG_DIR`, repetido en 6 sitios: un ayudante solo para eso sería diluvio.

## Riesgos aceptados y que los contiene

- **`es_hora` es más estricta**: valida el calendario. Las horas que se comprueban salen de `fecha::instante`. Lo contiene la suite completa.
- **Las fotos de `tablero` y `frescura` pasan a «worktree list + status de cada worktree»**, y `recursos` y `convivencia_016` ganan comprobaciones. Son más fuertes, no más débiles. Lo contiene la suite en verde.
- **La huella de `recursos` pierde la mtime** (decisión 2). Lo contiene que es el mismo criterio que usan los 55 usos de `instantanea`.
- **`tc2::proceso::esperar_con_plazo` queda pública.** Sigue siendo la única espera (A9-01). Lo contiene que la lib no se publica, cosa que se comprueba en `Cargo.toml`.
- **`tarea.rs` compila `comun` entero.** Lo contiene el `allow(dead_code)` que ya tiene `comun`.

## Plan de pruebas

- **Un test por ayudante en `tests/soporte.rs`**, cada uno con su mutante en rojo:
  - `partes` (mutante: intercambiar stdout y stderr);
  - `es_hora` (mutante: devolver siempre `true`);
  - `worktrees_con` (mutante: saltarse el bucle);
  - `refs` (mutante: ignorar los patrones);
  - `tarea_con` (mutante: no llamar a `ajustar`);
  - `subir_a_develop` (mutante: quitar el push).
- **Sin test propio:** `leer2` y `bloque_estimacion` se prueban por sus usos, y `esperar_con_plazo` ya tiene el suyo.
- **Comprobación por ID:** el grep de cada copia citada en el informe da 0.
- **Suite:** el mismo recuento menos 1 (4D-50) más los nuevos. Sin tests pesados.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»). Se aplica la opción recomendada en cada una:

1. El código de `partes` es `Option<i32>`, como `comun::salida`: sí.
2. Se quita la mtime de la huella de `recursos` y se usa `instantanea` tal cual: sí.
3. Se publica `tc2::proceso::esperar_con_plazo` en vez de crear una gemela en `comun`: sí.
4. No se trocea: sí.
5. Se incluye el arrastre (`subir_a_develop`, los `lanzar` de `siguiente`, `estimacion` y `progreso`, y los `refs` de `alta`, `importar`, `roadmap` y `convivencia`): sí.

## Cambios respecto al borrador

- **4D-49:** se publica la función del crate en vez de crear una gemela.
- **4D-44:** delega en `segundos_de`.
- **4D-42:** `partes` con `Option<i32>`, más 4 lanzadores de arrastre.
- **4D-43:** se añade su arrastre.
- **4D-45:** `tarea_con`.
- **4D-46:** se nombran los destinos.
- **4D-47:** se parte `huella` en `refs` y `worktrees_con`, con 13 usos de arrastre, y se quita la mtime.
- **4D-48:** se añade `subir_a_develop`.
- **Líneas:** se actualizan las que movió la ola 9.
- **Duración:** pasa a 110 min.
