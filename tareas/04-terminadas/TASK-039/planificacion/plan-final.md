# Plan — TASK-039: F4-4 Orquestador del modo automatico

(Consolida el unificador 2 roles lanzados en paralelo, arquitectura y riesgos, por complejidad media: 4 dependencias. Salidas del 2026-11-22; referencias reverificadas el 2026-11-30 contra develop 5e58274f. Las rutas `src/` de arquitectura son `crates/tc2/src/`.)

## Enfoque propuesto
Duracion estimada: 420 min (de la rama abierta al cierre con merge; senales: ~10 ficheros de codigo previstos, 4 capas carril/auto/contrato-CLI/skill, 2 criterios el segundo abierto). Conviene trocear en (a) `carril` puro y (b) `auto`: decision abajo.
- (1) `carril::politica` + `carril::accion` puras con la tabla de F1-10 decisiones 1 y 6 (arquitectura; riesgos: la unica fuente de paradas, antes que nada); (2) `carril::minimo`/`efectivo` sobre `git::ficheros_de_rama` (arquitectura).
- (3) `auto::fase_de` pura: estado observado -> `Fase`; (4) `auto::paso` = `tc2 auto [--json] TASK-NNN`, un paso por llamada y sin estado propio: ejecuta `start_en`/`review_en`, delega (rol, agente, modelo de `roles.*`), espera o para (arquitectura).
- (5) orden en `lib.rs` y skill del plugin que repite `tc2 auto` hasta `detener`, atajo y nunca unico camino (arquitectura). Una sola funcion de paso, que `lote` (TASK-086, espera a esta) reutiliza: tarea suelta = lote de uno (riesgos).

## Reutilizacion (Regla 4D)
- `toma::Entorno`/`revision::Entorno`, `start_en` (toma/mod.rs:90), `review_en` (revision/mod.rs:105), claves `revision-ia` (`REVISION_IA`, l. 68) y `hallazgos` (l. 345) — arquitectura; verificado que siguen.
- `plan::operacion::modo_congelado` (operacion.rs:224, ya usado en aprobar.rs:242, operacion.rs:423, tarea/cuerpo.rs:520) y `plan::aprobar::es_esqueleto` (aprobar.rs:104, no 110; firma `(plan, &Tarea, rutas)`, privada) — arquitectura cito solo el segundo.
- `toma::operacion::MODO` = "manual" fijo: hoy lo importan TRES sitios (toma/operacion.rs:240, revision/operacion.rs:159, ciclo/operacion.rs:97); arquitectura nombro solo toma: cambiar el modo en los tres o queda Desviacion.
- Nuevo: `carril::{politica,accion,minimo,efectivo}` (verificado: no existen; ROADMAP sin tarea F6 que las implemente) y `crates/tc2/src/auto/` (`next`/`siguiente` lista tareas, no fases). Ojo: `seleccion::orden::orden_seleccion` (orden.rs:558) ya se documenta como «contrato para el orquestador»; `auto` lee `roles.*` congelados y no la llama (arquitectura: no se recalcula).

## Desacuerdos entre roles, y como se resuelven
- Estado persistido — arquitectura anticipo que riesgos pediria fichero de progreso; riesgos dice «nunca guardar paso actual» — no hay desacuerdo: ambos sin estado propio. Es el unico punto grande en que coinciden sin haberse visto; no lo tomo como alarma porque hay discrepancias reales abajo.
- Rojo de revision — arquitectura: `hallazgos=rojo` -> delegar correccion / riesgos: clasificar antes; fallo de entorno (sin `cl.exe`, Git a medias, `LNK1104`, timeout) -> `detener entorno-no-responde` sin gastar ronda — gana riesgos — incidente verificado en TASK-085; corregir lo que no esta roto consume el tope.
- `sin-revisor`/`fallo` de `revision-ia` — arquitectura solo contempla esperar/rojo/verde / riesgos: parada, nunca verde — gana riesgos — sin saldo de API (TASK-052, 085) es el caso real; tratarlo de otro modo es Disfraz.
- Modo congelado — arquitectura: `start` toma el modo que congelo `plan` / riesgos: una fila 0.16 (`automatico|persona|0.16.1`) no habilita el encadenado — gana riesgos — verificado: `modo_congelado` filtra fase y modo pero no version, y la fila de esta misma tarea devolveria `automatico`.
- Tarea sin `carril:`/`roles:` (formato 0.16, verificado en TASK-039 y 085) — arquitectura: `auto` copia `roles.*` / riesgos: fallar cerrado, nunca `modelo_sugerido` heredado — gana riesgos — RR-17 prohibe elegir «a ojo»; es compatible con no recalcular.
- Fin del paso delegado — arquitectura: inferir por hechos (commits sobre `develop` desde el ultimo head revisado, worktree limpio) frente a `--hecho` declarado / riesgos: corte entre editar y commit deja worktree sucio y RF-23 prohibe `git add -A` — no se decide aqui: a persona.
- Verificacion solapada — riesgos: cerrojo por `target/` o `CARGO_TARGET_DIR` propio y no devolver el control con una verificacion viva / arquitectura: no lo trata — no se decide aqui: a persona (alcance).

