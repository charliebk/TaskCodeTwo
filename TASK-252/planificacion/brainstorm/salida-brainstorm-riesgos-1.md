> Nota (TASK-252, parte b de TASK-250): salida reutilizada del brainstorm de la TASK-250, ya troceada. Solo aplica lo de la operacion CambiarDependencias (criterios 1 y 2); el detector de ciclos ya esta en grafo.rs (TASK-251) y la orden CLI es la TASK-253.

# Salida del rol de riesgos — TASK-250 (ronda 1)

## Modos de fallo (de mas grave a menos)
- **Un agente se desbloquea a si mismo.** `start` solo frena por `dependencias-pendientes` (crates/tc2/src/toma/operacion.rs:227-244). Si `dependencias` la puede lanzar cualquiera, un agente o `tc2 auto` puede quitar una dependencia sin terminar y lanzar `start` sin que intervenga la persona: la puerta de dependencias pasa a ser un disfraz. Mitigacion: decidir de forma explicita quien puede lanzarla (persona con identidad, como `confiar` desde la TASK-248) y anotar `decidido_por` en una fila de `## Transiciones`.
- **Un plan aprobado conserva la aprobacion con otras dependencias.** `approve` firma solo el `Plan-Blob` de `plan-final.md` (crates/tc2/src/plan/aprobar.rs) y las dependencias viven en `tarea.md`, asi que cambiarlas en una tarea `en-diseno` con `plan_aprobado: true` no invalida nada. Mitigacion: rechazarla con `plan_aprobado: true`, o poner `plan_aprobado: false` y exigir un `approve` nuevo.
- **La comprobacion de ciclos se hace fuera de `aplicar`.** Dos ejecuciones simultaneas (A pone B y B pone A) validan cada una contra un estado viejo y se publica un ciclo: las tareas del ciclo y sus dependientes quedan `atascadas` y desaparecen de `next` sin error (grafo.rs:295-300). Mitigacion: validar existencia, estado y ciclo dentro de `Operacion::aplicar`, que se repite sobre el estado fresco en cada intento del CAS (transaccion.rs:92-104).
- **Un ciclo ajeno bloquea la orden que sirve para arreglarlo.** Si el rechazo se calcula con «el grafo tiene `atascadas`» y no con «el cambio crea un ciclo que pasa por TASK-NNN», un ciclo que ya existe en otra parte rechaza cualquier repunte, `--quitar` incluido. Mitigacion: comprobar solo los caminos nuevos desde los `--poner` hasta TASK-NNN y no rechazar nunca un `--quitar` puro por ciclo.
- **La orden queda pendiente y se pierde.** Si `exige_red()` devuelve false, sin red se guarda como pendiente; al repetirla, si ya no procede, acaba en `Destino::Rechazada` y solo cuenta en `rechazadas=N` (transaccion.rs:392-413). La persona cree que repunto y no repunto. Mitigacion: `exige_red = true`, como `descartar` (ciclo/operacion.rs:228-231).
- **Se pierden actualizaciones del mismo `tarea.md`.** Ocurre si la orden lee `tarea.md` fuera de la transaccion (por ejemplo del worktree `tareas/`, que puede ir atrasado) y reescribe el contenido entero: un `plan guardar` o una `pausa` concurrentes pierden su fila o su `## Retomada`. Mitigacion: leer con `tarea_propia`/`tarea_de` dentro de `aplicar` y reescribir solo el frontmatter, dejando el resto igual byte a byte, como `Lanzada::reescribir`.
- **Bordes de la entrada:**
  - `--poner` repetido o ya presente;
  - `--quitar` de una dependencia que no esta;
  - el mismo ID en `--quitar` y en `--poner`;
  - autodependencia (TASK-133 → TASK-133);
  - ID en minusculas;
  - sufijo de troceo (TASK-066 frente a TASK-066a);
  - ID que no casa con `TASK-NNN[a-z]`.

  `start` usa el ID como ruta (`format!("{d}/tarea.md")`, toma/operacion.rs:221), asi que un ID malo deja en el frontmatter duplicados o basura que arrastran todos los lectores. Mitigacion: validar la forma del ID antes de la transaccion; la autodependencia cuenta como ciclo; quitar un ID ausente da rechazo o `sin-cambios`, pero nunca un commit.

