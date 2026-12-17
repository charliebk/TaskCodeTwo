# Plan — TASK-208: el lote se repite sin fin si una correccion no deja commit

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 90 min (de la rama abierta al cierre con merge; senales: fix de complejidad declarada simple pero que cruza tres ficheros de `lote/` y un formato persistido, el diario `lotes/<nombre>.yml`; el test de integracion necesita un doble nuevo en el `Bucle` de `tests/lote.rs`; un motivo nuevo en la lista cerrada de `efecto`; una ronda de revision)

**Donde esta el bucle (verificado).** `tc2 auto` no guarda estado. Tras `review`, `tras_review` (`crates/tc2/src/auto/mod.rs:435-437`) devuelve `Delegado::Correccion` cada vez que la revision sale con `hallazgos=rojo`. Si el agente no hace commit, la siguiente llamada revisa el mismo head, con la misma ronda y el mismo `sha`, y vuelve a salir `delegar=correccion`. `auto` no distingue «primera correccion pedida sobre S» de «ya la pedi sobre S y no hubo commit». El lote si guarda estado, en su diario de eventos de la rama de estado: ahi va el cambio, y `auto` no se toca.

**Forma.** El lote anota en su diario cada correccion que delega, con el sha revisado. Si `auto` vuelve a pedir la misma correccion sobre ese mismo sha, el lote la convierte en una parada de tarea con un motivo propio, que entra por el punto unico de decision que ya existe (`apartar_o_parar`): aparta la tarea y sus dependientes y el lote sigue.

Orden de construccion:
1. `crates/tc2/src/lote/diario.rs`: constante de evento `CORRECCION = "correccion"` con `id` y `sha`, y `Diario::correcciones()` sobre el `de_clase` privado, igual que `integradas()`. El esquema de `Evento` no cambia (ya tiene `id` y `sha`), y `Anotar` ya evita repetir un evento igual al ultimo de su clase e id.
2. `crates/tc2/src/lote/paso.rs`: funcion pura `correccion_sin_commit(linea_auto: &Informe, previa: Option<&str>) -> bool`, verdadera si la linea trae `delegar=correccion` y su `sha` coincide con la ultima correccion anotada de esa tarea. En `efecto`, el brazo `"correccion-sin-commit" => Efecto::Apartar("correccion-sin-commit")`.
3. `crates/tc2/src/lote/mod.rs`, en `Lote::tarea` (linea 906): antes de `paso::tras_auto` se consulta `correccion_sin_commit` con la ultima `correccion` del diario para ese `id`.
   - Si es verdadera, se construye la misma linea `etapa=parar motivo=correccion-sin-commit` que hoy sale de `TrasAuto::Parar`, y `apartar_o_parar` (linea 812) la aparta sin codigo de apartado nuevo.
   - Si es falsa y la linea delega una correccion, se anota el evento `correccion` con `self.anotar` y la linea pasa tal cual.
4. Tests (plan de pruebas).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `paso::efecto` (`lote/paso.rs:84`): lista cerrada de motivos que apartan; se anade un brazo, no otro clasificador.
- `Lote::apartar_o_parar` (`lote/mod.rs:812`): apartado con cascada (`planificar::arrastrar`) en una transaccion; se reutiliza entero metiendole una linea `etapa=parar`.
- `Lote::anotar`, `Anotar` y `Evento::nuevo(..).de(id)` con `sha` (`lote/diario.rs`): el mismo camino de escritura que `integrada`, con su CAS y su control de repetidos.
- `Diario::de_clase` (privado, `diario.rs:163`): base de `correcciones()`, como `integradas()` y `apartadas()`. El cierre `instante` de `mod.rs:415` busca la primera aparicion y es local: no sirve.
- La clave `sha` de la linea de `auto`, que `Ctx::review` ya copia de `review` (`auto/mod.rs:389`); sin llamada nueva a git.
- Tests: el `Bucle` de `tests/lote.rs` (lineas 272-387), `rojo` y `rojas`, y la lectura del diario de `rojo_aparta_con_dependientes_y_sigue`.
- Nuevo: el evento `correccion` (no hay hecho persistido de «correccion delegada»); la funcion pura `correccion_sin_commit` (cambiar la firma de `tras_auto` tocaria sus ocho llamadas de test sin ganar nada); un campo del doble para «tareas cuya correccion no hace commit».