## Riesgos aceptados y que los contiene
- Merge o approve sin persona con el token de `gh` al alcance (A5 de F1-8 abierto) — riesgos — `accion()` resuelve `approve`/`merge-pr` antes que el modo (arquitectura, F1-10 d6); A5 se declara aceptado y no verificado.
- Paradas decididas fuera de `accion()` — riesgos (su riesgo mayor) — `auto` y la skill solo consultan `accion()`; test de la tabla completa (PoC C) contra el codigo real.
- Diluvio de contexto en 3 rondas — riesgos — la sesion solo recibe la linea del contrato; detalles en ficheros de la tarea.
- Subida de carril en `review` -> `detener` «vuelve a plan» sin reintentar; tope -> parar con informe, nunca `ronda-extra` — riesgos (F1-10 d5 y d6).
- Coste ~8-10 llamadas con `fetch` por fix, multiplicado en lote — arquitectura — mismo patron que las ordenes sueltas.
- Sin cubrir: dictamen `incompleta` (hallazgos/mod.rs: rojo|verde|incompleta|tope) — ningun rol dice que hace `auto` con el — se decide en implementacion como parada, y se revisa.
- Sin cubrir: medir si la eleccion acierta (hallazgos por revisora, coste por modelo, RR-17) — ningun rol — fuera de F4-4 salvo que la persona lo meta.
- Suposicion no verificada: `review_en` repetido con `revision-ia` pendiente sale `sin-cambios` sin efectos — arquitectura — solo consta «repetir converge» (revision/mod.rs:17).
- Suposicion no verificada: `plan` con un rol deja `Forma::Redaccion` (existe, operacion.rs:72) y `plan guardar` publica `plan-final.md`; idempotencia de `plan` y correcciones, y cerrojo en `plan guardar` — arquitectura y riesgos — ejecutar antes de fiarse.
- Suposicion no verificada: E2E con revisor doble; nunca hecho con modelo real — riesgos — `## Resultado` debe decir «no verificado con modelo real».

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio):
- C1: bucle sobre `tc2 auto` con agente doble lleva un fix de `planificada` a `detener motivo=merge-pr` con PR abierto y una ronda rojo->verde — `tests/comun` (`Fixture`, `http_mock`, `plataforma::Doble`), repo de pruebas, nunca TaskCodeTwo — mutante: `accion(merge-pr)` devuelve `continuar` -> el bucle intenta integrar — arquitectura y riesgos.
- C1: `sin-revisor`/`fallo` y fallo de entorno paran sin gastar ronda — doble de plataforma — mutante: mapear `sin-revisor` a verde o contar la ronda — riesgos.
- C2: tabla completa carril x modo x fase de `accion()`: 0 `continuar` sobre `approve`/`merge-pr` — puro, como la PoC C (1260 combinaciones) — mutante: `paradas_extra` vacia cambia `merge-pr` — riesgos.
- C2: tarea 0.16 sin `carril:`/`roles:` o con modo congelado por 0.16.1 -> `detener` con motivo; fila de `start`/`review` con `modo=automatico decidido_por=agente` en los tres usos de `MODO` — mutante: quitar el filtro de version o dejar `MODO` fijo en `ciclo` — riesgos y arquitectura.

## Lo que necesita decision de una persona
- Troceo: (a) sin trocear [recomendada]: `carril` puro solo lo consume `auto`, y la cadena H4 va en automatico / (b) dos tareas, `carril::accion` primero (lo reutilizan F6 y `lote`) — 420 min es largo; es decision de alcance.
- Fin del paso delegado: (a) inferencia por hechos y worktree sucio -> `detener` [recomendada]: arquitectura la prefiere y la parada cubre el corte de riesgos / (b) `--hecho` declarado — ningun rol pudo fundamentar cual falla menos.
- Contrato: (a) `resultado=delegar` nuevo / (b) `esperando` + clave `delegar=` [recomendada]: no anade codigo de salida al contrato (contrato.rs:31) — caro de deshacer, lo usaran `lote` y F4-5.
- Cerrojo de verificacion (verificado: `verificacion/` sigue sin cerrojo): (a) tarea aparte [recomendada] / (b) dentro de TASK-039 — ademas: ¿el criterio C1 cuenta como cumplido con revisor doble? El plan no vale hasta `taskctl approve`.

## Respuestas de la persona (consigna 2026-11-29: «cuando terminemos las tareas del H0, debemos seguir con las tareas del H4 de forma urgente»; opcion recomendada; ciclo corto)

- Troceo: a (sin trocear).
- D2 fin del paso del agente: a (se deduce de los commits; worktree sucio para).
- D3 contrato: b (`esperando` con la clave `delegar=`).
- D4 cerrojo de verificacion: a (tarea aparte). El criterio «fix de planificada a PR listo» se cumple con revisor simulado en los tests; la prueba con el modelo real queda como no verificado en el Resultado.
- Ciclo corto: los MENOR de revision se aceptan o pasan a tarea nueva salvo correccion trivial; solo la CI `ci`.
