# Brainstorm de dominio — TASK-255, ronda 2

Solo lectura. Fuentes: worktree TASK-255 (bfadc918), `tareas/TASK-255/planificacion/plan-final.md` y los ADR citados. Lo de GitHub sale de los documentos del repo salvo aviso.

## Vocabulario e invariantes

1. **«Falla cerrado» = check `carril` en rojo con motivo, no ausencia de check.** F1-5 d4 (`docs/adr/F1-5-puertas-en-github.md:450-452`): `carril` siempre informa; un check obligatorio que no corre deja el PR pendiente para siempre. El llamador nuevo no publica nada en tres casos que documenta como «falla cerrado» (`docs/ci/carril.md:94-101` y adenda F1-8): PR de fork, varias bases (`base-unica` falla, `carril` `skipped`, `publicar` de `carril.yml:191` no corre) y `verificacion` renombrado o con `paths:`. La persona ve `esperando falta=carril`, no `rechazada`; y el fallo de `base-unica` cuelga del SHA de la rama por defecto: no se ve en los checks del PR, solo en Actions.
2. **Un check-run es de un SHA, no de un PR.** El resumen (`carril.yml:171`) no dice la base; nada garantiza que el verde se calculó contra la base de este PR.
3. **Hotfix = dos PR seguidos con el mismo SHA** (`hotfix/*` → `main`, luego vuelta a `develop` con `abrir_esperando`, `crates/tc2/src/terminar/mod.rs:582-602`; F1-3:213-218). Normalmente no se solapan; sí si alguien abre la vuelta antes.
4. **`workflow_run` corre el fichero de la rama por defecto** (`docs/ci/revision-ia.md:110, 118, 203-204`). En el E2E (`main`) el llamador nuevo no actúa hasta release u hotfix; en TaskCodeTwo (`develop`) al integrarse.
5. **Viejo y nuevo viven en ramas distintas.** `carril.md:84-87` («se sustituye en la misma rama») no es posible: quitar el viejo de todas las bases y poner el nuevo en la rama por defecto.
6. **El ámbito de `carril` hereda el `branches:` de `verificacion`** (`docs/ci/verificacion-reutilizable.md:103`; E2E añade `lote`). Con `merge_group` (F1-7) el `if:` lo descarta y la cola se atasca: ya pasaba con el viejo; decirlo en límites.
7. **F1-5:442: `carril` se relanza con cada review, edición y push.** Las puertas de TASK-180b dependen de cosas que cambian sin push (plan aprobado, dos aprobaciones en riesgo alto, `## Resultado`, `revision-ia` en hotfix).

## Dónde lo técnicamente correcto es incorrecto aquí

1. **(IMPORTANTE) «Varias bases: falla cerrado» puede fallar abierto.** Si el SHA ya tiene `carril` verde de la otra base, `base-unica` no publica nada y `filter=latest` toma el verde viejo para el PR nuevo; un PR a `main` pasaría con un carril calculado sin el tipo `hotfix` (F1-10:164). Debe publicarse `carril` en rojo sobre el SHA con motivo («el SHA tiene PR a varias bases»). Igual para forks («PR de fork: sin carril»): basta `checks: write`, sin secretos.
2. **Forks: el motivo bueno no es el de `revision-ia`** (que necesita secretos, F1-15 d7), sino que un PR de fork no tiene tarea en la rama de estado (y su `head_branch` podría nombrar una tarea ajena). Falta el camino en `carril.md:96`: quien mantiene trae los commits a una rama de tarea propia (`tc2 start`, fetch/cherry-pick) y abre su PR.
3. **(MENOR) Corre aunque `verificacion` falle: correcto,** pero el carril aparece al terminar `verificacion` (decenas de minutos), no a los segundos: decirlo en `carril.md`.
4. **(IMPORTANTE) Desaparece el relanzado por review: correcto hoy, incorrecto para 180b.** Hoy `carril.yml:162` no impone puertas y el viejo solo usaba opened/synchronize/reopened. Pero la adenda no dice que cae F1-5 d4 «se relanza con cada review»: con las puertas de 180b el check quedaría rojo hasta otro push o re-run, y en hotfix `carril` y `revision-ia` se disparan a la vez con el mismo `workflow_run` (carrera estructural). La adenda debe dejarlo como restricción heredada por 180b (F1-5 d4 y F1-5:593).
5. **Migración con el llamador viejo fijado por SHA: huevo y gallina fuera del E2E.** Proyecto público con `main` por defecto, rulesets con `carril` y `pull_request_target` bloqueado: la tarea que cambia el llamador y la release que lo lleva a `main` necesitan `carril`. Hace falta bypass o quitar la regla un momento: documentarlo en `carril.md` como procedimiento de migración. A favor: el contrato del reutilizable no cambia, se puede mantener el SHA de `uses:`. Ni `init` ni `doctor` detectan el llamador viejo.
6. **El orden del E2E es correcto** (sustituir en `main` y `develop`, run verde, borrar 33943); que el plan explique por qué hacen falta las dos ramas.

## Preguntas para una persona

1. Forks: ¿`carril` rojo con motivo y camino documentado (recomendado) o sin check?
2. Varias bases: ¿publicar `carril` rojo (recomendado; `base-unica` necesitaría `checks: write` o pasar el rojo al reutilizable, toca `LLAMADOR_CARRIL`)? ¿Añadir `base=<rama>` al resumen?
3. Relanzado para 180b: ¿push o re-run para refrescar, otro disparador, o relanzar desde `tc2 finish`? ¿Y la carrera con `revision-ia`? Dejarlo escrito como restricción.
4. Rama por defecto de los proyectos destino y si alguno, aparte del E2E, tiene rulesets con `carril` y el llamador viejo.
5. Cola de merge con `carril` obligatorio: ¿límite documentado o tarea aparte?
6. ¿Es aceptable que el carril aparezca al acabar `verificacion`?
