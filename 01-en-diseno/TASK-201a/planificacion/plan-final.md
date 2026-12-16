# Plan — TASK-201: tc2 actualizar: medida real sobre una copia de Topoplanet (parte d de TASK-064c)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 50 min (parte a del troceo; la tarea entera estimaba 130 min)

Senales: 4 criterios; un fichero de codigo (`crates/tc2/src/migrar/aplicar.rs`), un test de integracion ampliado y dos notas en el ADR F1-12; una ejecucion real cuyo tiempo lo marca el `subtree split` (PoC M: 600-647 s con 1350 commits, ~0,45 s por commit, ADR lineas 133-139; en TASK-064b el `--plan` sobre los 3327 commits de TaskCodeTwo paso de 30 min sin acabar). Precedentes: TASK-064b se estimo en 50 y llevo 176; TASK-187e, 70 y llevo 124. Pasa de 60 min: se propone trocear (`## Troceo`).

**Hallazgo que cambia la forma de la tarea (verificado en el codigo):** con el criterio en verde, la linea de salida no lleva sus claves, asi que el criterio 1 no se puede cumplir sin tocar codigo.
- `aplicar::criterio` (`aplicar.rs:425-430`) acaba en `criterio::evaluar(...)?.exigir()` y devuelve `Result<(), Informe>`; las claves solo se anaden en rojo (`criterio.rs:240`).
- `cierre` (`aplicar.rs:225-248`) sale con `migracion_pr(&t)` -> `pr_pendiente` (`aplicar.rs:396-419`), que solo pone `motivo=pr plan= rama= base=`.

Cambio pequeno y aditivo:
- `aplicar::criterio` devuelve `Result<Criterio, Informe>`: `let c = evaluar(...)?; c.exigir()?; Ok(c)`.
- `cierre` pasa ese `Criterio` a `migracion_pr(&t, &c)`, que termina en `c.claves(pr_pendiente(...))`.
- Linea en verde: `actualizar esperando motivo=pr plan=<h> rama=actualizar/formato-2 base=develop tareas=N/N formato2=N/N diferencias=0 roadmap=iguales merge-base=ninguna historia=N/N follow=N/N` (7).
- `reintentar` y `--deshacer` no evaluan el criterio y no cambian. `Informe::con` no restringe claves (`contrato.rs:115`).

**«tareas=N de N»:** la linea real escribe `tareas=N/M` (Resultado de TASK-064c). Se da por cumplido con `tareas=1193/1193` y `formato2=1193/1193`: desviacion menor de forma. Igual la ruta: `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-201\` en lugar de `task-064c`.

**Topoplanet localizado:** `C:\Users\nullcad2025\Documents\sources\Personal\Topoplanet`. `HEAD` en `develop`; sin `tarea.md` en `01-en-diseno`, `02-en-curso` ni `03-en-revision` (no se espera rechazo por `precondicion`); `05-archivadas` vacia; `tareas/ROADMAP.md` con 1193 filas `TASK-N` (contadas, estructura sin comprobar).

**Montaje de la medida, todo fuera del repo y sin red:**
1. Foto «antes» del Topoplanet real en `...\task-201\foto-antes\`: `git status --porcelain=v2 --branch`, `for-each-ref --format="%(refname) %(objectname)"`, `worktree list` y `stash list`.
2. `git clone --bare --no-hardlinks <Topoplanet> ...\task-201\remoto.git` y `git clone ...\remoto.git ...\task-201\copia`: el `origin` de la copia es el bare, ningun push sale a GitHub. `git -C copia rev-list --count develop` da la cifra para el tope.
3. `tc2` en release desde `develop` de TaskCodeTwo, con `CARGO_TARGET_DIR` propio en la carpeta de la tarea.
4. `--config` fuera del repo (`...\task-201\config-2.yml`), minimo, como `DECLARADA` de `tests/actualizar_proyecto.rs:631`. Sin `--inventario` (no se detecta hueco bloqueante; ADR punto 1, nota de TASK-187b). Se anota.
5. `tc2 actualizar --simular --config ...` y `--plan <hash> --config ...` cronometrado de punta a punta con `GIT_TRACE2_EVENT=<fichero absoluto>` (el puerto no la quita: `ENTORNO_QUITADO`, `git/puerto.rs:266`).
6. De la traza: tiempo del split (start-exit del proceso `subtree split -P tareas <base>`) y procesos del criterio (`log --follow`, `log --name-only`, `merge-base`, lecturas de `Vista`), contrastados con 2N+3+lecturas. Si la traza no da el split, se cronometra aparte en un segundo clon del bare.
7. Foto «despues» y `diff` vacio. Cifras a `## Resultado`. Se borra `...\task-201\` tras comprobar que no queda nada sin subir.

