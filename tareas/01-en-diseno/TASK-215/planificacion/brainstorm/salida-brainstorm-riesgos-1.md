# Brainstorm — TASK-215, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a009c8a73c43797dc

## Riesgos, de mayor a menor dano
- Publicar 1200 `tarea.md` en el remoto real de Topoplanet — una copia hecha con `Copy-Item`/`robocopy` del `.git` hereda la configuracion real (`origin` a GitHub, posible `remote.origin.pushurl` u otros remotos), las reglas `url.*.insteadOf`/`pushInsteadOf` globales y las credenciales de la App GitHub del entorno. tc2 empuja siempre a `origin` a traves de git (`git/mod.rs:58`, `REMOTO = "origin"`), asi que manda la URL de push efectiva — commit sin `--force` en el remoto vivo del piloto H9 — antes de `--plan`, `git config --show-origin --get-regexp "^(remote|url)\."` y `git ls-remote origin` tienen que devolver las refs del bare, y se anota junto con `git remote -v`.
- Hooks heredados que actuan sobre el repo real — si se copia `.git/hooks` o `core.hooksPath` tiene una ruta absoluta a Topoplanet, el `pre-push`/`post-commit` de la copia se ejecuta durante el `push` de la transaccion — efectos (red, ficheros, la 0.16) sobre el proyecto o el remoto reales — en la copia, `core.hooksPath` apunta a una carpeta vacia, y se revisa `.git/hooks` antes del primer comando que escriba.
- Borrar la carpeta equivocada al limpiar — `Remove-Item -Recurse` con una variable vacia o mal compuesta, o un `cd` previo al Topoplanet real — se pierde trabajo sin subir del piloto — se borra por ruta literal absoluta bajo `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-215`, comprobando antes que no es la ruta del Topoplanet real.
- Cifras sobre una punta obsoleta sin aviso (H2 de la 212d: `recuperar.rs:333`, `.map(|(v, _)| v)` descarta la `Frescura`) — URL del bare mal escrita o bare inaccesible — `--simular` sale `ok` con 1200/2400 sobre `refs/remotes` viejos y esa cifra acaba en el Resultado; `--plan` falla despues con codigo 8 — no se acepta ninguna cifra de `--simular` si su `estado=` no coincide con `git ls-remote origin refs/heads/taskcodetwo/tareas` hecho justo antes.
- Bare que no representa el remoto — si se construye desde el repo local real, `taskcodetwo/tareas` puede ser solo `refs/remotes/origin/...` o una rama local atrasada — `sin-migracion`, cifras distintas o una «punta anterior» que no es la real — anotar el SHA de `taskcodetwo/tareas` del bare y su origen, y compararlo con el `refs/remotes` del Topoplanet real (solo lectura).
- `80a9f67^1` desfigurado por el shell — `cmd.exe` o un lanzador `.cmd` se comen el `^`; en una copia parcial puede faltar el objeto — para con `desde` o `sin-origen` (falla cerrado) — resolver antes con `git rev-parse 80a9f67^1`, pasar el SHA completo y anotar los dos.
- Oraculo del diff que pasa en falso — `core.autocrlf`, `textconv` o `diff` externo ocultan o inflan cambios, o se compara contra `refs/remotes` en vez de contra el primer padre del commit de recuperacion — diff entre `<commit>^1` y `<commit>` sin `textconv` ni `diff` externo; como la operacion solo anade, la senal fuerte es «cero lineas `-`».

## Puntos sin retorno
- `push` al remoto real de Topoplanet — sin `--force` no se puede retirar; deshacerlo exige un commit inverso visible en el historial del proyecto ajeno.
- Borrar el Topoplanet real (o su `.git`) por una ruta mal compuesta — el trabajo sin subir no se recupera.

## Descartado a proposito
- Repetir `--plan` con el hash de la primera pasada — da `plan-distinto` y falla cerrado; para la repeticion basta un `--simular` nuevo.
- Escala con 1200 `Cambio` (tiempo de commit o espera del cerrojo de 60 s) — es lentitud, no corrupcion; el cerrojo esta en la propia copia (`transaccion.rs:265`); se anota el tiempo.
- Restos en la cache de confianza `%LOCALAPPDATA%\taskcodetwo` con la ruta de la copia — no tocan el repo real; se mencionan al limpiar.

## Desacuerdos previstos
- Con testing y dominio — que 1200/2400 sean cifras exactas obligatorias — Topoplanet es un piloto vivo; si las cifras difieren se anotan las reales (`recuperadas`, `claves-anadidas`, `ausentes`, `estado=`) con su explicacion sacada de `git log`. Retocar la evidencia o el bare para que cuadre es un disfraz.
- Con arquitectura — copiar el directorio de trabajo con herramientas de ficheros — prefiero `git clone` desde el repo local real (lectura atomica, sin `index.lock` ni cerrojos copiados a mitad de una operacion del piloto) y un bare explicito; la copia de ficheros trae hooks, configuracion y credenciales.
- Con quien de `--simular` por prueba de frescura — tras el H2 no lo es; la frescura la demuestra `ls-remote` contra el bare.

## Suposiciones no verificadas
- Que el Topoplanet real no tiene `pushurl`, `insteadOf` ni `core.hooksPath` absolutos — mirar `git config --show-origin -l` (solo lectura) y la configuracion global.
- Que tc2 se invoca por `tc2.exe` directo y no por un `.cmd` — `where tc2`.
- Que `git remote -v` muestra la URL efectiva de push tras `insteadOf` — comprobarlo con `git ls-remote` y `git push --dry-run` a una ref inocua del bare.
- Que `80a9f67^1` sigue siendo base valida en la punta actual (`es_base`, `recuperar.rs:270`) — se confirma en la copia antes de ensayar.
- Que entre la migracion y hoy nadie anadio ya `legado:` a tareas de Topoplanet — mirar los `tarea.md` de la punta actual en el bare.
