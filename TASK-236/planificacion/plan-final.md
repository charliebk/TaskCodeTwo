# Plan — TASK-236: check carril parte b: paso calcular, concurrency y E2E antes de la 205 (troceo de TASK-180b)

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se señalan, no se promedian. Reaprovecha el plan de TASK-180b, sección Troceo, parte b, con las rutas y líneas comprobadas en `develop` dfa8b4df. Depende de TASK-235: sin `--base`/`--firma` en `tc2 carril` no hay nada que llamar.)

## Enfoque propuesto

Duracion estimada: 110 min (de la rama abierta al cierre con merge; señales: 3 ficheros (`.github/workflows/carril.yml`, `docs/ci/carril.md`, `xtask/src/workflows.rs`), sin eventos ni permisos nuevos, E2E con PR reales en el repo E2E (cada ejecución de `calcular` compila tc2, unos 5-8 min) y una parada de la persona para `tc2 approve` en el E2E; la estimación de la tarea da 95-144)

Todo cabe en el job `calcular` actual (`contents: read`, `actions: read`; `carril.yml:64-70`), sin abrir el lint F1-8 (arquitectura). Orden:

1. **`concurrency` en la raíz** de `carril.yml`: `group: carril-${{ github.repository }}-${{ inputs.head-sha }}`, `cancel-in-progress: true` (arquitectura; riesgos, modo 2). En la raíz para que la ejecución nueva espere a que la vieja acabe entera, `publicar` incluido.
2. **El paso «Carril efectivo» (l. 138-181) se parte en tres** (arquitectura):
   - «Puertas sin firma», sin token: `tc2 carril --json --rutas ... --nul [--tarea] --base "$BASE" --rama "$RAMA"`; si sale `puertas=falta:firma-sin-leer`, guarda `aprobaciones`, cada SHA validado con `^[0-9a-f]{40}$` (riesgos, modo 3).
   - «Firma del approve», con `GH_TOKEN: ${{ github.token }}` y sin tc2: `gh api --method GET "repos/$REPO/commits/$sha"` en crudo por cada SHA y `jq -s` a `firmas.json` (patrón de «Ronda anterior», `revision-ia.yml:271-330`), con `set -euo pipefail` y sin `||` (riesgos, modo 4).
   - «Carril efectivo», sin token: la misma orden con `--firma firmas.json` cuando hubo SHAs. **Verde solo con `codigo=0`, `resultado=ok` y `claves.puertas == "ok"`**, más la condición de tarea leída de l. 160 (riesgos, modo 1). Título con puerta que falta: `carril: falta <motivo>`; resumen con `puertas=...`; delimitador aleatorio como hoy (l. 173-181).
3. **`publicar`** (l. 183-220): sin cambios de lógica.
4. **Guía y comentarios**: cabecera de `carril.yml` (l. 18-19) y `docs/ci/carril.md` (l. 9-32, «Limites» l. 57-61): puertas que impone (plan aprobado y firmado en funcionalidad y riesgo alto), las que salen en rojo con motivo hasta la parte c (hotfix `revision-ia-sin-imponer`, `d6a-sin-imponer`), el `concurrency` y el **límite del verde viejo**: tras `tc2 approve`, una desaprobación o una replanificación sin commit nuevo, hay que relanzar la ejecución («Re-run all jobs») o empujar.
5. **Tests de xtask** (`xtask/src/workflows.rs`, sección «Check carril», l. 3527-3680) y después el **E2E** (ver Plan de pruebas).

## Reutilizacion (Regla 4D)

- Job `calcular` y su paso «Head del PR como dato» — `.github/workflows/carril.yml:64-137` — ya traen la base, el head como dato y la rama de estado (l. 136) con `contents: read`; no se añade job ni permiso (arquitectura).
- Patrón de volcado en crudo para que decida tc2 — `.github/workflows/revision-ia.yml:271-330` («Ronda anterior») — mismo `gh api --method GET` y la decisión en tc2 (arquitectura).
- Validación de SHA en bash — `carril.yml:127-129` y `204-206` — misma forma para los SHA de `aprobaciones` (riesgos).
- Delimitador aleatorio del resumen — `carril.yml:173-181` — se conserva.
- Test que ejecuta el `run:` con dobles — `el_check_carril_falla_cerrado`, `xtask/src/workflows.rs:3608` (JSON de fixture en l. 3640-3642) — se amplía con los casos de `puertas` en vez de escribir otro arnés; `el_workflow_del_carril_pasa_el_lint` (l. 3535) y `lint_carril` (l. 628) se reutilizan tal cual.
- Test de concurrencia — patrón de `la_concurrencia_es_por_pr_o_ref`, `xtask/src/workflows.rs:2049` — se copia la forma de leer el grupo, apuntado a `carril.yml`.
- Llamador y repo E2E de TASK-195b (`charliebk/taskcodetwo-e2e-github`, llamador `@ad81e38c` en `main` y `develop`, política 33943) — se reutilizan; solo se sube el SHA.
- Nuevo: ningún workflow, función ni fichero; solo pasos dentro de `calcular`.

