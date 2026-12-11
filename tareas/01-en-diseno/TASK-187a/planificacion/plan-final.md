# Plan — TASK-187: transaccion, vuelta atras y reanudacion de tc2 actualizar (parte c de TASK-064b)

(Consolidado por el unificador a partir de 2 roles lanzados en paralelo, arquitectura y riesgos; son 2 porque la heuristica da complejidad media, 4 puntos. Los desacuerdos se senalan, no se promedian. Este plan no vale hasta que una persona lo apruebe con `taskctl approve`.)

## Enfoque propuesto
Duracion estimada: 45 min (parte a del troceo; la tarea entera estimaba 265 min)
- Se crean `migrar/marcador.rs` (el marcador, que hace tambien de diario de deshacer) y `migrar/aplicar.rs` (el que orquesta); `--plan <hash>` entra en `leer_opciones` (migrar.rs:510) [arquitectura].
- Se extienden `git/puerto.rs` (`--no-guess`, `ejecutar_crudo`), `git/rama.rs` (`quitar_exclusion` y `quitar_worktree` suben desde desinstalar), `estado/montaje.rs` (`montar_bajo` con el cerrojo ya tomado) y `Plan::hash` [arquitectura].
- Orden: puerto y lecturas, luego los rechazos sin escribir, luego el marcador y la escritura hasta `fijar`, luego switch y montaje, y por ultimo la reanudacion [arquitectura]. Las mitigaciones de riesgos de mas abajo son obligatorias.

