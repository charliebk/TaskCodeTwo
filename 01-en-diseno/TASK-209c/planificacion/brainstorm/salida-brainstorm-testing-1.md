# Brainstorm — TASK-209c, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: a9c6179885a774af8

## Comprobabilidad del enfoque
Sin enfoque previo. Los tres criterios se pueden comprobar desde fuera con la línea de `finish`/`release` (`resultado`, `motivo=`, `arreglo=`, `pr=`), con la rama de estado del bare y con los apuntes del doble `Apuntes`/`Nada` (crates/tc2/tests/comun/plataforma.rs). La parte de la Regla 4D y de los dos lectores del check se puede probar con unitarios, y solo el ancestro necesita Git real.

## Pruebas que hacen falta
- `finish` en `Local`, con la rama ya mergeada en `origin/develop`, da `ok`, la tarea queda `terminada` y no hay `pr=` — contra Git real (tests/terminar.rs, calcado de `finish_con_el_merge_ya_hecho_termina_sin_mergear` pero con `CONFIG_LOCAL` y `Nada`) — se pone roja si se deja la comprobación del ancestro después de `modelo_de_base`: hoy sale `puertas-sin-origen` (terminar/mod.rs:274-288).
- `finish` en `Local`, con el PR abierto y sin mergear, da `esperando` con `pr=`, deja la rama de estado igual y no pide modelos ni merges (`modelos` y `merges` del doble vacíos) — Git real y `Apuntes` — se pone roja si `Local` pasa a `estado_puertas`: ojo, `Apuntes` no hace `panic!` ahí (devuelve `Error`), así que hay que aseverar `modelos` vacío, no solo el resultado.
- `release` con `CONFIG_LOCAL` (sin `revisor_id`) sigue en `rechazada motivo=puertas-sin-origen` con `Nada` — Git real — se pone roja si el atajo del ancestro o del modo `Local` se mete en `integrar_pr`, que comparten `finish` y `release`, en vez de en `terminar::integrar`. Hoy no hay ningún test de `release` que lo fije (verificado con grep).
- La Regla 4D de `Terminar::aplicar`, con la base en `ci` y el informe de la ronda más alta con `origen: local`, da rechazo con su motivo; con `Local` y el mismo informe, acepta — unitario en ciclo/operacion.rs, con el helper `con_informes` ampliado para escribir `origen` — se pone roja al quitar el filtro por `origen`. Hoy `informes_de_ultima_ronda` solo devuelve los `.md` y no mira el origen (revision/guardar.rs:115).
- El `arreglo=` de `regla-4d-sin-informe` es distinto en `Local` (con `--informe`) y en `Ci` (`tc2 review TASK-NNN`) — unitario si la elección es una función pura del `Modo`, más una aserción en el test de `finish` en `Local` — se pone roja al cambiar las ramas del `match` o al dejar el `format!` fijo de terminar/mod.rs:118.
- `aceptados_de_check` con un `raw_details` sin `evidencia.test` da `Err(CheckInvalido::Aceptado)`, y `leer_salida_veredicto` con un `incompleta` sin anotaciones y un título sin `ronda=` da `Err("no-casa")` — unitarios en hallazgos/mod.rs y en orden.rs, el segundo con `tempdir` — se ponen rojas al borrar mod.rs:1632 o orden.rs:478, respectivamente.

## Lo que se rompe de lo existente
- `finish_sin_informe_rechaza_sin_merge` (tests/terminar.rs:499) — sigue con `arreglo=tc2 review TASK-001`, pero solo porque `repo()` sube `CONFIG_REVISOR` (Ci) — es legítimo, y pasa a ser la mitad `Ci` de la distinción: no hay que relajarlo.
- `finish_sin_pr_ni_merge_o_sin_origen_rechaza_sin_escribir` (:416) — en `Ci` sin `revisor_id` y con la rama sin mergear tiene que seguir en `puertas-sin-origen` — si el ancestro se comprueba antes, sigue en verde solo porque la rama no está mergeada: hay que dejarlo dicho en su comentario.
- `terminar_exige_regla_4d` (operacion.rs:867) — si `Terminar` recibe el modo, cambia cómo se construye — es legítimo siempre que sus casos sigan iguales.

## No cubierto a proposito
- Que `conectar` no se llame literalmente — `Nada` solo detecta operaciones, no la conexión, y `lanzar_como` siempre conecta. Basta con un `conectar` que haga `panic!` en ese único test, y no compensa tocar el arnés común para todos.
- El informe `ci` con la base en `Local` — no lo piden los criterios; lo deja abierto el rol de riesgos y dominio.

## Coste de mantenimiento
Lo que va a doler es que `modo_de` se consulta en `review`, `auto`, `lote` y ahora en `finish`, y además en `Terminar`: un tercer modo obligaría a tocar cinco `match` sin que el compilador avise si se usa `==` en vez de un `match` exhaustivo. Y la plataforma doble `Apuntes`, que no hace `panic!` en `estado_puertas`, hará que pasen en verde pruebas de «sin puertas» si alguien solo asevera el resultado.

## Desacuerdos previstos
- Con arquitectura — si pone el atajo `Local`/ancestro dentro de `integrar_pr` — me opongo: rompe el criterio de `release` y solo lo detecta un test que hoy no existe.
- Con arquitectura — si la comprobación del origen en la 4D se hace en `terminar` (con Git) y no en `Terminar::aplicar` — prefiero `aplicar`: se prueba con un unitario sin Git, y lo otro solo con un test de integración.

## Suposiciones no verificadas
- Que el binario de tests/terminar.rs no sea el lento de ~8 min (el lento es el del lote) — mirar los tiempos de `cargo test --test terminar`.
- Que no exista ya un unitario que fije `no-casa` sin ronda en `leer_salida_veredicto` — el grep no encontró llamadas en los tests de orden.rs, pero no he leído el módulo de tests entero.
- Que `guardar_informe_verde` de los fixtures sirva para escribir un informe `origen: local` — leer tests/comun para ver si acepta el origen.
- Que en `Local` con PR abierto haya que conectar para ver el PR — lo decide arquitectura; si no se conecta, la segunda prueba cambia de forma.
