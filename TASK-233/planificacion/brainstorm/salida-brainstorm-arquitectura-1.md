## Enfoque propuesto, con rutas y nombres concretos

Dos cambios independientes, cada uno en su punto único (reaprovecha el diseño de TASK-225, parte c, verificado contra develop `dfa8b4df`).

**Tokens por fase en `finish` (fricción 16, criterio 1).**
- Hoy `finish` solo acepta el id: `terminar::orden` llama a `crate::tarea::id_unico(args)` (`crates/tc2/src/terminar/mod.rs:88-98`); su uso es `finish [--json] TASK-NNN` (`crates/tc2/src/i18n/catalogo/terminar.rs:4-6`). La suposición de TASK-225 «`finish` ya acepta tokens por fase» es falsa.
- El sitio donde se escriben los tokens ya existe: `tokens_<fase>` del frontmatter (`tokens_diseno`, `tokens_implementacion`, `tokens_revision`; claves fijas, `crates/tc2/src/alta.rs:843-845`) y la tabla `## Coste` de 11 columnas (`crates/tc2/src/tarea/coste.rs:31`), que hoy solo rellena `tc2 pausa --sesion` con `Coste::aplicar_a` (`coste.rs:265-330`).
- Propuesta: `finish [--json] TASK-NNN [--tokens diseno=N,implementacion=N,revision=N]` (cualquier subconjunto de las tres). Se parsea antes de leer nada. Se pasa a `Terminar` con un `con_tokens` como `con_modo`/`con_commits` (`crates/tc2/src/ciclo/operacion.rs:296-318`) y se aplica dentro del mismo cierre, en `escribir_con` (`operacion.rs:388-395`), antes de que `escrito` guarde la tarea para el resumen: una fila de `## Coste` por fase con fuente `finish` (desglose `-`, `total` = N; la fila la lee `FilaCoste::anotada`, `coste.rs:197-222`, porque `-` es «sin dato») y la suma a `tokens_<fase>` con el mismo `tokens_de` (`coste.rs:243-252`). Para no repetir el formato de la fila se extrae de `Coste::aplicar_a` un `fila_de_coste(fecha, fase, fuente, campos, total)` que usan los dos.
- El resumen F8-7 (`crates/tc2/src/metricas/resumen.rs`) hoy solo muestra el total (`tokens: fila.tokens_total()`, `resumen.rs:34`). Se añade `tokens_por_fase: [Option<u64>; 5]` desde `Fila::tokens` (`crates/tc2/src/metricas/fila.rs:72`) y: en texto, una línea `tokens por fase: diseno=… implementacion=… revision=…` (solo las registradas) tras la tabla de coste; en JSON, `resumen.tokens_por_fase` con el mismo `tokens_json` de las métricas (`crates/tc2/src/metricas/mod.rs:819`). `tokens` (total) no cambia.

**`new --tipo chore` con su carril (fricción 6, criterio 2).**
- La lista cerrada es `TIPOS` (`crates/tc2/src/tarea/modelo.rs:13`; la cita de TASK-225 a `carril.rs:684` era un test, no la lista). La usan `new` (`crates/tc2/src/alta.rs:187-188`) y la lectura del frontmatter (`modelo.rs:870`, `:1187`).
- Se añade `chore` a `TIPOS`. Carril: `Carril::declarado` (`crates/tc2/src/carril.rs:74-80`) da `Fix` para `fix` y `Funcionalidad` para el resto; `chore` pasa a `Fix` (mantenimiento sin cambio de comportamiento; el carril mínimo por ficheros, `carril::minimo`, lo sube si toca algo serio, `carril.rs:383-385`). La rama es `chore/task-NNN-<slug>` (`git::nombre_de_rama`, `crates/tc2/src/git/mod.rs:322`; `rama_valida` admite cualquier tipo en minúsculas, `crates/tc2/src/git/rama.rs:197-211`); la base es `develop` (`tarea::base_de`, solo `hotfix/` va a `main`); `carril::politica` con base `develop` no mira el tipo (`carril.rs:342-343`).
- Los workflows sacan el id de la rama con `(feature|fix|hotfix)/task-...`: `.github/workflows/carril.yml:151`, `.github/workflows/revision-ia.yml:328` y `:365`, y lo documenta `docs/ci/carril.md:19`. Se añade `chore` a los tres y al documento: si no, una rama `chore/...` no se asociaría a su tarea en CI.

## Que se extiende y que se crea

- Se extiende: `TIPOS`, `Carril::declarado`, `Terminar` (con `con_tokens`), `terminar::orden` (parseo), `USO_FINISH` (y `docs/referencia*.md`, que salen del catálogo), `Resumen` (campo y salida), los tres regex de los workflows y `docs/ci/carril.md`.
- Se crea: `con_tokens` y la extracción `fila_de_coste` (sale de `aplicar_a`, no es código nuevo). Ningún módulo ni esquema: el frontmatter ya tiene los tres campos.

## Limites que cruza

- Contrato de `finish`: opción nueva y clave nueva en la línea (`tokens=registrados|omitido:<motivo>`), y `resumen.tokens_por_fase` en el JSON (aditiva).
- Formato de `tarea.md`: filas nuevas de `## Coste` con fuente `finish`, que la 0.16 lee igual (11 columnas, `-` como sin dato).
- Esquema del frontmatter: `tipo` admite un valor más (afecta a la lectura de formato 1 y 2).
- CI: los regex de las ramas de tarea de dos workflows reutilizables.

## La decision de diseño que mas me preocupa (UNA sola)

Que los tokens entren por `finish`, la orden que lanza la persona (`cerrar.ps1`), cuando quien sabe la cifra es el agente. Funciona (el criterio lo pide así y la persona puede pasar la opción que le dé el agente), pero si no se pasa en ese momento, una vez `terminada` el `Terminar` repetido no escribe nada (`operacion.rs:351`) y la cifra ya no entra. Lo dejo dicho en la línea (`tokens=omitido:ya-terminada`) en vez de abrir un camino para escribir tokens en tareas cerradas.
