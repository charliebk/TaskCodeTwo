## Enfoque propuesto
Duracion estimada: 55 min (de la rama abierta al cierre con merge; senales: 0 ficheros de codigo, 1 capa operativa (copia + bare + tc2), 2 criterios, compilacion propia y revision que reproduce)
Ensayo sin codigo en el repo (arquitectura; lo da por bueno el paso 5 del plan de 212d). Orden: compilar `tc2` desde `develop` con `CARGO_TARGET_DIR` en `task-215\target`; copiar Topoplanet (metodo: decision humana) y construir un bare local; repuntar `origin` y blindar la copia (riesgos).
Despues: confirmar `80a9f67^1` con `git rev-parse` y pasar el SHA completo (riesgos); `--simular --desde`, `--plan <hash> --desde`; repetir con un `--simular` nuevo; diff por tarea con un filtro fuera del repo; cifras, tiempos y `git remote -v` al Resultado; borrar `task-215\` por ruta literal.
Restriccion fija del enunciado: Topoplanet real solo se lee; el ensayo nunca empuja a su remoto real. Este plan no vale hasta que una persona lo apruebe con `taskctl approve`.

## Reutilizacion (Regla 4D)
- `tc2 actualizar --simular/--plan --desde`, con `es_base`, `exacta` y los campos `recuperadas=`/`claves-anadidas=` — `crates/tc2/src/migrar/recuperar.rs:266-384` — se usa tal cual, sin codigo nuevo (arquitectura).
- Fixture `sin_legado_publicado` — `crates/tc2/tests/actualizar_proyecto.rs:2854` — es el mismo escenario en pequeno; ningun rol la nombro: el filtro del oraculo debe contrastarse con lo que esos tests ya comprueban para no inventar otro criterio de «solo legado» (hueco 4D, aportado por el unificador).
- `sin_legado` (`recuperar.rs:129`) NO se reutiliza a proposito: el oraculo tiene que ser independiente del codigo que se prueba (arquitectura).
- Nuevo: filtro de `git diff -U0` en el scratchpad (no en el repo) — evidencia de una sola vez sobre datos privados; meterlo como test o `xtask` es diluvio (arquitectura).

## Desacuerdos entre roles, y como se resuelven
- Metodo de copia — arquitectura: robocopy del directorio de trabajo, porque conserva estado no versionado que tc2 podria leer / riesgos: `git clone` desde el repo local real, porque robocopy hereda `origin` real, `pushurl`, `insteadOf`, hooks, credenciales e `index.lock` a mitad de operacion — sin decidir aqui, sube a decision humana con recomendacion: `git clone` local (riesgos). Motivo: el dano de riesgos es irreversible (push al remoto vivo del piloto H9) y el motivo de arquitectura es una suposicion que ella misma deja sin verificar. Ojo: arquitectura advierte que una copia por git desde el local deja `taskcodetwo/tareas` en `refs/remotes`; quien implemente tiene que llevarla a `refs/heads` del bare con refspec explicito, sin contactar el remoto real.
- Cifras 1200/2400 — el criterio de aceptacion las exige exactas / riesgos: si difieren se anotan las reales (`recuperadas`, `claves-anadidas`, `ausentes`, `estado=`) con su explicacion de `git log`; retocar evidencia o bare para que cuadre es un disfraz — arquitectura coincide con riesgos («se anota la desviacion, no se fuerza»), asi que el choque es con el enunciado, no entre roles — decision humana; recomendacion: anotar las reales y, si no cuadran, el criterio queda NO cumplido hasta que la persona lo resuelva.
- Frescura — arquitectura acepta la cifra de `--simular` como resultado / riesgos: `--simular` no prueba frescura tras el H2 de 212d (`recuperar.rs:333` descarta la `Frescura`) — gana riesgos: cita la linea del defecto; ninguna cifra vale si su `estado=` no coincide con `git ls-remote origin refs/heads/taskcodetwo/tareas` hecho justo antes.
- Blindaje de la copia — arquitectura: `set-url` + `git remote -v` / riesgos: ademas `git config --show-origin --get-regexp "^(remote|url)\."`, `git ls-remote origin`, `core.hooksPath` a carpeta vacia y revisar `.git/hooks` — gana riesgos: `remote -v` no muestra `insteadOf`/`pushInsteadOf` globales (suposicion que riesgos pide comprobar).
- Repeticion — arquitectura: repetir `--simular` y `--plan` / riesgos: repetir `--plan` con el hash viejo da `plan-distinto`; basta un `--simular` nuevo — gana riesgos en lo concreto: nunca se reusa el hash de la primera pasada; la idempotencia es `claves-anadidas=0` y el bare sin moverse.
- Base del diff — arquitectura: «punta anterior» frente al commit de recuperacion / riesgos: `<commit>^1` frente a `<commit>`, sin `textconv` ni `diff` externo — gana riesgos: el criterio dice «punta anterior» y riesgos evita comparar contra `refs/remotes` viejos; se anota que ambos SHA coinciden.

## Riesgos aceptados y que los contiene
- Push al remoto real de Topoplanet (punto sin retorno) — riesgos — `ls-remote origin` devuelve las refs del bare y config sin `pushurl`/`insteadOf` antes de cualquier `--plan`; anotado junto a `git remote -v`.
- Hooks heredados que actuan sobre el repo o remoto reales — riesgos — `core.hooksPath` a carpeta vacia y revision de `.git/hooks` antes del primer comando que escriba.
- Borrar la carpeta equivocada al limpiar (punto sin retorno) — riesgos — borrado por ruta literal absoluta bajo `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-215`, comprobando que no es la del Topoplanet real.
- Bare que no representa el remoto — riesgos y arquitectura — anotar el SHA de `taskcodetwo/tareas` del bare y compararlo con `refs/remotes` del Topoplanet real (solo lectura).
- `^` comido por `cmd.exe`/`.cmd` — riesgos — `git rev-parse` antes y SHA completo en la llamada; `tc2` compilado propio, no el del PATH (arquitectura).
- Oraculo que pasa en falso por `autocrlf`/`textconv` — riesgos — `--no-textconv --no-ext-diff`; senal fuerte: cero lineas `-`; aparte `--name-only` debe contar las tareas (arquitectura).
- Lentitud con 1200 cambios y cerrojo de 60 s — riesgos lo acepta (no corrompe; cerrojo en la copia, `transaccion.rs:265`) — se anota el tiempo.
- Suposicion no verificada: ruta del Topoplanet real (no esta en TASK-212d) — arquitectura — buscarla en TASK-069a.
- Suposicion no verificada: tc2 lee estado local no versionado del repo (base del robocopy) — arquitectura — mirar que carga `super::origen` como `principal`.
- Suposicion no verificada: nadie anadio `legado:` desde la migracion y 2400 = 2x1200 — arquitectura y riesgos — mirar los `tarea.md` de la punta actual; si lo hay, el filtro compara sin el bloque.

## Plan de pruebas
Tests nuevos por criterio (no hay tests de codigo: son comprobaciones del ensayo, ejecutadas y anotadas en el Resultado):
- C1: la copia no puede alcanzar el remoto real — `git ls-remote origin` + `config --show-origin` en la copia — dejar un `pushurl` o `insteadOf` heredado lo pone rojo — riesgos.
- C1: `80a9f67^1` es la base y `--simular` da 1200/2400 (o las reales, segun decision) con `estado=` igual al `ls-remote` previo — bare local — bare atrasado o URL mal escrita lo pone rojo — riesgos y arquitectura.
- C1: la repeticion da `claves-anadidas=0` y el bare no se mueve — `--simular` nuevo sobre el bare tras el `--plan` — un `--plan` que reescriba tareas ya recuperadas lo pone rojo — arquitectura y riesgos.
- C2: el diff `<commit>^1..<commit>` solo anade lineas de `legado:` en `tarea.md` y toca exactamente las tareas recuperadas — filtro del scratchpad, sin `textconv` — una linea `-` o un `+` fuera del bloque lo pone rojo — arquitectura y riesgos.

## Lo que necesita decision de una persona
- Copia por robocopy (arquitectura) o por `git clone` local (riesgos; recomendada) — es la eleccion que decide si el punto sin retorno queda alcanzable; ninguno de los dos roles verifico el estado no versionado que justificaria robocopy.
- Si las cifras no son 1200/2400 exactas: anotar las reales y dar el criterio por no cumplido hasta revisarlo (recomendada; riesgos y arquitectura) o exigir las exactas del enunciado — cambia el criterio de aceptacion, y eso no lo decide un rol.
- Aprobar el plan entero con `taskctl approve`; sin esa aprobacion no se empieza.

## Decidido por la persona

Carlos, 2026-12-18:

1. Copia: `git clone` desde la carpeta local `C:\Users\nullcad2025\Documents\sources\Personal\Topoplanet` (sin contactar GitHub) y un bare local como `origin`, con `taskcodetwo/tareas` llevada a `refs/heads` del bare por refspec explicito. Antes de escribir: `git remote -v`, `git config --show-origin --get-regexp "^(remote|url)\."`, `core.hooksPath` a una carpeta vacia y `git ls-remote origin` con las refs del bare, todo anotado.
2. Cifras: se anotan las reales (`recuperadas`, `claves-anadidas`, `ausentes`, `estado=`) con su explicacion de `git log`. Si no son 1200/2400, el criterio queda sin marcar y se pregunta a Carlos; nunca se retoca el bare para que cuadre.
3. Plan aprobado tal cual (55 min, sin trocear).
