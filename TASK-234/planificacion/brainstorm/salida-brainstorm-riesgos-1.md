## Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno

1. **Identidad sin lista que acaba autorizando algo.** Escenario: repo sin `.taskcode/personas.yml`; `tc2 identidad` guarda la caché de una cuenta cualquiera con token; después el agente (sin terminal) lanza `start`/`approve` en su nombre. Hoy no puede: `resolver` exige la lista antes de mirar la caché (`crates/tc2/src/identidad.rs:609`) y `quien_ejecuta` vuelve a exigir el id en la lista (`identidad.rs:309`). Si el cambio tocara `resolver` en vez de solo `tc2 identidad`, o relajara `quien_ejecuta`, cualquier poseedor de un token de la plataforma se volvería persona (RR-04). Mitigación: el camino sin lista vive solo en `orden_paso` de `tc2 identidad`; test que, con caché y sin lista, `start` y `approve` siguen dando `sin-personas`.
2. **Replanificar con trabajo sin guardar o a medias.** Escenario: el agente lanza `replanificar` con cambios sin commit en `.taskcodetwo/worktrees/TASK-NNN`; si se pasara a `en-diseno`, un `start` posterior o un `liberar` podrían quitar el worktree y perder el trabajo. Mitigación (el criterio): rechazar con `cambios-sin-guardar` antes de escribir, leyendo el worktree con `git::worktree_publicado` (`crates/tc2/src/git/worktree.rs:68`), y también con `sin-publicar`. La rama y los artefactos nunca se tocan.
3. **Replanificar una tarea con PR abierto.** Escenario: `en-revision` con PR y check corriendo; volver a `en-diseno` dejaría un PR vivo de una tarea sin plan aprobado, y `finish` podría mergearlo si alguien aprueba el PR. Mitigación: solo `en-curso`; `en-revision` → `estado-no-valido` (para eso está cerrar el PR y usar `descartar`, o seguir las rondas).
4. **`plan_aprobado` que sobrevive a la vuelta.** Si `replanificar` dejara `plan_aprobado: true`, `start` empezaría con el plan viejo sin que la persona apruebe el nuevo. Mitigación: la operación lo pone a `false` siempre; test.
5. **`start` que cambia la rama de una parte ya empezada.** Escenario: `TASK-040b` en curso con la rama de la madre (trabajo hecho allí); si `start` derivara una rama nueva, el trabajo quedaría en la rama vieja y la nueva vacía. Mitigación: solo se deriva en `planificada`/`en-diseno`; empezada con rama ajena se sigue rechazando con el arreglo.
6. **Desviación que se apaga de más.** Escenario: al admitir ficheros ocultos y los criterios como citas, un criterio con `` `src/` `` amplio haría que nada cuente como desviación. Mitigación: los criterios solo aportan rutas con la misma regla de `rutas_del_plan` (`crates/tc2/src/regla4d/alcance.rs:36`); test de que un fichero no citado en plan ni criterios sigue avisando.
7. **Tabla de cierre incompleta o falsa.** El criterio 3 exige cada entrada con motivo; la 4 se atribuía a TASK-210, que está descartada y troceada en TASK-228/229/230, ninguna de las cuales la cubre. Mitigación: la tabla cita la tarea concreta o el motivo, nunca «TASK-210».

## Estados intermedios y fallos parciales

- `replanificar`: la comprobación del worktree va antes de la transacción; la transacción escribe frontmatter y fila en un solo commit (punto único de escritura). Si el push falla, reintenta desde el estado fresco; si entre medias otra orden la pasó a `en-revision`, la operación la rechaza por estado. No queda mixta.
- `start` con rama heredada: la rama derivada se escribe en el mismo commit de la toma; si después falla crear la rama o el worktree, la tarea queda `en-curso` con la rama nueva y `start` repetido crea lo que falte (C2 de TASK-033), como hoy.
- `identidad`: la caché se escribe después de verificar la cuenta; un fallo al escribirla deja la orden en error sin caché, como hoy.

## Compatibilidad hacia atras

- Tareas con la fila `replanificar` en `## Transiciones`: la leen las métricas y la estimación por nombre de fase; una fase desconocida para un tc2 viejo no debe romper la lectura (las filas se leen como texto, `Cuerpo::transiciones`); a comprobar en la implementación.
- `asignado_a`, `rama:` y la caché: sin cambio de formato.
- El test C8 (`crates/tc2/tests/identidad.rs:369-375`) cambia a propósito: es el criterio 2.

## Vuelta atras

- `replanificar` no borra nada: deshacerla es `approve` (persona) y `start`.
- La rama derivada en una parte heredada: la vieja (de la madre) sigue intacta; volver a ella sería editar `rama:` a mano.
- La identidad sin lista: borrar la caché (`<git-common-dir>/taskcodetwo/identidad.yml`) la deja como antes.

## El riesgo que mas me preocupa (UNO solo)

El 1: que la identidad sin lista se convierta en autorización. Es el único fallo de esta parte que rompe un requisito rector (RR-04) en vez de molestar; los demás se ven en la línea y se repiten.
