# Plan — TASK-066: F9-4 Suite E2E del flujo con dos personas a la vez

(Lo consolida el agente unificador a partir de 4 roles de brainstorm lanzados en paralelo
—arquitectura, riesgos, testing, dominio—; 4 porque la heuristica da «critica» por 15 dependencias.
Los desacuerdos se senalan, no se promedian. El titulo dice «dos»; el objetivo dice «tres» y manda (dominio).)

## Enfoque propuesto

Duracion estimada: 35 min (parte a del troceo; la tarea entera estimaba 165 min)
- Se crea `crates/tc2/tests/equipo.rs`: un recorrido acumulado con tres clones (ana 1001, beto 1002, carla 1003) del mismo bare via el ssh falso de `comun/remoto.rs` (arquitectura).
- Se extiende `comun` con `a_la_vez(n, Fn)` y `PERSONAS_TRES` + `Fixture::equipo`, migrando los sitios que hoy copian el patron (arquitectura).
- Se extienden `plataforma_e2e.rs` y `plataforma_gitlab_e2e.rs` con tests `#[ignore]` contra la plataforma real (arquitectura, testing).
- Orden: helpers comunes sin cambio de comportamiento -> recorrido local por fases -> variantes reales `#[ignore]`.

## Troceo

### Parte a: helpers comunes
Extrae `comun::a_la_vez` (barrera de N hilos) y `Fixture::equipo` (tres clones identificados), migrando los sitios que hoy los repiten. Antes, grep de todos los `Barrier::new` de `crates/tc2/tests/` y nota de cuales se migran o se excluyen y por que.
Duracion estimada: 35 min
- [ ] `comun::a_la_vez` existe y `alta.rs`, `importar.rs` y `toma.rs` lo usan en vez de su propio `Barrier::new` (grep en `crates/tc2/tests/` sin copias sueltas salvo las excluidas con motivo)
- [ ] `Fixture::equipo` devuelve tres clones identificados (ana, beto, carla) y lo usan `toma.rs` C1 y `solape.rs::escena`
- [ ] `cargo test -p tc2 --test alta --test importar --test toma --test solape` en verde sin cambiar ninguna asercion

### Parte b: recorrido, fases de altas, toma y tablero
`crates/tc2/tests/equipo.rs` con las fases de altas a la vez, toma a la vez y comparacion del tablero de los tres clones tras cada fase.
Duracion estimada: 45 min
- [ ] `cargo test -p tc2 --test equipo`: tres altas a la vez (dos con el mismo titulo) dejan 3 IDs y 3 ramas distintas en `taskcodetwo/tareas` del bare y aviso de titulo duplicado
- [ ] Tres `start` a la vez de la misma tarea: exactamente 1 `ok` y 2 `rechazada motivo=tomada asignado=<login ganador>`; el test falla si no observa al menos un reintento o rechazo de CAS
- [ ] Tras cada fase, `board`, `status --json` y `roadmap --json` de los tres clones coinciden salvo la hora de sincronizacion, sin `fetch` del arnes, y con la rama de estado del bare

### Parte c: recorrido, fases de solape, abandono/reasignacion y merge
Extiende `equipo.rs` con solape, abandono reasignado y `finish` con puertas sobre el doble de plataforma.
Duracion estimada: 45 min
- [ ] Solape: `start` de beto avisa con `ana`, la tarea y el fichero, tanto con el mismo fichero como con otro de la misma carpeta
- [ ] Abandono: tras `liberar`/`reasignar` a carla (sin puertas traseras: `dias_sin_actividad` bajo o actividad fechada atras), carla sigue en la misma rama con los commits de ana y ana recibe `ajena` en `review`; incluye una tarea con `asignado_a` heredado
- [ ] Merge: `tc2::terminar` de T2 con check rojo en `comun::plataforma::Doble` devuelve `rechazada` y `Apuntes` no registra merge, con T1 ya mergeada

### Parte d: variantes reales `#[ignore]`
Pruebas contra GitHub y GitLab reales: tres pushes simultaneos a la rama de estado e identidad real, con sufijo unico y limpieza al arrancar.
Duracion estimada: 40 min
- [ ] `cargo test -p tc2 --test plataforma_e2e -- --ignored` y `--test plataforma_gitlab_e2e -- --ignored`: tres pushes simultaneos a la rama de estado acaban con 3 IDs distintos
- [ ] Identidad real: el `asignado_a` publicado lleva el login de la persona del token y el agente figura como agente (App 5832411)
- [ ] El `## Resultado` declara que F2-13 con tres usuarios reales de plataforma no queda probado (limite aceptado por Carlos)