## Desacuerdos entre roles, y como se resuelven

- **Dónde va `concurrency`** — arquitectura: en la raíz del reutilizable, con el llamador como plan B si no se aplica / riesgos: la marca como supuesto sin verificar y no propone sitio — gana arquitectura, con la condición de riesgos: el E2E lo comprueba con dos ejecuciones sobre el mismo head antes de cerrar; si no se aplica, pasa al llamador de `docs/ci/carril.md` y se dice en `## Resultado`.
- **Token y tc2 en el mismo paso** — el precedente de `revision-ia.yml` (l. 271-330) corre tc2 en el paso que tiene `GH_TOKEN` / arquitectura los separa — gana arquitectura: no cuesta nada y deja tc2 sin token (la alternativa descartada en el brainstorm de TASK-180b era justo meter el token en tc2); riesgos no discrepa.
- **Verde viejo** — riesgos: declararlo como límite / arquitectura: límite más instrucción de «Re-run» — no es desacuerdo; queda la versión de arquitectura (límite con salida concreta). Relanzar solo se reabre en la parte c con los eventos de la TASK-205.
- **Alarma**: los dos roles discrepan poco porque parten del mismo plan de TASK-180b, ya consolidado; no es señal de calidad, es contexto compartido. Faltaron dominio y testing (2 roles por complejidad): el plan de pruebas lo redacta el unificador con los modos de fallo de riesgos.

## Riesgos aceptados y que los contiene

- Verde viejo tras desaprobar o replanificar sin commit nuevo — riesgos — límite escrito en `docs/ci/carril.md`; se corrige en la parte c (TASK-237).
- Al subir el SHA del llamador, PR abiertos de funcionalidad o riesgo alto en el E2E pasan a rojo — riesgos — reversible volviendo a `@ad81e38c`.
- Hotfix y riesgo alto con 2 o más personas en rojo con motivo hasta la parte c — decisión de Carlos del 2026-12-19.
- Suposición no verificada: el GITHUB_TOKEN con `contents: read` devuelve `commit.verification` y `committer` de un commit de la rama de estado — riesgos y arquitectura — es lo primero que se mira en el E2E; si `committer` sale `null`, rojo (no verde) y se revisa el correo de firma de la persona.
- Suposición no verificada: `concurrency` en la raíz de un `workflow_call` — arquitectura — ver desacuerdo 1.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; se respeta):

- C1 (carril.yml calcula la puerta con `contents: read` y `concurrency` por head-sha, documentado) — tests de xtask, sin red:
  1. `el_check_carril_falla_cerrado` ampliado: con JSON `resultado=ok` y `puertas=ok` → `conclusion=success`; con `resultado=ok` y `puertas=sin-evaluar` o sin `puertas` → `failure`; con `rechazada motivo=puerta puertas=falta:sin-aprobacion` → `failure` y título `carril: falta sin-aprobacion`. Mutación que lo detecta: volver a la condición de l. 160 sin `puertas`.
  2. Test nuevo de forma: `concurrency.group` de la raíz contiene `inputs.head-sha` y `cancel-in-progress` es `true`; `calcular` sigue con solo `contents: read` y `actions: read`; el único paso con `GH_TOKEN` en `calcular` que no es «Version de tc2» no corre `tc2`; ningún paso nuevo tiene `|| true`. Mutación: quitar el grupo, añadir `checks: read` o un `|| true` en la firma.
  3. Test de contenido de `docs/ci/carril.md`: nombra la puerta del plan, el `concurrency` y el límite del verde viejo con «Re-run». Mutación: borrar la sección de límites.