## Troceo
### Parte a: puerto y lecturas (45 min; criterios 7, 8, 9 en su mitad de planificar, 11 y la mitad del hash del 1)
Duracion estimada: 45 min
- [ ] El `switch` del puerto lleva `--no-guess`: con `origin/actualizar/formato-2` y sin la rama local no la crea (MEN-2 de la ronda 1 de TASK-064b).
- [ ] Un test con un repo real borra `actualizar/formato-2` con `borrar_rama(RamaPropia::Formato2, ..)` y comprueba que `taskcodetwo/tareas` sigue (MEN-3 de la ronda 1 de TASK-064b).
- [ ] Una base con un submodulo (gitlink 160000) planifica: `planificar` no lo lee como blob (IMP-3 de la ronda 1 de TASK-186).
- [ ] Una ruta UTF-8 valida con un U+FFFD literal no sale rechazada motivo=ruta-no-utf8: entradas_de_arbol comprueba los bytes crudos de `ls-tree -z` (R2-1 de la ronda 2 de TASK-186).
- [ ] `Plan::hash` no incluye las acciones del marcador ni de la rama de estado: dos planes que solo difieren en ellas dan el mismo hash, y la salida de `--simular` no cambia.
- `Switch` con `--no-guess`, `ejecutar_crudo` de bytes para `ls-tree -z` (R2-1), `Plan::hash` sin estado_real, el gitlink en `planificar` y el test MEN-3 [arquitectura].
### Parte b: `--plan` y rechazos sin escribir (55 min; criterios 1, 6 y 12)
Duracion estimada: 60 min
- [ ] `tc2 actualizar --plan <hash>` sin escribir nada sale Rechazada (3) con motivo=plan-distinto si el hash no es el recalculado, motivo=hueco-bloqueante con un hueco que bloquea y motivo=precondicion con una tarea a medias, el arbol sucio, un ID repetido (comprobado en planificar), ficheros ignorados o no versionados dentro de tareas/ (nombrandolos) o HEAD desacoplado: 0 refs nuevas y sin marcador.
- [ ] Desde un worktree enlazado sale rechazada motivo=worktree-enlazado antes de planificar (MEN-4 de F9-1).
- [ ] El ADR F1-12 anota el marcador rico en el punto 4 y que el codigo 5 del punto 8 pasa a Rechazada con motivo=hueco-bloqueante.
- plan-distinto, hueco-bloqueante, precondicion (tarea a medias, arbol sucio, ID repetido comprobado en `planificar`) y worktree-enlazado, mas el ADR F1-12 puntos 4 y 8 [arquitectura]. Ignorados y no versionados en `tareas/` y HEAD desacoplado como precondicion [riesgos; aprobado por Carlos].
### Parte c: marcador y escritura hasta `fijar` (55 min; criterio 10, y 2 y 3 hasta `fijar`)
Duracion estimada: 55 min
- [ ] Con el cerrojo de aplicar tomado antes de leer el marcador, escribe el marcador (version, rama y SHA previos, si anade /tareas/ a .git/info/exclude; escritura atomica con temporal y renombrado), la historia de TASK-186 y una segunda escritura del marcador con los SHA de las ramas creadas.
- [ ] Un fallo hasta `fijar` lanza la vuelta atras: borra las ramas creadas solo por CAS con los SHA del marcador (si una punta ya no coincide, rechaza sin borrar), quita la linea de exclude si la anadio y borra la cache de subtree y .git/taskcodetwo/actualizar/ al final; si un paso de la vuelta atras falla, para ahi y conserva el marcador.
- [ ] Tambien con exito se borra .git/subtree-cache tras el split, y un fallo de adelantar despues de crear actualizar/formato-2 la quita con la vuelta atras: 0 refs nuevas y git status limpio (MEN-2 y MEN-3 de la ronda 1 de TASK-186).
- Marcador con version y escritura atomica (temporal y renombrado) [riesgos]; primera escritura antes de `construir` y **segunda escritura tras `fijar` con los SHA creados** [riesgos]; cerrojo de aplicar tomado **antes de leer el marcador** [riesgos].
- Aplicar **lee y clasifica el marcador antes de validar `--plan`** [riesgos]: esto cambia el orden que deja la parte b.
- Vuelta atras de refs, exclude, cache de subtree y carpeta: **borra ramas solo por CAS con los SHA del marcador** (si la punta no coincide, rechaza sin borrar) y **para en el primer paso que falle conservando el marcador** [riesgos]. Cache de subtree borrada tambien cuando sale bien [arquitectura].
### Parte d: comprobar HEAD, switch y montaje (55 min; criterio 4, y 2 y 3 desde el switch)
Duracion estimada: 55 min
- [ ] Antes del switch, si HEAD ya no es el SHA del marcador, aborta con la vuelta atras sin tocar la rama de la persona.
- [ ] Hace el switch a actualizar/formato-2 y monta tareas/ con `montar_bajo`, con el cerrojo de aplicar ya tomado; un resultado que no es exito cuenta como fallo.
- [ ] Un fallo desde el switch lanza la vuelta atras: quita el worktree sin --force y vuelve a la rama previa sin moverla, ademas de lo de la parte c; quedan 0 refs nuevas, git status limpio y el mismo plan.
- HEAD frente al SHA del marcador antes del switch; `montar_bajo(git, dir, &Cerrojo)` **con el cerrojo de aplicar ya tomado** [riesgos y arquitectura]; un resultado que no es exito cuenta como fallo; la vuelta atras quita el worktree sin `--force` y vuelve a la rama previa [arquitectura].
### Parte e: reanudacion (55 min; criterio 5 y la mitad "migra" del 9)
Duracion estimada: 55 min
- [ ] El marcador se lee y clasifica antes de validar --plan, recalculando sobre el SHA del marcador y no sobre HEAD: una migracion a medias reanudable (la raiz de taskcodetwo/tareas, el split, tiene el arbol de tareas/ en la base) se reanuda sin volver a llamar a construir y sin duplicarse; una migracion completa queda terminada y nunca se deshace; un marcador no reanudable lanza la vuelta atras al entrar.
- [ ] Una base con un submodulo migra de punta a punta y la rama actualizar/formato-2 conserva el gitlink (IMP-3 de la ronda 1 de TASK-186).
- **"Reanudable" se redefine: compara la raiz (el split, `base:tareas`, historia.rs:432) o el arbol recalculado, nunca la punta**; no vuelve a llamar a `construir`, y recalcula el plan sobre el SHA del marcador, no sobre HEAD [riesgos]. Un marcador de una migracion completa es "terminada" y nunca se deshace [riesgos].
- Unificador: se parte la c de arquitectura (110 min) en c y d por la frontera del switch; e (reanudacion) pasa de 40 a 55 min por las mitigaciones de riesgos.

