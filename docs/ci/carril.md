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
   tc2 carril --json --rutas <rutas> --nul --base <base> --rama <rama> [--tarea TASK-NNN]
   ```

   Con `--base` y `--rama`, tc2 evalua tambien las puertas del carril
   (seccion «Puertas»). Si pide la firma del approve (`aprobaciones` en el
   JSON), un paso sin tc2 lee cada commit con `gh api` y el GITHUB_TOKEN de
   solo lectura, y tc2 se repite una vez con
   `--firma <fichero>`: el workflow no interpreta la firma, solo la trae.

   La tarea sale del nombre de la rama de tarea, `<tipo>/task-NNN[a]-...`
   con cualquier tipo de `TIPOS` salvo `release` (hoy
   `(feature|fix|chore|hotfix)/task-NNN-...`): `release` no tiene rama de
   tarea, `tc2 start` la rechaza con `tipo-release`. La tarea se lee de la
   rama de estado. `revision-ia.yml` saca la tarea con la misma regla.
   Los consumidores fijados por SHA siguen sacando sin tarea sus ramas
   `chore/task-*` (y, en `revision-ia`, las de subtarea con letra) hasta que
   suban el SHA de `carril.yml` y `revision-ia.yml`; al subirlo, una rama
   `chore/task-NNN-*` cuya tarea no se lea da `carril` en rojo.
2. **publicar** (`checks: write`, sin checkout): publica el check-run
   `carril` en el head con `GITHUB_TOKEN`.
   - En verde solo si tc2 da `ok` con `puertas=ok`, con el carril en el
     titulo y `carril=... minimo=... declarado=... puertas=ok` en el resumen.
   - En rojo si no hay carril: una politica de la base que no vale (falla
     cerrado), una ruta que no vale o un job caido.
   - En rojo con `carril: puertas (<motivos>)` si falta una puerta.
   - En rojo, sin calcular, si el llamador pasa `motivo-rojo` (varias bases,
     fork, run sin PR o `base-unica` caida), con un texto fijo por motivo.

El carril efectivo es el mayor entre el minimo por las rutas y el de la
tarea. El minimo usa `rutas_carril` de la configuracion de `origin/develop`,
como el resto de tc2, tambien en un PR contra `main`.

Los runs de `carril` del mismo head van en cola (`concurrency` por
repositorio y `head-sha`, sin cancelar el que corre): el que corre acaba
entero, `publicar` incluido, y el ultimo en empezar es el que publica el
ultimo.

## Puertas

El titulo del rojo lleva los motivos literales de tc2. Que significan:

| Motivo | Que significa | Que hacer |
|---|---|---|
| `falta:sin-aprobacion` | La tarea (o una de sus partes) no tiene el **approve del plan** vigente (`tc2 approve`). No es la review del PR. | La persona aprueba el plan con `tc2 approve`; despues, refrescar el check (ver «Limites»). |
| `falta:firma-no-vale` | El commit del approve no tiene firma verificada por la plataforma, o no es de una persona de `personas.yml` de la base. | Aprobar de nuevo con la clave de firma dada de alta en GitHub y un correo enlazado a la cuenta. |
| `falta:revision-ia-sin-imponer` | Hotfix a `main`: la puerta de `revision-ia` aun no se impone. | Nada en el PR: sale en rojo hasta TASK-237. |
| `falta:d6a-sin-imponer` | Riesgo alto con dos o mas personas en la lista: la doble aprobacion aun no se impone. | Nada en el PR: sale en rojo hasta TASK-237. |
| `tarea-no-leida` | La rama nombra una tarea que no se lee de la rama de estado. | Comprobar que la tarea existe en `taskcodetwo/tareas` y que la rama es la suya. |
| `sin-tarea` | El carril exige plan y la rama no nombra ninguna tarea (por ejemplo, un PR de release `develop`→`main` con codigo). | Ver «Limites»: las releases con codigo salen en rojo hasta TASK-237. |
| `falta:firma-sin-leer`, `firma-de-otro-commit`, `no-se-pudo-comprobar` | El workflow no trajo bien la firma del approve. | Es un fallo de CI, no algo que la persona deba hacer: mirar el log del paso «Firma del approve». |

Otros motivos de la politica salen igual, literales, con el diagnostico de
tc2 en el resumen.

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
    # Forks y runs sin PR tambien pasan: carril los publica en rojo.
    if: github.event.workflow_run.event == 'pull_request'
    runs-on: ubuntu-latest
    permissions: {}
    outputs:
      motivo: ${{ steps.base.outputs.motivo }}
    steps:
      - name: Una sola base
        id: base
        env:
          PRS: ${{ toJSON(github.event.workflow_run.pull_requests) }}
          HEAD_REPO: ${{ github.event.workflow_run.head_repository.full_name }}
          REPO: ${{ github.repository }}
        run: |
          set -eu
          # Sin PR: fork u otro run sin PR. PR a bases distintas: rojo, nunca
          # una base al azar. Una sola base: sin motivo.
          n=$(printf '%s' "$PRS" | jq -r '[.[].base.ref] | unique | length')
          case "$n" in
            1) motivo= ;;
            0) if [ "$HEAD_REPO" != "$REPO" ]; then motivo=fork; else motivo=sin-pr; fi ;;
            *) motivo=varias-bases ;;
          esac
          echo "motivo=$motivo" >> "$GITHUB_OUTPUT"
  carril:
    needs: base-unica
    if: ${{ !cancelled() && github.event.workflow_run.event == 'pull_request' }}
    permissions: { contents: read, actions: read, checks: write }
    uses: charliebk/TaskCodeTwo/.github/workflows/carril.yml@<sha>
    with:
      head-sha: ${{ github.event.workflow_run.head_sha }}
      base: ${{ github.event.workflow_run.pull_requests[0].base.ref }}
      rama: ${{ github.event.workflow_run.head_branch }}
      motivo-rojo: ${{ needs.base-unica.result != 'success' && 'base-unica-caida' || needs.base-unica.outputs.motivo }}
```

