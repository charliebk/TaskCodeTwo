# Brainstorm — TASK-211, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a525245b28f093a09

## Riesgos, de mayor a menor dano
- `.git/taskcode/*` no está en ningún commit (verificado: en Topoplanet y en TaskCodeTwo hay `gitflow/gitflow-AAAA-MM-DD.log`, `puertas.log`, `freno-ultimo-verde.json`, `progreso.json` y `progreso-contador`) — lo dispara recuperar «desde el commit anterior a la migración» (criterio 3), limpiar el clon, volver a clonar o que la desinstalación de la 0.16 lo borre — se pierde sin remedio y además es distinto en cada clon — la adenda tiene que decir que de esto se recupera solo lo que siga en disco, en qué clon, y copiarlo fuera del repo antes de cualquier desinstalación.
- La recuperación pisa trabajo posterior a la 069a — aplicar `revision_codex` o `ultimo_commit_revisado` sacados del commit previo sobre tareas que en Topoplanet han cambiado desde entonces (H9) o que se han creado después — se pierden datos de la 2.0 o aparecen datos legados en tareas que nunca los tuvieron — recuperar tarea a tarea por `id`, añadiendo solo esas claves, sin reemplazar ficheros, y que cada fila diga «solo tareas existentes en <sha>».
- El bloque legado deja ilegible la tarea en la 2.0 — si el legado va en el frontmatter y el lector de la 2.0 rechaza o avisa con claves desconocidas (existe `claves_desconocidas()` en `migrar/formato2.rs:481`), `tc2 board/estado` falla sobre todo el proyecto — la adenda tiene que fijar dónde va el legado y comprobar que `tc2` lee una tarea que lo lleva antes de declarar el destino.
- Hay pérdidas que el enunciado no nombra — `formato2.rs` retira toda clave de `CLAVES_016` que no esté renombrada (p. ej. `rama_base` → `Destino::Retirar`, línea 311) y `plana_016` se salta los comentarios `#` de la config (línea 67) — la tabla cubre las dos claves de `migrar.rs:64` y dice «sin pérdida» siendo falso — una fila por cada clave de `CLAVES_016`, más los comentarios de la config, cada una con su destino.
- Inventario cerrado sobre dos muestras — Topoplanet (0.16) y TaskCodeTwo no recogen las claves o ficheros que solo escriben las 0.17–0.20 ni los de OpenDockTrading o ToolsaWeb — «ninguna fila sin destino» se cumple en el papel y la próxima migración descarta en silencio lo que no salió en la muestra — la adenda tiene que tener una regla para lo no inventariado (va al legado y el plan lo avisa), no solo filas.
- Error de clasificación de `logs/` — en Topoplanet, `logs/` contiene `servidor.log`, `maqueta.log` y `panel.log` (verificado), que parecen del propio proyecto y no de TaskCode — si se inventarían como datos de TaskCode, una migración o desinstalación futura los mueve o los borra — cada fila tiene que llevar quién es el dueño, y lo que no es de TaskCode se marca «del proyecto, no se toca».
- Choque de nombres con CHANGELOG, BOARD e INDEX — en TaskCodeTwo están en `CHANGELOG.md` (raíz), `docs/BOARD.md` y `docs/INDEX.md`, no en `tareas/`; la 2.0 reserva `tareas/CHANGELOG.md` y escribe `CHANGELOG.md` en la raíz de la rama de estado (`estado/mod.rs:63-65`) — el destino «traducido» acaba con dos CHANGELOG o pisa el del proyecto — la fila tiene que nombrar la ruta real de origen y la rama de destino.

## Puntos sin retorno
- Borrar o desinstalar `.git/taskcode/` en cualquier clon — no está versionado: ningún commit lo devuelve.
- Recuperar con escritura en la rama de estado de Topoplanet sin copia previa de su ref — una vez que haya commits encima, deshacerlo exige reescribir la historia de la rama de estado.

## Descartado a propósito
- Que crezca el `gitflow-*.log` del día mientras se hace el inventario — afecta al volumen, no a la lista de ficheros.
- Fallos de concurrencia de `tc2 actualizar` — esta tarea solo escribe una adenda y no ejecuta la migración.

## Desacuerdos previstos
- Con arquitectura — si propone recuperar re-ejecutando `tc2 actualizar` — con `formato: 2` el plan sale vacío (`migrar.rs`, `ya_migrado`), así que hace falta otra vía, por tarea y solo con las claves que faltan.
- Con dominio — sobre llamar «sin pérdida» al proyecto entero — sin pérdida solo puede afirmarse de lo versionado; lo de `.git/taskcode/` es «sin pérdida si sigue en disco» y debe escribirse así.

## Suposiciones no verificadas
- Que «la desinstalación borra `.git/taskcode/`» se refiera a la de la 0.16 — en `crates/tc2/src/desinstalar/` no he encontrado que se borre esa ruta; hay que mirar el desinstalador de taskctl.
- Que el commit de Topoplanet anterior a la 069a siga siendo alcanzable — no he podido ejecutar `git`; hay que confirmar el sha y que ninguna rama lo pierda.
- Que la status line y los hooks de la 0.16 estén en `.claude/settings*.json` del proyecto o del usuario — en Topoplanet no hay `.claude/` en la raíz; hay que mirar la configuración del usuario.
- Que el `.taskcode/config.yml` previo de Topoplanet tuviera claves retiradas o comentarios — hay que leerlo en el commit previo.
- Que la 2.0 acepte un bloque legado en `tarea.md` — hay que mirar `crate::tarea::Documento` y cómo trata las claves desconocidas.
