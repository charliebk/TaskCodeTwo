## Enfoque propuesto, con rutas y nombres concretos

Cuatro arreglos en sus puntos únicos más la tabla de cierre de la lista de TASK-225 (reaprovecha el diseño de TASK-225, parte d, verificado contra develop `dfa8b4df`).

**1. Devolver una tarea al plan (fricción 2, criterio 1).** Orden nueva `tc2 replanificar [--json] TASK-NNN`, operación `Replanificar` de la rama de estado en `crates/tc2/src/ciclo/liberar.rs` (el precedente: `Liberar` pasa `en-curso` → `planificada`, toca solo frontmatter y una fila de transición, `liberar.rs:1-27`; y su orden comprueba antes el worktree con trabajo sin publicar, `crates/tc2/src/ciclo/mod.rs:37-46`). Semántica:
- `en-curso` → `en-diseno` con `plan_aprobado: false` y fila `replanificar`; rama, worktree, `plan-final.md` y peticiones, intactos.
- Ya `en-diseno` sin aprobar → `sin-cambios` (idempotente). `en-revision` (tiene PR), `planificada`, `terminada` y `descartada` → `estado-no-valido` (`por_estado`).
- Antes de la transacción, el worktree con `git::worktree_publicado` (`crates/tc2/src/git/worktree.rs:68`): `cambios-sin-guardar` → `rechazada motivo=cambios-sin-guardar`, sin escribir (el criterio); `sin-publicar` también rechaza (lo que se perdería al replanificar es lo mismo que al liberar).
- La línea lleva `arreglo=tc2 plan TASK-NNN`: `plan` ya sabe hacer una ronda de re-planificación sobre una tarea `en-diseno` sin aprobar (`crates/tc2/src/plan/operacion.rs:381-391` y la sección «Esto es una re-planificación» de `crates/tc2/src/plan/plantillas.rs:242-250`, la de `approve --pedir-cambios`). Después, `approve` de la persona y `start`, que reutiliza el worktree de su propia rama (`carpeta_libre`, `crates/tc2/src/toma/mod.rs:270-279`; `EMPEZABLES` incluye `en-diseno`, `crates/tc2/src/toma/operacion.rs:48`).
- Quién: el dueño (también su agente), como `liberar`; baja privilegios (quita la aprobación), nunca los sube.
- Catálogo `USO_REPLANIFICAR`/`QUE_REPLANIFICAR` en `crates/tc2/src/i18n/catalogo/ciclo.rs`, despacho en `crates/tc2/src/lib.rs` junto a `ciclo::LIBERAR` (`lib.rs:221-223`, con `de_una_tarea`), `desde_anotacion` (`ciclo/mod.rs:87-89`) y `docs/referencia*.md` regenerados.

**2. Rama heredada de las partes troceadas con la 0.23 (fricción 1).** `start` rechaza `rama-invalida` cuando la `rama:` de la tarea no es suya (`crates/tc2/src/toma/mod.rs:132-141`, `git::partes_de_rama`, `crates/tc2/src/git/rama.rs:219`): las partes `TASK-040b` traían la de la madre. En `Tomar::aplicar` (`crates/tc2/src/toma/operacion.rs:171-175`), si la tarea es empezable (`planificada`/`en-diseno`) y su `rama:` no es de su id, se usa la derivada (`alta::rama_de`, `crates/tc2/src/alta.rs:707`) y se escribe en el mismo commit de la toma (hoy solo se escribe si falta, `operacion.rs:233-235`); la línea gana `rama-heredada=<la vieja>`. Empezada ya con la rama ajena: se sigue rechazando (no se cambia la rama de un trabajo en marcha).

