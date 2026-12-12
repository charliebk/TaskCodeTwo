# Brainstorm — TASK-066, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a9eff784a695a6837

## Riesgos, de mayor a menor daño
- Disfraz de E2E: la suite sale en verde sin que la plataforma real haya intervenido nunca — el remoto es el bare de la fixture servido por un `GIT_SSH_COMMAND` falso (`crates/tc2/tests/comun/remoto.rs`) y `finish` usa una «plataforma doble» (`tests/terminar.rs`) — «merge solo con puertas» e «identidad real» quedan probados contra dobles, y RR-12 se da por garantizado sin haberlo garantizado — nombrar en la propia suite y en el `## Resultado` qué criterio va contra un doble y cuál contra GitHub/GitLab real; ninguno se marca como cumplido «E2E» si solo pasó contra el doble.
- Una carrera que no llega a correr: hilos con `Barrier` (`toma.rs::c1_dos_clones_a_la_vez_solo_uno_la_toma`) o un fichero de barrera (`estado_concurrencia.rs`) sueltan los procesos a la vez, pero el arranque de `tc2.exe` (y en Windows el antivirus) los separa lo suficiente para que se ejecuten en serie — «ningún ID pisado» sale verde aunque el CAS esté roto — la suite tiene que dejar constancia de que hubo solape de verdad (al menos un reintento o rechazo de CAS observado) y fallar si no lo hubo.
- Tres personas sin tres identidades reales: el binario solo devuelve `Quien::Persona` con un token real (`remoto.rs::como_persona`, `liberar.rs`); sin terminal, el «quién» sale de la caché que siembra `identificar()`, y para el E2E real solo existe una persona (`TC2_E2E_TOKEN`) más las Apps (`plataforma_e2e.rs`) — F2-13 se prueba con logins inventados en la caché, no con usuarios de la plataforma — declarar esa limitación; si se exige identidad real, faltan cuentas, y eso sería gasto (memoria «Sin gasto extra»).
- «Todos ven lo mismo» probado con trampa: si el test hace `git fetch` a mano en cada clon antes de `status`/`roadmap` (como en `estado_concurrencia.rs` línea 205), ya no se ejercita F3-5b — un `status` rancio pasaría — comparar la salida de `status`/`roadmap` de los tres clones sin ningún fetch previo del arnés.
- Dos `finish` a la vez contra `develop`: el segundo se evalúa con un `sha` que ya no es la punta tras el primer merge — con un doble que no reproduce el «head changed» de la plataforma, la integración con puertas obsoletas no se detecta — incluir el caso; si el doble no puede reproducirlo, llevarlo a «Suposiciones» del `## Resultado`.
- Variante contra el repo real de pruebas que muere a medias (panic, Ctrl-C, CI cancelada): `Drop` de `Limpieza` (`plataforma_e2e.rs:160`) no corre con un kill — quedan ramas, PR abiertos y tareas tomadas en la rama de estado `taskcodetwo/tareas` del repo compartido — sufijo único por ejecución (`arnes_e2e::sufijo()`) en títulos y ramas, y limpieza al arrancar, no solo en `Drop`.
- Flaky en la matriz de CI (`ci.yml`: ubuntu, macos y windows): tres procesos con worktrees y ficheros `.lock` simultáneos en Windows (antivirus, borrados retenidos), y `sh -c` en `GIT_SSH_COMMAND` — fallos intermitentes que acaban en reintentos o `#[ignore]` silenciosos — `Fixture::en_target` en vez de `%TEMP%` y nada de reintentos automáticos que tapen el rojo.

## Puntos sin retorno
- Escrituras en la rama de estado `taskcodetwo/tareas` del repo real de pruebas (altas, tomas, liberaciones) — historia lineal publicada; los IDs consumidos y los commits de estado se quedan.
- PR cerrados o mergeados en el repo real — no se pueden borrar desde la API.

## Descartado a propósito
- Restos de la fixture local si `remove_dir_all` falla en `Drop` — basura en `target/tmp`, sin daño funcional.
- Compatibilidad con datos ya escritos — la tarea solo añade pruebas.
- Más de tres personas o volumen alto — es del ámbito de F9-4b.

## Desacuerdos previstos
- Con testing — reutilizar sin más las piezas ya probadas (toma C1, altas concurrentes, `solape.rs`, `liberar.rs`) escalando de 2 a 3 duplica cobertura (regla 4D) sin probar lo nuevo de F9-4: la secuencia encadenada con estado compartido; la suite reutiliza `comun::remoto` (`preparar`, `clon_github`, `identificar`) sin recrear helpers.
- Con arquitectura — si la suite completa queda `#[ignore]` contra la plataforma real, no corre nunca en CI; tiene que haber una parte local que corra siempre y otra real a mano, separadas y nombradas.

## Suposiciones no verificadas
- Que no exista ya un test de tres clones encadenado en `crates/tc2/tests/`.
- Que la plataforma doble de `finish` no simule el rechazo de merge por `sha` obsoleto — mirar `comun/plataforma.rs`.
- Que solo haya una cuenta de persona para el E2E real (`TC2_E2E_*`).
- Que el bare local serialice las actualizaciones de refs como GitHub ante tres pushes simultáneos.
- Que `liberar`/`reasignar` avisen a quien tenía la tarea por un canal observable — revisar `tests/liberar.rs` y F3-10.
