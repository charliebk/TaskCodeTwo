## Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno
- **Un arreglo que confirma la destrucción.** El principal se cambia al `develop` de la 0.16 y se hace pull. Git pisa en silencio los ficheros de `tareas/` (para él son ignorados: `/tareas/` está en exclude). Si el `arreglo=` del aviso nuevo es del tipo `git -C tareas add -A && git commit`, o la persona lo deduce, el borrado se publica en la rama de estado y llega a todos los clones. Mitigación: el arreglo solo restaura desde la rama (`git -C tareas restore`/`checkout -- .`), nunca confirma, y dice qué ficheros se perderían si había trabajo propio.
- **El arreglo restaurador se lleva trabajo legítimo.** Un agente o la persona escribe un borrador en `tareas/TASK-x/` antes de `tc2 plan guardar`. Doctor lo marca «con cambios» y propone `restore`, que lo borra. Mitigación: separar `D`/`M` (algo versionado) de `??` (nuevo), y no proponer nunca borrar lo `??`.
- **El aviso no protege.** Con cambios en `tareas/` la transacción no adelanta la carpeta montada (`estado/lectura.rs:242-276`, `con-cambios`; `estado/mod.rs:22`); los agentes leen peticiones y `tarea.md` viejos o pisados. Si solo lo detecta `doctor`, que nadie lanza a diario, es un disfraz. Mitigación: que `status`/`board` den el mismo hallazgo.
- **Se relaja el criterio de (C)/(D) y se tapa un hueco real.** La migración escribe solo `/tareas/` (`.gitignore`: `migrar/historia.rs:193-206`; exclude: `estado/montaje.rs:242,312`). `/.taskcodetwo/worktrees/` lo añade `git/rama.rs:235` en el primer worktree de tarea, y `/.taskcodetwo/` no lo añade nadie. «exclude falta» y «gitignore falta» son verdad según `huella::LINEAS_*`: no son falsos positivos. Quitar líneas de `LINEAS_*` haría que `tc2 init` dejara de escribirlas (doctor e `init` comparten `init::plan`, `doctor/estado.rs:90-115`).
- **El «versionar sin-versionar» de (D) es una cascada y el texto miente.** `init/inventario.rs:737-745` salta con `los_toca` aunque `git status` esté limpio. Mitigación: motivo distinto para «init lo cambiará» y para «no está versionado».
- **Tres criterios de «misma línea» (4D):** `misma_linea` (recorta la barra final; `inventario.rs:42`), `tiene_linea` (exacto; `rama.rs:268`), `con_tareas_ignoradas` (acepta `tareas` sin barra; `historia.rs:196`). Corregir uno solo hace discrepar doctor, `migrar` y `excluir`. Buscar todos los usos.
- **Un fallo de `git status` en `tareas/` tumba todo `doctor`** (worktree prunable, gitdir movido). Si se reutiliza `local_de` con su `?`, el error se propaga. Mitigación: degradar a `no-comprobado` en ese hallazgo.

## Estados intermedios y fallos parciales
- Proyecto migrado sin `tc2 start` todavía: exclude sin la línea de worktrees; es normal. El test de Topoplanet debe reproducir justo este estado.
- Doctor mientras otra ejecución adelanta `tareas/`: «con cambios» pasajero. Sin bloqueo del índice: el puerto fija `GIT_OPTIONAL_LOCKS=0` (`git/puerto.rs:275-280`).
- Principal todavía en el `develop` viejo: el índice sigue `tareas/ROADMAP.md`. Doctor debe avisar también en ese estado.

## Compatibilidad hacia atrás
- Repos ya migrados (Topoplanet, TaskCodeTwo) con exclude y `.gitignore` versionados con solo `/tareas/`: si la migración pasa a escribir más líneas, siguen avisando hasta un `tc2 init`, y el arreglo tiene que decirlo.
- Añadir `/.taskcodetwo/` al `.gitignore` versionado exige un PR en cada proyecto (fichero de la persona).
- Las claves `instalacion exclude|gitignore|versionar` son contrato de salida; cambiar el motivo de `versionar` rompe a quien lo filtre (p. ej. `tests/init.rs:978`).

## Vuelta atrás
- Código y guía se revierten enteros.
- No se deshace un commit en la rama de estado ya publicado con un arreglo que confirma el borrado; solo se recupera rehaciendo los ficheros desde un commit anterior.
- Lo `??` borrado por un `restore`/`clean` no tiene vuelta.

## El riesgo que más preocupa
- Que el `arreglo=` del aviso del worktree de estado lleve a confirmar o a limpiar `tareas/` sin distinguir lo pisado por el `develop` viejo de lo escrito a mano.

## Desacuerdos previstos
- Con arquitectura: resolver (C)/(D) relajando `LINEAS_*` o el chequeo de doctor es un disfraz; los avisos son ciertos y lo que falla es lo que escribe la migración y el motivo de `versionar`.
- Con arquitectura: un chequeo de `status --porcelain` en doctor que no reutilice `local_de` sería duplicación 4D con otra semántica de `con-cambios`.

## Suposiciones no verificadas
- Que Topoplanet tenga exactamente `/tareas/` y le falten `/.taskcodetwo/worktrees/` y `/.taskcodetwo/` (mirar su `.git/info/exclude` y `git show develop:.gitignore`).
- Que un BOM o `\r` no estén detrás de (C) (`trim` quita `\r` pero no el BOM).
- Que el `develop` de la 0.16 versionara todo `tareas/` y no solo `ROADMAP.md` (si es así, el daño de (A) alcanza todo el worktree).