**3. `tc2 identidad` sin `personas.yml` (fricción 3, criterio 2).** Hoy `resolver` (`crates/tc2/src/identidad.rs:592-619`) falla en `personas_de_base` (`identidad.rs:352-387`) con `sin-personas` antes de llamar a la API, y no deja caché (lo fija el test C8, `crates/tc2/tests/identidad.rs:369-375`). Propuesta: solo en `tc2 identidad` (`orden_paso`, `identidad.rs:420-436`), si la lista falta, se verifica la cuenta por la API igual (persona `User`, no `Bot`, no `web-flow`, login válido: la primera mitad de `asignable`, `identidad.rs:154-178`, que se parte en `cuenta_de_persona` + la comprobación de lista para no copiarla), se guarda la caché y sale `identidad ok rol=persona id=N login=L lista=sin-personas` con un diagnóstico de aviso que da la entrada exacta para `.taskcode/personas.yml` (`- {id: N, login: "L"}`) y que se añade con un PR. Nada más cambia: toda operación que use la identidad sigue exigiendo estar en la lista en el momento de usarla (`quien_ejecuta`, `identidad.rs:309`), así que la caché sin lista no autoriza nada.

**4. Avisos falsos de `review` (fricción 7).**
- `desviacion:.gitignore`: `rutas_del_plan` (`crates/tc2/src/regla4d/alcance.rs:36-61`) solo toma como ruta un texto con `/` o con una extensión con nombre delante (`alcance.rs:51-55`): `` `.gitignore` `` (nombre que empieza por punto, sin extensión) nunca cuenta como citado. Se admite el fichero oculto (`.` seguido de letras, sin `/`). Además, las rutas citadas entre comillas invertidas en `## Criterios de aceptacion` del `tarea.md` cuentan como citadas (`avisos_4d`, `crates/tc2/src/revision/mod.rs:699-717`, ya tiene la vista y el id).
- `no-instalado:taskcodetwo:code-quality-reviewer`: lo da la selección cuando la skill no está en el inventario de la máquina (`crates/tc2/src/seleccion/mod.rs:112`, `:342`). TASK-224 (terminada) dio revisoras y roles propios de tc2; aquí solo se comprueba que con el plugin `taskcodetwo` instalado no sale (sin cambio de código si es así).

**5. Tabla de cierre (criterio 3).** En el `## Resultado`, una fila por fricción 1-16 de la lista de TASK-225 con «corregida en TASK-23N» o su motivo. Para las que no tienen parte: la 10 (MENOR de TASK-040b: `crates/tc2/tests/hallazgos.rs:24` atribuye el aislamiento a `GIT_DIR` y `:52` lo pone aunque es inerte) se corrige aquí, es una línea; la 4 (`status-line pegar-a-mano`) es diseño documentado (`crates/tc2/src/init/inventario.rs:416-434`, C2 de TASK-028: no lee el fichero) y no la cubre ninguna parte de TASK-210 (TASK-228/229/230 tratan exclude, gitignore, versionar y el worktree de estado): motivo y propuesta de tarea nueva; 11 y 12, por TASK-224.

## Que se extiende y que se crea

- Se crea: `Replanificar` (operación y orden) con su catálogo. Es una transición nueva, no hay otra que devuelva `en-curso` a `en-diseno`.
- Se extiende: `Tomar::aplicar`, `identidad::orden_paso` y `asignable` (partida en dos), `rutas_del_plan` y `avisos_4d`, el despacho de `lib.rs`, `desde_anotacion`, y el test C8 de `tests/identidad.rs`.

## Limites que cruza

- Estados del ciclo: una transición nueva `en-curso → en-diseno` (fila `replanificar`) que leen las métricas y la estimación por sus filas.
- Seguridad (identidad): `tc2 identidad` llama a la API y escribe la caché también sin lista; el contrato de la caché no cambia.
- Contrato de salida: claves nuevas `lista=`, `rama-heredada=`; orden nueva en la referencia.

## La decision de diseño que mas me preocupa (UNA sola)

La de la identidad: cambia una decisión explícita (C8 dice «sin la lista de personas, rechazada y sin llamar a la API»). La propuesta mantiene la frontera de seguridad en el uso (`quien_ejecuta` exige la lista siempre), pero deja en la caché una cuenta que aún no está en la lista. Si alguna ruta futura leyera la caché sin volver a mirar la lista, sería un agujero; lo contiene un test que prueba que con caché y sin lista `start` y `approve` siguen rechazando.