- El llamador no tiene `secrets`, ni checkout del head, y la rama del PR
  (`head_branch`) solo va como entrada `with:`, nunca dentro de un `run:`.
  `HEAD_REPO` y `REPO` llegan al `run:` de `base-unica` por `env:`, nunca
  como `${{ }}` dentro del script.
- Corre con cualquier resultado de `verificacion` (sin condicionar a
  `conclusion`): el check `carril` no depende de que la verificacion salga en
  verde.
- Del run disparador solo se usan `head_sha`, la base, la rama,
  `head_repository` y la lista de PR; el reutilizable recalcula todo desde la
  base.
- `base-unica` no falla: calcula el `motivo` (vacio si hay una sola base) y
  `carril` lo pasa como `motivo-rojo`. Si `base-unica` cae, `carril` corre
  igual (`!cancelled()`) con `base-unica-caida`. El orden de la expresion
  importa: `result != 'success' && 'base-unica-caida' || motivo`; al reves
  (`result == 'success' && motivo || ...`) un motivo vacio es falso y daria
  `base-unica-caida` en el caso bueno.
- Con `motivo-rojo`, el reutilizable no compila tc2 ni trae el head y
  publica `carril` en rojo con un texto fijo por motivo; esa via nunca da
  verde.

## Migracion desde `pull_request_target`

`workflow_run` corre solo el llamador de la **rama por defecto**;
`pull_request_target` corria el de la **base de cada PR**. No se pueden
sustituir en la misma rama: hay que quitar el llamador viejo de **todas** las
ramas base (si no, donde GitHub admita `pull_request_target` publica un
segundo `carril` de la misma App, y `filter=latest` toma el ultimo; donde no,
deja runs en `startup_failure` de ruido) y poner el nuevo en la rama por
defecto. Se pone tambien en las demas ramas largas (`develop`, `main`) para
que release y hotfix no lo diverjan.

En un repo con rulesets que exigen `carril` y el llamador viejo bloqueado, el
PR que trae el nuevo no puede recibir `carril` (huevo y gallina):

1. Un admin quita a mano `carril` de los checks exigidos (tc2 no tiene orden
   para quitar rulesets, F1-8 D3).
2. Una tarea pone el llamador nuevo y quita el viejo; PR a `develop` y merge.
3. Se lleva a la rama por defecto (release u hotfix); nada si la rama por
   defecto es `develop`.
4. En un PR cualquiera se comprueba que `carril` llega de un run con
   `event == workflow_run`.
5. `tc2 init --aplicar-puertas` restaura los rulesets.

El SHA de `uses:` del reutilizable puede quedarse igual si no se quiere
`motivo-rojo`: el contrato solo anade entradas. Ni `tc2 init` ni `tc2 doctor`
detectan un llamador viejo que siga en alguna rama: hay que buscarlo a mano.

