# Plan — TASK-205: carril sin pull_request_target (bloqueado por defecto en repos publicos)

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se senalan, no se promedian. Se lanzaron 2 porque la complejidad declarada es media y la heuristica, simple: se toma el mayor.)

## Enfoque propuesto

Duracion estimada: 130 min (de la rama abierta al cierre con merge; senales: 6-7 ficheros (carril.yml, carril.md, adenda ADR F1-8, xtask/workflows.rs, github.rs, catalogo i18n), 3 capas (workflow, CLI, E2E real), 3 criterios, esperas de runs en el E2E)
- Parte A (arquitectura): helper `checks_de_cabeza` en `github.rs` (cabeza de `develop` + su segundo padre directo) usado por `preparar_puertas` y `puertas_de_rama`; `CommitApi` gana `parents`; se borra `Endpoint::CheckRunsDeRama`.
- Parte B (arquitectura): llamador de `carril` con `workflow_run` de `verificacion`, patron de `revision-ia`; `carril.yml` no cambia de contrato; adenda a F1-8 D2; perfil `LLAMADOR_CARRIL` en xtask; `docs/ci/carril.md`.
- E2E (orden fijado por la persona y por riesgos): llamador nuevo en la rama por defecto del E2E, run verde, solo entonces borrar la politica 33943 (autorizado expresamente por Carlos), despues un run de carril sin ella e `init --aplicar-puertas` sobre `develop` integrado con merge commit, sin fast-forward.

## Reutilizacion (Regla 4D)

- Patron de llamador `workflow_run` — `docs/ci/revision-ia.md:132-156` — modelo del llamador nuevo (arquitectura); riesgos avisa: copiar sin `secrets: inherit` ni escritura.
- `LLAMADOR_REVISION` — `xtask/src/workflows.rs:464` y su test en `:3463` — molde del perfil y del test que extrae el llamador del doc (arquitectura).
- `Endpoint::Commit` y `CommitApi` — `github.rs:308` — leer `parents` de la cabeza; tests con `http_mock` como el resto de `tests/plataforma.rs` e `init.rs` (arquitectura).
- Nuevo: `checks_de_cabeza` — sustituye a `Endpoint::CheckRunsDeRama`, cuyos unicos usos son `github.rs:1242` (`preparar_puertas`) y `github.rs:1386` (`puertas_de_rama`), comprobado por grep; arreglar solo uno seria Duplicacion (arquitectura y riesgos coinciden).

## Desacuerdos entre roles, y como se resuelven

- Disparador — arquitectura: `workflow_run` de `verificacion` / riesgos: avisa que el PR puede suprimir carril renombrando o filtrando el disparador, y que no se condicione a `conclusion == success` — gana arquitectura (`verificacion`, sin condicion de conclusion) — falla cerrado (develop exige carril), es el acoplamiento que ya acepta `revision-ia` y el disparador propio solo lo defiende arquitectura como reserva; queda pendiente verificar que `verificacion` no usa `paths:`.
- Forks sin carril — arquitectura: documentarlo como limite en carril.md / riesgos: otra fuente de base o documentarlo, sin cerrarlo — gana arquitectura (limite documentado) — ningun rol propone una fuente de base concreta y es el mismo limite que `revision-ia` (F1-15 decision 7); riesgos pide diagnostico, que se cubre con el mensaje de `CHECKS_SIN_ORIGEN_VISTO` y la nota del doc.
- PR con varias bases para el mismo SHA — arquitectura: `pull_requests[0].base.ref` / riesgos: `[0]` es arbitrario, un carril por PR o fallar cerrado — gana riesgos, fallar cerrado si las `base.ref` difieren — el check-run es por SHA, asi que un carril por PR no cabe; tomar `[0]` puede bajar el minimo (riesgo de seguridad frente a coste de un hotfix bloqueado).
- GitLab `leer_para_aplicar` (`gitlab.rs:1231`) — arquitectura: no se toca, supone que GitLab no tiene el fallo / riesgos: mismo patron, `doctor` diria «carril no publicado» — gana arquitectura (fuera del alcance) — el objetivo y los criterios nombran solo GitHub y `pull_request_target`; la sospecha de riesgos queda como suposicion a mirar en la revision y, si se confirma, tarea de seguimiento.
- Guarda de segundo padre — arquitectura: cabeza + segundo padre sumados / riesgos: solo segundo padre directo, nunca mas atras — no discrepan en el alcance, se escribe como regla dura: solo el padre 2 de la cabeza, sin recorrer historia, con test que lo fija.
- Perfil del llamador — arquitectura: `contents: read, actions: read, checks: write`, sin secrets / riesgos: `checks: write` y nada mas de escritura, sin checkout del head, sin `head_branch` en `run:`, con tests negativos — gana riesgos en los tests negativos (arquitectura no los pide); permisos de lectura de arquitectura se mantienen.

