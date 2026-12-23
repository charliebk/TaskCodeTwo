# Plan — TASK-255: carril con workflow_run sin pull_request_target y E2E sin la politica 33943 (parte b de TASK-205)

(Parte b del troceo de TASK-205. Se reutiliza el plan unificado de TASK-205, ronda 1, roles arquitectura y riesgos; aqui la parte B y los criterios 1 y 2 originales. La parte A, `checks_de_cabeza` en `github.rs`, ya esta en develop 98e3aa68 por TASK-254.)

## Enfoque propuesto

Duracion estimada: 80 min (de la rama abierta al cierre con merge; senales: 4-5 ficheros (`.github/workflows/carril.yml` solo cabecera, `docs/ci/carril.md`, adenda en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`, `xtask/src/workflows.rs`), 2 capas (lint/docs y E2E real), 3 criterios, esperas de runs en el E2E)

1. **Llamador nuevo** (documentado en `docs/ci/carril.md`, seccion «Llamador»), patron de `revision-ia` (`docs/ci/revision-ia.md:132-156`):
   - `on: workflow_run: {workflows: [verificacion], types: [completed]}`, sin condicionar a `conclusion`.
   - `if: github.event.workflow_run.event == 'pull_request' && github.event.workflow_run.pull_requests[0] != null`.
   - Falla cerrado si los `pull_requests` del run tienen `base.ref` distintas (un paso previo que lo comprueba; decision por defecto con lo recomendado: un SHA con PR a dos bases no recibe carril verde).
   - `head-sha: workflow_run.head_sha`, `base: pull_requests[0].base.ref`, `rama: workflow_run.head_branch` solo como entrada `with:` (nunca interpolado en `run:`).
   - Permisos `{contents: read, actions: read, checks: write}`, sin `secrets`, sin checkout del head en el llamador.
   - `carril.yml` reutilizable: sin cambio de contrato (no se quitan ni renombran entradas); solo la cabecera de uso y la mencion a D1b.
2. **Perfil `LLAMADOR_CARRIL`** en `xtask/src/workflows.rs`, junto a `LLAMADOR_REVISION` (:464): `eventos: ["workflow_run"]`, escritura solo `checks`, `herencia_admitida: None`. Tests: el bloque del llamador de `docs/ci/carril.md` pasa el perfil (molde: `llamador_de_revision_ia_hereda_solo_hacia_revision_ia`, :3463); negativos que lo rechazan con `secrets`, con escritura distinta de `checks`, con checkout del head y con `head_branch` en `run:`.
3. **Adenda a F1-8 D2 / D1b**: `carril` pasa de `pull_request_target` a `workflow_run` (misma clase de privilegio que ya admite la tabla de F1-8); se citan F1-5 d6 y F1-10 como superados en ese punto. Limites documentados en `carril.md`: PR desde forks sin carril (como `revision-ia`, F1-15 d7); varias bases para un SHA falla cerrado; si se renombra `verificacion` o se le pone `paths:`, carril no se publica (falla cerrado).
4. **Guia de init**: `docs/referencia.md` (unica guia de `--aplicar-puertas` encontrada) y `carril.md` dicen el llamador nuevo y que `init --aplicar-puertas` acepta los checks del PR que integro un merge commit (TASK-254).

## E2E (repo `charliebk/taskcodetwo-e2e-github`, publico, rama por defecto `main`)

Estado leido el 2026-12-23: `main` tiene `carril.yml` (llamador viejo, `pull_request_target`, @ad81e38c) y `revision-ia.yml`; `develop` tiene `carril.yml` (viejo) y `verificacion.yml` (`pull_request` a develop/main/lote, sin `paths:`). Politica de Actions 33943 «tc2-ensayo-permitir-pull-request-target» activa.

Orden obligatorio (riesgos de TASK-205):
1. Sustituir el llamador de `carril.yml` en `main` y en `develop` del E2E por el nuevo (llamador @ el sha de develop de TaskCodeTwo que trae el reutilizable).
2. Abrir un PR de prueba a `develop` del E2E: ver `verificacion` y despues `carril` por `workflow_run` en verde, con check-run `carril` de la App de Actions (15368) sobre el head del PR.
3. Solo entonces borrar la politica 33943 (`DELETE repos/.../actions/policies/33943`), autorizado expresamente por Carlos el 2026-12-23.
4. Otro push o PR: `carril` sale de nuevo en verde sin la politica (evidencia del criterio 1: ids de run y check-run).
5. Mergear el PR con merge commit y lanzar `tc2 init --aplicar-puertas` (binario con TASK-254) sobre `develop` integrado: sale ok sin fast-forward. `init --aplicar-puertas` y el borrado posterior de los rulesets de prueba los lanza/autoriza Carlos (persona; borrar en GitHub requiere su confirmacion expresa).

## Reutilizacion (Regla 4D)

- Llamador `workflow_run` de `docs/ci/revision-ia.md:132-156` — molde; sin `secrets: inherit` ni escritura extra.
- `LLAMADOR_REVISION` y su test (`xtask/src/workflows.rs:464`, `:3463`) — molde del perfil y del test que extrae el llamador del doc; el perfil nuevo no copia `inherit` ni `sin_escritura`.
- `carril.yml` sin cambio de contrato: los proyectos con el llamador viejo por SHA siguen funcionando donde `pull_request_target` este permitido.

## Desacuerdos entre roles, y como se resuelven

- Disparador: `workflow_run` de `verificacion` (arquitectura) frente a disparador propio — gana arquitectura; comprobado que `verificacion` del E2E no usa `paths:`; sin condicion de `conclusion` (riesgos).
- Forks sin carril — limite documentado (arquitectura), con el diagnostico del doc (riesgos).
- Varias bases para un SHA — falla cerrado (riesgos).
- Perfil — permisos de arquitectura y tests negativos de riesgos.

## Riesgos aceptados y que los contiene

- Falsificacion via `workflow_run` (A8, ALTA): del run disparador solo `head_sha` e ids; `carril.yml` recalcula desde la base.
- Convivencia de dos llamadores (dos check-runs `carril`, gana el ultimo): se sustituyen en `main` y `develop` del E2E antes del PR de prueba.
- Huevo y gallina: en el E2E no hay rulesets aplicados (0 tras TASK-195b), asi que el PR de migracion no queda atascado.
- Borrar 33943 solo se deshace recreandola con otro id: se borra tras el run verde.
- Suposiciones a confirmar con el run real: `workflow_run` no bloqueado por la politica por defecto; check-run con `app.id = 15368`.

## Plan de pruebas

- C1: run real de `carril` por `workflow_run` en el E2E tras borrar 33943 (evidencia, no test): ids de run y check-run.
- C2: `tc2 init --aplicar-puertas` ok en el E2E sobre `develop` con merge commit, sin fast-forward (evidencia).
- C3: test xtask: el llamador de `docs/ci/carril.md` pasa `LLAMADOR_CARRIL` — relajar o romper el perfil lo pone rojo.
- C3: tests negativos (2-3): `secrets`, escritura distinta de `checks`, `head_branch` en `run:` / checkout del head — quitar la regla correspondiente los pone rojos.

## Lo que necesita decision de una persona

- Ya decidido por defecto con lo recomendado (2026-12-23): forks sin carril documentado; varias bases falla cerrado; adenda a F1-8 D2.
- Borrar la politica 33943: autorizado por Carlos (2026-12-23).
- `tc2 init --aplicar-puertas` en el E2E y el borrado posterior de los rulesets de prueba: los lanza o confirma Carlos.
- Aprobar el plan con `tc2 approve` (vigilante).

## Troceo

No aplica: 80 min, ya es una parte del troceo de TASK-205.