**Tope y que es «razonable»:** proyeccion = commits de `develop` x 0,5 s. Razonable si el split acaba en 2 x proyeccion y nunca en mas de 45 min; el `--plan` entero, split medido + 30 min (criterio con N = 1193: ~2389 procesos `git`). Si el split pasa el tope: se para el arbol de procesos, se anota «no acaba en X min con C commits», la copia se tira entera, el criterio 1 queda sin cumplir y decide la persona. No se cambia la fidelidad de la historia (HI1) en esta tarea.

**Orden:** parte a (claves en verde, test, notas del ADR); parte b (medida con el binario que ya lleva la parte a).

## Troceo

### Parte a: claves del criterio en verde y notas del ADR F1-12

Duracion estimada: 50 min

`aplicar::criterio` devuelve el `Criterio` y `migracion_pr` anade sus claves a la linea `esperando motivo=pr` del verde (sin cambiar reintento ni `--deshacer`); el ADR F1-12 recoge en el punto 4 la salida real de `--plan` y `--deshacer` tras TASK-064c, 199 y 200, y en el punto 9 marca ToolsaWeb como sustituido por Topoplanet.

- [ ] Con el criterio en verde, `tc2 actualizar --plan <hash>` sale `esperando motivo=pr` (7) con `tareas= formato2= diferencias= roadmap= merge-base= historia= follow=` detras de `base=`; la linea de reintento (`Previo::Terminada`) y la de `--deshacer` no cambian
- [ ] Nota en `docs/adr/F1-12-actualizacion-entre-versiones.md`, punto 4 («Nota de TASK-064c, TASK-199 y TASK-200»): criterio en rojo = `rechazada motivo=criterio vuelta-atras=hecha` (3) y no el codigo 6; en verde, `completa: true` antes del primer push, las dos ramas publicadas (estado primero), `esperando motivo=pr` (7) con plan, rama, base, claves del criterio y ordenes `gh`/`glab`; reintento por `--plan` (`reintento=si`); desaparece `sin-aplicar`; `--deshacer` (exige `completa`, revert con `merge-tree`/`commit-tree` en `actualizar/deshacer` con `Deshace:`, congela con `Congelada-por:` por fast-forward, publica sin borrar ni forzar, `esperando motivo=pr rama=actualizar/deshacer` (7), rechazos `sin-migracion`, `sin-merge`, `conflicto`, `deshacer-existente`, `estado-diverge`); sustituye a las notas de TASK-187c/187d sobre el ensayo y al «Codigo 6»; cada afirmacion con su `fichero:linea`
- [ ] Punto 9, parrafo de ToolsaWeb marcado como sustituido por Topoplanet (piloto unico, adenda de TASK-171), sin borrar el texto original

### Parte b: medida real sobre la copia de Topoplanet

Duracion estimada: 80 min

Migrar una copia de Topoplanet con un remoto bare local, sin GitHub ni gasto, con el binario de la parte a: anotar la linea del criterio, el tiempo del split, el tiempo total de `--plan` y los procesos git del criterio, probar `--deshacer` sobre la copia y dejar el Topoplanet real intacto.

- [ ] `--simular` y `--plan <hash>` sobre `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-201\copia` con el bare local: la linea da `tareas=1193/1193 formato2=1193/1193 diferencias=0 roadmap=iguales merge-base=ninguna historia=N/N follow=N/N` (o las tareas con `--follow` ya roto en `develop`, nombradas); en rojo, la linea tal cual como hallazgo
- [ ] En `## Resultado`: tiempo del split (traza o cronometro), tiempo total de `--plan`, commits de `develop` y procesos `git` del criterio con la formula y el recuento
- [ ] La foto del Topoplanet real (status, refs, worktrees, stash) es igual antes y despues; la carpeta `task-201` se borra tras comprobarlo

## Reutilizacion (Regla 4D)

- `criterio::Criterio::claves` (`criterio.rs:203`): el mismo formateador en rojo y en verde.
- `aplicar::criterio`, `cierre`, `migracion_pr`, `pr_pendiente` (`aplicar.rs:425, 225, 383, 396`): se cambian dos firmas internas, ninguna funcion nueva.
- Test `verde_publica_las_dos_ramas_y_pide_pr` (`tests/actualizar_proyecto.rs:1165`) y helper `publicada(..., extra)` (`:1112`).
- `DECLARADA` (`tests/actualizar_proyecto.rs:631`) como modelo del `--config`.
- `GIT_TRACE2_EVENT` de git para contar procesos y cronometrar el split; no se anade un contador al puerto `Git` (diluvio).
- Metodo de la PoC M de TASK-013 y formato de las notas del ADR.

