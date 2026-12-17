# Brainstorm — TASK-209c, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a9e65af83d17738a7

## Riesgos, de mayor a menor dano
- En `Local`, `finish` deja una tarea `terminada` sin que se haya mergeado nada — lo dispara una rama sin commits propios (o devuelta a la punta de `develop`), porque `git merge-base --is-ancestor origin/<rama> origin/develop` da 0 con cero commits por delante (`git/mod.rs:151`). Con la comprobación del ancestro antes del modelo y sin conectar, nada lo frena — el cierre es falso y no se puede deshacer limpio — Mitigación: exigir ancestro y además que la rama tenga commits fuera de la base desde que nació (o que el sha del informe esté en `origin/develop` y no sea la base).
- En `Local`, la puerta de la Regla 4D acepta el informe de un head antiguo — `Terminar::aplicar` lee `informes_de_ultima_ronda` (`ciclo/operacion.rs:329`), que no mira el `sha`. Lo dispara que la persona empuje commits después de `review --informe` y mergee a mano. Se cierra con código que no revisó nadie, y es la Regla 4D haciendo de Disfraz — Mitigación: en `Local`, exigir el informe de `informe_del_commit` para el head que se mergeó (`origin/<rama>`).
- El filtro por `origen` está mal ordenado en `ci` — si se filtra después de calcular la ronda más alta, un informe local de ronda 5 junto a uno de CI de ronda 3 deja el máximo en 5, se filtra y queda vacío: sale `regla-4d-sin-informe` aunque haya un informe válido. Si no se filtra, el informe local tapa al de CI y se cuela — Mitigación: quitar los `origen: local` en `ci` antes de calcular el máximo, leyendo el JSON.
- Filtrar el origen por el texto del `.md` — `informes_de_ultima_ronda` devuelve solo `.md`, y el `.md` local lleva la línea «Origen: revision local» (`hallazgos/mod.rs:2093`). Es la tentación barata. Un `.md` editado o ausente (cuenta como `""`) burla el filtro — Mitigación: decidir el origen solo con el JSON (`#[serde(default)]` hace que los informes viejos sin clave cuenten como `ci`).
- `release` y la vuelta del hotfix pasan a cerrar o saltarse las puertas — si el ancestro se mete en `integrar_pr`, que es compartido (`release/mod.rs:144`, `terminar/hotfix.rs:116`), y no solo en el `integrar` de `finish`, un `develop` que ya es ancestro de `main` se da por mergeado y se rompe el criterio 2 — Mitigación: dejar el ancestro solo en `terminar::integrar` y no tocar `integrar_pr`.
- En `Local`, la tarea se queda atascada para siempre en `en-revision` — lo disparan un merge squash o rebase en la plataforma (la rama no queda como ancestro, no hay PR abierto y sale `sin-pr` en cada intento) o el borrado automático de la rama tras el merge (`origin/<rama>` no existe, `merge-base` sale con 128 y da `Error`). Es lo más frecuente en modo manual — Mitigación: un `motivo=` propio y accionable para la rama ausente y para el squash; nunca un `Error` genérico.
- Leer la configuración antes de `op.aplicar` añade un fallo nuevo — saber el modo para separar los `arreglo=` obliga a leer `config::de_base` antes del rechazo en seco. Una configuración ilegible cambia el motivo que ven los scripts y los tests de `regla-4d-sin-informe` (`tests/terminar.rs:508`, `tests/referencia.rs:337`) — Mitigación: que solo cambie el `arreglo=` y no el `motivo=`, y que un fallo de lectura caiga en el `arreglo` de `Ci`.

## Puntos sin retorno
- La transición `en-revision` -> `terminada` en la rama de estado, con `ROADMAP.md` y `## Duracion` — `tc2` no tiene una orden que la deshaga. Un cierre falso (riesgos 1 y 2) solo se arregla con un revert manual en la rama de estado.
- `merge_pr` en `Ci` — un merge en la plataforma no se deshace. Este cambio no lo toca, pero el ancestro no debe adelantarse a él cuando hay un PR abierto.

## Descartado a proposito
- `informe_del_commit` no filtra por `origen` en `review` — Hoy solo alimenta `hallazgos=` de la línea en `Local` (`revision/mod.rs:556`). Un informe de CI del mismo sha es una prueba más fuerte, no más débil, así que el daño es casi nulo. Pasa a ser riesgo si 209c lo reutiliza en la puerta de `finish` en `ci`: en ese caso el filtro va en el lector, en un solo sitio.
- Dos `finish` a la vez — `Terminar` ya converge: con la tarea ya `terminada` sale `sin-cambios`, y la escritura pasa por la transacción única.
- Muerte del proceso a mitad en `Local` — antes de escribir no se hace nada irreversible. Repetir es seguro.

## Desacuerdos previstos
- Con arquitectura — dónde va el ancestro. Mi posición: solo en `terminar::integrar` de `finish`; nunca en `integrar_pr`, que comparten `release` y el hotfix.
- Con dominio y arquitectura — si en `Local` basta con «un informe de la ronda más alta». Mi posición: no basta. Sin atar el informe al head que se mergeó, la puerta 4D de `Local` es un Disfraz.
- Con quien proponga reutilizar la línea «Origen» del `.md` para filtrar — la rechazo. El origen sale del JSON o no sale.

## Suposiciones no verificadas
- Que `review` en `Local` puede dejar una tarea `en-revision` con la rama sin commits propios — hay que mirar si `start` o `review` exigen algún commit por delante de la base.
- Que `git::traer` no hace `--prune` y que el borrado automático de ramas deja `origin/<rama>` ausente — hay que mirar `git/remoto.rs` y probar con una rama borrada en el remoto.
- Que el hotfix en `Local` (sin `revisor_id`, cosa que la lectura de la configuración prohíbe) acaba siempre en `puertas-sin-origen` por `integrar_pr` — no lo he ejecutado. Hay que confirmar si eso es de 209d o 209e o si es un hueco.
- Que la ronda de un informe local (salida de `hallazgos veredicto`) puede valer más que la de CI — hay que mirar de dónde saca `ronda` `informe_de` en `revision/mod.rs`.
- Que el enfoque es «leer el modo antes de `op.aplicar` y pasárselo a `Terminar`» — no hay un enfoque escrito, lo he supuesto a partir de los criterios.
