# Plan — TASK-186: historia de la rama de estado de tc2 actualizar (parte b de TASK-064b)

Plan del unico rol del brainstorm, arquitectura (agente a7729e7c611f717a2). Reutiliza el brainstorm de TASK-064b (`tareas/04-terminadas/TASK-064b/planificacion/`) y las decisiones de Carlos del 2026-12-11.

## Enfoque propuesto

Duracion estimada: 60 min (de la rama abierta al cierre con merge; senales: 1 fichero nuevo, `migrar/historia.rs`, y 5 extendidos, `git/estado.rs`, `git/puerto.rs`, `estado/transaccion.rs`, `estado/mod.rs` y `migrar.rs`; 3 capas; 4 criterios; 5 tests pesados con git real y 2 ligeros)

Comprobaciones:
- **Escritura por lotes de TASK-127 sin `Contexto`: si.** Es `git::estado::construir_commit` (`git/estado.rs:332`). Tiene dos limites: `Cambio` solo lleva contenido `String`, sin modo ni borrado, y cada blob se vuelve a hashear. Por eso solo sirve para el commit de formato 2.
- **`adelantar`** (`estado/transaccion.rs:597`): `fn adelantar(git, principal, sha) -> Result<Tareas, Informe>`. Pasan a `pub(crate)` `adelantar` y `Tareas`, con un `pub(crate) use` en `estado/mod.rs`. Sus errores se pasan por `Informe::renombrado(NOMBRE)`, como en `planificar`.
- **`git subtree -h`:** sale con 0 en esta maquina (Git for Windows, comprobado por el coordinador). La CI corre en ubuntu, macos y windows.

Que se crea y que se extiende, en orden:
1. **`estado/transaccion.rs` y `estado/mod.rs`:** `adelantar` y `Tareas` pasan a `pub(crate)` y se reexportan. No se copia nada (C3).
2. **`git/puerto.rs`:** `Subcomando::Subtree` acepta ademas la forma exacta `["-h"]`, la sonda de C4.
3. **`git/estado.rs`:**
   - `entradas_de_arbol`: un solo `ls-tree -r -z` con modo, sha y ruta.
   - `construir_commit_de_entradas`: un indice temporal vacio, un `update-index --add -z --index-info`, `write-tree` y `commit-tree`.
   - El bucle de `hash-object` se comparte con `construir_commit`.
4. **`migrar.rs`:** se saca de `movimientos` la conversion de una tarea a `tarea_2(texto, estado)`. La usan el hash del plan y `historia`, que asi no dan dos caminos. Ademas, `pub mod historia;`.
5. **`migrar/historia.rs` (nueva):**
   - `comprobar_subtree`, `construir` y `fijar`.
   - `construir` crea objetos y no toca ninguna ref:
     - `subtree split -P tareas <base>`;
     - el aplanado: renombres segun las acciones `tarea` del plan, sin `.gitkeep`, con el trailer `Migrado-desde: <base>`;
     - el formato 2: `construir_commit` con los `tarea.md` convertidos por `tarea_2` y comparados con el `hash` del plan;
     - la rama de formato 2: la base sin `tareas/`, con el `.gitignore` y `config_2`.
   - `fijar` escribe las refs al final: `branch actualizar/formato-2 <sha>`, sin `-f`, y `estado::adelantar`.
   - En esta parte no se despacha desde la CLI; eso es de TASK-187.
   - Coste: unos 12 procesos `git`, sin importar cuantas tareas haya. Solo el split crece con la historia.

## Reutilizacion (Regla 4D)

- Se reutilizan:
  - `construir_commit`, `Temporal`, `dir_comun`, `con_indice`, `con_entrada`, `hashear` y `leer_blobs` de `git/estado.rs`;
  - `estado::transaccion::adelantar`;
  - `formato2::tarea` y `formato2::config`;
  - `migrar::Plan`, unica fuente de los renombres;
  - `Git::registro` y `Git::con_entorno`;
  - las fixtures `git::prueba` y `tests/actualizar_proyecto.rs`;
  - `RamaPropia::Formato2`.
- Se crea nuevo:
  - `entradas_de_arbol`: `listar_arbol` descarta el modo y el sha.
  - `construir_commit_de_entradas`: `construir_commit` no puede borrar ni conservar blobs byte a byte, y darle borrado a `Cambio` romperia F1-1 para todo el estado.
  - `tarea_2`: es una extraccion.

## Lo que el rol no cubrio

- Los ficheros sueltos de `tareas/`.
- El contenido exacto del `.gitignore`.
- Los fallos de `adelantar` con `tareas/` montada.
- Si `GIT_EXEC_PATH` vacio simula «sin subtree» en las tres plataformas.
- La firma GPG de `commit-tree`.
- Las rutas largas en Windows.
- La cache de subtree, que es de TASK-187.

## Riesgos aceptados y que los contiene

- `construir_commit_de_entradas` permite borrados: es `pub(crate)`, su doc dice «solo migracion» y su unico llamador es `historia`.
- Si `fijar` falla entre `branch` y `adelantar`, quedan refs sin vuelta atras. Lo contiene que las refs van al final y que `historia` no se puede alcanzar desde la CLI hasta TASK-187.
- Durante el split la 0.16 puede hacer commits. Lo contiene que `historia` trabaja sobre el SHA `base`.
- Un `tarea.md` con perdida UTF-8: lo para la comparacion con el `hash` del plan.
- La cache de subtree tras un split correcto: va a TASK-187.

## Plan de pruebas

- **C1 (3 tests, 2 pesados):**
  - ligero: el renombre desde el plan, sin `.gitkeep` y conservando el modo;
  - pesado: el split es huerfano y su arbol es `base:tareas`; el aplanado solo trae renombres (`diff-tree -M`), con un binario intacto y el trailer; el formato 2 lleva el `hash` del plan;
  - pesado: dos ejecuciones dan los mismos arboles.
- **C2 (1 pesado):** el arbol de `actualizar/formato-2` es la base sin `tareas/`, con el `.gitignore` y la config; HEAD, la rama de la persona y `status` no cambian.
- **C3 (1 pesado):** sin rama previa, la crea `adelantar`; con rama previa, se rechaza antes de escribir (decision de Carlos). `Git::registro` no tiene ningun `update-ref refs/heads/`.
- **C4 (2 tests, 1 pesado):**
  - pesado: con `GIT_EXEC_PATH` en una carpeta vacia sale `rechazada motivo=sin-subtree` y no cambian ni las refs ni los objetos;
  - ligero: el puerto acepta `subtree -h` y rechaza `-h x` y `--help`.
  - Si el truco de `GIT_EXEC_PATH` no funciona en Windows o macOS, se usa un `git` falso en `PATH` y el test se marca solo para Linux.

Total: 7 tests nuevos, 5 pesados.

## Lo que necesita decision de una persona

### Decisiones (2026-12-11)

- **Rama `taskcodetwo/tareas` previa (Carlos):** se rechaza antes de escribir, con `rechazada motivo=rama-de-estado-previa`. TASK-187 la trata como precondicion del plan.
- **Sonda de subtree (por defecto, recomendada):** el puerto se amplia con la forma exacta `subtree -h`.
- **Sin subtree (por defecto, en linea con la decision de Carlos sobre los codigos):** `Rechazada` (3) con `motivo=sin-subtree`.
- **Ficheros sueltos de `tareas/` (por defecto):** se conservan en la raiz de la rama de estado.
- **Config sin `--config` (por defecto):** `historia` exige `config_2`, y TASK-187 rechaza antes de llamarla.