Nuevo: nada salvo pasar `Criterio` de `criterio` a `migracion_pr`. Los comandos de la medida van en un guion del scratchpad, fuera del repo, y se copian a `## Resultado`.

## Lo que el rol no cubrio

- Riesgos, dominio y testing: no se lanzaron.
- Si el ROADMAP de Topoplanet casa por estructura (solo contado).
- Si hay tareas con `--follow` ya roto en `develop` (lo dira la medida).
- El numero de commits de `develop` de Topoplanet (sin el, el tope es una formula).
- Que `develop` del bare sea la del Topoplanet de trabajo: se clona del local, incluye lo no subido; es lo que se quiere.
- Si `herramientas/panel` de Topoplanet lee `tareas/NN-estado/` (hueco bloqueante para TASK-069; aqui no se detecta sin `--inventario`).

## Riesgos aceptados y que los contiene

- El split no acaba (aviso de TASK-064b): tope, parada del arbol de procesos, copia desechable y decision de la persona.
- Criterio en rojo por el ROADMAP o por `--follow`: vuelta atras automatica (`aplicar.rs:243`); la linea en rojo ya trae las claves.
- Tocar el Topoplanet real: solo `clone --no-hardlinks`, foto antes y despues.
- Traza de cientos de MB: en la carpeta de la tarea, se borra; si estorba, `GIT_TRACE2` normal.
- Antivirus bloquea `tc2.exe`: se avisa a Carlos en el momento.
- Rutas largas en Windows: ruta corta de `%LOCALAPPDATA%`; si falla, hallazgo.

## Plan de pruebas

- C1 (parte a): ampliar `verde_publica_las_dos_ramas_y_pide_pr` para exigir `tareas=2/2 formato2=2/2 diferencias=0 roadmap=iguales merge-base=ninguna historia=2/2 follow=2/2` detras de `base=develop` (mutacion: `migracion_pr` sin `c.claves`); la prueba de reintento (`:1347`) conserva su linea exacta sin claves (mutacion: evaluar el criterio en `reintentar`). 1-2 tests ampliados, ninguno pesado.
- C1 (parte b): sin test automatico; evidencia = linea copiada de la ejecucion.
- C2: sin test; cifras con su fuente (traza o cronometro).
- C3: sin test; el revisor contrasta cada frase con `aplicar.rs` y `deshacer.rs` y que no queda «Codigo 6» sin su nota.
- C4: sin test; `diff` vacio de las fotos y carpeta `task-201` borrada.

## Lo que necesita decision de una persona

1. Cambio de codigo en una tarea de medida (claves del criterio en la linea de verde). Recomendado: si, en la parte a. Descartado: un test `#[ignore]` que llame a `criterio::evaluar` (segundo camino de salida, disfraz).
2. Desviaciones menores: `tareas=N/M` por «N de N», ruta `task-201` por `task-064c`, sin `--inventario`. Recomendado: aceptarlas y anotarlas.
3. Tope: split <= 2 x proyeccion y <= 45 min; `--plan` <= split + 30 min. Si se pasa: cerrar con la cifra «no acaba», criterio 1 no cumplido y explicado, y tarea nueva con un split propio sobre `git fast-export` (ADR lineas 744-746, RR-16).
4. Probar `--deshacer` sobre la copia (~10 min mas: merge `--no-ff` del PR en el bare desde un segundo clon y `--deshacer`), para que la fila «RR-13 reversible» del ADR (linea 695) deje de decir «no verificado». Recomendado: si, en la parte b.
5. Troceo en a (50 min) y b (80 min). La b no se trocea mas: la medida es una sola ejecucion.

Suposiciones no verificadas: que la traza registre `git subtree split` con argv y tiempos; que `Criterio` se pueda devolver sin `Clone`; que `publicada` acepte las claves detras de `base=` sin tocar mas pruebas.

## Decidido por la persona

- Carlos (2026-12-16): trocear en 201a (claves del criterio en verde y notas del ADR) y 201b (medida real, con --deshacer sobre la copia). Decisiones 1-4 del plan, las recomendadas.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-16: TASK-201a, TASK-201b, todas en la misma rama. Este plan es el de TASK-201a; las demas partes se planifican al empezarlas.
