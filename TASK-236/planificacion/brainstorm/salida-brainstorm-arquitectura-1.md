## Enfoque propuesto, con rutas y nombres concretos

La parte b lleva al workflow lo que la parte a (TASK-235) dejó en tc2. Sin cambiar eventos, permisos de los jobs ni el lint: todo cabe en el job `calcular` actual (`contents: read`, `actions: read`; `.github/workflows/carril.yml:64-70`). `publicar` (l. 183-220) no cambia salvo el texto.

1. **`concurrency` por head-sha** en la raíz de `carril.yml` (hoy no tiene; los únicos precedentes son `ci.yml:20-22`, `release.yml:48-50` y la de job de `verificacion.yml:327-329`):
   ```yaml
   concurrency:
     group: carril-${{ github.repository }}-${{ inputs.head-sha }}
     cancel-in-progress: true
   ```
   En la raíz y no por job: así la ejecución nueva espera a que la vieja termine entera, incluido su `publicar` con `if: always()`, y la última publicación es siempre la de la ejecución más nueva. El prefijo `carril-` evita chocar con un grupo del llamador.
2. **El paso «Carril efectivo» (l. 138-181) se parte en tres**, para que el token y tc2 no compartan paso:
   - «Puertas sin firma» (sin token): `tc2 carril --json --rutas ... --nul [--tarea] --base "$BASE" --rama "$RAMA"`. Si sale `puertas=falta:firma-sin-leer`, deja en un fichero la lista `aprobaciones` (cada una validada como 40 hex en bash).
   - «Firma del approve» (con `GH_TOKEN: ${{ github.token }}`, sin tc2): por cada SHA, `gh api --method GET "repos/$REPO/commits/$sha"` volcado en crudo; `jq -s` los junta en `firmas.json`. Patrón de «Ronda anterior» (`revision-ia.yml:271-330`), que también vuelca JSON en crudo para que decida tc2. Con `set -euo pipefail` y sin `|| true`: si falla, el paso falla y `publicar` pone rojo.
   - «Carril efectivo» (sin token): la misma orden con `--firma firmas.json` cuando hubo SHAs; si no, la salida de la primera pasada. Verde solo con `codigo=0`, `resultado=ok`, `claves.puertas == "ok"` y, en rama de tarea, sin `tarea-no-leida` (la condición de l. 160 más `puertas`).
3. **Título y resumen** del check: con puerta que falta, `carril: falta <motivo>` y el resumen con `carril=... puertas=falta:<motivo>`; se conserva el delimitador aleatorio (l. 173-181).
4. **Comentarios y guía**: cabecera de `carril.yml` (l. 18-19 dicen que las puertas son de TASK-180b) y `docs/ci/carril.md` (l. 28-32 lo mismo): qué puertas impone ya (plan aprobado en funcionalidad y riesgo alto), cuáles salen en rojo con motivo hasta la parte c (hotfix, D6a), el `concurrency` y el **límite del verde viejo**: el check se calcula al abrir o empujar; tras `tc2 approve`, una desaprobación o una replanificación sin commit nuevo hay que relanzar la ejecución («Re-run all jobs») o empujar.
5. **Tests de xtask** en `xtask/src/workflows.rs` (sección «Check carril», l. 3527-3680): `el_workflow_del_carril_pasa_el_lint` (l. 3535) sigue en verde; `el_check_carril_falla_cerrado` (l. 3608), que ya ejecuta el `run:` con dobles y JSON de fixture (l. 3640-3642), gana los casos con `puertas`; un test nuevo comprueba el grupo de `concurrency` (patrón de `la_concurrencia_es_por_pr_o_ref`, l. 2049).
6. **E2E** en `charliebk/taskcodetwo-e2e-github`, que ya tiene el llamador de `carril.yml` en `main` y `develop` fijado a `@ad81e38c` y la política de Actions 33943 (TASK-195b, `## Resultado`): subir el SHA del llamador al commit de esta tarea, PR de una tarea de funcionalidad sin approve → rojo; `tc2 approve` de la persona y «Re-run» → verde.

## Qué se extiende y qué se crea

- Se extiende `carril.yml` (job `calcular` y raíz), `docs/ci/carril.md` y los tests de `xtask/src/workflows.rs`.
- No se crea ningún workflow, entrada de `workflow_call` ni permiso. No se toca tc2 (lo hizo TASK-235); si el E2E destapa un fallo de tc2, se corrige aquí en el mismo módulo.

## Límites que cruza

- **Contrato del reutilizable con sus llamadores**: mismas entradas (`head-sha`, `base`, `rama`, `tc2-sha`) y mismos permisos del llamador (`contents: read, actions: read, checks: write`); cambia el resultado: PR de funcionalidad o riesgo alto sin approve firmado pasan de verde a rojo al subir el SHA.
- **Lista blanca F1-8 (perfil `carril`, `xtask/src/workflows.rs:476-482`)**: sin cambios; `concurrency` no la toca `lint_con` (l. 650-697).
- **Repo E2E**: un PR que cambia su llamador (un fichero de `.github/workflows/`) y PR de prueba. No toca ajustes de GitHub (rulesets, políticas de Actions).

## La decisión de diseño que más me preocupa

`concurrency` en la raíz de un reutilizable. Si GitHub no la aplica en un `workflow_call` como en un workflow normal, o la combina mal con una del llamador, el «run viejo que publica el último» sigue abierto. Alternativa: documentarla en el llamador de `docs/ci/carril.md`, que es el que sí controla la ejecución entera. Hay que verlo en el E2E (dos ejecuciones seguidas sobre el mismo head) antes de cerrar; si no se aplica, va al llamador y se dice en la guía.
