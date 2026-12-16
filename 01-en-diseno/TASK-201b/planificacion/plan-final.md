# Plan — TASK-201b: medida real sobre la copia de Topoplanet (parte b de TASK-201)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 100 min

Desglose: compilar `tc2` release con `CARGO_TARGET_DIR` propio (~8), montaje y fotos (~5), `--simular` (~2), `--plan` sobre todo espera de git (~30: split ~8-17, criterio ~10-20 con ~2389 procesos), leer la traza (~10), `--deshacer` (~10), notas del ADR (~15), Resultado, revision y merge (~20). Sin codigo: solo `docs/adr/F1-12-actualizacion-entre-versiones.md`. Precedentes: plan madre 80 min sin las notas de los MENORES; TASK-064b 50 -> 176; TASK-187e 70 -> 124.

**Por que no se trocea mas:** la medida es una sola ejecucion; split, criterio y `--deshacer` van encadenados sobre la misma copia, y la fila RR-13 y el «no se ha ejecutado» del ADR dependen del resultado de `--deshacer`. Separar las notas daria una tarea de 15 min con su ciclo completo.

**Comprobado del plan madre:**
- ROADMAP de Topoplanet: cabecera `generado por taskctl; formato 1`, tablas `| Paso | Tarea | Titulo | Complejidad | Depende de | Estado |`, 1193 filas, la forma que lee `criterio::roadmap` (`criterio.rs:108-114`). Hay sufijos (`TASK-024a`) e ids altos; `roadmap=iguales` lo confirma la ejecucion.
- Commits de `develop`: sin shell; el reflog tiene 394 entradas (~75 merges `--no-ff`); estimacion ~800-1300. Primer paso: `git -C copia rev-list --count develop` y el tope en cifra en `## Resultado` antes de `--plan`.
- La traza da el split: `ENTORNO_QUITADO` no quita `GIT_TRACE2_*` (`git/puerto.rs:266-273`). Los hijos directos de `tc2` son raices (`sid` sin `/`); `subtree split` es una raiz con `t_abs` en su `exit`; sus hijos llevan `sid` con `/`. Los del criterio: raices posteriores con `log --follow`, `log --name-only`, `merge-base` y lecturas de `Vista`, contra 2N+3+lecturas. Si no se separa, cronometro en un segundo clon del bare.

**Montaje** (del plan madre), bajo `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-201\`:
1. Fotos «antes» del Topoplanet real: `status --porcelain=v2 --branch`, `for-each-ref`, `worktree list`, `stash list`.
2. `clone --bare --no-hardlinks` en `remoto.git`, `clone` en `copia`, `rev-list --count develop` y tope.
3. `tc2` release desde `develop` (lleva la 201a), `CARGO_TARGET_DIR` en la carpeta de la tarea.
4. `config-2.yml` minima fuera del repo, modelo `DECLARADA` (`tests/actualizar_proyecto.rs:631`).
5. `--simular` y `--plan <hash>` cronometrados con `GIT_TRACE2_EVENT=<ruta absoluta>`.
6. En verde, `--deshacer`: desde un segundo clon del bare, `merge --no-ff origin/actualizar/formato-2` en `develop` y push al bare (`localizar_merge` busca el merge cuyo segundo padre es `m.formato2`, `deshacer.rs:112-125`); `git fetch` en la copia (`tc2` no lo hace); `tc2 actualizar --deshacer`; anotar la linea (7), `Congelada-por:` en la rama de estado del bare y `Deshace:` en `actualizar/deshacer`. En rojo: no ejecutable, con el motivo.
7. Fotos «despues», `diff` vacio, cifras a `## Resultado`, borrar `task-201` tras comprobar que no queda nada.

**Notas del ADR** (una nota con el contenido y punteros cortos; sin borrar texto):
- Nota de TASK-201b en el punto 4, tras la de TASK-064c/199/200 (l.543), con los seis MENORES de la 201a y su `fichero:linea`: (1) `--plan` con la rama de estado remota en otro commit -> `rechazada motivo=no-fast-forward` con `ESTADO_PUBLICADO_DISTINTO`, repetir no converge (`aplicar.rs:325`, `catalogo/actualizar.rs:183`); (2) `ref-ocupada`, contencion, repetir si arregla (`aplicar.rs:282`, `:305`); (3) la nota de TASK-187e (l.460) tambien queda sustituida; (4) los textos de la rama de estado no proponen borrar (F1-5), `RAMA_REMOTA_DIVERGE` si para `actualizar/*` (`aplicar.rs:326`, `actualizar.rs:143`); (5) congelada de dos padres (`deshacer.rs:224`, test `:519`); (6) `--deshacer` exige la SHA de estado (`deshacer.rs:98-106`). Mas el resultado real de `--deshacer` sobre la copia.
- Fila «RR-13 reversible» (l.751): al final de la celda, `; *nota de TASK-201b:* --deshacer ejecutado sobre una copia de Topoplanet (punto 4)` o «no ejecutable: criterio en rojo».
- Nota del punto 9 (l.632-636): frase de alcance (cabecera de pilotos, fila RR-13 «primero ToolsaWeb y OpenDockTrading» l.752, frase «Antes de migrar…» l.630-631; lo demas, adenda de TASK-171).
- PoC M2 «codigo 6» (l.145, dentro de un bloque `text`): puntero tras el bloque (l.150), «*Nota de TASK-201b:* hoy es codigo 3, ver la nota del punto 4».
- «No verificado» (l.813-814): `(*nota de TASK-201b:* ejecutado sobre la copia, ver punto 4)` o el motivo.
- Una linea en «Preguntas abiertas -> Rendimiento» (l.800-802) con la cifra del split y los commits.

