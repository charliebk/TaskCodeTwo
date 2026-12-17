# Plan — TASK-209c: finish con la rama ya mergeada (parte c de TASK-209)

(Lo consolida el agente unificador a partir de 3 roles de brainstorm lanzados en paralelo: arquitectura,
riesgos, testing. Se lanzaron 3 porque la complejidad declarada (alta) gana a la heuristica (simple, 2 puntos).
Los desacuerdos se senalan, no se promedian. Este plan no vale hasta que una persona lo apruebe con `taskctl approve`.)

## Enfoque propuesto

Duracion estimada: 110 min (de la rama abierta al cierre con merge; senales: ~6 ficheros de codigo (terminar/mod.rs, ciclo/operacion.rs, revision/guardar.rs, i18n, hallazgos/mod.rs, orden.rs) + tests/terminar.rs, 3 capas (git, ciclo, revision), 3 criterios, revision por pares)
- (arquitectura) `finish` lee el `Modo` de la base una vez en `terminar::paso`, tras `git::traer`, y lo pasa a `Terminar::con_modo` y a `terminar::integrar`.
- (arquitectura) Orden: 1) predicado `admitido(modo, origen)` + filtro en `informes_de_ultima_ronda` antes del `max`; 2) `arreglo_4d` por modo; 3) `integrar` con ancestro primero y `Local` -> `esperando pr=`/`sin-pr`; 4) tests de 209a.
- (arquitectura, riesgos, testing) `integrar_pr` no cambia: `release` y hotfix siguen en `puertas-sin-origen`.

## Troceo propuesto (no aplicado: TASK-209c ya es una parte y no se vuelve a trocear)

- 209c1 (~50 min): pasos 1, 2 y 4 de arquitectura — filtro por origen, `arreglo=` por modo, tests de `aceptados_de_check` y `no-casa`. Cubre el criterio 3 y la mitad 4D del 2; se entrega sola (arquitectura).
- 209c2 (~60 min): paso 3 — ancestro antes del modelo, `Local` -> `esperando`, test de `release`, y lo que se decida abajo sobre head mergeado, squash y rama borrada. Cubre el criterio 1 y la mitad `release` del 2.

## Reutilizacion (Regla 4D)

- `git::es_ancestro` — git/mod.rs:151, ya usado en `integrar` (terminar/mod.rs:189) — se reordena, no se duplica (arquitectura).
- `revision::OPCION_INFORME` — revision/mod.rs:100 — texto `--informe` del `arreglo=` en `Local`, sin copiarlo (arquitectura; comprobado por el unificador con grep).
- `git::contiene` — git/mod.rs:172 — si gana la opcion de riesgos "sha del informe en origin/develop", se usa este y no un helper nuevo (hallado por el unificador al buscar usos de `es_ancestro`; ningun rol lo nombro).
- Nuevo: `admitido(modo, origen)` en revision::guardar y `arreglo_4d` — no hay predicado de aceptacion por origen: solo `InformeTarea::local()` y el `if` del markdown en hallazgos/mod.rs:2093 (arquitectura). Hueco 4D: la busqueda de arquitectura fue solo en hallazgos/ y revision/; el `match` de modo ya se repite en review, auto, lote (testing) y no se nombra cada sitio.

## Desacuerdos entre roles, y como se resuelven

- Puerta 4D en `Local`: ronda mas alta o informe del head mergeado — arquitectura: ronda mas alta filtrada por `admitido`, `informe_del_commit` no se toca / riesgos: sin atar el informe a `origin/<rama>` (via `informe_del_commit`) la puerta es un Disfraz y el cierre es irreversible — gana riesgos como recomendacion, pero sube a decision humana: amplia el criterio 1 y arquitectura no respondio al argumento del sha (su descarte trata de filtrar origen en `review`, no de atar el sha).
- Rama sin commits propios — riesgos: `--is-ancestor` da 0 y cierra en falso; exigir ademas commits propios o sha del informe en develop y distinto de la base / arquitectura: ancestro -> `Ok(None)` sin mas — gana riesgos en el fondo (cierre falso sin vuelta atras), con la forma a decidir por la persona; queda ligado a la decision anterior.
- Squash/rebase y rama borrada en `Local` — riesgos: `motivo=` propio y accionable, nunca `Error` generico ni `sin-pr` eterno / arquitectura: `sin-pr` si no hay PR, sin caso de rama ausente — gana riesgos: el diseno de arquitectura deja `Error` por `merge-base` 128, que ningun criterio acepta como cierre.
- Origen del informe en el filtro — riesgos: solo del JSON, nunca de la linea "Origen" del `.md` / arquitectura: filtra "los JSON con origen Local" — coinciden; se fija el JSON como regla del plan.
- Donde va la comprobacion de origen — testing: en `Terminar::aplicar`, probable con unitario / arquitectura: lo pone ahi — coinciden; pero si gana la opcion de riesgos del sha, hace falta Git y la prueba pasa a integracion: testing pierde parte de lo que pide.
- Ancestro dentro de `integrar_pr` — los tres lo rechazan; desacuerdo previsto que no se produjo. No es alarma: hay desacuerdos reales arriba.

## Riesgos aceptados y que los contiene

