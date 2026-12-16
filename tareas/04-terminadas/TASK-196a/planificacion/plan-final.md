# Plan — TASK-196: Revision IA sin API de pago (subagente o suscripcion)

(Consolidado de 3 roles lanzados en paralelo: arquitectura, riesgos, testing. Se lanzan 3 porque la complejidad declarada es alta y la heuristica da simple; se toma el mayor. Los desacuerdos se senalan, no se promedian.)

## Enfoque propuesto
Duracion estimada: 55 min (parte a del troceo; la tarea entera estimaba 150 min)
Senales: 1 workflow (`revision-ia.yml`), 1 lint (`xtask/src/workflows.rs`), tests en `crates/tc2/tests/lote.rs`, 1 guia (`docs/ci/revision-ia.md`), 1 ADR, 3 criterios, uno de ellos E2E real con paso manual. Parte a ~90 min, parte b ~60 min.
Via A (los tres roles coinciden): el paso «Consultar al modelo» de `consultar` cambia `jq`+`curl` por `claude -p --model "$modelo" --output-format json` sin herramientas, autenticado con `CLAUDE_CODE_OAUTH_TOKEN` del entorno `revisor` (arquitectura).
El contrato `r<i>`/`e<i>` (64 KiB, base64) no cambia; `validar`, `publicar`, `leer_revision` y las puertas de `tc2` no se tocan (arquitectura).
Orden (arquitectura): ADR -> paso `consultar` + lint + tests -> `claude setup-token` y secreto en E2E (persona) -> subir SHA del llamador E2E y lote de 2 tareas con evidencia.

## Reutilizacion (Regla 4D)
- Tabla de secretos y `el_workflow_del_revisor_pasa_el_lint` — `xtask/src/workflows.rs:2842-2852` — se invierte `ANTHROPIC_API_KEY` y se anade `CLAUDE_CODE_OAUTH_TOKEN` (arquitectura, testing).
- `cada_mutacion_del_revisor_da_su_error` — `xtask/src/workflows.rs:2929, 2934, 3028` — se reescriben con el secreto nuevo, no se borran (testing).
- Doble de plataforma de `crates/tc2/tests/lote.rs:114` y `ronda::revision_de_origen` (`ronda.rs:121`, github.rs:934) — caso de origen equivocado sin codigo de produccion nuevo (testing).
- Nuevo: ninguna pieza en `tc2`; solo el transporte CLI dentro del paso existente, porque no hay invocacion de modelo reutilizable fuera de `consultar` (arquitectura). Hueco 4D: ningun rol busco si `docs/ci/revision-ia.md` y su test (`llamador_de_revision_ia_hereda_solo_hacia_revision_ia`) son los unicos otros sitios que nombran el secreto; hay que buscar todos los usos de `ANTHROPIC_API_KEY` antes de empezar.

## Desacuerdos entre roles, y como se resuelven
- Test mutable del criterio 2 — arquitectura: con via A no hay codigo nuevo en `tc2` que mutar; basta el test del lint y no conviene inventar codigo para mutarlo / testing: el doble de `lote.rs:114` ignora el origen (`_: u64`) y hoy ninguna prueba de lote detecta un origen equivocado; pide un caso con verde de otra App (5832411) que no integra — gana testing — el criterio nombra `tc2 lote` y testing no pide codigo de produccion, solo un test sobre un hueco medido; la objecion de arquitectura es a codigo inventado, que no se propone. Para `review`/`auto` solo se anade el caso si `elegir_salta_incompletas_y_otras_apps` no lo cubre ya (lo condiciona testing).
- Rama `curl` con `ANTHROPIC_API_KEY` — arquitectura: conservarla como respaldo en el mismo paso para no romper a llamadores que pagan la API; si el ADR quita la API, se borra / testing: el lint debe prohibir el secreto en todo job y en el `env:` del workflow, o «sin gasto» solo se comprueba en la configuracion de un entorno — gana testing, pendiente de confirmacion humana — el objetivo es no llamar a la API de pago y el criterio 3 exige evidencia «sin gasto»; con la rama viva el lint no puede prohibir el secreto, y arquitectura y testing suponen ambos que el CLI prefiere la API key si estan las dos (cobro silencioso). Arquitectura ya delega la decision en el ADR.
- Inyeccion de prompt — riesgos: lista explicita y vacia de herramientas permitidas y el paso sin `GH_TOKEN` en su `env` / arquitectura: aceptable sin herramientas y sin checkout, y se opone a un job aislado — no hay choque real: riesgos no pide job aparte; se aplican las dos mitigaciones de riesgos dentro de `consultar`.
- Via B — riesgos la rechaza de raiz (verde falsificable con la clave de la App en local, carrera con CI); arquitectura la descarta por F1-6 D5b; testing senala que no se puede probar la no-autoaprobacion — descartada por los tres; el riesgo de testing sobre B (test de verde publicado fuera del workflow) decae con ella.

