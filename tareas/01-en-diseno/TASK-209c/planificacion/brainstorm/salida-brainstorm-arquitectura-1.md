# Brainstorm — TASK-209c, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a371a37b691089cd6

## Enfoque
`finish` lee una sola vez el `Modo` de la base (`revision::modo(&config::de_base(g, &principal))`, en `terminar::paso` justo después de `git::traer`) y se lo pasa a dos sitios: a `Terminar`, que filtra por `origen` en la puerta 4D, y a `terminar::integrar`, que comprueba el ancestro antes que nada y en `Local` no pasa por `integrar_pr`. `integrar_pr`, la función que comparten `release` y la vuelta de hotfix, no cambia de firma ni de comportamiento.

## Piezas y limites
- `terminar::integrar` (crates/tc2/src/terminar/mod.rs:180) — se extiende, firma `+ modo: revision::Modo`. Primero mira `es_ancestro(origin/rama, origin/base)`: si es ancestro, devuelve `Ok(None)` sin conectar y sin leer el modelo. Si no lo es y el modo es `Ci`, llama a `integrar_pr` como ahora. Si es `Local`, conecta, busca el PR abierto de la rama y devuelve `esperando pr=<n>` (sin puertas y sin `merge_pr`), o `sin-pr` si no lo hay. Así la excepción de `Local` se queda en la parte de `integrar` que es solo de `finish`.
- `terminar::integrar_pr` (mod.rs:266) — no se toca. `release` (release/mod.rs:144) y el hotfix (terminar/hotfix.rs:116) siguen dando `puertas-sin-origen` cuando falta `revisor_id`. Meter el `Modo` aquí obligaría a `release` a declarar un modo que no tiene (lo descarto abajo).
- `ciclo::Terminar` (ciclo/operacion.rs:248) — se extiende con `con_modo(Modo)`, que por defecto es `Ci{origen:None}`, el mismo suelo que `revision::modo`. `aplicar` le pasa el modo a `informes_de_ultima_ronda`. `ciclo` ya importa `revision::guardar`, así que no aparece ninguna dependencia nueva ni ningún ciclo.
- `revision::guardar::informes_de_ultima_ronda` (guardar.rs:115) — se extiende con un parámetro de origen admitido. En `Ci`, los JSON con `origen: Local` se quedan fuera antes de calcular la ronda más alta. El filtro tiene que ir antes del `max`: si va después, un informe local de una ronda más alta tapa al de la CI.
- Predicado único `fn admitido(modo: Modo, o: Origen) -> bool` en `revision::guardar` — es nuevo. Busqué con `grep origen` en hallazgos/ y revision/ y no hay ningún predicado parecido: solo `InformeTarea::local()` y el `if origen == Local` del markdown (hallazgos/mod.rs:2093), y ninguno decide si un informe se acepta. Lo usan los dos lectores, para que no acaben existiendo dos reglas.
- `arreglo=` de la Regla 4D — se saca el `if regla_4d` de `paso` (mod.rs:112-121) a una función `arreglo_4d(motivo, modo, id) -> Option<String>`. Con `Ci` da `tc2 review {id}`; con `Local`, `tc2 review {id} --informe <dir>`. El texto `--informe` viene de `revision::OPCION_INFORME` y no se copia a mano. Los textos nuevos van al catálogo `i18n::catalogo::terminar`.

## Orden de construccion
1. Predicado `admitido` y parámetro de modo en `informes_de_ultima_ronda`; `Terminar::con_modo`, que por defecto se comporta igual que ahora en `Ci`. Se puede entregar solo y cubre el criterio de 209a.
2. Lectura del `Modo` en `terminar::paso` y `arreglo_4d` separado por modo y por motivo.
3. `integrar` con el ancestro primero y la rama `Local` → `esperando`.
4. Tests que pide la revisión de 209a (`aceptados_de_check`, `ronda_de_titulo`). Son solo de pruebas y no cambian la forma de nada: el detalle es del rol de testing.

## Alternativa descartada
- Pasar `Modo` a `integrar_pr` para que `release` y hotfix lo compartan: `release` no tiene ningún criterio para `Local`, y su criterio exige seguir en `puertas-sin-origen`. Meterlo ahí acopla `release` a una política de revisión de tareas y abre un hueco para que `release` se salte las puertas.
- Filtrar por `origen` en `informe_del_commit` en esta parte. Solo lo llama `review` con `Modo::Local` (revision/mod.rs:553-556). Si `Local` acepta los dos orígenes, el filtro no hace nada y no aporta. Basta con que use el mismo predicado `admitido` si el dominio decide que `Local` rechaza los informes de la CI. Si no lo decide, no se toca.

## Desacuerdos previstos
- Con riesgos — si el ancestro va antes del modelo también en `Ci`. Mi posición: sí. Una rama ya mergeada no necesita leer puertas, y así el «ya está hecho» tiene un único camino en los dos modos.
- Con riesgos/dominio — sobre la nota de 209b de filtrar `informe_del_commit`. Mi posición: no se filtra ahora, porque solo se lee en `Local`. Lo que se hace es dejar el predicado en un único sitio.
- Con testing — sobre los tests de 209a dentro de esta parte. Mi posición: caben aquí, porque son solo de pruebas y no necesitan otra pieza.

## Suposiciones no verificadas
- Que `Local` deba aceptar también los informes con `origen: Ci` (por ejemplo, si una base cambia de modo). Es una regla de dominio: lo decide la persona o el rol de dominio.
- Que `Local` sin PR y sin mergear dé `sin-pr` y no `esperando`. Habría que mirar el ADR de F1-10 (paradas locales) en docs/adr/.
- Que la reconstrucción de `Terminar` desde su anotación (ciclo/operacion.rs:537, `Terminar::con_base`) nunca llegue a la puerta 4D sin modo. `exige_red` es `true`, pero no comprobé quién usa esa ruta.
- Que el hotfix en `Local` quede fuera de alcance: con `integrar_pr` intacto sigue dando `puertas-sin-origen`. Habría que confirmarlo con el troceo de TASK-209 (partes d y e).
- Que `config::de_base` en `paso` no lea dos veces la configuración que `integrar_pr` vuelve a leer en `Ci`. Hoy la vuelve a leer por dentro: el coste es una lectura más del fichero, no se ha medido y es aceptable.