## Lo que el rol no cubrio

- Riesgos sin revisar: linea de `delegar=correccion` sin `sha`; `--reanudar` despues de apartar; fallo al escribir el diario a mitad; commit sin empujar (se supone cubierto porque `review` empuja lo nuevo, sin verificar).
- Dominio sin revisar: apartar o parar el lote; el nombre `correccion-sin-commit`; si basta una repeticion o se tolera N.
- Testing: el plan de pruebas es del rol de arquitectura, sin contraste de un rol de testing.
- `tc2 auto` suelto: el objetivo dice «el lote (o auto)», el criterio solo exige el lote.

## Riesgos aceptados y que los contiene

- Linea de correccion sin `sha`: la funcion daria falso y el bucle volveria a ser posible. Propuesta: cerrar en fallo (parada de tarea con el mismo motivo).
- Nueva clase de evento en el diario: quien lee filtra por clase (`informe.rs:65` y `263-266`, `mod.rs:419` y `1060`) y `deny_unknown_fields` solo afecta a campos; lo contiene el test de ida y vuelta de `diario.rs`.
- `tc2 auto` suelto puede seguir repitiendo: lo contiene la persona o la skill que lo llama.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

Criterio unico (sin repetir la correccion con el sha igual; apartar con motivo propio), 3 tests:
1. Unitario en `lote/paso.rs`, `correccion_sin_commit_y_su_efecto`: mismo sha y `delegar=correccion` da verdadero; sha distinto, sin previo o `delegar=implementacion` da falso; `efecto("correccion-sin-commit") == Apartar(..)`. Mutaciones: `==` por `!=`, quitar la condicion de `delegar=correccion`, borrar el brazo de `efecto`.
2. Integracion en `tests/lote.rs`, `correccion_sin_commit_aparta_y_sigue`: lote de dos tareas (TASK-002 depende de TASK-001), TASK-001 siempre en rojo y su correccion sin commit (campo nuevo del doble; tope de rondas mayor que 1). Asevera una sola linea `etapa=apartar motivo=correccion-sin-commit apartadas=TASK-001,TASK-002`, una sola `delegar=correccion` de TASK-001, el `apartada` con ese motivo en el diario y el fin antes de `maximo`. Mutaciones: no anotar el evento, no consultar el diario antes de `tras_auto`.
3. Integracion, `correccion_con_commit_no_aparta`: el `Bucle` normal integra sin `apartada`. Mutacion: comparar con la primera correccion anotada en vez de la ultima, o apartar ante cualquier repeticion sin mirar el sha.

Ninguno pesado.

## Lo que necesita decision de una persona

- Apartar la tarea (recomendado, como `tope-de-rondas` en la D6 de F1-16) o parar el lote.
- Linea de correccion sin `sha`: cerrar en fallo (recomendado).
- `tc2 auto` suelto fuera de esta tarea (recomendado: su falta de estado es la decision D2 de TASK-039).
- Pasa de 60 min: trocear o aprobar entera.

## Troceo

### Parte a: evento `correccion` en el diario y funcion pura
`diario.rs` (`CORRECCION`, `correcciones()`), `paso.rs` (`correccion_sin_commit` y el brazo de `efecto`) y el test unitario 1. Unos 45 min.

### Parte b: el lote consulta el diario y aparta
`Lote::tarea` anota y consulta antes de `tras_auto`, el campo del doble y los tests 2 y 3 de `tests/lote.rs`. Unos 45 min.

## Decidido por la persona

Carlos, 2026-12-17:
- Una correccion repetida sobre el mismo sha aparta la tarea y sus dependientes con motivo `correccion-sin-commit` y el lote sigue (como `tope-de-rondas`).
- Linea de correccion sin `sha`: se cierra en fallo, se aparta con el mismo motivo (con su test).
- `tc2 auto` suelto queda fuera de esta tarea.
- Aprobada entera. Motivo para no trocear mas: es un fix pequeno y cohesionado (un evento, una funcion pura y su uso en `Lote::tarea`); trocearlo duplica el ciclo de revision y cierre para muy poco codigo.