## Reutilizacion (Regla 4D)
- `borrar_rama` (git/puerto.rs:511, CAS con `update-ref -d`) y `excluir` (rama.rs:239) — vuelta atras de ramas y de exclude [arquitectura]. `mover_rama` se descarta (decision de Carlos).
- `quitar_exclusion` (desinstalar/proyecto.rs:156) y `quitar_worktree` sin `--force` (desinstalar/proyecto.rs:377) — se suben a `git/rama.rs`, no se copian [arquitectura]. Hueco: arquitectura cita un solo sitio de cada uno; antes de mover hay que buscar todos los usos y nombrarlos.
- `estado::montaje::montar` (montaje.rs:166) y `MARCADOR` (migrar.rs:66) — se reutilizan; `montar_bajo` comparte el cuerpo de `paso` y no lo duplica [arquitectura].
- Nuevo: `marcador.rs`, `aplicar.rs` y `ejecutar_crudo` — `estado::transaccion` no vale (una sola ref, reintentos y push) [arquitectura]. Hueco: no se dice si el puerto ya tiene un ejecutor que devuelva bytes; hay que buscarlo antes de crear `ejecutar_crudo`.

## Desacuerdos entre roles, y como se resuelven
- Cuando se escribe el marcador — arquitectura: guarda "el SHA de cada rama creada", pero lo escribe antes de `historia::construir` / riesgos: sin una segunda escritura tras `fijar`, el CAS sale de un `rev-parse` del momento y no protege nada (disfraz) — gana riesgos — es lo que evita borrar commits de la persona.
- Clases del marcador — arquitectura: `clasificar() -> Reanudable | NoReanudable`, y NoReanudable lanza la misma vuelta atras / riesgos: falta "terminada", y un CAS que no coincide rechaza sin borrar — gana riesgos — un marcador que sobrevive a una migracion completa borraria dias de trabajo. Choca con la letra de los criterios 3 y 5 (ver decision humana).
- "Reanudable" — arquitectura: toma el criterio 5 al pie de la letra (paso 5, sin definirlo) / riesgos: tal como esta escrito no se cumple nunca, porque la punta tras `fijar` es el commit de formato 2 — gana riesgos — lo verifica con historia.rs:432; la nueva redaccion del criterio la confirma una persona.
- Ninguno mas: en el cerrojo (montar con el ya tomado) estan de acuerdo; el desacuerdo que riesgos preveia ("soltarlo antes de montar") no lo propone arquitectura.

