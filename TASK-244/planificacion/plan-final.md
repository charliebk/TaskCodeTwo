# Plan — TASK-244: F11-9a Bandeja Pendiente de ti en tc2 panel --json

> Parte a de la TASK-223, troceada por la regla de una hora. Es el plan unificado de la TASK-223; a esta tarea le toca SOLO la «Parte a»: `pendiente_de_ti` en `panel/datos.rs` reutilizando `auto::fase::Paso::Puerta`, contrato v1 aditivo y el test de la bandeja. Nada de POST, confirmacion, subprocesos ni `servidor.rs`. Las partes b y c son las TASK-245 y 246 y esperan decisiones de Carlos.

Duracion estimada de esta parte: 60 min (la linea de abajo es la de la tarea entera).

## Enfoque propuesto
Duracion estimada: 270 min (de la rama abierta al cierre con merge; senales: 2 ficheros nuevos y 3 extendidos en panel/, capas HTTP+confirmacion del SO+subproceso+ADR, 4 criterios con 3 tests de seguridad)
Se lanzaron 2 roles (arquitectura, riesgos): heuristica simple = 1, el carril funcionalidad sube a 2; dominio y testing no se lanzaron.
Se extiende `panel/datos.rs` con `pendiente_de_ti` (arquitectura); se crean `panel/confirmacion.rs` (trait `Confirmador`) y `panel/accion.rs` (arquitectura).
Se extiende `servidor.rs::responder` con POST /api/v1/accion/{aprobar|cerrar} que lanza `tc2 approve|finish` como subproceso, uno por tarea (ambos roles).
Orden: bandeja -> confirmacion -> accion de una tarea -> POST y lote -> adenda al ADR de la TASK-129 (arquitectura). Nada se implementa sin `tc2 approve` de la persona.

## Reutilizacion (Regla 4D)
- `panel::datos` (datos.rs, `situacion`/`Fase`) y `auto::fase::Paso::Puerta` (auto/fase.rs:55,96; auto/mod.rs:20,459) — la bandeja; hueco 4D: ningun rol nombro `Paso::Puerta`, que ya clasifica las puertas approve/merge-pr; no se escribe un segundo clasificador.
- `servidor.rs::responder` (:409, 405 en :419), `VARIABLE_PRUEBA` (:30) y `vivo::confirmado` (vivo.rs:116) — entrada POST unica y doble de prueba (arquitectura).
- `tc2 approve|finish` como subproceso (`plan::aprobar_en` plan/mod.rs:288, `identidad::resolver` :635, `quien_ejecuta` :292) y helpers `finish<P>` de tests/terminar.rs:166 — hueco 4D: nadie nombro la funcion publica de finish.
- Nuevo: `confirmacion.rs` y `accion.rs` — en panel/ no hay POST, confirmacion ni ejecutor (arquitectura; buscado `Confirmador`/`UserConsentVerifier`: 0 usos).

## Desacuerdos entre roles, y como se resuelven
- Identidad del subproceso — arquitectura: hereda `TC2_TOKEN_PERSONA` y la clave del entorno del panel / riesgos: el panel no cachea ni hereda la identidad, se resuelve por accion y se rechaza `agente` — gana riesgos — el panel vive horas y lo alcanza cualquier proceso del usuario; de donde sale entonces el token va a decision humana.
- Peticion bloqueante o trabajo asincrono — arquitectura: sin estado, POST que corre N subprocesos y responde por tarea / riesgos: id de trabajo con estado consultable — gana riesgos — las esperas leidas son 5 s/10 s y finish espera CI y merge queue (terminar.rs:262,1246); el estado vive en memoria, no se persiste.
- Que liga la confirmacion — arquitectura: nonce por lote, `pedir(verbo, &[id])` / riesgos: ids + version/sha del plan visto, revalidado antes de ejecutar — gana riesgos — sin version la bandeja obsoleta (TOCTOU) aprueba un plan que la persona no vio.
- Panel vivo reutilizado — arquitectura: un solo servidor, se extiende `responder` / riesgos: un panel arrancado en `MODO_LECTURA` y reutilizado via `confirmado` no hereda la escritura — gana riesgos como restriccion; no contradice el servidor unico.
- Fallo a mitad del lote — arquitectura: parar en el primer fallo, sin rollback / riesgos: informe ok/fallo/no tocada y reintento que reconoce lo hecho — compatibles, no es desacuerdo: se para en el primer fallo y se informa por tarea.
- Defensa CSRF como prueba de persona — arquitectura lo preveia como choque; riesgos coincide en que token/cookie/Origin no prueban a la persona — sin desacuerdo; Origin obligatorio en POST lo piden los dos.

