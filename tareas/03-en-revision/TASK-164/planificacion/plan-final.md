# Plan — TASK-164: Regla 4D: Seleccion

Plan del rol brainstorm-arquitectura, el único que resolvió `taskctl plan`, contrastado con `develop` tras las olas 1 a 13. No se han lanzado los roles de riesgos, testing ni dominio.

## Enfoque propuesto

Cinco commits, uno por ID. Primero van los que solo tocan comentarios y tests, para que la tabla dorada y la muestra queden comprobadas antes de cambiar `fuentes`, que es lo único que cambia el comportamiento.

Duracion estimada: 50 min

1. **4D-74 (A3-07).** `docs(TASK-164): 4D-74 comentario del modelo sin roles ampliado`.
   - El comentario de `tarea/modelo.rs:75-77` pasa a decir «Sin `zonas` (F1-17) ni `hito` (F1-18): se conservan como claves desconocidas».
   - Se corrige también `plan/heuristica.rs:286`: «el tope de `hotfix` es un maximo» (el código hace `n.min(ROLES_HOTFIX)`).
2. **4D-72.** `test(TASK-164): 4D-72 la muestra repite la seleccion con catalogo e inventario permutados`. Cambia `seleccion/mod.rs:1070-1118`:
   - El vector `hash` pasa a llamarse `primera` y guarda la terna entera de cada tarea.
   - Se construyen `cat2` e `inv2` con las entradas invertidas, se repite `tres(...)` para las 10 tareas y se compara con `primera`.
   - Se comprueba además que `cat2.huella()` e `inv2.huella()` son iguales a las originales (el «mismo hash» de la PoC de F1-15).
   - `Tres` gana `#[derive(Debug, PartialEq)]`.
3. **4D-73.** `test(TASK-164): 4D-73 aserciones propias por estrato`. Cambia `tests/seleccion.rs:104-123`:
   - **rust-y-workflow:** la revisión contiene `rust-wasm-reviewer` y aparece la señal `puertas-seguridad:ruta:.github/**`.
   - **puertas-sin-ruta:** `puertas-seguridad` está en los dominios de diseño y no hay ninguna señal de ruta suya.
   - **simple-sin-dominio:** `complejidad == simple` y los dominios de diseño y de revisión son `ninguno`.
   - **seguimiento, H2, H6 y sustituto-H5:** van en un brazo explícito que dice «solo caracterización (tabla dorada)».
   - El `_ => {}` pasa a `otro => panic!("estrato sin regla: {otro}")`.
   - La comprobación «tiene la señal X» va a una función de test que comparten `toca-github` y `rust-y-workflow`.
   - La doc del módulo dice qué estratos tienen aserción propia.
4. **4D-71 (A5-04).** `fix(TASK-164): 4D-71 agentes del proyecto de la base en el inventario`. Cambia `catalogo::de_base`:
   - Un solo `ls-tree` con dos pathspecs, `.claude/skills` y `.claude/agents`.
   - Un clasificador privado de rutas sustituye al cierre de filtro: `skills/<n>/SKILL.md` y `agents/<n>.md`, sin subcarpeta y con `.md` sin distinguir mayúsculas.
   - Un solo lote de `leer_blobs`.
   - Un agente entra como `Entrada{Agente, nombre_de(..), Proyecto}`: al inventario, no al catálogo.
   - Se actualizan las docs de `catalogo.rs`, `Lectura::entradas` y `orden.rs`.
5. **4D-70 (A5-01).** `fix(TASK-164): 4D-70 ilegibles del inventario a avisos sin --plugin`.
   - En `orden.rs` se crea `fn avisos_de_ilegibles(i: &[Incidencia])`, con el formato `ilegible:<motivo>:<id>`.
   - La usan la rama `--plugin`, donde sustituye al `format!` de `:144`, y la rama sin `--plugin`, sobre `l.ilegibles` de `inventario::leer`.
   - Se actualiza la doc de `Fuentes::avisos`.

## Reutilizacion (Regla 4D)

- **Se reutiliza:**
  - `inventario::skills_de` y `inventario::nombre_de`, la única lectura de skills y agentes;
  - `git::estado::leer_blobs`;
  - `Incidencia` y `Lectura::ilegibles`;
  - `Catalogo::huella` e `Inventario::huella`;
  - los ayudantes de test `catalogo_muestra`, `tres` y `celdas`, los de `tests/revisoras.rs` y `git::prueba`.
- **Se crea:**
  - `avisos_de_ilegibles`, que sustituye al literal de `:144`. El `ilegible:` de `doctor/capacidades.rs:640` es otro contrato;
  - el clasificador de rutas, que sustituye al cierre de filtro;
  - la función de test «tiene la señal».
- **Fuera de alcance, anotado:** `plan/mod.rs:413` descarta `f.avisos`, y los avisos `nombre-distinto` no llegan a ninguna de las dos ramas.

## Riesgos aceptados y que los contiene

- **Sin `--plugin`, las skills de los plugins se siguen leyendo dos veces.** Los ilegibles solo se toman de `inventario::leer`, así que no se repiten avisos.
- **Aparecen avisos nuevos en `revisoras`, `seleccion` y `review`.** Usan el formato que ya existe en la lista `avisos` del contrato.
- **Los ilegibles del worktree del proyecto salen como aviso aunque luego no influyan.** Es lo que pide C8 (lo que no se lee no desaparece sin rastro).
- **La tabla dorada podría cambiar.** Si cambia la columna de avisos, se investiga; no se regenera la tabla para ponerla en verde.

## Plan de pruebas

Cada test, con su mutante en rojo:

- **4D-70:** `tests/revisoras.rs::sin_plugin_skills_ilegibles_dan_aviso` (`skills` escrito como fichero, sin `--plugin`, que da `ilegible:no-se-lee:skills`). Mutante: quitar el ayudante de la rama sin `--plugin`.
- **4D-71:** unitario `catalogo::tests::de_base_lee_los_agentes_del_proyecto`, sobre un repo de `git::prueba`:
  - entra el agente `mi-agente` con origen `Proyecto`;
  - no entran `sub/x` ni `nota.txt`;
  - un bloque yaml del agente no lo mete en el catálogo.
  - Mutante: quitar el pathspec o el brazo de agentes.
- **4D-72:** `la_muestra_del_adr_se_reproduce`, ampliado. Mutante: quitar `entradas.sort()` en `Inventario::nuevo`.
- **4D-73:** `diez_tareas_de_taskcodetwo`, ampliado. Mutante: cambiar el patrón de `rust-wasm-reviewer` o la ruta de `puertas-seguridad`. El `panic!` se comprueba con un estrato ficticio, que se deshace.
- **4D-74:** solo comentarios, comprobados leyendo el código.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»). Se aplica la opción recomendada en cada una:

1. **A5-04:** se incorporan los agentes del proyecto, al inventario y no al catálogo. Lo pide el ADR F1-15, decisión 2, y la adenda F4-6 no lo retira.
2. **Avisos sin `--plugin`:** todos los ilegibles de `inventario::leer`, con una sola regla para las dos ramas.
3. **4D-74:** se corrige también `heuristica.rs:286`.
4. **Trocear:** no; son 50 min.