## Riesgos aceptados y que los contiene
- `worktree remove` sin `--force` falla por un handle abierto (editor, antivirus en Windows) o un fichero no versionado — riesgos — lo contiene parar con el marcador conservado; queda un estado a medias que hay que arreglar a mano.
- Borrar `.git/subtree-cache` entero pisa un `git subtree` ajeno lanzado a la vez — riesgos (descartado a proposito) — es improbable y la cache se regenera.
- Quitar una linea `/tareas/` de exclude que la persona anadio entre medias — riesgos (descartado) — el dano es cosmetico.
- El plan impreso por `--simular` no es exactamente del que sale el hash — arquitectura (lo acepta) — el hash filtra las clases `rama-de-estado` y `marcador`.
- Suposicion no verificada: que `Cerrojo` / `File::try_lock` rechaza un segundo handle del mismo proceso en Windows y en Linux — arquitectura y riesgos — hay que probarlo en las dos plataformas antes de la parte d.
- Suposicion no verificada: que `planificar` lee un gitlink como blob y usa HEAD y no un SHA explicito — arquitectura y riesgos — git/estado.rs:213 y lectura.rs.
- Suposicion no verificada: la cache en `<comun>/subtree-cache` y la deteccion de worktree enlazado con `--git-dir` frente a `--git-common-dir` — arquitectura — hay que mirarlo en un repo real.
- Suposicion no verificada: que se detecta una `taskcodetwo/tareas` ya publicada en origin (`sin_ramas_previas` solo mira `refs/heads/`) y que no queda una carpeta vacia bloqueada en Windows tras el switch — riesgos.
- Sin cubrir: el punto de vista de dominio (riesgos lo invoca para redefinir "reanudable") no se lanzo; esa redefinicion la decide una persona.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; aqui se agrupan por parte para caber en 7 lineas):
- a: switch con un `origin/actualizar/formato-2` y sin la rama local no la crea; ruta con U+FFFD literal no sale ruta-no-utf8; MEN-3 borra formato-2 y `taskcodetwo/tareas` sigue; gitlink 160000 planifica — repo real — quitar `--no-guess`, volver a mirar el texto con perdida, hash con estado_real — arquitectura.
- b: plan-distinto, hueco-bloqueante, precondicion (tarea a medias, arbol sucio, ID repetido) y worktree-enlazado sin escribir nada (0 refs, sin marcador) — repo real — meter el marcador en el hash, escribir antes de validar — arquitectura.
- c: CAS — tras `fijar` se anade un commit a formato-2 y se fuerza el fallo: la rama sigue y sale rechazo — repo real — que el CAS use `rev-parse` del momento en vez del SHA de la segunda escritura — riesgos.
- c: fallo de adelantar tras crear formato-2: 0 refs nuevas, status limpio, exclude restaurado, cache y carpeta borradas; y la cache borrada tambien con exito — repo real — saltarse un paso de la vuelta atras — arquitectura.
- c: la vuelta atras falla en un paso intermedio: para ahi y el marcador sigue — repo real con un fichero bloqueado — que siga con los pasos o borre el marcador — riesgos.
- d: HEAD movido antes del switch aborta sin tocar la rama de la persona; montar con el cerrojo tomado llega a exito; un resultado que no es exito lanza la vuelta atras — repo real — montar con `montar` en vez de `montar_bajo`, quitar la comprobacion de HEAD — riesgos y arquitectura.
- e: corte tras el switch y tras `fijar`: reanuda sin duplicar (mismos SHA, mismo split) y la base con submodulo conserva el gitlink; marcador "terminada" no deshace — repo real — comparar la punta en vez del split, recalcular sobre HEAD — riesgos.

## Lo que necesita decision de una persona
- Reescribir los criterios 3 y 5: "reanudable" pasa a ser raiz/split y no la punta; un marcador cuyo CAS no coincide o que es "terminada" se rechaza sin borrar, en vez de lanzar la vuelta atras — riesgos lo pide y contradice la letra actual; el dominio no se lanzo.
- `taskcodetwo/tareas` "a su SHA previo": arquitectura dice que con `sin_ramas_previas` ese camino no se alcanza y ofrece mantener `mover_rama` con CAS o quitarlo del criterio 3 — el mismo rol deja las dos opciones abiertas.
- Ampliar la precondicion con los ficheros ignorados en `tareas/` y el HEAD desacoplado (riesgos; sin estos, cada intento falla igual o no hay vuelta a la rama previa): no estan en los criterios; suman unos 5 min a la parte b.
- Aprobar el plan entero y el troceo en 5 partes (a, b, c, d, e), cada una por debajo de 60 min, con `taskctl approve`: nada se implementa antes.

## Decisiones de Carlos (2026-12-11)

- Trocear en 5 partes: a, b, c, d y e, cada una por debajo de 60 min.
- Reescribir los criterios 3 y 5 con las protecciones de riesgos: se borra solo por CAS con los SHA de la segunda escritura del marcador, y si una punta no coincide se rechaza sin borrar; una migracion completa queda terminada y nunca se deshace; «reanudable» compara la raiz (el split), no la punta; el marcador se lee antes de validar `--plan`.
- Devolver `taskcodetwo/tareas` a su SHA previo se quita del criterio 3: TASK-186 ya rechaza una rama previa, asi que no hay `mover_rama`.
- La precondicion se amplia con los ficheros ignorados o no versionados dentro de `tareas/` y con un HEAD desacoplado.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-11: TASK-187a, TASK-187b, TASK-187c, TASK-187d, TASK-187e, todas en la misma rama. Este plan es el de TASK-187a; las demas partes se planifican al empezarlas.
