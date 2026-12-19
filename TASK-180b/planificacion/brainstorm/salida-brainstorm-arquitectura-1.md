## Enfoque
La 180b se trocea en dos partes. **180b1** (aprobacion del plan en funcionalidad o riesgo alto) va **antes de la TASK-205**: cabe en el job `calcular` actual (`contents: read`), no cambia eventos ni el lint y su evidencia E2E se saca con la politica 33943, que sigue en pie. **180b2** (`revision-ia` en hotfix y D6a con 2 personas) va **despues de la 205 o junto a ella**: depende de con que eventos se dispare `carril`, y eso lo decide la 205. Quien decide el rojo es `tc2 carril`, no el bash del workflow.

## Piezas y limites
- `crates/tc2/src/seleccion/carril.rs` (`tc2 carril`) — se extiende — recibe `--base`, `--rama` y `--firma <json>` y evalua la puerta con `carril::politica(...).plan`; saca `puertas=ok|falta:<motivo>` y la puerta que falta deja `resultado` en rojo. La puerta no se reimplementa en el yml.
- `crates/tc2/src/carril.rs` `Politica` — ya tiene `plan` y `aprobaciones`; su comentario (l. 231) deja «revisoras y checks» para el check `carril`. El requisito de `revision-ia` en hotfix va como columna aqui (180b2), no como un `if tipo == "hotfix"` suelto.
- `crates/tc2/src/plataforma/mod.rs` `Firma::cuenta_como_aprobacion(&Personas)` — se reutiliza tal cual (hoy sin uso en produccion; es la regla 1-4 de F1-6 D3). La regla 5 (`Plan-Blob` igual al blob de `plan-final.md` en la rama de estado) la comprueba `tc2 carril` con git local.
- Commit de `approve` en la rama de estado — busqueda nueva (ultimo commit con `Operacion: approve` y `Plan-Blob` de la tarea), junto a `Sello` en `crates/tc2/src/git/estado.rs`. Una sola funcion.
- `.github/workflows/carril.yml`, job `calcular` — paso nuevo: tc2 da el SHA del approve y `gh api repos/$REPO/commits/<sha>` (con `contents: read`) se vuelca en crudo para que decida tc2 (patron de «Ronda anterior» en `revision-ia.yml` l. 264-330). `publicar` no cambia.
- `xtask/src/workflows.rs` `lint_carril` — no se toca en la 180b1; en la 180b2 si (`checks: read` o `pull-requests: read` y el evento que relanza), y eso reabre F1-8 (lista blanca).

## Orden de construccion
1. 180b1 en tc2: busqueda del approve, `--base/--rama/--firma` en `tc2 carril` y puerta del plan con `cuenta_como_aprobacion` (`personas` de `origin/develop`).
2. 180b1 en `carril.yml` (`calcular`) mas su lint. Evidencia E2E con PR reales (abrir PR y aprobar no borra ni cambia ajustes): rojo sin approve y verde con el, con la politica 33943 intacta.
3. TASK-205 (con la persona de vuelta: su criterio 1 exige borrar la politica 33943).
4. 180b2 sobre la topologia de la 205: `carril` por `workflow_run` de `revision-ia` en hotfix, check `revision-ia` de la App del revisor y D6a con `pull-requests: read`.

## Alternativa descartada
- La 180b entera antes de la 205: anadiria un `workflow_run` sobre un llamador `pull_request_target` que la 205 va a tirar (dos aperturas del lint y dos E2E).
- Que tc2 llame a la API con el `GITHUB_TOKEN` dentro de `calcular`: metería el token en tc2 y romperia el precedente de revision-ia.

## Desacuerdos previstos
- Riesgos — publicar una 180b1 que exige el plan y aun no la `revision-ia` del hotfix: el check solo sube puertas y falla en cerrado; no es un retroceso.
- Riesgos — `workflow_run` encadenado para el hotfix: se decide en la 180b2.
- Dominio — «firmante de la lista» = `Personas` de la config de `origin/develop`.

## Suposiciones no verificadas
- Que el `GITHUB_TOKEN` con `contents: read` devuelve `commit.verification` y `committer` de un commit de la rama de estado.
- Que `Personas` se carga de la config de la base sin red (`crate::config::de_base_o_suelo`).
- Que GitHub admite la cadena de `workflow_run` hasta `carril`.
- Que la regex de rama de `revision-ia.yml` (sin sufijo `[a-z]`) no afecta a la 180b2.
- Que ningun ADR fija el disparo de `carril` en `pull_request_target` (F1-8, `docs/ci/carril.md`).
