# Brainstorm — TASK-212c, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a2e2f8ffe8e0ba4bc

## Enfoque
`--informe` es un modo más de `migrar::orden` que solo lee. Monta dos `Vista` (la de la base `desde` y la de la punta de `taskcodetwo/tareas`) y les pasa dos capas puras: `campos` (las entradas crudas del frontmatter y de la config) y `ficheros` (los id de blob de `ls-tree`). Saca una línea por cada pérdida y la final `perdidos=N` con los recuentos del origen. No llama a `criterio::evaluar` ni a `seguidos`: la historia es cosa de `--plan`.

## Piezas y límites
- `migrar.rs` (`enum Modo`, `leer_opciones`, `orden`; líneas 816-916) — se extiende: `Modo::Informe` y la opción `--desde <sha>`. Despacha antes de `planificar_orden` (no planifica) y no pasa por `preparar_aplicacion`, así que no toma el cerrojo y no escribe nada. La salida reutiliza `con_acciones` y el tipo `Accion`, con líneas `clase=perdido`. Propongo `desde` en `Opciones` y no dentro de `Modo::Informe { desde }`: la 212d lo reutiliza con `--plan` y así no hay que volver a darle forma al enum.
- `migrar/informe.rs` — nuevo. Lo parecido que existe es `criterio.rs`, y no vale extenderlo: su `Foto` compara solo 5 campos tipados y su `evaluar` lanza N `git log --follow`. Esto se aparta del plan de la TASK-212, que decía «se extiende `criterio.rs`». Aquí van `fn campos(...) -> Vec<Perdido>` y `fn ficheros(...) -> Vec<Perdido>`, puras y sin E/S, más `fn informe(g, principal, desde, estado) -> Result<Informe, Informe>`, que solo lee.
- Origen de `campos`: `tareas_016(&vista_base)` (`migrar.rs:290`, la misma lectura que usa `criterio.rs:256`) y `tarea::yaml::partir` → `Partes.entradas`, que guarda los valores crudos. Se enumera desde los bytes y nunca desde `legado::FILAS`, porque el catálogo es lo que se muta.
- Destino de `campos`: `estado::tareas(&vista_estado)` sobre lo escrito, también con `partir`, y el bloque `legado:` con `yaml::desanidar` (`yaml.rs:179`). Qué clave de origen se busca y dónde solo lo dicen `legado::destino` (`legado.rs:345`) y `legado::de_v1` (`legado.rs:361`). Los dos lados se leen al mismo nivel, como entradas crudas, para no comparar un `u32` con un texto ni recalcular la conversión.
- `ficheros`: un `ls-tree` por lado, que dé `ruta → blob`. Cada ruta del origen que está en `legado::al_legado(ruta)` (`legado.rs:249`) tiene que tener el mismo blob en `legado/<destino>`. `.git/taskcode/` se compara con el hash que ya calcula `leer_git_taskcode` (`migrar.rs:462`), sin un segundo lector.
- Parada con motivo, en `informe.rs`: si el origen tiene 0 tareas 0.16 y no tiene config plana, sale `rechazada` con el motivo y los recuentos del origen antes de comparar nada. Un «perdidos=0» sobre un origen vacío no puede salir verde por construcción.

## Orden de construcción
1. Las capas puras en `informe.rs` (`campos` y `ficheros`) sobre entradas ya leídas. Se pueden entregar sin la orden.
2. Su lectura con git: las dos `Vista`, `tareas_016`, `tareas`, `ls-tree` y la ref de `taskcodetwo/tareas`.
3. `Modo::Informe` y `--desde` en `leer_opciones`, el despacho en `orden`, la línea final y el código de salida.
4. La parada por origen vacío y los textos en `i18n::catalogo::actualizar` (es y en), con la línea de uso de `USO_ACTUALIZAR`.

## Alternativa descartada
- Añadir las capas a `criterio::Criterio`/`evaluar` y que `--informe` llame a `evaluar`: hereda los más de 2.400 `git log --follow` de Topoplanet (`seguidos`, `criterio.rs:369`) y mezcla «se conservó la historia» con «se conservó el dato». Que `--plan` exija también `perdidos=0` es una decisión aparte; no la meto aquí, para no desviarme.
- Un interruptor en el binario (una variable `TC2_*` que haga que el convertidor suelte un campo): no existe ningún precedente de ese tipo en `crates/tc2/src` (lo he buscado), y deja código de prueba en producción, que es el disfraz de la regla 4D. Como `--informe` lee lo escrito y no recalcula, perder un campo es indistinguible de un commit en `taskcodetwo/tareas` al que le falta ese campo. El interruptor vive entonces en el fixture, con `historia::tests::repo_016` (`historia.rs:512`, git real dentro del crate) o con `Fixture` más un commit retocado.

## Desacuerdos previstos
- Con testing: el criterio 2 dice «interruptor de prueba» y el plan de la 212a dejaba abierto un interruptor en producción. Mi posición es que no haya ninguno en el binario y que la mutación se haga sobre la rama escrita. Si la persona exige un interruptor literal, que sea `#[cfg(test)]` dentro del crate y nunca una variable de entorno.
- Con riesgos: la normalización de valores (CRLF, `~`/`null`, comillas). La pongo en un único sitio, la comparación de entradas crudas de `informe.rs`, con una lista explícita. Rechazo normalizar en cada lado o pasar por `Tarea` tipada.
- Con el plan de la TASK-212: las capas van en un fichero nuevo y no en `criterio.rs`, y `desde` va en `Opciones` y no en el payload de `Modo::Informe`. Hay que decirlo al revisar el plan.

## Suposiciones no verificadas
- Que la base por defecto de `--informe` sin `--desde` se puede deducir (el marcador o el primer padre del merge de `actualizar/formato-2`). Propongo exigir `--desde` en la 212c. Habría que mirar `marcador.rs` y si el marcador se borra al terminar.
- Que `Vista` expone `ls-tree` con el blob de cada ruta, no solo la lista de rutas. Habría que mirar `estado/vista` (`Vista::rutas` y lo que devuelve).
- Que `leer_git_taskcode` da un hash comparable con el blob de `legado/git-taskcode/X` (sha256 frente a id de git). Si no lo es, hay que hacer un `hash-object` por fichero; habría que mirar `migrar.rs:462` y `historia.rs`, en la parte de `blobs_de_bytes`.
- Que con `--desde` en un proyecto ya migrado, `.git/taskcode/` se compara con el disco actual porque no hay versión histórica. Esto se tiene que leer en `migrar.rs:462-566`.
- Cómo se nombran en la salida las pérdidas de la config (`config#clave` o similar), y el nombre del motivo de la parada. Es del rol de dominio, que no se ha lanzado.

Ficheros consultados: `crates/tc2/src/migrar.rs`, `crates/tc2/src/migrar/criterio.rs`, `crates/tc2/src/migrar/legado.rs`, `crates/tc2/src/tarea/yaml.rs`, `tareas/04-terminadas/TASK-212a/planificacion/plan-final.md`, `tareas/04-terminadas/TASK-212b/tarea.md`.
