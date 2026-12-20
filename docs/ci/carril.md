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

   La tarea sale del nombre de la rama (`feature|fix|chore|hotfix/task-NNN-...`) y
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

En el proyecto, fijado por SHA. `pull_request_target` corre el llamador de la
base, que el PR no puede cambiar (F1-8 D1b), y el reutilizable nunca saca el
head:

```yaml
name: carril
on:
  pull_request_target:
    branches: [develop, main]
    types: [opened, synchronize, reopened]
permissions: {}
jobs:
  carril:
    permissions: { contents: read, actions: read, checks: write }
    uses: charliebk/TaskCodeTwo/.github/workflows/carril.yml@<sha>
    with:
      head-sha: ${{ github.event.pull_request.head.sha }}
      base: ${{ github.event.pull_request.base.ref }}
      rama: ${{ github.event.pull_request.head.ref }}
```

## Limites

- Solo GitHub. En GitLab, `carril` es un job del pipeline y queda fuera.
- Un repo de la 0.16, sin la configuracion de la 2.0, da el check en rojo:
  su `.taskcode/config.yml` no vale para tc2.