## Riesgos aceptados y que los contiene
- Texto del CLI (cuota agotada, auth fallida) entra como `r<i>` con codigo 0 — riesgos — comprobar codigo de salida e `is_error` antes de escribir `r<i>` y acabar en `estado=error-...`.
- Suscripcion agotada a mitad de lote — riesgos — `incompleta` no cuenta (ronda.rs:160); `tc2 lote` corta y lo dice, sin reintentar en bucle. Sin cubrir: ningun rol dice si `tc2 lote` ya corta asi o hace falta codigo; se comprueba en la parte a.
- Token OAuth caducado o revocado — riesgos — aviso `::error::` distinguible y rotacion documentada en el ADR.
- Equivalencia de modelo (`fallbacks`, `effort: high`, `max_tokens: 16000` sin igual en el CLI) — riesgos — la cabecera del resumen dice la via; choca con «el contrato no cambia» de arquitectura si toca `publicar`: decidirlo al implementar.
- Check-run verde publicado e integrado no se puede borrar (punto sin retorno) — riesgos — parte b con lote E2E de 2 tareas y una con IMPORTANTE inyectado que debe apartarse (testing).
- Sin cubrir: criterio 1 pide «un ADR de docs/adr/»; arquitectura propone adenda a F1-8 y F1-15 — si la adenda vale, lo decide la persona al aprobar.
- Suposicion no verificada: los terminos de la suscripcion admiten `claude setup-token` en CI y la cuota (ventanas de 5 h) aguanta 6 revisoras por tarea — arquitectura, riesgos — terminos de Anthropic y docs de `claude-code-action`.
- Suposicion no verificada: `claude -p` acepta los ids de `tc2 revisoras` y devuelve `.result`, `is_error`, `usage`; prefiere `ANTHROPIC_API_KEY` al token — arquitectura, testing — documentacion del CLI.
- Suposicion no verificada: `validar` deja un `r<i>` sin bloque json en `incompleta` (yml:583-705 no leido) — riesgos — leer `validar`.
- Suposicion no verificada: el repo E2E llama a `revision-ia.yml` por SHA, tiene entorno `revisor` protegido y sus minutos de Actions no generan gasto — arquitectura, riesgos, testing — mirar el repo E2E y su plan.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; criterio 2 usa 3 por cubrir lint, lote y review):
- Ningun job ni `env:` de `revision-ia.yml` lee `ANTHROPIC_API_KEY`; `consultar` solo `CLAUDE_CODE_OAUTH_TOKEN` — lint `el_workflow_del_revisor_pasa_el_lint` — reponer `CLAVE: ${{ secrets.ANTHROPIC_API_KEY }}` en `consultar` da rojo — testing.
- API key en el `env:` del job o del workflow — nuevo caso en `cada_mutacion_del_revisor_da_su_error` — anadirla da rojo — testing.
- `tc2 lote` no integra con verde publicado por otra App (5832411) y aparta con `revision-ia` pendiente — doble de `tests/lote.rs` que respete el origen — pasar el id del agente o `None` como origen da rojo — testing.
- `tc2 review`/`auto`: verde sobre sha que no es HEAD no abre la puerta (solo si `elegir_salta_incompletas_y_otras_apps` no lo cubre) — dobles de `tests/revision.rs`/`auto.rs` — quitar la comparacion de sha u origen en `revision_de_origen` da rojo — testing.
- Paso `consultar` no escribe `r<i>` con `is_error: true` — lint o revision del yml (no hay `act`) — quitar la comprobacion de `is_error` — riesgos.
- Criterio 3: lote de 2 tareas en el repo E2E, `lote/<nombre>` con 2 merges `--no-ff` y trailer `Tarea:`, 2 check-runs `revision-ia` app.id 5846307 `success`, secretos del entorno `revisor` sin `ANTHROPIC_API_KEY` — GitHub real — IMPORTANTE inyectado aparta esa tarea — testing.

