# Salida — brainstorm testing (ronda 1), TASK-196b

## Comprobabilidad del enfoque

Los dos criterios se demuestran desde fuera con lecturas `gh api` del repo E2E y `git log` de `lote/<n>`. «Sin gasto de API» no se prueba en positivo: se demuestra que la clave de pago no esta en el entorno ni en el repo y que cada revisora salio `ok` por el CLI. La factura de Anthropic queda fuera de cualquier prueba.

## Pruebas que hacen falta

- C1: `gh api repos/charliebk/taskcodetwo-e2e-github/environments/revisor/secrets --jq '.secrets[].name'` con `CLAUDE_CODE_OAUTH_TOKEN` y los `TC2_APP_REVISOR_*`, sin `ANTHROPIC_API_KEY`; igual para `.../actions/secrets` del repo (`secrets: inherit`).
- C2, origen y veredicto: para el head de cada PR, `gh api repos/.../commits/<head>/check-runs?check_name=revision-ia --jq '.check_runs[]|{app:.app.id,c:.conclusion,s:.head_sha,t:.output.title}'` da `app=5846307`, `c=success`. Control negativo gratis: la misma orden sobre el PR 14 de TASK-049 (neutral) falla el filtro.
- C2, integrado lo revisado: `git log --first-parent --format='%H %P %(trailers:key=Tarea)' develop..origin/lote/<n>` da 2 merges cuyo segundo padre es el `head_sha` del check.
- C2, sin API: el `output.summary` lleva `ok tokens=` por revisora y ningun `sin-clave-del-modelo` ni `error-cli-*`; `gh api repos/.../actions/runs/<id> --jq '.referenced_workflows[].sha'` es el SHA de TaskCodeTwo con 196a (`git merge-base --is-ancestor`).
- Mutacion pendiente de 196a, linea 342 de `crates/tc2/src/revision/mod.rs`: el doble de `crates/tc2/tests/lote.rs:126` (`leer_revision`, hoy ignora `origen`) devuelve `Esperando motivo=sin-check` si `origen != publica`, como GitHub en `github.rs:934`. Sin test nuevo. Mutacion que debe ponerlo rojo: `let origen = Some(5_832_411)` en la 342.
- Linea 277 de `crates/tc2/src/terminar/mod.rs`: sin test nuevo; `terminar.rs:241` ya asevera `("revision-ia", 99001)`. Ejecutar la mutacion (`p.revisor_id` -> `Some(5_832_411)`) y anotar el rojo.

## Lo que se rompe de lo existente

- `lote.rs:126`: el doble pasa a filtrar el origen (contrato real de GitHub). Si algun test de lote cae, era un verde falso.
- `auto.rs:72` tiene el mismo doble ciego al origen: MENOR documentada, no se cambia aqui.

## No cubierto a proposito

- Un `#[ignore]` automatizado con el lote real y el modelo: gasta cuota cada vez; basta la evidencia de una vez.
- Que no hubo cargo en la consola de Anthropic: solo lo ve Carlos, a mano.
- Mutacion E2E con `revisor_id` = 5832411 en el repo real: gasta cuota; el control negativo del PR 14 cubre el filtro.

## Coste de mantenimiento

Dos IDs a fuego (5846307 y el SHA del llamador). El doble de lote.rs filtrando el origen ya no puede quedarse ciego sin que se note.

## Desacuerdos previstos

- Con arquitectura: no anadir test en lote.rs para la 342 (duplicaria `revision.rs:391/579`); arreglar el doble.
- Con riesgos: una sola ejecucion con evidencia, no repetir ni meter en CI.

## Suposiciones no verificadas

- Que con el doble filtrando, la mutacion de la 342 pone rojo el camino feliz de lote.rs.
- Que `revision.rs:391/579` y `terminar.rs:241` se ponen rojos con esas mutaciones.
- Que `check_name=revision-ia` filtra en `/commits/<sha>/check-runs` y que `referenced_workflows` aparece.
- Que el resumen del check lleva el estado por revisora.
- Que no hay `ANTHROPIC_API_KEY` de organizacion o cuenta (repo de usuario: comprobado, el repo no tiene secretos).