## Riesgos aceptados y que los contiene

- Guarda D2 aparente: carril del llamador viejo o de commits anteriores deja rulesets sin bypass exigiendo un check que nadie publica — riesgos — solo segundo padre directo y test con mutacion.
- Falsificacion de carril via `workflow_run` (A8, ALTA) — riesgos — del run disparador solo `head_sha` e ids; `carril.yml` recalcula desde la base (arquitectura: el contrato no cambia).
- Huevo y gallina y convivencia de dos llamadores (dos check-runs carril, gana el ultimo) — riesgos — orden E2E obligatorio y llamador en la rama por defecto antes del PR.
- Borrar la politica 33943 solo se deshace recreandola con otro id; las notas que citen 33943 quedan obsoletas — riesgos — se borra tras run verde, con autorizacion expresa de Carlos.
- Proyectos con el llamador viejo por SHA — riesgos — no quitar ni renombrar entradas de `carril.yml`, solo anadir.
- Suposicion no verificada: `workflow_run` no lo bloquea la politica por defecto — arquitectura — lo confirma el run E2E sin 33943.
- Suposicion no verificada: el check de `workflow_run` con `GITHUB_TOKEN` lleva `app.id = 15368` — arquitectura (riesgos lo da por igual) — mirar el check-run real del E2E.
- Suposicion no verificada: `pull_requests` lista todos los PR con ese head y `git fetch origin <sha>` trae commits de forks — riesgos — documentacion de GitHub y run real.
- Suposicion no verificada: el segundo padre es siempre el head del PR al mergear por API; no hay «guia de init» aparte de `referencia.md` — riesgos / arquitectura — mirar el merge del E2E y buscar la guia antes de cerrar el criterio 2.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- C3: `init --aplicar-puertas` reconoce carril del segundo padre de un `develop` con merge commit — `http_mock` (commits/develop con 2 padres) — leer solo la cabeza lo pone rojo — arquitectura.
- C3: un carril en el abuelo o en el primer padre no cuenta, sale `puertas-sin-origen` — `http_mock` — recorrer historia o usar `parents[0]` lo pone rojo — riesgos.
- C3: `puertas_de_rama` / doctor no dice `check-sin-publicar` con merge commit — `http_mock` — dejar `CheckRunsDeRama` en ese sitio lo pone rojo — arquitectura.
- C1: perfil `LLAMADOR_CARRIL` acepta el llamador de `carril.md` y rechaza `secrets`, escritura distinta de `checks`, checkout del head y `head_branch` en `run:` — xtask sobre el YAML del doc — relajar el perfil lo pone rojo — arquitectura y riesgos.
- C1: llamador falla cerrado con `pull_requests` de bases distintas — revision del YAML y test xtask si el perfil lo permite — tomar `[0]` lo pone rojo — riesgos.
- C1/C2 (evidencia, no test): run real de carril en el E2E tras borrar 33943 e `init --aplicar-puertas` ok sin fast-forward — repo E2E — con la politica aun presente no vale como evidencia — persona y riesgos.

## Lo que necesita decision de una persona

- Aceptar que los PR desde forks no tienen carril (limite documentado) — cambia el contrato con proyectos publicos con contribuciones externas.
- Aceptar que un SHA con PR a dos bases (hotfix a `main` y `develop`) falle cerrado — protege el minimo pero bloquea ese flujo; es coste de producto, no tecnico.
- Adenda a F1-8 D2 (`carril` pasa a `workflow_run`) — decision de seguridad registrada en ADR, la firma una persona.
- Aprobar el plan entero con `tc2 approve`: no se implementa nada antes.

## Troceo

- Recomendado (supera 60 min): 205a = parte A, `github.rs` segundo padre + tests (C3), ~50 min, sin dependencias externas; 205b = llamador, perfil xtask, docs, adenda ADR y E2E con borrado de 33943 (C1, C2), ~80 min, depende de 205a para el `init` ok sin fast-forward.
- Alternativa: una sola tarea de ~130 min; solo compensa si la revision por pares se quiere hacer una vez sobre el E2E completo.
