# Brainstorm — TASK-209d, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: abf0fa1565f537744

## Comprobabilidad del enfoque
Sin enfoque previo. Sí se puede demostrar desde fuera: la línea de `finish` (resultado, `pr=`, `motivo=`), el estado en el bare, el informe `revision-ia-*.json` escrito en la rama de estado y lo que anota el doble (`pr`, `origen`). Todo eso se comprueba con Git real en `crates/tc2/tests/terminar.rs`, el adaptador contra `http_mock` y E2E `#[ignore]`.

## Pruebas que hacen falta
- Modo Ci, merge a mano (`mergear_a_mano`), sin informe de la punta mergeada y con `Apuntes` ampliado con el PR mergeado y el check en verde: `finish` da `ok` con `pr=`, deja la tarea `terminada`, guarda el informe de ese sha con origen ci y el doble anota `origen` = `revisor_id` de `develop`. Recurso: `terminar.rs` (Git real + doble). Se pone roja si se quita el guardado (no hay fichero) o si se pasa `origen` fijo o `None`.
- Mismo fixture, pero el doble da un PR mergeado cuyo head no es la punta de `origin/<rama>`, o el check sin terminar: `rechazada` o `esperando`, rama de estado intacta (`rama_estado` antes == después). Recurso: `terminar.rs`. Se pone roja si se borra la comparación head == commit mergeado (entonces cierra).
- Adaptador GitHub contra `http_mock` en `tests/plataforma.rs`: un PR cerrado sin `merged` se rechaza y uno mergeado devuelve el check de su head. Recurso: mock HTTP. Se pone roja si se quita el filtro de mergeado. No repetir el filtro por App ni la paginación: ya los asevera `leer_revision_filtra_por_origen_y_pagina` (línea 1034).
- GitLab, en el mismo test de `tests/plataforma.rs` (línea 1132, la que comprueba `no-soportada`): la operación nueva da `rechazada motivo=no-soportada`, y `finish` en Ci sobre GitLab rechaza sin escribir, nunca `error` ni cierre. Se pone roja si el valor por defecto devuelve `Ok`.
- E2E GitHub `#[ignore]`: ampliar `revision_ia_publica_el_veredicto_y_review_lo_lee` (`plataforma_e2e.rs:773`), que ya gasta cuota IA. Tras su `leer_revision`, mergear con el token de la persona y leer el PR mergeado, que debe dar el mismo `sha` y el mismo `titulo`. Un E2E nuevo pagaría la revisión IA otra vez.
- E2E GitLab `#[ignore]` en `plataforma_gitlab_e2e.rs` con la cuenta de servicio: MR mergeado de verdad, la operación sale `no-soportada`. Es de poco valor; ver «Desacuerdos previstos».

## Lo que se rompe de lo existente
- `finish_con_el_merge_ya_hecho_termina_sin_mergear` (T5b, `Apuntes::default`, con informe de la cabeza): debe seguir igual si solo se lee el check cuando falta el informe del commit mergeado. Si el diseño lo lee siempre, cambia, y eso no es legítimo: es la red de "con informe no se conecta para leer".
- `finish_sin_informe_rechaza_sin_merge` (con `Nada`, sin merge): tiene que seguir rechazando antes de conectar. Si el chequeo 4D se mueve detrás de conectar, salta el `panic!` de `Nada`, y eso sería una regresión, no un cambio de expectativa.
- `Parcial` y `Doble` en `tests/comun/plataforma.rs`: hay que añadir el método nuevo con un valor por defecto que haga `panic!`, para que `Nada` siga sirviendo de guardia. Es legítimo: es la ampliación del puerto.

## No cubierto a proposito
- `lote::fin` con el suelo `Ci{origen:None}` (MEN-2 de 209c): queda fuera de esta parte, salvo que el diseño haga que el lote lea el modo.
- La carrera real "el check termina después del merge": solo se cubre su efecto con el doble (`esperando`). Reproducir los tiempos reales en un E2E sería frágil y pagaría cuota IA.
- Squash o rebase a mano en Ci: el rol de riesgos dirá qué se espera; probarlo con Git real sale barato si hace falta, pero no es de este criterio.

## Coste de mantenimiento
Cada operación nueva del puerto toca el trait, `Parcial`, `Doble`, dos adaptadores y el mock. Además, si la lectura del PR mergeado duplica el parseo y la validación título/anotaciones de `leer_revision` (`github.rs:915-969`), el próximo cambio de formato del check habrá que hacerlo en dos sitios.

## Desacuerdos previstos
- Con el criterio de aceptación y con dominio — el E2E en GitLab: GitLab no publica `revision-ia` (`i18n/catalogo/plataforma.rs:354`), así que un E2E allí solo prueba `no-soportada` contra la red real. Pido que Carlos decida si eso basta o si se cambia la redacción del criterio.
- Con arquitectura — si propone una operación nueva separada que copia la lectura del check: la rechazo. Prefiero una función común con `leer_revision`, de modo que la validación ya probada (`github.rs:1419`) cubra los dos caminos.
- Con el presupuesto de 1 a 3 tests por criterio: propongo 4 sin red más 2 ampliaciones E2E, porque el único criterio junta tres capas (finish, adaptador GitHub y GitLab).

## Suposiciones no verificadas
- Que los métodos por defecto de `Parcial` hacen `panic!` (lo deduzco de que `Nada` tiene un `impl` vacío y de la función `inesperada`): mirar `tests/comun/plataforma.rs:1-58`.
- Que `PrApi` y `http_mock` pueden servir un PR con `merged`/`merged_at`: mirar los structs de `github.rs` y los fixtures del mock.
- Que el informe se guarda como `revision-ia-<sha12>.json` (lo deduzco de `metricas/fila.rs:537`): mirar `revision/guardar.rs`.
- Que el E2E de la línea 773 deja el PR abierto, de forma que se puede mergear antes de limpiar: leer su cuerpo hasta la línea 940.
- Que el modo Ci, en `finish` con el merge ya hecho, no comprueba hoy el informe del commit mergeado (lo leo en `terminar/mod.rs:165-178`, donde solo `Integrado::Commit` vuelve a pasar por `en_seco`): confirmarlo con una ejecución.