## Reutilizacion (Regla 4D)
- `comun::remoto::{Fixture, preparar (remoto.rs:85), clon_github, identificar, publicado, en_target}` — `crates/tc2/tests/comun/remoto.rs` — clones, identidades en cache y lectura de lo publicado (arquitectura, testing, riesgos).
- `comun::plataforma::{Doble, Apuntes}` + `tc2::terminar` por biblioteca — patron de `tests/terminar.rs` — «merge solo con puertas» sin mock HTTP nuevo (arquitectura, testing).
- `arnes_e2e::{Cliente, sufijo}` y `Limpieza` (`plataforma_e2e.rs:160`) — E2E reales — limpieza y nombres unicos (arquitectura, riesgos).
- Nuevo: `comun::a_la_vez` y `Fixture::equipo` — el patron Barrier+spawn esta copiado 4 veces y el arranque de clones 2; una copia mas es Duplicacion (arquitectura). Hueco 4D: testing cita tambien `estado_concurrencia.rs` como sitio; antes de la parte a hay que listar con grep TODOS los `Barrier::new` de `crates/tc2/tests/` y nombrar cada uno como migrado o excluido con motivo.

## Desacuerdos entre roles, y como se resuelven
- Forma de la suite — arquitectura y riesgos: un recorrido acumulado (lo nuevo de F9-4 es el estado compartido) / testing: pruebas separadas mas un encadenado, avisando que el encadenado es fragil — gana el recorrido — los casos aislados ya existen con dos personas y rehacerlos con tres es Diluvio (arquitectura, riesgos); la fragilidad de testing se contiene con aserciones por clave (`valor()`) y fases con nombre en el mensaje de fallo.
- Alcance de la barrera comun — arquitectura: migrar 4 sitios y excluir `estado_concurrencia.rs` (barrera de fichero entre procesos, otro mecanismo) / testing: extraer tambien de `estado_concurrencia.rs` — gana arquitectura — es el unico que distingue mecanismo y da lineas; queda sujeto al grep del hueco 4D.
- Que va contra la plataforma real — arquitectura: solo pushes simultaneos, las puertas reales ya estan en `puertas_reales_contra_github` / testing: identidad real (login + agente como agente) / riesgos: parte local siempre en CI y parte real a mano, separadas y nombradas — entran los dos tests reales (cubren criterios distintos: F1-2 y F2-13) y la separacion de riesgos; no se repiten las puertas reales.
- Que vistas son «tablero» — testing: `status --json` y `roadmap` / dominio: `board`, `status` y `roadmap`, las tres — gana dominio — el criterio dice «tablero» y RR-12 dice «roadmap y status».
- Solape — testing: dos tareas sobre el mismo `src/x` / dominio: tambien ficheros distintos de la misma carpeta — gana dominio — es el caso que pide F3-11; se aserta en la misma fase, sin test nuevo.
- Abandono — arquitectura supone que `liberar`/`reasignar` desde la cache de identidad bastan / dominio: sin puertas traseras (ni frontmatter ni lanzar como agente), bajar `dias_sin_actividad` o fechar la actividad en el pasado, y mostrar que le pasa a ana (`review` -> `ajena`) — gana dominio — si no, no prueba lo que vive una persona; como se hace sin terminal queda abierto (suposicion de arquitectura).
- Evidencia de carrera real — riesgos: la suite debe observar al menos un reintento o rechazo de CAS y fallar si no lo hubo / arquitectura y testing: basta la barrera — no se decide aqui: depende de que significa «a la vez» (dominio) y sube a la persona.

