## Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno

1. **La aprobación del plan se falsifica leyendo el qué.** Si la puerta mira `plan_aprobado: true` de `tarea.md` o la fila `approve` de Transiciones (`revision/operacion.rs:197`, `aprobada_desde`), cualquiera con push a `taskcodetwo/tareas` (el agente lo tiene) lo escribe a mano y el check sale en verde. Mitigación: solo cuenta un commit con `Plan-Blob` igual al blob vigente de `plan-final.md` y una `Firma` que pase `cuenta_como_aprobacion` (`plataforma/mod.rs:124`) contra las personas de `origin/develop` (`identidad.rs:352`), nunca del worktree ni del head del PR.
2. **Un JSON de firma de otro commit.** Si tc2 acepta el fichero de `--firma` sin cruzarlo con el SHA que encontró, un commit firmado por una persona cualquiera (por ejemplo, el de otra tarea) aprueba esta. Hoy `CommitApi` (`plataforma/github.rs:308-312`) no deserializa `sha`. Mitigación: leer `sha` y exigir que coincida con el SHA de la búsqueda; si falta o no coincide, rojo `firma-de-otro-commit`.
3. **Commit fusionado por GitHub.** Un commit `web-flow` sale `verified: true` (observado en `tests/plataforma_e2e.rs:349-364`). Si la puerta mirara solo `verified`, un merge en la web de la rama de estado aprobaría. `cuenta_como_aprobacion` ya lo excluye (`es_persona`, `plataforma/mod.rs:90-92`): no reescribir la regla.
4. **Anotación parecida.** `approve-pedir-cambios` (`plan/aprobar.rs:44`) empieza por `approve`. Un filtro por prefijo contaría un «pedir cambios» firmado como aprobación. Mitigación: comparar la orden exacta tras `AnotacionConDueno::leer` (`estado/dueno.rs:100-117`), `approve` con el id o `approve-hito`.
5. **Plan replanificado tras aprobar.** `tc2 plan guardar` cambia el blob de `plan-final.md`; el `Plan-Blob` del approve viejo ya no coincide. Es lo correcto (regla 5 de F1-6 D3): rojo `sin-aprobacion`. Riesgo de falso verde si se compara con el blob del approve y no con el actual: la comparación es siempre contra el blob de la cabeza de la referencia.
6. **Release bloqueada.** La fila `release` unida al carril efectivo exige plan cuando el diff de `develop`→`main` llega a funcionalidad (ADR F1-10, l. 225: «release funcionalidad desde develop → True»). Un PR de release no tiene tarea en la rama (`rama=develop`), así que no hay plan que buscar: rojo `sin-tarea`. Hoy solo afecta al repo E2E (TaskCodeTwo no tiene llamador de `carril.yml`). Fallo cerrado; lo decide la persona.
7. **Fallo de lectura confundido con falta de aprobación.** Un `git log` que falla, un blob que no se lee o un JSON que no se parsea no pueden salir como «falta la aprobación» ni, peor, como «no hace falta». Mitigación: motivos distintos (`no-se-pudo-comprobar` frente a `sin-aprobacion`), los dos en rojo.

## Estados intermedios y fallos parciales

- **Entre la parte a y la b** `carril.yml` no pasa `--base`: con el diseño de arquitectura (sin `--base`, `puertas=sin-evaluar`) el check sigue como hoy. No es un verde nuevo: es el mismo de la 180a. Pero si alguien forzara `tc2-sha` a la versión nueva con el yml viejo, tampoco ganaría verde, porque el yml viejo no mira `puertas`. La parte b tiene que exigir `puertas=ok` además de `resultado=ok`.
- **Primera pasada sin la segunda**: sale `rechazada` con `firma-sin-leer`; nunca verde.
- **Tarea troceada con partes a medio aprobar**: si una parte tiene approve y otra no, rojo (se exige en todas las que se leen, que comparten la rama y el carril máximo).
- **Aprobación de hito**: un commit con varios `Plan-Blob` (`plan/aprobar.rs:375-386`); la búsqueda por `--grep` de la línea exacta la encuentra en cualquier posición del mensaje.
- **Commit falso posterior**: un commit sin firmar con el mismo trailer, hecho a mano después del approve bueno, sería «el último» y daría rojo. Es denegación, no falso verde; se arregla volviendo a aprobar.

## Compatibilidad hacia atrás

- `tc2 carril` sin `--base` da la misma línea que hoy más `puertas=sin-evaluar`: los 4 tests de `tests/carril.rs` y el test de xtask `el_check_carril_falla_cerrado` (`xtask/src/workflows.rs:3608`) no cambian de expectativa.
- Tareas aprobadas con la 0.16 (sin commit `approve` firmado ni `Plan-Blob`) quedan en rojo cuando su PR pase por el check nuevo. Salida: volver a aprobar con `tc2 approve`.
- `firma_commit` de GitHub cambia de implementación (mismo mapeo extraído): sus usos en `tests/plataforma*.rs` lo cubren.

## Vuelta atrás

- Revertir el commit de la tarea; ningún dato nuevo se escribe en la rama de estado ni en GitHub. Los llamadores fijan el SHA del reutilizable, y esta parte no toca el reutilizable: nada se rompe fuera hasta la parte b.

## El riesgo que más me preocupa

El cruce del JSON con el commit (modo 2). Todo lo demás reutiliza reglas ya probadas, pero la frontera nueva es un fichero que escribe el workflow y lee tc2: si tc2 se fía de «hay una firma verificada de una persona» sin atarla al SHA que buscó, la puerta vuelve a leer el qué. Hacen falta un test con el JSON de otro commit firmado y otro con `sha` ausente.
