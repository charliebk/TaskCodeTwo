# Brainstorm de arquitectura — TASK-227 (ronda 1)

Parte b de la TASK-065 (F9-3): aplicar con `--plan <hash>` la cadena que planifica la TASK-226, deshacerla, y el paso 2→3 de prueba solo bajo `cfg(test)` con prueba de extremo a extremo. Parto del plan-final de la TASK-065 («Parte b») y del de la TASK-226; todo contrastado con `develop` (dfa8b4df).

## Enfoque propuesto, con rutas y nombres concretos

**Dónde vive la config.** `.taskcode/config.yml` (`config::RUTA`, `config/mod.rs:39`) está en la rama de código, no en la rama de estado: `config::de_base` la lee de `origin/develop` (`config/mod.rs:581`) y la migración 0.16→2.0 la escribe en el commit de `actualizar/formato-2` (`historia.rs:309-320`, `Cambio::nuevo(crate::config::RUTA, config_2)`). Por eso el plan original suponía mal que «la transacción de `recuperar.rs` sirve para escribir config y tareas en la rama de estado»: `RecuperarLegado` (`recuperar.rs:230-265`) es una `Operacion` de la rama de estado y no toca la config. La cadena escribe un commit de código, como la migración, y no toca la rama de estado ni `tareas/`.

**Forma de la aplicación**: un solo commit con la config ya convertida, en una rama propia, sin `push`:

1. `migrar/cadena_aplicar.rs` (nuevo; `cadena.rs` sigue puro). `fn aplicar(g, principal, cerrojo, plan) -> Result<Informe, Informe>`:
   - **Commit**: `git::estado::construir_commit_de_entradas` (`git/estado.rs:506`) con padre `plan.base`, las entradas de `entradas_de_arbol(base)` (`git/estado.rs:456`) y un único `Cambio::nuevo(config::RUTA, plan.cadena.config)`. Es exactamente lo que hace `historia::construir` para la rama de formato 2 (`historia.rs:309-320`). Mensaje `taskcodetwo: formato 2 a 3` con tres trailers: `Actualizado-desde: <base>`, `Rama-previa: <rama>` y `Plan: <hash>` (precedente: `Migrado-desde:`, `historia.rs:338-340`, leído con `lleva_trailer`, l. 367).
   - **Rama**: `git branch actualizar/cadena <commit>` (`Subcomando::Branch`, como `historia::fijar`, l. 439-445). `git branch` sin `-f` falla si existe: es la creación con compare-and-swap.
   - **Cambio**: `git switch -q --no-guess actualizar/cadena` con `aplicar::cambiar` (`aplicar.rs:563`, hoy privada; pasa a `pub(super)`).
   - **Salida**: `actualizar ok desde=2 hasta=3 rama=actualizar/cadena plan=<hash>` con un diagnóstico que dice que se publica la rama y se abre el PR como cualquier cambio de código. No hay `push`.
