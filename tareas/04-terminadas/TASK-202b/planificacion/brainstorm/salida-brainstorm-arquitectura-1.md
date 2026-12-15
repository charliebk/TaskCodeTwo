# Salida — brainstorm-arquitectura (ronda 1)

## Enfoque
Las revisoras salen del mismo checkout `tc2-src` (ya fijado al SHA del workflow o a `tc2-sha`): `PLUGIN=${{ github.workspace }}/tc2-src/plugin` y `PLUGIN_NOMBRE: taskcodetwo` fijo en «Seleccion y prompts». Se borran el checkout `path: plugin` (yml:173-178) y las cuatro entradas `plugin-*` (yml:106-121). El lint del perfil `REVISION` cierra la puerta para que no vuelva un repo externo. Ninguna pieza nueva fuera del lint.

## Piezas y limites
- `.github/workflows/revision-ia.yml` — se extiende: fuera entradas 106-121 y checkout 173-178; en «Seleccion y prompts» (353-361) `PLUGIN` a `tc2-src/plugin` y `PLUGIN_NOMBRE` literal. El `elif git -C base show` (453) se queda (skills del proyecto de la base). Comentarios 13 y 449 se corrigen.
- `xtask/src/workflows.rs`, `repository` en checkouts — se extiende el recorrido de `lint_con` (700-748) con un campo de `Perfil` `repos_checkout: Option<&[&str]>`; `REVISION` = `Some(&["charliebk/TaskCodeTwo"])`, el resto `None` (una funcion aparte recorreria jobs dos veces: 4D).
- `xtask/src/workflows.rs`, entradas `plugin-*` y `PLUGIN` — funcion propia de revision en `lint_revision` (491), como `sin_api_de_pago`.
- Test `cada_mutacion_del_revisor_da_su_error` (2976) — el array crece con las mutaciones nuevas (cadena del yml real, sustitucion, error esperado).
- `docs/ci/revision-ia.md` — se borra la fila 191; `tc2-sha` (192) explica que fija tambien las revisoras; la regla «tras el cambio de prefijo, ronda completa» en la seccion de rondas, enlazando la adenda F1-15. El llamador de ejemplo (148) no pasa `plugin-*`.
- Llamadores — en el repo ninguno pasa `plugin-*` (grep). Fuera: el llamador del E2E (y Topoplanet): mirarlo antes, GitHub rechaza una entrada no declarada.

## Orden
1. Lint primero (debe fallar con el yml actual). 2. yml hasta `cargo test -p xtask` verde, con mutaciones nuevas. 3. docs. 4. Push; llamador del E2E sin `plugin-*` y al SHA nuevo. 5. PR real y `gh run download` de `revision-ia-prompts`.

## Alternativas descartadas
- Mantener `plugin-*` con defaults a TaskCodeTwo: dos fuentes de verdad del SHA; la adenda F1-15 decidio una; el criterio 1 exige quitarlas.
- `tc2 revisoras` con plugin embebido sin `--plugin`: toca `crates/tc2` y el contrato F1-15 decision 4.

## Desacuerdos previstos
- Lint del llamador que rechace `plugin-*`: no; GitHub ya falla con entrada no declarada.
- «Tu SKILL.md, de la rama base» (prompt.rs:92) deja de ser exacto: no tocarlo en 202b (cruza al crate); MENOR para otra tarea.

## Suposiciones no verificadas
- El llamador del E2E/Topoplanet pasa `plugin-*`.
- `lint_con` permite leer `repository` literal (workflows.rs 690-720).
- `--plugin taskcodetwo=<tc2-src>/plugin` da `skill` absoluta que pasa `[ -f "$skill" ]` (yml:451).
- El job con `tc2-src` en yml:614 no usa `plugin`.