## Estados intermedios y fallos parciales
- **El proceso muere a mitad:** no queda nada a medias. El commit se hace con `commit-tree` y se publica con un push sin force; si muere antes del push, no se escribe nada. Solo seria un riesgo si la orden escribiera algo fuera de la transaccion.
- **El push se publica pero `adelantar` falla:** el resultado es `tareas=con-cambios` o `diverge`, con el remoto ya cambiado. La persona ve `tareas/` atrasado y puede creer que no se aplico. Si la relanza, tiene que dar `sin-cambios`, sin duplicar ni fallar.
- **`ROADMAP.md` desfasado** si el `Contexto` se construye con `roadmap: None`: el commit cambia dependencias y el ROADMAP publicado sigue mostrando el grafo viejo.
- **`agotada` tras 5 intentos, o cerrojo ocupado:** no se escribe nada. La salida tiene que decirlo y no imprimir la «lista nueva» como si se hubiera aplicado.

## Compatibilidad hacia atras
- **`tarea.md` de la 0.16 (`Documento::Formato1`):** `tarea_de` lo rechaza con `formato-1` (estado/tareas.rs:62). Es correcto.
- **Bloque `legado:` y orden de claves:** hay que conservarlos (TASK-133 los lleva, tareas/TASK-133/tarea.md:26-28). Reescribirlos con otro orden mete ruido en `migrar/criterio.rs`.
- **Consumidores del campo `dependencias`:** el grafo (next y roadmap), el panel (`panel/datos.rs`), los lotes (`lote/planificar.rs` y `lote/mod.rs:493`) y `start`. Un lote en marcha planifico su orden con las dependencias viejas y no se entera del cambio.

## Vuelta atras
- **Mientras la tarea siga `planificada` o `en-diseno`:** se deshace con la orden inversa. Deja dos commits y no hace falta reescribir historia.
- **Punto sin retorno:** si entre el repunte y la correccion alguien lanza `start` o `auto`, la tarea pasa a `en-curso` y la orden ya la rechaza.
- **Lo que no se puede hacer:** un `git revert` a mano sobre `taskcodetwo/tareas`, que esta prohibido editar a mano.

## El riesgo que mas preocupa
- Que cualquier identidad, agentes y `tc2 auto` incluidos, pueda quitar una dependencia sin terminar y lanzar `start` sin la persona. Convierte la unica puerta de orden del grafo en algo decorativo, y el unico rastro es un commit de estado.

## Desacuerdos previstos
- **Con arquitectura:** si propone validar ciclo y existencia en la orden, antes de la transaccion, o `exige_red = false`, me opongo. Las dos cosas tienen que ir en `aplicar` y con red.
- **Con dominio:** si da por buena una tarea con `plan_aprobado: true` sin invalidar la aprobacion, me opongo.

## Suposiciones no verificadas
- **Que la orden acepte varios `--quitar` y `--poner`:** la TASK-133 tiene que quitar dos (TASK-131 y TASK-132) y conservar la TASK-213; la TASK-134 solo depende de la TASK-132.
- **Lotes ya planificados:** no mire si `lote/diario.rs` congela sus dependencias.
- **Tareas `Ilegible`:** un ciclo que pase por una no se detecta (grafo.rs:87-93).
- **`--poner` de una tarea descartada:** no comprobe si debe rechazarse o solo avisar, como hace `alta::descartadas`.

Ficheros consultados: crates/tc2/src/estado/transaccion.rs, crates/tc2/src/grafo.rs, crates/tc2/src/toma/operacion.rs, crates/tc2/src/ciclo/operacion.rs, crates/tc2/src/plan/aprobar.rs, crates/tc2/src/estado/tareas.rs, tareas/TASK-133/tarea.md.