- Filtro despues del `max`: un local de ronda 5 tapa o vacia el de CI de ronda 3 — riesgos y arquitectura — filtrar antes del `max`, test con las dos rondas.
- Leer config antes de `op.aplicar` cambia el `motivo=` si la config es ilegible — riesgos — solo cambia `arreglo=`; un fallo de lectura cae en el `arreglo` de `Ci`.
- `Apuntes` no hace `panic!` en `estado_puertas`: pruebas de "sin puertas" en verde en falso — testing — aseverar `modelos`/`merges` vacios, no solo el resultado.
- Cinco `match` sobre el modo sin aviso del compilador si se usa `==` — testing — `match` exhaustivo en `arreglo_4d` y `admitido`.
- Sin cubrir: hotfix en `Local` (sigue en `puertas-sin-origen`) — arquitectura y riesgos lo dejan fuera — confirmar que es de 209d/209e antes de aprobar.
- Suposicion no verificada: que `Local` acepte informes `origen: ci` — arquitectura (riesgos: un CI del mismo sha es prueba mas fuerte) — decision humana.
- Suposicion no verificada: `Local` sin PR y sin mergear da `sin-pr` y no `esperando` — arquitectura — mirar el ADR de F1-10 en docs/adr/.
- Suposicion no verificada: `git::traer` sin `--prune` y `review` en `Local` sin exigir commits por delante — riesgos — mirar git/remoto.rs y `start`/`review`.
- Suposicion no verificada: la reconstruccion de `Terminar` desde anotacion (operacion.rs:537) no llega a la puerta 4D sin modo — arquitectura — buscar quien usa esa ruta.
- Suposicion no verificada: tests/terminar.rs no es el binario lento; `guardar_informe_verde` admite `origen` — testing — medir `cargo test --test terminar` y leer tests/comun.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; el criterio 3 lleva 3 porque trae tres cosas distintas de la revision de 209a):
- C1: `finish` en `Local` con rama mergeada da `ok`, `terminada`, sin `pr=` y `conectar` con `panic!` — Git real, calco de `finish_con_el_merge_ya_hecho_termina_sin_mergear` con `CONFIG_LOCAL` y `Nada` — rojo si el ancestro queda despues de `modelo_de_base` — testing.
- C1: `finish` en `Local` con PR abierto da `esperando pr=`, rama de estado igual, `modelos` y `merges` vacios — Git real + `Apuntes` — rojo si `Local` pasa por `estado_puertas` — testing.
- C1 (si se aprueba la opcion de riesgos): rama sin commits propios o informe de un head anterior no cierra — Git real — rojo si se vuelve a la ronda mas alta sin sha — riesgos.
- C2: `release` con `CONFIG_LOCAL` sigue en `rechazada motivo=puertas-sin-origen` con `Nada` — Git real — rojo si el atajo entra en `integrar_pr`; hoy no hay test que lo fije — testing.
- C2: `arreglo=` de `regla-4d-sin-informe` con `--informe` en `Local` y `tc2 review TASK-NNN` en `Ci` — unitario de `arreglo_4d` + asercion en C1 — rojo al cambiar las ramas del `match` o dejar el `format!` fijo — testing; `finish_sin_informe_rechaza_sin_merge` queda como mitad `Ci` sin relajar.
- C3: 4D en `Terminar::aplicar`, base `ci`, ronda mas alta `origen: local` (y CI en ronda menor) rechaza; en `Local` acepta — unitario con `con_informes` ampliado — rojo al quitar el filtro o moverlo tras el `max` — testing y riesgos.
- C3: `aceptados_de_check` sin `evidencia.test` da `Err(CheckInvalido::Aceptado)`; `leer_salida_veredicto` sin `ronda=` da `Err("no-casa")` — unitarios en hallazgos/mod.rs y orden.rs con `tempdir` — rojo al borrar mod.rs:1632 u orden.rs:478 — testing.

## Lo que necesita decision de una persona

- Puerta 4D de `finish` en `Local`: ronda mas alta (arquitectura) o informe del head mergeado con `informe_del_commit`, y no la base (riesgos) — recomendado: riesgos; el cierre falso no se deshace con `tc2` y amplia C1 en una prueba.
- Squash/rebase y rama borrada en `Local`: `motivo=` propio accionable sin cerrar (riesgos) o dejar `sin-pr`/`Error` (arquitectura) — recomendado: motivo propio, sin cierre automatico.
- Si `Local` acepta informes `origen: ci` — regla de dominio que ningun rol decide — recomendado: aceptarlos (riesgos: prueba mas fuerte), con el mismo `admitido`.
- Trocear en 209c1/209c2 (110 min > 60) o hacerla de una vez — recomendado: trocear; y aprobar el plan entero con `taskctl approve`, sin implementar antes.

## Decidido por la persona

- Carlos (2026-12-17): puerta 4D en `Local` atada al head mergeado: `finish` exige el informe de `informe_del_commit` para el commit que se mergeo, que ese commit este en `origin/<base>` y que no sea la propia base (cubre la rama sin commits propios y el push tras la revision). Va en la prueba del criterio 1.
- Carlos (2026-12-17): squash/rebase y rama borrada en `Local`: `finish` para con un `motivo=` propio y accionable; nunca cierra solo ni da `Error` generico.
- Carlos (2026-12-17): en `Local` tambien vale un informe con `origen: ci` del mismo commit (mismo predicado `admitido`); en `ci` los `origen: local` se rechazan, filtrados antes del `max`.
- Carlos (2026-12-17): se aprueba entera, sin trocear. Motivo para no trocear mas: TASK-209c ya es una parte de TASK-209 y `taskctl trocear` no permite volver a trocear una parte; Carlos eligio aprobarla entera (110 min) frente a sacar c2 a una tarea nueva.