**Orden:** tope y fotos; `--simular` y `--plan`; traza; `--deshacer`; fotos y borrado; notas del ADR con las cifras; `## Resultado`.

## Reutilizacion (Regla 4D)

- Binario `tc2` de `develop` con la linea de verde de la 201a (`Criterio::claves`, `criterio.rs:203`); ningun camino de salida nuevo.
- `DECLARADA` como modelo de la config; `GIT_TRACE2_EVENT` para contar y cronometrar (sin contador en el puerto: diluvio).
- Montaje de la madre y metodo de la PoC M de TASK-013; formato de notas del ADR.
- Nuevo: un guion de medida en el scratchpad (comandos copiados a `## Resultado`) y una sola nota de TASK-201b con punteros.

## Lo que el rol no cubrio

- Riesgos, dominio y testing no se lanzaron.
- C1: tareas con `--follow` ya roto en `develop` o renombres 0.16 que den `historia`/`follow` < N: lo dira la ejecucion.
- C2: si 2N+3 sigue siendo exacta tras 187e/199: se contrasta con el recuento y se anota la diferencia.
- C3: modos de fallo de las fotos (stash vacio frente a ausente, rutas de worktrees, finales de linea).
- La revision debe reproducir el `diff` de las fotos y contrastar cada cita de la nota.

## Riesgos aceptados y que los contiene

- El split no acaba: tope en cifra antes de lanzar, parada del arbol de procesos, copia desechable, cifra «no acaba en X min con C commits»; C1 sin cumplir y decide la persona.
- El criterio se alarga (~2400 `log --follow` en Windows): limite split + 30 min; si se pasa, se para y se anota como hallazgo de rendimiento.
- Criterio en rojo: vuelta atras automatica, linea con claves, sin `--deshacer`, RR-13 «no ejecutable».
- Tocar el Topoplanet real: solo `clone --no-hardlinks`; fotos; nunca `tc2` ni git de escritura en esa ruta.
- Traza grande: en la carpeta de la tarea, se borra; si estorba, `GIT_TRACE2_EVENT_NESTING` o traza normal.
- Antivirus bloquea `tc2.exe`: se avisa a Carlos en el momento.
- No solapar cargo: `CARGO_TARGET_DIR` propio y ningun turno acaba con un proceso en marcha.

## Plan de pruebas

Sin cambio de codigo: ningun test automatico nuevo (0, la evidencia es la ejecucion); ninguno pesado.
- C1: linea de `--plan` literal con `tareas=1193/1193 formato2=1193/1193 diferencias=0 roadmap=iguales merge-base=ninguna historia=N/N follow=N/N` (rojo: clave distinta o verde sin claves); `--simular` da el hash que se pasa a `--plan`; `--deshacer` sale `esperando motivo=pr rama=actualizar/deshacer` (7) con `Congelada-por:` y `Deshace:` en el bare (rojo: `sin-merge` o cualquier `rechazada`).
- C2: split de la traza (`t_abs`) o cronometro, recuento contra 2N+3+lecturas, `rev-list --count develop` anotado (rojo: cifra sin fuente o diferencia sin explicar).
- C3: `diff` de fotos vacio; `task-201` ya no existe.
- ADR: el revisor contrasta cada `fichero:linea` de la nota y que el diff solo anade.

## Lo que necesita decision de una persona

1. Merge para `--deshacer` desde un segundo clon del bare con `merge --no-ff` y `git fetch` en la copia. Recomendado: si (simula el PR sin GitHub).
2. Puntero de la PoC M2 fuera del bloque `text` (l.150). Recomendado: si.
3. Linea con la cifra del split en «Preguntas abiertas -> Rendimiento». Recomendado: si.
4. Sin troceo aunque pase de 60 min. Recomendado: si.

Suposiciones no verificadas: commits de `develop` ~800-1300 (lo fija `rev-list`); que Git para Windows trace la raiz `git subtree` con `t_abs` y sus hijos con `sid` anidado; que `tc2` no ponga `GIT_TRACE2_PARENT_SID` (no esta en `ENTORNO_FIJO`, `puerto.rs:278`; sin leer `entorno_extra`); que el bare acepte el push de `--plan` sin config extra.

## Decidido por la persona

- Carlos (2026-12-16): aprobada entera, 100 min; motivo para no trocear: la medida es una sola ejecucion encadenada y las notas del ADR dependen de su resultado. Decisiones 1-4, las recomendadas.
