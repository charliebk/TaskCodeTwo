## Enfoque propuesto
Duracion estimada: 330 min (de la rama abierta al cierre con merge; senales: 4-5 ficheros de codigo (carril.rs de seleccion, git/estado.rs, carril.yml, workflows.rs, docs/ci/carril.md), 3 capas (tc2, workflow, lint), 3 criterios, E2E con PR reales y dependencia de TASK-205)
Quien decide el rojo es `tc2 carril` (`--base`, `--rama`, `--firma <json>`), no el bash del yml; la puerta sale de `carril::politica(...).plan` (arquitectura). Las puertas leen el quien, nunca el que: approve firmado por una persona de `origin/develop` con `Plan-Blob` vigente, y `revision-ia` solo si su `app.id` es `plataforma.revisor_id` (riesgos).
Orden: (1) tc2: busqueda del ultimo approve en la rama de estado y puerta del plan; (2) `carril.yml` job `calcular`: tc2 da el SHA y `gh api .../commits/<sha>` se vuelca en crudo (patron de revision-ia.yml l. 264-330), mas `concurrency` por head-sha; (3) TASK-205; (4) hotfix con `revision-ia` por `workflow_run` y D6a con `pull-requests: read` (arquitectura).
Hasta (4), hotfix y riesgo alto con 2+ personas salen en rojo con motivo literal («revision-ia sin imponer», «D6a sin imponer»), nunca en verde (riesgos; ver desacuerdos). Fallo cerrado siempre: ningun paso nuevo con `|| true`.

## Reutilizacion (Regla 4D)
- `Firma::cuenta_como_aprobacion` — crates/tc2/src/plataforma/mod.rs:124 — reglas 1-4 de F1-6 D3; hoy solo la usan tests (tests/plataforma.rs:751, plataforma_e2e.rs:364, plataforma_gitlab.rs:754-790, plataforma_gitlab_e2e.rs:454); la regla 5 (`Plan-Blob`, const `PLAN_BLOB` en plan/aprobar.rs:47, usos l. 172 y 384) la comprueba `tc2 carril` con git local (arquitectura).
- `CommitApi` → `Firma` de `firma_commit` — crates/tc2/src/plataforma/github.rs:1152 — deserializar el JSON crudo de `gh api` con el mismo mapeo, sin reescribirlo (hallado por el unificador en la busqueda 4D; ningun rol lo nombro).
- `CHECKS_DEL_REVISOR` — crates/tc2/src/plataforma/puertas.rs:247 (uso l. 310) y `plataforma.revisor_id` de config — filtro por origen del check `revision-ia` (riesgos); `de_base_o_suelo` (config/mod.rs:598) para `Personas` de la base (arquitectura).
- Nuevo: busqueda del ultimo commit `Operacion: approve` con `Plan-Blob` de la tarea, junto a `Sello` en git/estado.rs (arquitectura) — no vale `aprobada_desde` (revision/operacion.rs:197) porque lee la tabla de Transiciones, que es el que y no el quien.

## Desacuerdos entre roles, y como se resuelven
- Estado intermedio de la parte que va antes de la 205 — arquitectura: «el check solo sube puertas», publicarla sin la puerta de hotfix no es retroceso / riesgos: D6a o hotfix sin imponer dan rojo explicito, «nunca verde silencioso» — gana riesgos — es la opcion de fallo cerrado; el verde de un hotfix sin revision seria el sello que cualquiera pone.
- Carreras al publicar — arquitectura: «`publicar` no cambia» / riesgos: `concurrency` por head-sha que cancele el run en curso y releer el ultimo `revision-ia` por `completed_at` antes de publicar — gana riesgos — un run viejo en verde que publica despues de uno rojo rompe el fallo cerrado; la relectura entra con el hotfix (parte c).
- Origen de `revision-ia` — arquitectura lo nombra de pasada («check revision-ia de la App del revisor») / riesgos lo exige con `revisor_id` ausente o 0 = rojo — no es desacuerdo de fondo; gana la forma estricta de riesgos.
- Verde que se queda viejo (desaprobar o replanificar sin commit nuevo en el PR) — riesgos lo deja a arquitectura / arquitectura no lo trata — se declara como limite en docs/ci/carril.md en las partes a y b; relanzar `carril` se reabre en la parte c con la topologia de la 205.
- Tareas aprobadas con la 0.16 sin approve firmado — riesgos: «decide dominio» / no hay rol de dominio — rojo (fallo cerrado); la salida es volver a aprobar con `tc2 approve`.
- Salida que falto: dominio — no se lanzo (heuristica media: 2 roles) — pierde quien fija «firmante de la lista» y que pasa con lo aprobado en la 0.16; arquitectura lo asume por el.