## Riesgos aceptados y que los contiene
- Confirmacion imitable: el agente lee el token de `panel.json` y curl no manda Origin — riesgos — factor fuera de banda del SO + Origin exigido en POST + nonce ligado a ids/versiones.
- Dos escrituras a la vez sobre la rama de estado (64 hilos, dos pestanas) — riesgos — cerrojo de un solo escritor por tarea y global; arquitectura no lo trato.
- Punto sin retorno: merge del PR y commit firmado publicado; lote sin rollback — riesgos — confirmacion por lote con la lista exacta visible y parada en el primer fallo.
- Sin cubrir: criterio 1 "el panel muestra la bandeja" — arquitectura deja la UI de seleccion multiple a la TASK-241 — solo queda el JSON; ver decision humana.
- Sin cubrir: macOS/Linux sin Windows Hello — riesgos lo delega a dominio, que no se lanzo — sin decidir; ver decision humana.
- Sin cubrir: puntos de vista de dominio y testing (no lanzados) — aplicada solo la lista minima: criterios contrastados uno a uno en el plan de pruebas.
- Suposicion no verificada: Windows Hello invocable sin dependencias nuevas — arquitectura — Cargo.toml de tc2 no tiene crate `windows` (buscado), asi que probablemente exige una dependencia.
- Suposicion no verificada: un subproceso sin tty se clasifica como agente (identidad.rs:66,100) — arquitectura — si es asi, approve/finish rechazarian siempre desde el panel.
- Suposicion no verificada: approve y finish son idempotentes — ambos roles — finish tiene tests de converger (terminar.rs:354,581); approve sin mirar (tests/aprobar.rs).
- Suposicion no verificada: el agente puede leer `panel.json` (mismo usuario del SO) — ambos roles — mirar permisos de `vivo::escribir` (vivo.rs:74).

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; se usan 6):
- La bandeja lista exactamente las tareas en approve y merge-pr de la rama de estado — repo temporal con tareas en varias fases — quitar merge-pr del filtro — arquitectura.
- POST con token valido, Origin propio y sin confirmacion no escribe commit — servidor real en puerto libre, `Confirmador` de prueba que niega — aceptar sin pedir confirmacion — riesgos.
- POST como curl (sin Origin, con token de `panel.json`) responde 403 y la rama de estado no cambia — servidor real — volver a Origin opcional (`is_some_and`) — riesgos.
- Con identidad de agente y confirmacion concedida, approve/finish se rechazan — subproceso `tc2` real con entorno de agente — saltar `identidad::resolver` — arquitectura.
- Lote de N=3 pide una confirmacion y deja 3 commits; con fallo en la 2.a, 1 commit y 3.a "no tocada" — doble que cuenta llamadas a `pedir` — pedir por tarea o seguir tras fallo — ambos roles.
- Plan cambiado entre la bandeja y la confirmacion se rechaza — repo temporal, commit al plan antes del POST — no revalidar la version — riesgos.

## Lo que necesita decision de una persona
- Dependencia nueva para Windows Hello (crate `windows`, no esta en Cargo.toml) o un dialogo/tty del SO sin dependencias — la restriccion de la persona exige decidirlo; ningun rol midio si el sustituto es inimitable para el agente.
- De donde saca el subproceso `TC2_TOKEN_PERSONA` y la clave si el panel no puede heredarlos (gana riesgos) — ningun rol propuso la fuente; es el nucleo de RR-04.
- Si la UI de la bandeja y la seleccion multiple entran aqui o en la TASK-241 — sin UI el criterio 1 ("el panel muestra") queda solo en JSON.
- macOS/Linux: solo lectura o equivalente de Hello — lo delego riesgos a dominio, no lanzado.

## Troceo
### Parte a
- `pendiente_de_ti` en datos.rs reutilizando `auto::fase::Paso::Puerta`, contrato v1 aditivo; test de la bandeja (60 min).
### Parte b
- `confirmacion.rs` + `accion.rs` + subproceso de una tarea con identidad resuelta por accion; tests de agente y de sin confirmacion (100 min). Requiere decidida la dependencia y la fuente del token.
### Parte c
- POST en servidor.rs (Origin obligatorio, cuerpo JSON acotado), lote con trabajo asincrono, cerrojo de escritor, revalidacion de version, adenda al ADR de la TASK-129; tests de curl, lote y TOCTOU (110 min).