## Riesgos aceptados y que los contiene
- Disfraz de E2E: verde sin que intervenga la plataforma real — riesgos — tabla criterio -> doble o real en la suite y en `## Resultado`; nada contra el doble se marca «E2E».
- Tres personas sin tres identidades reales; F2-13 se prueba con logins en cache — riesgos, dominio — limite declarado en `## Resultado`; crear cuentas es gasto (decision humana).
- «Todos ven lo mismo» con trampa si el arnes hace `git fetch` antes de `status` — riesgos — comparar sin fetch del arnes (testing: igualdad salvo la hora de sincronizacion).
- Dos `finish` a la vez con `sha` obsoleto que el doble quiza no reproduce — riesgos — se incluye; si el doble no puede, va a Suposiciones del `## Resultado` (arquitectura prohibe mock HTTP nuevo).
- Variante real que muere a medias deja ramas, PR y estado en `taskcodetwo/tareas` (punto sin retorno) — riesgos — `arnes_e2e::sufijo()` y limpieza al arrancar, no solo en `Drop`.
- Flaky en la matriz de CI (Windows, antivirus, `.lock`) — riesgos — `Fixture::en_target`, sin reintentos automaticos ni `#[ignore]` silenciosos.
- Suposicion no verificada: `tc2::terminar` acepta un worktree creado por `tc2 start` del binario — arquitectura — mirar `terminar.rs::en_revision` (l. 93).
- Suposicion no verificada: el aviso a quien tenia la tarea (F3-10) es observable, no solo una fila en `## Transiciones` — dominio, riesgos — revisar `tests/liberar.rs` y el plan de TASK-081.
- Suposicion no verificada: el bare local serializa refs como GitHub; `clon_github` admite un tercer clon; aprobador distinto del dueno (ADR F1-5) — riesgos, testing, dominio — mirar antes de la parte b.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio); el recorrido es un `#[test]` pesado en `equipo.rs` con fases asertadas por separado:
- C1 «Ningun ID, rama ni tarea pisada» -> fase altas: `cargo test -p tc2 --test equipo`; 3 IDs y 3 ramas distintas en `taskcodetwo/tareas` del bare (`f.publicado`) y aviso de titulo duplicado — bare local — mutacion: `alta::siguiente_id` ignora `ocupados` o no reintenta el push rechazado — testing. PESADO.
- C1 -> fase toma: exactamente 1 `ok` y 2 `rechazada motivo=tomada asignado=<login ganador>`; `asignado_a` del bare es el ganador y solo el tiene rama — bare local — mutacion: publicar sin lease -> dos `ok` (si no la pone roja con 3 y si `toma::c1` ya, sobra; testing) — testing, dominio. PESADO.
- C1 -> fase abandono: carla sigue en la misma rama con los commits de ana y ana recibe `ajena` en `review` — bare local — mutacion: `liberar`/`reasignar` borra o recrea la rama — testing, dominio. PESADO.
- C2 «Tablero correcto y todos ven lo mismo» -> tras cada fase, `board`, `status --json` y `roadmap --json` de los tres clones iguales salvo la hora de sincronizacion, sin fetch del arnes, e iguales a la rama de estado del bare — mutacion: `status` lee la rama local sin traerla — testing, riesgos, dominio. PESADO (va dentro del recorrido).
- C3 «Merge solo con puertas» -> fase merge: `tc2::terminar` de T2 con check rojo en `comun::plataforma::Doble` devuelve `rechazada` y `Apuntes` no registra merge, con T1 ya mergeada — doble — mutacion: saltarse la comprobacion de checks — testing. Ligero salvo por los clones.
- C4 «Cumple F9-4» -> fase solape (mismo fichero y misma carpeta, aviso con `ana`, `T1` y fichero) + `#[ignore]` tres pushes simultaneos a la rama de estado en GitHub y GitLab — bare local y plataforma real — mutacion: el solape no lee ramas en curso / push sin CAS — testing, dominio, arquitectura. PESADO (real).
- C4 -> `#[ignore]` identidad real: login de la persona publicado y el agente figura como agente (`TC2_E2E_REPO`, `TC2_E2E_APP_ID`) — GitHub real — mutacion: `quien` toma texto libre — testing. PESADO (real).

## Lo que necesita decision de una persona
Decisiones tomadas por Carlos el 2026-12-12 (fase de diseno):
- Identidades: **se declara el limite**. Tres personas simuladas (ana, beto, carla) contra el bare local; la identidad real solo con el token de persona y la App 5832411 (parte d). El `## Resultado` dice que F2-13 con tres usuarios reales de plataforma no queda probado.
- Carrera: **se exige evidencia**. La suite falla si en las altas y la toma simultaneas no observa al menos un reintento o rechazo de CAS (riesgos gana).
- CI: **`equipo.rs` corre siempre en la CI**; las pruebas contra GitHub/GitLab reales van `#[ignore]` con sufijo unico y limpieza al arrancar; se aceptan IDs y commits de estado irreversibles en el repo real de pruebas.
- Troceo: **se trocea en las 4 partes (a-d) sin renombrar**; titulo y rama siguen diciendo «dos» y la divergencia con el objetivo (tres personas) queda anotada aqui.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-12: TASK-066a, TASK-066b, TASK-066c, TASK-066d, todas en la misma rama. Este plan es el de TASK-066a; las demas partes se planifican al empezarlas.