- C2 (E2E con la política 33943 intacta: rojo sin plan aprobado y verde con él) — GitHub real, en `charliebk/taskcodetwo-e2e-github`:
  1. PR de una tarea de funcionalidad del E2E sin `tc2 approve` → check-run `carril` de la App 15368 en `failure`, título `carril: falta sin-aprobacion` (o `firma-sin-leer` no puede salir: sin approve no hay SHA). Mutación: revertir el paso nuevo de `calcular` (el check volvería a verde).
  2. La persona lanza `tc2 approve` de esa tarea en el E2E; «Re-run all jobs» → `success` con `puertas=ok` en el resumen; en el log, el JSON de `commits/<sha>` con `verification.verified=true` y `committer` de la persona. Antes y después, `gh api repos/.../actions/permissions` (solo lectura) muestra la política 33943 sin cambios.
  3. Dos ejecuciones seguidas sobre el mismo head (dos «Re-run» casi a la vez): la segunda espera o cancela la primera y el último check-run publicado es el de la segunda. Si no, se aplica el plan B del desacuerdo 1.

**Qué necesita el E2E** (sin tocar ajustes de GitHub):
- Repo de pruebas `charliebk/taskcodetwo-e2e-github`, con la política de Actions 33943 en pie y el llamador `carril.yml` en `main` y `develop`.
- Identidad del agente: App `tc2-agente-charliebk` (App ID 5832411), con `TC2_E2E_REPO`, `TC2_E2E_APP_ID` y `TC2_E2E_APP_CLAVE` (la clave por ruta, nunca leída ni mostrada). Con ella se crean la tarea y la rama de prueba y se abre el PR.
- Subir el SHA del llamador al commit de TASK-236 (empujado a `charliebk/TaskCodeTwo`): toca `.github/workflows/` del E2E, que la App 5832411 no puede empujar (sin permiso `workflows`, F1-8; D7a de F1-10). Se hace con el token de `gh` de la persona (`TC2_E2E_TOKEN`), como los PR 36 y 37 de preparación de TASK-195b; si eso no procede, lo empuja Carlos.
- La persona: `tc2 approve` de la tarea de prueba en su clon del E2E, con `TC2_TOKEN_PERSONA` y su clave de firma (RR-04); su clave tiene que estar dada de alta en GitHub como clave de firma y su cuenta en `.taskcode/personas.yml` de `develop` del E2E.
- No hace falta la App del revisor (5846307) ni la suscripción: no se prueba `revision-ia`.
- Limpieza al terminar: cerrar los PR de prueba, borrar las ramas de prueba del E2E y el clon en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-236-e2e`, tras comprobar que no queda nada sin subir. El llamador nuevo se queda.

## Lo que necesita decision de una persona

- Aprobar este plan con `tc2 approve TASK-236` (RR-04).
- Durante el E2E, una parada de la persona: el `tc2 approve` de la tarea de prueba en el repo E2E (el agente no aprueba). Es la única forma de tener un approve firmado nuevo.

## Troceo

No se trocea aunque pase de 60 min: el cambio del workflow y su E2E son el mismo criterio visto desde dos lados (el E2E es la prueba de que el `calcular` nuevo funciona en GitHub real), y separar el yml de su E2E dejaría publicado un reutilizable sin evidencia real o un E2E sin nada que probar. El grueso del tiempo son esperas de CI y de la persona, que no se reducen troceando.

## Decisiones de la persona

- **Approve del E2E**: se pide a Carlos un `tc2 approve` nuevo sobre la tarea de prueba (opción fiel: prueba rojo → approve → «Re-run» → verde en el mismo PR). Si Carlos no puede, la alternativa es reutilizar un approve firmado ya existente en el E2E (por ejemplo, el de TASK-910 si su `Plan-Blob` sigue vigente) en un PR nuevo; da el verde pero no el paso de rojo a verde en el mismo PR. Se elige la primera; la segunda solo con su visto bueno.
- **Subida del SHA del llamador en el E2E** con el token de `gh` de la persona, como en TASK-195b; no cambia ajustes ni la política 33943.
- **`concurrency`** en la raíz del reutilizable; si el E2E muestra que no se aplica, va al llamador y se documenta (opción más segura que dejar la carrera abierta).
- **Verde viejo**: límite documentado con «Re-run» hasta la parte c; no se añaden eventos ni permisos (el lint F1-8 solo se abre en la parte c, en el perfil `carril`, como decidió Carlos).
- **Hotfix y riesgo alto con 2 o más personas**: rojo con motivo hasta la parte c (TASK-237), que va después de TASK-205.
