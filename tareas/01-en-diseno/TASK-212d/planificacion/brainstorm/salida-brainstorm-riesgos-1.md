# Brainstorm — TASK-212d, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: ac063e188bdb5976d

## Riesgos, de mayor a menor dano
- El ensayo publica en el Topoplanet real — la copia en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-212d` conserva `origin` apuntando al remoto real, y `transaccion` publica siempre que `hay_remoto` (leído en `estado/transaccion.rs:252` y `:439`) — un commit que toca 1200 `tarea.md` acaba en `origin/taskcodetwo/tareas` de un proyecto vivo, sin `--force` para retirarlo — antes del ensayo, `origin` apunta a un bare local copiado (o se quita), y se comprueba con `git remote -v` y se anota en el Resultado.
- `--desde --plan` pasa por `preparar_aplicacion` y deshace o republica — si el modo se mete en el camino `Modo::Plan` actual, `marcador::leer` + `clasificar` se ejecutan antes que la recuperación: con un marcador `NoReanudable` se lanza `deshacer_no_reanudable` (vuelta atrás de ramas) y con `Terminada` se lanza `aplicar::reintentar` (`migrar.rs:1076-1085`, leído) — una orden de «solo añadir claves» deshace o empuja la migración — despachar la recuperación antes de `planificar_orden`, como ya hace `--informe` (`:946`), y no tocar nunca el marcador.
- Se bloquea a sí mismo con el cerrojo — `abrir_clon` toma `estado.lock` (`migrar.rs:1109`) y `transaccion` vuelve a tomarlo con otro `File` (`transaccion.rs:257`); `try_lock` es por handle, así que en el mismo proceso da `WouldBlock` (leído en `cerrojo.rs:47`) — 60 s de espera y `agotada motivo=cerrojo` siempre, o que alguien «lo arregle» quitando un cerrojo — un solo dueño del cerrojo: o la transacción o la orden, nunca los dos.
- «Aborto si la ref cambió» no existe en `transaccion` — su contrato es reintentar volviendo a ejecutar la operación sobre la punta nueva (`transaccion.rs:1-9`, `:456`), el trait `Estado` que recibe `aplicar` no expone el commit (`lectura.rs:17-27`; `Vista::commit` existe, pero fuera del trait) y las pendientes de otras órdenes se superponen antes (`:364-388`) — se publica una fusión calculada sobre un estado distinto del simulado, mezclada con pendientes ajenas, y el criterio sale verde sin cumplirse — la ref esperada viaja en el plan y se compara con la base de cada intento; si es distinta, rechazada sin reintento.
- Cuerpo o frontmatter alterados en 1200 tareas — `Estado::leer` da `String` vía `leer_blobs`, con `from_utf8_lossy` (`git/estado.rs:193`, leído); además `Tarea::escribir` reserializa el bloque y puede cambiar comillas, orden, CRLF o `~`/`null` de claves que no son de `legado:` — se cambian bytes que nadie pidió, sin que cambie la cuenta de 2400, y ya publicados — se para ante un blob que no es UTF-8, y antes del commit cada tarea se compara con su original y solo pueden diferir las líneas nuevas de `legado:`.
- Una base `--desde` equivocada pero no vacía pasa la guarda — la parada del criterio solo mira «sin tareas 0.16»; una 0.16 anterior, o la de otra rama, tiene tareas — se escriben en la rama compartida valores viejos (no los de la migración) como si fueran el legado — exigir que `desde` sea la base de la migración (padre del merge o el trailer del commit de formato 2) y, si no, parar con motivo.
- Sin red se convierte en pendiente — si `exige_red()` devuelve `false`, `sin_red` guarda un commit pendiente que otra orden publica después, sin cerrojo de recuperación ni comparación de ref (`transaccion.rs:555-597`); si el `Catalogo` no conoce la anotación, se marca `Rechazada` en silencio (`:366-369`) — recuperación diferida e invisible, o perdida — `exige_red() = true`, y `roadmap: None` para que el commit no lleve `ROADMAP.md`.

## Puntos sin retorno
- El push del commit de recuperación a `origin/taskcodetwo/tareas` — sin `--force` solo se corrige con otro commit; el primero queda en la historia compartida que leen los clones del H9.
- El push accidental desde la copia de ensayo al remoto real de Topoplanet — el mismo motivo, en un proyecto ajeno a esta tarea.
- `deshacer_no_reanudable` lanzado por error en un clon migrado — deshace ramas propias que la recuperación no tenía por qué tocar; recuperarlas depende del reflog local.

## Descartado a proposito
- `agotada` por choques con el trabajo vivo del H9 mientras se leen 1200 tareas — falla cerrado y sin escribir nada; basta con reintentar.
- `tareas=con-cambios` porque la persona tiene editado el `tareas/` montado — es el comportamiento que ya existe en `adelantar` (`transaccion.rs:602`) y lo publicado es correcto.
- Coste de `choque` (cuadrático, con `to_lowercase`) con 1200 cambios — es de arquitectura, y como mucho da lentitud, no corrupción.

## Desacuerdos previstos
- Con arquitectura — reutilizar `transaccion` tal cual — es incompatible con «aborto si la ref cambió»: reintenta, mete pendientes ajenas y toma el cerrojo que la orden ya tiene; o gana un modo CAS estricto sin pendientes, o la recuperación no puede decir que aborta.
- Con arquitectura — meter la recuperación en `Modo::Plan`/`orden_plan` — tiene que ir despachada aparte, antes de `preparar_aplicacion`, porque si no hereda la vuelta atrás y el reintento del marcador.
- Con testing — que el ensayo 1200/2400 y la repetición con 0 prueben «sin tocar el cuerpo» — una cuenta exacta convive con bytes cambiados fuera de `legado:`; hace falta una comprobación de diferencias por tarea, y cómo hacerla lo decide testing.

## Suposiciones no verificadas
- Cómo se obtiene el hash de `--plan` para la recuperación — hoy `--simular --desde` y `--plan --desde` dan `uso` (`migrar.rs:1272-1273`); mirar qué ata ese hash (la ref esperada y el conjunto de claves) cuando arquitectura lo fije.
- Que el clon de Topoplanet no tiene marcador, o lo tiene `completa` — mirar `.git/taskcodetwo/actualizar/` en la copia antes de ensayar.
- Que los `tarea.md` de Topoplanet son UTF-8 y con LF — mirar los blobs de `taskcodetwo/tareas` (por ejemplo con `git grep -I -L`) antes del ensayo.
- Que `Tarea::escribir` conserva byte a byte las claves que no son de `legado:` — hacer un ciclo leer/escribir en tc2 sobre una tarea real de Topoplanet y comparar los bytes.
- Que `80a9f67^1` es la base real de la migración de Topoplanet — contrastarlo con el padre del merge de formato 2 en esa copia.