2. **Rama propia**: `huella::RAMA_CADENA = "actualizar/cadena"` (junto a `RAMA_FORMATO_2` y `RAMA_DESHACER`, `huella.rs:39, 44`) y `RamaPropia::Cadena` (`git/puerto.rs:142-157`), para que `Git::borrar_rama` (`git/puerto.rs:605`, `update-ref -d` con valor viejo, única excepción a «nunca `refs/heads/*`») pueda borrarla en la vuelta atrás y en `--deshacer`. Un nombre fijo y no `actualizar/cadena-2-a-3` porque `RamaPropia::nombre` es `&'static str` y una sola cadena a la vez es el caso real.
3. **Despacho de `--plan`** (`migrar::planificar_orden`, `migrar.rs:1082`): hoy `preparar_aplicacion` (l. 1195) toma el cerrojo **y** clasifica el marcador de la 0.16 antes de planificar. Se parte en dos: `abrir_clon` (l. 1222, ya existe) y la clasificación del marcador. Con el cerrojo tomado se lee `formato_de` de la config de `HEAD`; si `n < cadena.actual`, el plan es de cadena y **no** se clasifica el marcador: si existe `actualizar/previo.json`, `rechazada motivo=migracion-pendiente` sin tocar nada; si no, `planificar` y `cadena_aplicar::aplicar`. En otro caso, el camino de hoy sin cambios.
4. **Validación**: `aplicar::validar` (`aplicar.rs:35`) se reutiliza: hash, precondiciones y huecos son los mismos; la exigencia de `config_2` (l. 61-63) pasa a ser solo para planes sin `cadena`.
5. **Reanudación**: si `actualizar/cadena` ya existe al aplicar, se acepta solo si su punta tiene por padre `plan.base`, lleva `Plan: <hash>` y su config es la del plan; entonces se salta a «cambio». Si no, `rechazada motivo=rama-cadena-previa` (patrón de `historia::sin_ramas_previas`, `historia.rs:77-89`).
6. **`--deshacer`** (`migrar::orden`, l. 1052): antes de `deshacer::orden`, si existe `refs/heads/actualizar/cadena` y no hay marcador de la 0.16, `cadena_aplicar::deshacer`: cerrojo (`abrir_clon`), árbol limpio, punta con los tres trailers y con padre igual a `Actualizado-desde` (nadie ha comiteado encima), y no alcanzable desde la rama previa (no mergeada). Entonces `git switch` a `Rama-previa` si `HEAD` está en la cadena y `borrar_rama(RamaPropia::Cadena, punta)`. Sale `ok deshecha=si rama=<previa>`.
7. **Prueba de extremo a extremo** dentro del crate (el binario de `tests/` se compila sin `cfg(test)` y no ve el paso sintético): repo real con `crate::git::prueba` y `orden_con(…, &cadena::PRUEBA)` (la inyección de la TASK-226).

Orden de construcción: (1) `RamaPropia::Cadena` y `RAMA_CADENA`; (2) `cadena_aplicar::aplicar` con su vuelta atrás; (3) el reparto de `preparar_aplicacion`; (4) `deshacer`; (5) catálogo y `docs/referencia.md`; (6) pruebas.

## Qué se extiende y qué se crea

Se extiende: `migrar.rs` (`planificar_orden`, `preparar_aplicacion`, `orden`), `migrar/aplicar.rs` (`validar` y `cambiar` visibles para la cadena), `git/puerto.rs` (`RamaPropia::Cadena` y su prueba de l. 1387-1398), `huella.rs` (`RAMA_CADENA`), `i18n/catalogo/actualizar.rs` (textos de `migracion-pendiente`, `rama-cadena-previa`, `cadena-mergeada`, `cadena-con-cambios`, publicar y abrir PR) y `docs/referencia.md` (contrato nuevo, incluido lo de la TASK-226).

Se crea: `migrar/cadena_aplicar.rs`. No sirven: `aplicar::ejecutar` (construye la historia de `git subtree`, monta `tareas/`, publica las dos ramas y escribe el marcador versión 1: nada de eso hace falta para cambiar un fichero de código), ni `recuperar` (escribe en la rama de estado), ni el `Marcador` (`marcador.rs:23`, su `clasificar` lo interpretaría como una migración 0.16 a medias).

## Límites que cruza

- **Refs**: una rama nueva `refs/heads/actualizar/cadena`, creada con `git branch` y borrada solo con `borrar_rama` y valor viejo. Es una ref de `tc2` más en `huella.rs`.
- **Árbol de trabajo**: `git switch` cambia `.taskcode/config.yml` en el principal. No toca `tareas/` (ignorada; el `.gitignore` de la base viaja entero en las entradas).
- **Contrato de salida** de `actualizar --plan` y `--deshacer`: motivos y claves nuevos, que van a `docs/referencia.md`.
- **No cruza**: la rama de estado, el marcador de la 0.16, el remoto (sin `push`), el formato del `tarea.md`.

## La decisión de diseño que más me preocupa

**Rama propia sin `push` frente al flujo de la migración 0.16 (publicar y quedar `esperando motivo=pr`).** Dejar la rama local hace que la aplicación y el deshacer sean puramente locales y reversibles, y que la prueba no necesite un `origin`; a cambio, el cambio de config llega a `develop` por un PR que abre la persona y el `--deshacer` solo cubre hasta el merge. Publicar como F9-2 daría consistencia, pero mete en esta parte el reintento del `push`, la rama remota divergente (`tests/actualizar_proyecto.rs:1496-1620`) y un deshacer que también tiene que borrar en `origin`. Me inclino por no publicar; es la decisión que más condiciona el resto.