## Limites

- Solo GitHub. En GitLab, `carril` es un job del pipeline y queda fuera.
- Un repo de la 0.16, sin la configuracion de la 2.0, da el check en rojo:
  su `.taskcode/config.yml` no vale para tc2.
- Un PR desde un fork llega sin `pull_requests` en el run de `workflow_run`:
  `carril` sale en **rojo** con el motivo `fork`. No es por los secretos
  (como en `revision-ia`, F1-15 d7), sino porque un fork no tiene tarea en la
  rama de estado y su `head_branch` podria nombrar una ajena. Hay que traer
  los commits a una rama de tarea propia y abrir el PR desde ella. No
  probado en real (no hay cuenta con fork).
- Si el SHA tiene PR abiertos a mas de una base, `carril` sale en **rojo**
  con `varias-bases` y bloquea todos esos PR hasta cerrar los sobrantes; no
  se elige una base al azar, ni se deja un verde calculado contra otra base.
- Un run de `verificacion` de un PR que llega sin `pull_requests` desde el
  mismo repo da `carril` en rojo con `sin-pr`; si `base-unica` cae, en rojo
  con `base-unica-caida`. Si el run entero de `carril` no arranca (cancelado,
  Actions caido) no hay check: no se puede publicar desde un run que no corre.
- El llamador cuelga del nombre `verificacion`: si se renombra ese workflow,
  o se le pone `paths:`, `carril` no se dispara y no se publica (no hay run
  que lo dispare; sin check, el PR queda pendiente). Hay que cambiar el
  llamador a la vez.
- `carril` aparece cuando termina `verificacion` (minutos), no a los pocos
  segundos de abrir el PR.
- `verificacion` corre en `opened`, `synchronize` y `reopened`: cambiar la
  base de un PR sin empujar no recalcula `carril` hasta otro push o hasta
  relanzar el run de `verificacion` del PR.
- **Verde viejo.** `carril` solo se recalcula con cada run de
  `verificacion`. Tras un `tc2 approve`, un `approve-pedir-cambios`, una
  desaprobacion o una replanificacion sin commit nuevo, el check no cambia.
  Un rojo viejo solo bloquea, pero un verde viejo deja integrar un plan que
  ya no esta aprobado. Para refrescarlo, **empujar** a la rama del PR (vale
  `git commit --allow-empty`) o **relanzar el run de `verificacion` del
  PR**: los dos crean un `workflow_run` nuevo con el llamador actual de la
  rama por defecto. **No usar «Re-run» del run de `carril`**: relanza el
  llamador y el SHA del reutilizable del disparo original, y tras subir el
  SHA correria el reutilizable viejo, que puede publicar verde sin plan.
  Tampoco «Re-run failed jobs», que solo relanza `publicar` con las salidas
  viejas de `calcular`. El refresco automatico es de TASK-237.
- `concurrency` evita la carrera entre dos runs del mismo head; no refresca
  tras un approve, que no crea ningun run.
- **Release `develop`→`main` con codigo**: sin tarea en la rama, sale en
  rojo con `sin-tarea` hasta TASK-237 (riesgo aceptado en TASK-236).
- **Tareas troceadas con rama compartida**: el PR de una parte exige el
  approve vigente de todas las partes que existan. Hay que planificar y
  aprobar todas las partes antes del primer PR.
- **Al subir el SHA de `carril.yml`** en un proyecto: funcionalidad y
  riesgo alto salen en rojo hasta tener el approve firmado; hotfix a `main`,
  riesgo alto con dos o mas personas y releases con codigo, en rojo hasta
  TASK-237. No subirlo en un proyecto con `carril` exigido en `main` si hay
  que sacar releases antes de TASK-237, ni antes de que el E2E de TASK-236
  de evidencia.
- Cola de merge (`merge_group`, F1-7): el `if:` del llamador descarta esos
  runs y no hay `carril` sobre el commit de la cola; con `carril` obligatorio
  la cola se atasca. Ya pasaba con el llamador viejo; el soporte es un
  seguimiento.
- `tc2 init --aplicar-puertas` y `tc2 doctor` leen los checks del PR que
  integro un merge commit (su segundo padre), asi que el `carril` publicado
  sobre el head del PR vale tras un merge commit sin fast-forward (TASK-254).