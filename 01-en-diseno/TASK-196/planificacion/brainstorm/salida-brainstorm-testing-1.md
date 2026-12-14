# Brainstorm — TASK-196, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: a61e08357d45bfe49

## Comprobabilidad del enfoque

Las vías A y B se pueden demostrar desde fuera: lo observable es el check-run `revision-ia` con `app.id`=5846307 sobre el `head_sha` del PR. Pero ese check tiene la misma forma en las dos vías y no demuestra «sin gasto». Esa prueba es negativa: que `ANTHROPIC_API_KEY` no exista, ni en el entorno `revisor` ni en el workflow.

## Pruebas que hacen falta

- **Ningún job de `revision-ia.yml` lee `secrets.ANTHROPIC_API_KEY`.** En la vía A, `consultar` lee solo `CLAUDE_CODE_OAUTH_TOKEN`. Recurso: el lint de `xtask/src/workflows.rs`, `el_workflow_del_revisor_pasa_el_lint` (tabla de la línea 2843). Mutación: volver a poner `CLAVE: ${{ secrets.ANTHROPIC_API_KEY }}` en `consultar` da rojo. Hoy esa expectativa dice lo contrario y hay que invertirla.
- **Vía A: la API key no llega al CLI por ninguna variable.** Si existe, el CLI la prefiere al token OAuth y se cobra. Recurso: el lint (no hay `act`). Mutación: `ANTHROPIC_API_KEY` en el `env:` del job o del workflow da rojo; caso nuevo en `cada_mutacion_del_revisor_da_su_error`.
- **Vía B: la publicación local.** Se publica el `check.json` de `tc2 hallazgos veredicto` (POST y PATCH) en el formato que ya lee `leer_revision`. Recurso: `comun/http_mock.rs` y el E2E `revision_ia_publica_el_veredicto_y_review_lo_lee`. Mutación: con la credencial del agente en vez de `Rol::Revisor`, o con otro título, `leer_revision` falla cerrado (`RAW_DETAILS_REVISION`).
- **Criterio 2 en `tc2 lote`.** El doble de `crates/tc2/tests/lote.rs:114` ignora el origen (`_: u64`): hoy ninguna prueba de lote detecta un origen equivocado. Hace falta un caso con una revisión verde publicada por otra App (la del agente, 5832411) que no integra nada y aparta con `revision-ia` pendiente. Mutación: que `lote` pase el id del agente o `None` como origen da rojo.
- **Criterio 2 en `tc2 review` y `auto`.** Una revisión verde sobre un sha que no es el HEAD del PR no abre la puerta. Recurso: los dobles de `tests/revision.rs` y `tests/auto.rs`. Mutación: quitar la comparación de sha o de origen en `ronda::revision_de_origen`. Mirar antes que no la duplique `elegir_salta_incompletas_y_otras_apps`.
- **Criterio 3, E2E con un lote de 2 tareas** en charliebk/taskcodetwo-e2e-github: `lote/<nombre>` con 2 merges `--no-ff` con trailer `Tarea:`. Evidencia por PR: 2 check-runs `revision-ia` con `app.id`=5846307 y conclusión `success`, y la lista de nombres de secretos del entorno `revisor` sin `ANTHROPIC_API_KEY` (`gh api .../environments/revisor/secrets`). Mutación: con un IMPORTANTE inyectado, esa tarea se aparta.

## Lo que se rompe de lo existente

- `el_workflow_del_revisor_pasa_el_lint`: la tupla `("ANTHROPIC_API_KEY","consultar")` pasa a «en ningún job». Es el objetivo: se invierte, no se borra.
- `cada_mutacion_del_revisor_da_su_error`, líneas 2929, 2934 y 3028 (`secrets.ANTHROPIC_API_KEY`, título «incompleta (la API»): se reescriben con el secreto nuevo. Quitarlas sin más sería una regresión con permiso.
- `docs/ci/revision-ia.md` y su test `llamador_de_revision_ia_hereda_solo_hacia_revision_ia`: si cambian los secretos que exige el llamador, cambia el bloque yaml de la guía.
- La vía B puede dejar el workflow intacto y no romper nada de esto, pero el lint seguiría bendiciendo `ANTHROPIC_API_KEY`.

## No cubierto a proposito

- Que el modelo revise bien: no es determinista; basta con lo que cubren las pruebas de `tc2 hallazgos validar`.
- Que el token OAuth funcione de verdad en el runner: solo lo demuestra una ejecución real en GitHub. Un doble del CLI reproduciría lo que creemos que hace.
- Que el consumo no aparezca en la consola de Anthropic: no se automatiza; la prueba negativa es que el secreto no existe.

## Coste de mantenimiento

- **Vía A:** el lint fija los nombres de secretos en tres sitios (tabla, mutaciones y guía); si cambia el nombre del secreto OAuth se tocan los tres.
- **Vía B:** aparece un segundo camino de publicación que tiene que seguir el formato de `publicar` (POST, PATCH y lotes de 50). Si no comparten código, se separarán en silencio, y la única red común es `leer_revision`.

## Desacuerdos previstos

- **Con arquitectura:** si elige B y deja `revision-ia.yml` con `ANTHROPIC_API_KEY`, «sin gasto» no se comprueba en el repo, solo en la configuración de un entorno. El lint tiene que prohibir el secreto, o el workflow tiene que dejar de usarse.
- **Con riesgos:** en la vía B, ninguna prueba demuestra que el agente no se autoaprueba. Hay que decirlo así en el ADR.

## Suposiciones no verificadas

- Que el repo E2E tiene un llamador de `revision-ia.yml` y el entorno `revisor`.
- Que `lote` pasa el origen a `leer_revision` y `estado_puertas` (`crates/tc2/src/lote/paso.rs`).
- Que los minutos de Actions del repo E2E no generan gasto (si el repo es privado depende del plan).
- Que el CLI de Claude Code prefiere `ANTHROPIC_API_KEY` al token OAuth cuando están las dos.
- Qué asevera `elegir_salta_incompletas_y_otras_apps` (`crates/tc2/src/hallazgos/ronda.rs:501`); solo se leyó su nombre.
