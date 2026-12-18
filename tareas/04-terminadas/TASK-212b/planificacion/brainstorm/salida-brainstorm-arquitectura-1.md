# Brainstorm — TASK-212b, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: ac84eab14e1d968fa

## Enfoque
El catálogo sin E/S (`migrar/legado.rs`) también clasifica rutas de fichero. El plan emite una `Accion` de clase `legado` por fichero con su hash. `historia::construir` relee esas acciones, igual que hoy hace `movimientos(plan)` con las tareas, y mete `legado/**` como `Entrada` en el commit 3. Ese commit pasa de `construir_commit` a `construir_commit_de_entradas`. Lo versionado reutiliza el blob de la base sin leerlo. `.git/taskcode/` se lee una vez de disco y esos mismos bytes dan el sha256 y el blob.

## Piezas y limites
- `migrar/legado.rs` — se extiende con `fila_fichero(ruta) -> Option<&Fila>` y `en_legado(ruta) -> Option<String>`. Son puras y usan `crate::glob::compilar`; no hace falta otro comparador, y `guardar.rs:91`, `regla4d/alcance.rs:66` y `seleccion/mod.rs:141` no se tocan. El patrón sale de `FILAS`, así que no hay una segunda lista de rutas en ningún sitio. `.git/taskcode/X` va a `legado/git-taskcode/X` (filas 72-76 del ADR), porque `ruta_valida` (`git/estado.rs:40`) rechaza `.git`. Lo demás va a `legado/<ruta>`. Lo que no casa bajo `.taskcode/` o `.git/taskcode/` va a legado con `motivo=no-inventariado`. `docs/` solo entra por sus filas 69, 70 y 83-85.
- `git/estado.rs` — se extiende con `pub(crate) fn blobs_de_bytes(git, dir, op, &[(String, Vec<u8>)]) -> Paso<Vec<Entrada>>`. Saca de `entradas_de_cambios` (`:340`) el camino `Temporal` + `hashear` para que lo compartan las dos y no se duplique. `Cambio` sigue siendo `String`, porque es el contrato de `transaccion` y de todas las órdenes.
- `migrar.rs` — se extiende `planificar_sobre` (`:573`) con un `fn legado(...)` junto a `config()` (`:404`). Sale una línea por fichero: `ruta=<origen> clase=legado decision=legado a=legado/... (blob=<sha> | hash=<sha256>) [motivo=no-inventariado]`. Para lo versionado se usa `blob=`, el id que ya da `ls-tree`, porque `cat-file --batch` devuelve `String` y no sirve para binarios. Para `.git/taskcode/` se usa `hash=sha256`, porque en `--simular` no hay `hash-object` sin `-w`. La carpeta común sale de `dir_comun`.
- `migrar/historia.rs` — se extiende `construir` (`:160`) con `de_legado(plan)`, que hace con las acciones de legado lo mismo que `movimientos` con las tareas. Lo versionado pasa como `Entrada{ruta: a, sha: blob}`, comprobado contra `entradas_de_arbol(base)`. Lo de `.git/taskcode/` se hace con `fs::read` una sola vez: el sha256 se compara con el plan, y si no casa sale `plan-distinto`, el mismo precedente que en `:212`. Después pasa por `blobs_de_bytes`. El commit 3 queda como `construir_commit_de_entradas(Some(&aplanado), aplanadas ++ legado, cambios_tarea, ..)`.
- `migrar/criterio.rs`, `raiz`, `fijar` y `aplicar.rs` — no se tocan. `evaluar` filtra por `id_de_carpeta` (`criterio.rs:275`), así que no ve `legado/`. `raiz` sigue cuadrando porque el commit 3 tiene de padre al aplanado.
- `CHANGELOG.md` — no tiene ninguna pieza: la rama de formato 2 ya copia el árbol de la base menos `tareas/` (`historia.rs:230-233`). Queda con el mismo hash por construcción, y le basta un test.

## Orden de construccion
1. `legado.rs`: `fila_fichero` y `en_legado`, puras y probadas contra `FILAS`, sin E/S.
2. `git/estado.rs`: `blobs_de_bytes`, con `entradas_de_cambios` reescrita encima. Este paso se entrega solo y no cambia ningún comportamiento.
3. `migrar.rs`: las acciones `legado` en el plan. A partir de aquí cambia el hash del plan, y con él las expectativas de los tests que lo fijan.
4. `historia.rs`: `de_legado` y el commit 3 por entradas, con la comprobación de `blob=` y `hash=` contra el plan.

## Alternativa descartada
- Ensanchar `Cambio.contenido` a `Vec<u8>` y meter el legado como `cambios` de `construir_commit` — no: cambia el contrato que usan `transaccion` y todas las órdenes que escriben en la rama de estado, para un único llamante que necesita bytes. Además lo versionado se leería y se volvería a escribir en vez de reutilizar el blob, y eso es lo que de verdad garantiza el «byte a byte».
- Un quinto commit «legado» después del de formato 2, o una copia por `transaccion` después de `fijar` — no: el plan de TASK-212 fija que vaya en el mismo commit, y así deja de ser atómico con la migración. `raiz` (`historia.rs:284`) espera que el commit de formato 2 sea el aplanado o su hijo.

## Desacuerdos previstos
- Riesgos — si `.git/taskcode/` entra en el hash del plan. Mi posición: sí, porque si no el plan no ata lo que se copia. Un `puertas.log` que crece entre `--simular` y `--plan` da `plan-distinto` y falla cerrado; ese coste lo acepto. La reanudación (TASK-187e, `planificar_sobre` con `comprobar_arbol=false`) también lo sufre: o sale el mismo hash, o hay que volver a simular.
- Testing — «quitar una ruta de la lista». Mi posición: la única lista es `FILAS`, y no debe aparecer otra en `historia.rs` ni en `migrar.rs` (4D). La mutación es quitar o cambiar de tipo una fila, o filtrar una clase en `de_legado`. Dos hashes, `blob=` y `hash=`, es lo correcto, porque cada uno es el id que la fuente ya da sin una segunda lectura.
- Unificador o persona — `.taskcode/config-2.yml` (fila 35). El catálogo la marca `traducido`, pero el destino del ADR también la copia a `legado/.taskcode/config-2.yml`, igual que el paso 3 de la recuperación. Mi posición: copiarla, porque es «texto entero» según el propio ADR. Los criterios de la 212b no la nombran; hay que decidirlo, no dejarlo caer en silencio.

## Suposiciones no verificadas
- Que `Vista` o `entradas_de_arbol(base)` dan en el plan el blob id de `.taskcode/**` y `docs/**` sin una lectura extra — mirar la API de `Vista` (`estado::Vista::rutas`/`leer_varios`).
- Que `cadena.lock` (fila 77, regenerado: precondición) no es de la 212b; si lo es, solo cabe como `precondicion bloquea` en `precondiciones_del_arbol` — confirmarlo con el troceo.
- Que todos los nombres de `.git/taskcode/` son UTF-8 y caben en `ruta_valida` (sin `:` ni `,`; p. ej. `gitflow-*.log`) — mirar la lista de Topoplanet en el ADR (`:1190`).
- Que los dos sitios del hash del plan que habrá que actualizar son `hash_sin_estado_real` (`historia.rs:807`) y los hashes fijados en `tests/actualizar_proyecto.rs` — buscar en esos tests los valores literales del hash del plan.
- Que `crate::glob::compilar` con `Mayusculas::Iguales` admite `{a,b}` y `**` como los patrones del ADR. Lo hace con globset, pero no lo he ejecutado con la fila 5.
