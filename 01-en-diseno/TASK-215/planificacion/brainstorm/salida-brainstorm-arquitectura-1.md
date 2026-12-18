# Brainstorm — TASK-215, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a5bdf23ef666cec6a

## Enfoque
Ensayo operativo, sin cambios de codigo en el repo. Se trabaja sobre una copia en disco del Topoplanet real dentro de `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-215\` (tres carpetas: `copia\`, `bare\`, `target\`). El bare se construye a partir de la copia, asi que el remoto real no se toca nunca. Se ejecuta `tc2` compilado desde `develop` y el diff por tarea se comprueba con `git` y un filtro fuera del repo. No se reimplementa la logica de `recuperar.rs`.

## Piezas y limites
- `tc2 actualizar --simular --desde` / `--plan <hash> --desde`: se usa tal cual. Ya trae lo que el ensayo necesita: `es_base` (trailer `Migrado-desde` o primer padre del commit `ASUNTO_RAMA_FORMATO_2`), `exacta`, el hash y los campos `recuperadas=` y `claves-anadidas=` (`crates/tc2/src/migrar/recuperar.rs:266-384`). No hace falta codigo nuevo.
- Binario: se compila desde `develop` (b91ed00a o posterior) con `CARGO_TARGET_DIR` en `task-215\target`. No se usa el `tc2.exe` del PATH porque puede ser anterior a 212d (8f0659c4), y asi tampoco se comparte el target con otras verificaciones.
- `copia\`: copia del Topoplanet real con robocopy, no `git clone`. Conserva lo que no esta versionado y pueda necesitar `o.principal` (configuracion local de tc2, marcador). Despues se hace `git remote set-url origin <bare>` y se anota `git remote -v`.
- `bare\`: `git init --bare`, y desde `copia\` un push de `refs/remotes/origin/*:refs/heads/*` y de los tags. Asi `taskcodetwo/tareas` queda como rama del bare aunque en local solo exista como `refs/remotes`. El remoto real no se contacta.
- Comprobacion de la base, antes de escribir: `git rev-parse 80a9f67^1` frente al primer padre del merge de formato 2, con `git log --all --grep` y el mismo asunto que usa `es_base`. Es la doble comprobacion que pide el criterio; ademas `--simular` ya se para con `sin-migracion` si no cuadra.
- Oraculo del criterio 2: `git diff -U0 <punta anterior> <commit de recuperacion> -- '*/tarea.md'`, con un filtro en el scratchpad. No debe haber lineas `-` y cada `+` tiene que ser `legado:` o una linea sangrada de su bloque. Aparte, `--name-only | wc -l` tiene que dar 1200. `sin_legado` es privado y no se expone: el oraculo tiene que ser independiente del codigo que se prueba.

## Orden de construccion
1. Compilar `tc2` desde `develop` en `task-215\target` y anotar el SHA y la version.
2. Copiar Topoplanet con robocopy, construir el bare desde la copia, repuntar `origin` y anotar `git remote -v` y `git branch -r`.
3. Confirmar que `80a9f67^1` es la base. Despues `--simular --desde 80a9f67^1`: tiene que dar `recuperadas=1200`, `claves-anadidas=2400` y el hash.
4. `--plan <hash> --desde 80a9f67^1`, anotando la punta anterior y el commit nuevo del bare. Repetir `--simular` y `--plan`: tienen que dar `claves-anadidas=0` / `sin-cambios`, con el bare sin moverse.
5. Diff por tarea con el filtro, cifras y tiempos en el Resultado. Al final se borra `task-215\`, despues de comprobar que no queda nada que haya que conservar.

## Alternativa descartada
- Construir el bare con `git clone --mirror` desde la URL de GitHub de Topoplanet: obliga a contactar el remoto real (aunque sea solo para leer) y pierde el estado no versionado de la copia local. Si ademas se usa el Topoplanet local como fuente del mirror, `taskcodetwo/tareas` queda bajo `refs/remotes` del bare y `fetch` no la ve.
- Meter el ensayo como un test o un `xtask` del repo: es diluvio y desviacion. Es evidencia de una sola vez sobre datos privados que no entran en CI, y el plan de 212d ya lo dejo «sin codigo» (paso 5).

## Desacuerdos previstos
- Riesgos — robocopy de la copia frente a un clon limpio. Posicion: robocopy, porque conserva la configuracion local que lee tc2. El riesgo de que la copia herede el `origin` real se cubre con `set-url` y `git remote -v` antes de ejecutar ningun `--plan`.
- Riesgos — oraculo con un filtro de `diff -U0` frente a releer cada tarea con un parser de YAML. Posicion: con `diff -U0` basta si en `80a9f67^1` no hay `legado:` previo. Si lo hay, se compara sin el bloque, en script y fuera del repo, nunca exponiendo `sin_legado`.

## Suposiciones no verificadas
- En el Topoplanet local, `taskcodetwo/tareas` y la rama de formato 2 existen al menos como `refs/remotes/origin/*`. Mirar `git for-each-ref` en la copia antes de construir el bare.
- tc2 lee estado local no versionado dentro del repo (por eso robocopy). Mirar que resuelve `super::origen` como `principal` y la configuracion que carga.
- La ruta del Topoplanet real: no esta en `tareas/04-terminadas/TASK-212d/tarea.md`. Buscarla en TASK-069a.
- 2400 sale de 2x1200 con `legado::de_v1`, y en la punta actual no hay claves de `legado:` que reduzcan esa cifra. Lo confirma la primera `--simular`; si no cuadra se anota la desviacion, no se fuerza.
- `--simular` hace `fetch` contra `origin` (el bare): escribe `refs/remotes` en la copia y no toca el remoto real. Confirmar con `git remote -v` que no queda ningun `pushurl` heredado.

Ficheros consultados: `crates/tc2/src/migrar/recuperar.rs`, `tareas/04-terminadas/TASK-212d/planificacion/plan-final.md`, `tareas/04-terminadas/TASK-212d/tarea.md`.
