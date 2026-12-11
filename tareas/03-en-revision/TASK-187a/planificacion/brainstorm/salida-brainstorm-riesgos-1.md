# Brainstorm — TASK-187, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: brainstorm-riesgos (subagente independiente)

## Riesgos, de mayor a menor dano

- **Una vuelta atras borra dias de trabajo.** El caso: la migracion termino pero el marcador sobrevivio (corte entre `montar` y el borrado de `.git/taskcodetwo/actualizar/`, o un borrado fallido), la persona trabaja en `actualizar/formato-2` y `taskcodetwo/tareas` y vuelve a lanzar `tc2 actualizar`.
  - Se clasifica como «no reanudable» y la vuelta atras al entrar borra las dos ramas con commits nuevos.
  - `borrar_rama` hace `update-ref -d <ref> <viejo>` (git/puerto.rs:511), pero el marcador se escribe antes de `construir` y no conoce los SHA creados. Si `viejo` sale de un `rev-parse` del momento, la comprobacion no protege nada (disfraz).
  - Mitigacion: una segunda escritura del marcador tras `fijar` con los SHA creados, y borrar solo con esos SHA. Si la punta no coincide, rechazar sin borrar. Un marcador de una migracion completa es «terminada», nunca «deshacer».
- **Un corte despues del `switch` deja la migracion atascada: no reanuda ni deshace.** Ocurre si se mata el proceso con HEAD ya en `actualizar/formato-2`.
  - Al volver a entrar, `planificar` recalcula sobre un arbol sin `tareas/` y sale `plan-distinto`, `hueco-bloqueante` o `precondicion` antes de leer el marcador.
  - Mitigacion: leer y clasificar el marcador antes de validar `--plan`, y recalcular el plan sobre el SHA del marcador, no sobre HEAD.
- **`montar` se bloquea a si mismo con el cerrojo.** `montar` llama a `Cerrojo::tomar` con un `File` nuevo (estado/montaje.rs:166, estado/cerrojo.rs:39).
  - `flock` y `LockFileEx` bloquean por descriptor o handle, asi que el mismo proceso choca contra el cerrojo de aplicar. Sale `Agotada motivo=cerrojo`, que cuenta como fallo, y ninguna migracion llega al final.
  - Mitigacion: una variante de `montar` que reciba el cerrojo ya tomado. Aplicar lo toma antes de leer el marcador.
- **La vuelta atras se queda a medias.** `worktree remove` sin `--force` falla con un fichero no versionado en `tareas/`, un worktree bloqueado o un handle abierto (editor, antivirus en Windows); despues `switch -q <previa>` falla.
  - Si los pasos siguen o se borra el marcador, se pierde el unico registro del estado previo.
  - Mitigacion: parar en el primer paso que falle conservando el marcador, con cada paso idempotente y el marcador escrito de forma atomica (temporal y renombrado).
- **«Reanudable», tal como esta escrito, no se cumple nunca.** El criterio pide que el arbol de la rama de estado sea el de `tareas/` en la base, pero tras `fijar` la punta es el commit de formato 2; solo el split tiene `base:tareas` (historia.rs:432).
  - Ademas, reanudar llamando otra vez a `construir` choca con `sin_ramas_previas`, y reconstruir da otros SHA.
  - Mitigacion: la reanudacion no llama a `construir` y compara la raiz (el split) o el arbol recalculado.
- **Los ficheros ignorados o bloqueados en `tareas/` hacen fallar la migracion siempre igual.** `status --porcelain` no ve los ignorados; tras el `switch`, `previsto_en` da `Ocupada` (montaje.rs:108), sale `tareas-ocupada` y se lanza la vuelta atras en cada intento.
  - Mitigacion: incluirlos en la precondicion (`ls-files -o` con ignorados) y nombrarlos.
- **No se puede volver a la rama de la persona.** El puerto solo admite `switch -q <rama>` (puerto.rs:658), asi que un HEAD previo desacoplado no tiene vuelta; tampoco la tiene una rama previa sacada en un worktree enlazado.
  - Mitigacion: rechazar en la precondicion un HEAD desacoplado y, si la rama previa esta ocupada, parar conservando el marcador.

## Puntos sin retorno

- Borrar `actualizar/formato-2` o `taskcodetwo/tareas` con commits de la persona.
- Borrar `.git/taskcodetwo/actualizar/` antes de terminar la vuelta atras.

## Descartado a proposito

- Borrar `.git/subtree-cache` entero pisa un `git subtree` ajeno lanzado a la vez: es improbable y la cache se regenera.
- Quitar de `info/exclude` una linea `/tareas/` que la persona anadio entre medias: el dano es cosmetico.
- Hooks `post-checkout` o filtros LFS: ya los recogen la comprobacion de arbol limpio y la regla de que todo lo que no es exito cuenta como fallo.

## Desacuerdos previstos

- **Con arquitectura:** sin una segunda escritura del marcador con los SHA creados, la vuelta atras borra a ciegas. Lo pido como obligatorio.
- **Con dominio:** hay que redefinir «reanudable» antes de implementar.
- **Con arquitectura:** no vale soltar el cerrojo antes de montar; `montar` tiene que aceptar el cerrojo ya tomado.

## Suposiciones no verificadas

- Que `File::try_lock` rechaza un segundo handle del mismo proceso en Windows y en Linux.
- Que `planificar` usa HEAD y no un SHA explicito.
- Que se detecta una `taskcodetwo/tareas` ya publicada en `origin` (`sin_ramas_previas` solo mira `refs/heads/`).
- Que el marcador lleva version de formato: un marcador de otra version tiene que rechazarse, no deshacerse.
- Que no queda en Windows una carpeta vacia y bloqueada tras el `switch`.
