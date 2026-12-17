# Brainstorm — TASK-212, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: aee9f98f1c47b9c22

## Comprobabilidad del enfoque
Sin enfoque previo. Se puede demostrar desde fuera si `--informe` saca una línea estable por tarea, por campo y por fichero (origen, destino, hash, veredicto) y un total `perdidos=N`. Hoy no se puede: `migrar/criterio.rs:6-7` solo compara id, título, estado, dependencias, sprint y etiquetas, así que un `revision_codex` perdido pasa en verde.

## Pruebas que hacen falta
- La tarea de `tarea_016_a_formato_2`, con las 22 claves fuera de su valor por defecto y `extra:`, sale en formato 2 con `legado.revision_codex: true`, `legado.ultimo_commit_revisado: abc1234` y `legado.extra`, y se vuelve a leer sin claves desconocidas. Se prueba en memoria (`formato2.rs`). Se pone roja si se vuelve a poner `RETIRADAS` (`migrar.rs:64`) en el camino de escritura.
- Recorrer `CLAVES_016` entera: cada clave R acaba en `legado` (en el plan, `decision=legado`, no `retirar`) y `legado/.taskcode/config.yml` tiene el mismo hash que el original, comentarios `#` incluidos. Se prueba con un repositorio git real (Fixture de `actualizar_proyecto.rs`). Se pone roja si una sola clave vuelve a `Destino::Retirar` o si se copia la salida de `plana_016` en vez de los bytes.
- `tc2 actualizar --informe` sobre un fixture que lleva un fichero de cada fila de tipo legado: `docs/BOARD.md`, `docs/INDEX.md`, `.git/taskcode/{gitflow/*.log,puertas.log,progreso-contador de 0 bytes,...}`, `docs/METRICAS.md`, `docs/registro-puertas.md`, `docs/doctor-deploy/x` y `.taskcode/doctor-deploy.yml`. Debe terminar en `perdidos=0` y con un hash por fichero en `legado/` de la rama `taskcodetwo/tareas`. Se prueba con git real y la rama real. Se pone roja si se quita de la lista de copia una ruta cualquiera.
- La mutación que pide el criterio 2, dentro de la suite: se inyecta un convertidor (o una variable de entorno de prueba) que suelta un campo de una tarea, y `--informe` sale con un código distinto de 0, `perdidos=1` y la línea `TASK-NNN#campo`. Se prueba en el mismo fixture. Esta prueba es el detector: si alguien hace que `--informe` imprima siempre 0, se pone roja ella misma.
- Regla por defecto: una clave de frontmatter `zonas:`, una clave de config inventada y un fichero `.git/taskcode/raro.bin` van a legado y el plan dice `motivo=no-inventariado`. Se prueba con git real. Se pone roja si se cambia la rama por defecto a «descartar».
- Recuperar desde el commit de antes: un fixture que imita la forma de Topoplanet (la base con formato 1, luego un merge a formato 2 sin `legado`, luego un commit posterior que toca el cuerpo). Pasa `claves-anadidas=2×N`, el cuerpo posterior no cambia, `solo-en-pre` aparece en la lista sin recrearse y la ref anterior se guarda. Con la base `^2`, `claves-anadidas=0`. Se prueba con git real y, aparte, con la copia de Topoplanet en `%LOCALAPPDATA%\pruebas-claude\topoplanet\task-212`, que debe dar las cifras del ensayo del ADR (1200/2400/0).

## Lo que se rompe de lo existente
- `formato2.rs:439` afirma `!nuevo.contains("revision_codex")`. Pasa a exigir que esté bajo `legado:`. Es legítimo porque es justo la pérdida que corrige la adenda (filas 25-26).
- `formato2.rs:311` y `:316`, `destino("rama_base") == Retirar`. Pasa a `Legado`. La aserción «ninguna Conservar» se mantiene, porque protege la lectura de la config de la 2.0.
- `actualizar_proyecto.rs:666`, `decision=retirar` para `rama_base`. Pasa a `decision=legado`, como dice la adenda (texto del plan en `migrar.rs:412`).
- `uso_de_campos_fuera_del_defecto` (22 `clase=uso`) y el aviso de `doctor` por `legado:` desconocido. Hay que revisar si este último cambia de expectativa: con `legado:` ya no debe avisar. No he leído qué asevera hoy `tests/doctor.rs` sobre eso.

## No cubierto a propósito
- La copia de `.git/taskcode/` desde otros clones. No se puede comprobar: no está en ningún commit (paso 4 del ADR). Basta con que el informe lo declare `ausente`.
- La ejecución real sobre Topoplanet, no la del ensayo. Es un paso manual con evidencia en `## Resultado`, no un test de la suite, porque depende del disco de Carlos.
- `CHANGELOG.md` sin tocar (fila 71). Basta una aserción de que tiene el mismo hash dentro del test 3. No merece una prueba propia.

## Coste de mantenimiento
La lista de destinos queda en tres sitios: la tabla del ADR, el código y los fixtures de los tests. Cada clave nueva de la 0.2x obliga a tocar los tres. Pido que la prueba recorra `CLAVES_V1` y `CLAVES_016` en vez de enumerarlas a mano, y que el informe se genere desde el mismo mapa que la conversión, nunca desde una lista paralela.

## Desacuerdos previstos
- Con arquitectura: si `--informe` reutiliza la conversión para calcular el «destino esperado», se está comparando consigo misma y pasa siempre. El destino tiene que leerse de la rama escrita (`git show`), no recalcularse en memoria.
- Con arquitectura y riesgos: los criterios añaden `docs/METRICAS.md`, `docs/registro-puertas.md` y `docs/doctor-deploy/`, que no son filas de la tabla de 82. El contraste del ADR no los detecta. O se añaden filas a la adenda, o el test 3 es la única red para ellos.
- Con riesgos: la mutación del criterio 2 hecha a mano y fuera de la suite es una prueba de un solo día, y la quiero dentro de la suite. No es aceptable si para inyectarla hace falta código de producción solo para el test más allá de un interruptor mínimo; si no cabe así, que se diga.

## Suposiciones no verificadas
- Que `tests/doctor.rs` asevera el aviso por claves desconocidas. Habría que leer `doctor.rs` y `modelo.rs:1141`.
- Que `Tarea` de formato 2 conserva `legado:` en crudo al reescribirse (`tarea/yaml.rs:98-140`). El ADR dice que lo sacó leyendo el código, sin ejecutarlo. Habría que hacer un ciclo `tc2` sobre una tarea con `legado:`.
- Que el Fixture actual puede crear `.git/taskcode/` y la rama `taskcodetwo/tareas` sin red. Habría que mirar `repo_aplicable` y `tests/soporte.rs`.
- Las pruebas se lanzan con `cargo test -p tc2` y un target propio. No he leído el script de verificación del proyecto.
