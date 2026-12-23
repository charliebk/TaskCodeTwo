# El check `carril` (TASK-180a)

`tc2 finish` y `tc2 release` miran las puertas de la base del PR, y en
GitHub `main` y `develop` exigen el check `carril`, publicado por la App de
Actions (ADR F1-5 y F1-10). Sin un workflow que lo publique, se quedan en
`esperando` con `falta=carril`. El reutilizable
[`carril.yml`](../../.github/workflows/carril.yml) lo publica.

## Que hace

1. **calcular** (solo lectura, sin secretos): saca la base (nunca el head
   del PR) y compila tc2 a la version del workflow. Trae el head como dato,
   para el `git diff --name-only` contra la base, y corre:

   ```text
   tc2 carril --json --rutas <rutas> --nul [--tarea TASK-NNN]
   ```

   La tarea sale del nombre de la rama (`feature|fix|hotfix/task-NNN-...`) y
   se lee de la rama de estado.
2. **publicar** (`checks: write`, sin checkout): publica el check-run
   `carril` en el head con `GITHUB_TOKEN`.
   - En verde, con el carril en el titulo y
     `carril=... minimo=... declarado=...` en el resumen.
   - En rojo si no hay carril: una politica de la base que no vale (falla
     cerrado), una ruta que no vale o un job caido.

El carril efectivo es el mayor entre el minimo por las rutas y el de la
tarea. El minimo usa `rutas_carril` de la configuracion de `origin/develop`,
como el resto de tc2, tambien en un PR contra `main`. Imponer las
puertas de cada carril (la aprobacion del plan en funcionalidad y riesgo
alto, `revision-ia` en hotfix) es de TASK-180b.

## Llamador

En el proyecto, fijado por SHA. El llamador corre en `workflow_run` de
`verificacion` (como `revision-ia`, F1-8 D1b y adenda de TASK-255): corre
siempre el workflow de la rama por defecto, que el PR no puede cambiar, y el
reutilizable nunca saca el head. No usa `pull_request_target`, que GitHub
bloquea por defecto en repos publicos (el run acaba en `startup_failure` y el
check `carril` no se publica).

```yaml
name: carril
on:
  workflow_run:
    workflows: [verificacion]
    types: [completed]
permissions: {}
jobs:
  base-unica:
    # Los PR de forks llegan sin pull_requests: sin carril.
    if: github.event.workflow_run.event == 'pull_request' && github.event.workflow_run.pull_requests[0] != null
    runs-on: ubuntu-latest
    permissions: {}
    steps:
      - name: Una sola base
        env:
          PRS: ${{ toJSON(github.event.workflow_run.pull_requests) }}
        run: |
          # Un SHA con PR a bases distintas no recibe carril: falla cerrado.
          n=$(printf '%s' "$PRS" | jq -r '[.[].base.ref] | unique | length')
          if [ "$n" != "1" ]; then
            echo "::error::el SHA tiene PR a mas de una base: sin carril"
            exit 1
          fi
  carril:
    needs: base-unica
    permissions: { contents: read, actions: read, checks: write }
    uses: charliebk/TaskCodeTwo/.github/workflows/carril.yml@<sha>
    with:
      head-sha: ${{ github.event.workflow_run.head_sha }}
      base: ${{ github.event.workflow_run.pull_requests[0].base.ref }}
      rama: ${{ github.event.workflow_run.head_branch }}
```

- El llamador no tiene `secrets`, ni checkout del head, y la rama del PR
  (`head_branch`) solo va como entrada `with:`, nunca dentro de un `run:`.
- Corre con cualquier resultado de `verificacion` (sin condicionar a
  `conclusion`): el check `carril` no depende de que la verificacion salga en
  verde.
- Del run disparador solo se usan `head_sha`, la base y la rama; el
  reutilizable recalcula todo desde la base.
- Quien tenga el llamador viejo (`pull_request_target`) puede seguir con el
  mientras GitHub lo permita en su repo, pero no debe dejar los dos: dos
  check-runs `carril` de la misma integracion, y `filter=latest` toma el
  ultimo. Se sustituye uno por otro en la misma rama.

## Limites

- Solo GitHub. En GitLab, `carril` es un job del pipeline y queda fuera.
- Un repo de la 0.16, sin la configuracion de la 2.0, da el check en rojo:
  su `.taskcode/config.yml` no vale para tc2.
- Un PR desde un fork llega sin `pull_requests` en el run de `workflow_run`:
  no recibe carril (como `revision-ia`, F1-15 d7). Si `carril` es
  obligatorio, ese PR no se puede integrar.
- Si el SHA tiene PR a mas de una base, el job `base-unica` falla y no se
  publica ningun check `carril` (falla cerrado).
- El llamador cuelga del nombre `verificacion`: si se renombra ese workflow,
  o se le pone `paths:`, `carril` no se dispara y no se publica (falla
  cerrado). Hay que cambiar el llamador a la vez.
- `tc2 init --aplicar-puertas` y `tc2 doctor` leen los checks del PR que
  integro un merge commit (su segundo padre), asi que el `carril` publicado
  sobre el head del PR vale tras un merge commit sin fast-forward (TASK-254).