## Riesgos aceptados y que los contiene
- Hotfix bloqueado para siempre (sin App del revisor, cuota agotada, PR desde fork) — riesgos — motivo literal «sin check revision-ia de la App <id>»; la via de escape sin tocar ajustes de GitHub queda a la persona.
- Al subir el SHA del reutilizable, PR abiertos de funcionalidad, riesgo alto o hotfix pasan de verde a rojo — riesgos — reversible fijando el SHA anterior; consumidores conocidos: repo E2E y docs/ci/carril.md.
- Choque con TASK-205 en carril.yml, docs/ci/carril.md y el llamador — riesgos — las partes a y b no cambian eventos ni lint; la c va despues de la 205 (arquitectura).
- Fallo de API al leer firma o check — riesgos — rojo «no se pudo comprobar», distinto de «falta la aprobacion».
- Aprobacion de hito con varios `Plan-Blob` en un commit (plan/aprobar.rs:375) — riesgos — la busqueda nueva lee todos los trailers, con test.
- Sin cubrir: criterio 2 y la parte «minimo 2 personas» del objetivo no se cumplen hasta la parte c, que depende de la 205 — las partes a y b dan rojo explicito en esos casos.
- Suposicion no verificada: el `GITHUB_TOKEN` con `contents: read` devuelve `commit.verification` y `committer` de un commit de la rama de estado — arquitectura y riesgos — mirarlo en el primer run E2E de la parte b.
- Suposicion no verificada: limite de 3 niveles en la cadena `verificacion` → `revision-ia` → `carril` por `workflow_run` — riesgos y arquitectura — probarlo antes de disenar la parte c.
- Suposicion no verificada: `Personas` se carga de la base sin red y ningun ADR fija `carril` en `pull_request_target` (F1-8) — arquitectura — leer config/mod.rs:598 y los ADR de F1-8.
- Suposicion no verificada: la regex de rama sin sufijo `[a-z]` de revision-ia.yml (l. 328, 365; verificado por riesgos) no afecta a la parte c — arquitectura — revisarla en la parte c.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; se respeta):
- C1: rojo en funcionalidad y riesgo alto con `plan_aprobado: true` y sin commit approve firmado — rama de estado de fixture — leer el campo del yaml en vez del commit — riesgos
- C1: rojo con approve firmado por una no-persona o con `Plan-Blob` distinto del `plan-final.md` actual — git local con `allowed_signers` (patron de tests/aprobar.rs:168) — quitar la regla 5 o `cuenta_como_aprobacion` — riesgos y arquitectura
- C1: rojo «no se pudo comprobar» si el JSON de la firma falta o no se parsea — `tc2 carril --firma` — un `|| true` o tratar el error como aprobado — riesgos
- C2: rojo en hotfix con `revision-ia` en `success` de otra App o con `revisor_id` ausente/0 (en partes a y b, rojo «revision-ia sin imponer») — JSON de check-runs de fixture — quitar el filtro de `app.id` — riesgos
- C2/C3 parte c: verde con `revision-ia` de la App del revisor y D6a con firmante distinto del aprobador; rojo con el mismo — E2E real — quitar la comparacion de D6a — riesgos
- C3: verde con approve firmado vigente, incluido un approve de hito con varios `Plan-Blob` — fixture de estado — leer solo el primer trailer — riesgos
- C3 E2E: PR real en el repo E2E, rojo sin approve y verde con el, con la politica 33943 intacta — GitHub real — revertir el paso nuevo de `calcular` — arquitectura

## Troceo
### Parte a: puerta del plan en tc2 (90 min)
- Busqueda del approve en git/estado.rs, `--base/--rama/--firma` en `tc2 carril`, puerta con `cuenta_como_aprobacion` + `Plan-Blob`, rojo explicito en hotfix y D6a; tests C1 y C3 de fixture.
### Parte b: carril.yml y E2E antes de la 205 (75 min)
- Paso nuevo en `calcular` con `contents: read`, `concurrency` por head-sha, limite del verde viejo en docs/ci/carril.md; E2E con la politica 33943 intacta.
### Parte c: hotfix y D6a tras TASK-205 (165 min)
- `carril` por `workflow_run` de `revision-ia`, filtro `app.id`, relectura antes de publicar, D6a con `pull-requests: read`, apertura del lint solo en el perfil `carril`; E2E. Depende de la 205.

## Lo que necesita decision de una persona
- Abrir la lista blanca del lint (F1-8, xtask/src/workflows.rs perfil `carril`) a `pull-requests: read` y `workflow_run` para la parte c — es una decision de seguridad que Carlos aparco el 2026-12-09; ningun rol puede reabrir un ADR.
- Hacer la TASK-205 (borrar la politica 33943, punto sin retorno segun riesgos) antes de la parte c — exige ajustes de GitHub y la persona esta de viaje.
- Via de escape del hotfix bloqueado (sin App, sin cuota, PR desde fork) que no toque ajustes de GitHub — ningun rol la diseno y cualquier escape debilita el fallo cerrado.
- Aprobar el plan entero con `tc2 approve`: no vale hasta entonces y no se implementa nada antes.