## Lo que necesita decision de una persona
- Trocear en 196a/196b o no — la parte b depende de un paso manual de la persona y de la parte a; el plan lo propone (arquitectura), no lo decide.
- Quitar la rama `curl` con `ANTHROPIC_API_KEY` o conservarla como respaldo — gana testing en este plan, pero rompe a llamadores que pagan la API y es una decision de politica de gasto, no tecnica.
- Paso manual `claude setup-token` y alta de `CLAUDE_CODE_OAUTH_TOKEN` en el entorno `revisor` del repo E2E — interactivo, con la suscripcion de la persona; ningun agente puede ni debe hacerlo.
- Aprobar el plan entero con `taskctl approve` (incluido si una adenda a F1-8/F1-15 cumple el criterio 1) — el checkpoint humano es obligatorio; nada se implementa antes.

### Decisiones de Carlos (2026-12-14)
- **Trocear** en 196a y 196b (lo recomendado).
- **Quitar la rama `curl`** con `ANTHROPIC_API_KEY`: solo la via de la suscripcion; el lint prohibe el secreto en el workflow. Sin token, `consultar` deja `sin-clave-del-modelo` (revision `incompleta`), nunca llama a la API de pago.
- La parte a se aprueba en automatico por la regla de la cadena; la b espera al paso manual del token.

## Troceo
### Parte a: ADR, workflow, lint y tests en el repo
Duracion estimada: 55 min

ADR (o adenda) con A frente a B; paso `consultar` con el CLI; lint y mutaciones; guia `docs/ci/revision-ia.md`; tests de lote/review. Sin token, `consultar` deja `sin-clave-del-modelo` y la revision queda `incompleta`; nunca llama a la API de pago (decision de Carlos).

- [ ] Adenda en docs/adr/F1-8-seguridad-modelo-de-amenazas.md y F1-15 con la via A (CLI de Claude Code con CLAUDE_CODE_OAUTH_TOKEN, sin herramientas) frente a B, y la decision
- [ ] .github/workflows/revision-ia.yml sin ANTHROPIC_API_KEY: consultar llama a claude -p con CLAUDE_CODE_OAUTH_TOKEN; el lint de xtask/src/workflows.rs da rojo si vuelve ANTHROPIC_API_KEY a cualquier job o env
- [ ] tc2 lote y tc2 review no abren la puerta con un revision-ia verde de otra App (test en crates/tc2/tests/lote.rs que sale rojo si lote pasa otro origen)
### Parte b: token, secreto y lote E2E real
Duracion estimada: 50 min

Persona: `claude setup-token` y secreto en el entorno `revisor` del repo E2E; subir el SHA del llamador; lote de 2 tareas hasta `lote/<nombre>` con la evidencia del criterio 3. Depende de la parte a.

- [ ] La persona ejecuta claude setup-token y CLAUDE_CODE_OAUTH_TOKEN queda en el entorno revisor de charliebk/taskcodetwo-e2e-github, sin ANTHROPIC_API_KEY (gh api .../environments/revisor/secrets)
- [ ] Un lote de 2 tareas en el repo E2E integra en lote/<nombre> con 2 check-runs revision-ia success de la App 5846307, sin gasto de API, con la evidencia en el Resultado

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-14: TASK-196a, TASK-196b, todas en la misma rama. Este plan es el de TASK-196a; las demas partes se planifican al empezarlas.
