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
   (seccion «Puertas»). Si pide datos de la plataforma, el paso «Datos de la
   plataforma» (sin tc2, con el GITHUB_TOKEN de solo lectura) los lee con
   `gh api` y tc2 se repite una sola vez con ellos:
   - la firma del approve (`aprobaciones` en el JSON): cada commit, y
     `--firma <fichero>`;
   - el check `revision-ia` del head (`revision` en la clave `pide`): todos
     los check-runs `revision-ia` del head (`filter=all`), y
     `--revision <fichero>`;
   - las reviews del PR (`reviews` en `pide`): las del PR de la entrada
     `pr`, y `--reviews <fichero> --head <head>`.

   El workflow no interpreta nada de eso, solo lo trae; decide tc2.
   Si el verde conto un check `revision-ia`, `publicar` lo relee justo antes
   de publicar: si ya hay uno mas nuevo de la misma App, o no se puede
   releer, publica rojo (`carril: revision-ia cambio durante el calculo` o
   `carril: no se pudo releer revision-ia`).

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
| `falta:revision-ia` | Hotfix a `main`: el head no tiene un check `revision-ia` terminado de la App del revisor (`plataforma.revisor_id` de la base). Aun no lo hay, esta en curso, o es de otra App. | Esperar a que `revision-ia` termine: su run vuelve a calcular `carril` (ver «Llamador»). Si no llega, «Hotfix bloqueado». |
| `falta:revision-ia-roja` | Hotfix a `main`: el check `revision-ia` mas nuevo de la App del revisor no esta en `success` (tambien `neutral` o `skipped`). | Leer el titulo del check `revision-ia`: `rojo (...)`, corregir el codigo; `tope (...)`, la seccion `## Rondas extra` de la tarea; `incompleta (...)`, «Hotfix bloqueado». |
| `falta:revision-ia-sin-origen` | Hotfix a `main` y la configuracion de `origin/develop` no da `plataforma.revisor_id` (o da 0): no hay revision que mirar. | La puerta no se apaga: hace falta la App del revisor dada de alta (ver «Hotfix bloqueado»). |
| `falta:d6a` | Riesgo alto con dos o mas personas en la lista: ninguna persona de la lista distinta de quien firmo el approve del plan aprueba el PR sobre su head (su ultima review que decide es `APPROVED` y es sobre el head). | Otra persona de la lista aprueba el PR; despues, refrescar el check relanzando `verificacion` (ver «Limites»). |
| `tarea-no-leida` | La rama nombra una tarea que no se lee de la rama de estado. | Comprobar que la tarea existe en `taskcodetwo/tareas` y que la rama es la suya. |
| `sin-tarea` | El carril exige plan y la rama no nombra ninguna tarea (por ejemplo, un PR de release `develop`→`main` con codigo). | Ver «Limites»: las releases con codigo salen en rojo; es un seguimiento con tarea propia. |
| `falta:firma-sin-leer`, `falta:revision-ia-sin-leer`, `falta:d6a-sin-leer`, `firma-de-otro-commit`, `no-se-pudo-comprobar` | El workflow no trajo bien un dato de la plataforma (la firma del approve, el check `revision-ia` o las reviews). | Es un fallo de CI, no algo que la persona deba hacer: mirar el log del paso «Datos de la plataforma». `falta:d6a-sin-leer` tambien sale con un llamador sin la entrada `pr`. |

Otros motivos de la politica salen igual, literales, con el diagnostico de
tc2 en el resumen.

## Hotfix bloqueado (via de escape)

Un hotfix a `main` solo sale en verde con el check `revision-ia` de la App
del revisor en `success` sobre el head del PR. Que **no** es un bloqueo:
- `revision-ia: rojo (...)`: la revision encontro algo; se corrige el codigo
  y se empuja.
- `revision-ia: tope (...)`: se acabaron las rondas; la seccion
  `## Rondas extra` de la tarea, como en `develop`.

Que **si** es un bloqueo: `revision-ia: incompleta (...)` (la cuota del
modelo, un token caducado, un fallo del run) o ningun check de la App
(`falta:revision-ia`). La via de escape es **reintentar**:

1. Esperar a que vuelva la cuota, o renovar el token del entorno `revisor`.
2. **Relanzar el run de `revision-ia` del head** («Re-run all jobs» del run
   de `revision-ia` del PR). Su `completed` vuelve a disparar `carril` por
   el camino de `revision-ia` del llamador, sin push: con el check en
   `success`, `carril` sale en verde.

No empujar un commit vacio para reintentar si el PR es de riesgo alto con
dos o mas personas: el push retira la aprobacion del PR y D6a vuelve a rojo.

Ninguna clave de configuracion, entrada del llamador, etiqueta del PR ni
accion del agente abre la puerta: la configuracion solo la endurece.

Los bloqueos duraderos no tienen salida por hotfix: sin la App del revisor,
sin `plataforma.revisor_id` en la base (`falta:revision-ia-sin-origen`) o
con `modo_revision: local` (como TaskCodeTwo hoy). Tampoco es salida hoy una
release `develop`→`main`, que con codigo sale en rojo `sin-tarea` (ver
«Limites»). Una dispensa firmada por una persona queda como diseno de
seguimiento, con tarea propia, y estas condiciones: la firma una persona de
la lista por id, va atada al PR y al arbol del head, solo quita la puerta de
`revision-ia` (nunca el plan ni D6a), el titulo del check la delata y nunca
vale contra un `rojo` por hallazgos.

## Llamador

En el proyecto, fijado por SHA. El llamador corre en `workflow_run` de
`verificacion` y de `revision-ia` (como `revision-ia`, F1-8 D1b y adendas de
TASK-255 y TASK-237): corre siempre el workflow de la rama por defecto, que
el PR no puede cambiar, y el reutilizable nunca saca el head. No usa
`pull_request_target`, que GitHub bloquea por defecto en repos publicos (el
run acaba en `startup_failure` y el check `carril` no se publica).

```yaml
name: carril
on:
  workflow_run:
    workflows: [verificacion, revision-ia]
    types: [completed]
permissions: {}
jobs:
  pr-de-revision:
    # Camino de revision-ia: su run no trae el PR (es un workflow_run con el
    # head de la rama por defecto). El PR sale de la API: solo enruta.
    if: github.event.workflow_run.name == 'revision-ia' && github.event.workflow_run.event == 'workflow_run'
    runs-on: ubuntu-latest
    permissions: { pull-requests: read, checks: read }
    outputs:
      head-sha: ${{ steps.pr.outputs.head-sha }}
      base: ${{ steps.pr.outputs.base }}
      rama: ${{ steps.pr.outputs.rama }}
      pr: ${{ steps.pr.outputs.pr }}
      prs: ${{ steps.pr.outputs.prs }}
    steps:
      - name: PR del run de revision-ia
        id: pr
        env:
          GH_TOKEN: ${{ github.token }}
          REPO: ${{ github.repository }}
          SERVIDOR: ${{ github.server_url }}
          RUN_ID: ${{ github.event.workflow_run.id }}
        run: |
          set -euo pipefail
          # Casa el run con el head cuyo check revision-ia lo enlaza
          # (details_url); nunca usa el head ni la rama del evento.
          if ! [[ "$RUN_ID" =~ ^[0-9]+$ ]]; then
            echo "::error::carril: RUN_ID no valido; no se enruta"
            exit 0
          fi
          url="$SERVIDOR/$REPO/actions/runs/$RUN_ID"
          prs=$(gh api --method GET "repos/$REPO/pulls" -f state=open -f per_page=100)
          if [ "$(printf '%s' "$prs" | jq 'length')" -ge 100 ]; then
            echo "::error::carril: 100 PR abiertos o mas; no se enruta"
            exit 0
          fi
          # Solo PR a main desde el propio repo: un PR de fork con el mismo
          # SHA no elige la rama ni el numero (head.repo null tampoco cuenta).
          internos=$(printf '%s' "$prs" | jq -c --arg r "$REPO" '[.[] | select(.base.ref == "main" and .head.repo.full_name == $r)]')
          casados=()
          for sha in $(printf '%s' "$internos" | jq -r '[.[].head.sha] | unique | .[]'); do
            if ! [[ "$sha" =~ ^[0-9a-f]{40}$ ]]; then continue; fi
            checks=$(gh api --method GET "repos/$REPO/commits/$sha/check-runs" -f check_name=revision-ia -f filter=all -f per_page=100)
            if printf '%s' "$checks" | jq -e --arg u "$url" 'any(.check_runs[]; .details_url == $u)' > /dev/null; then
              casados+=("$sha")
            fi
          done
          if [ "${#casados[@]}" -ne 1 ]; then
            echo "carril: ${#casados[@]} heads casan con el run $RUN_ID; no se enruta"
            exit 0
          fi
          sha=${casados[0]}
          # Un solo PR interno a main con ese head; con dos, no se enruta.
          if [ "$(printf '%s' "$internos" | jq --arg s "$sha" '[.[] | select(.head.sha == $s)] | length')" -ne 1 ]; then
            echo "carril: mas de un PR a main con el head $sha; no se enruta"
            exit 0
          fi
          pr=$(printf '%s' "$internos" | jq -c --arg s "$sha" '[.[] | select(.head.sha == $s)][0]')
          numero=$(printf '%s' "$pr" | jq -r '.number')
          rama=$(printf '%s' "$pr" | jq -r '.head.ref')
          if ! [[ "$numero" =~ ^[1-9][0-9]*$ ]] || ! [[ "$rama" =~ ^[A-Za-z0-9._/-]+$ ]]; then
            echo "::error::carril: numero o rama del PR no validos; no se enruta"
            exit 0
          fi
          todos=$(printf '%s' "$prs" | jq -c --arg s "$sha" '[.[] | select(.head.sha == $s) | {number, base: {ref: .base.ref}}]')
          echo "carril: el run $RUN_ID es del PR $numero ($sha)"
          {
            echo "head-sha=$sha"
            echo "base=main"
            echo "rama=$rama"
            echo "pr=$numero"
            echo "prs=$todos"
          } >> "$GITHUB_OUTPUT"
  base-unica:
    needs: pr-de-revision
    # Forks y runs sin PR tambien pasan: carril los publica en rojo.
    if: ${{ !cancelled() && (github.event.workflow_run.event == 'pull_request' || needs.pr-de-revision.outputs.head-sha != '') }}
    runs-on: ubuntu-latest
    permissions: {}
    outputs:
      motivo: ${{ steps.base.outputs.motivo }}
    steps:
      - name: Una sola base
        id: base
        env:
          PRS: ${{ needs.pr-de-revision.outputs.head-sha != '' && needs.pr-de-revision.outputs.prs || toJSON(github.event.workflow_run.pull_requests) }}
          HEAD_REPO: ${{ needs.pr-de-revision.outputs.head-sha != '' && github.repository || github.event.workflow_run.head_repository.full_name }}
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
    permissions: { contents: read, actions: read, checks: write, pull-requests: read }
    uses: charliebk/TaskCodeTwo/.github/workflows/carril.yml@<sha>
    with:
      head-sha: ${{ github.event.workflow_run.head_sha }}
      base: ${{ github.event.workflow_run.pull_requests[0].base.ref }}
      rama: ${{ github.event.workflow_run.head_branch }}
      pr: ${{ github.event.workflow_run.pull_requests[0].number }}
      motivo-rojo: ${{ needs.base-unica.result != 'success' && 'base-unica-caida' || needs.base-unica.outputs.motivo }}
  carril-revision:
    needs: [pr-de-revision, base-unica]
    if: ${{ !cancelled() && needs.pr-de-revision.outputs.head-sha != '' }}
    permissions: { contents: read, actions: read, checks: write, pull-requests: read }
    uses: charliebk/TaskCodeTwo/.github/workflows/carril.yml@<sha>
    with:
      head-sha: ${{ needs.pr-de-revision.outputs.head-sha }}
      base: ${{ needs.pr-de-revision.outputs.base }}
      rama: ${{ needs.pr-de-revision.outputs.rama }}
      pr: ${{ needs.pr-de-revision.outputs.pr }}
      motivo-rojo: ${{ needs.base-unica.result != 'success' && 'base-unica-caida' || needs.base-unica.outputs.motivo }}
```

Dos caminos, cada uno con su job que llama al reutilizable (el mismo
`uses:`, con el mismo SHA):
- **Camino de `verificacion`** (cada push): `base-unica` y `carril`, con los
  datos del run de `verificacion` (su head, su base, su rama y su PR).
- **Camino de `revision-ia`** (TASK-237; solo cuenta en un hotfix a `main`):
  el run de `revision-ia` es un `workflow_run`, asi que no trae el PR y su
  `head_sha` es la punta de la rama por defecto. `pr-de-revision` lee los
  PR abiertos a `main` desde el propio repo (los de un fork no cuentan) y,
  de cada head, sus checks `revision-ia`, y se
  queda con el head cuyo check enlaza este run (`details_url`, que escribe
  `revision-ia.yml`). Con exactamente uno, da su head, su rama, su PR y la
  lista de PR de ese head; con cero, dos o mas, o 100 PR abiertos o mas, no
  da nada y no se publica (el `carril` del camino de `verificacion` sigue).
  Tampoco enruta si ese head tiene dos o mas PR internos a `main`.
  `base-unica` repite su comprobacion con esa lista y `carril-revision`
  publica sobre el head del PR. Un check falso con ese `details_url` solo
  provoca un recalculo: tc2 vuelve a filtrar por la App del revisor.

- El llamador no tiene `secrets`, ni checkout del head, y la rama del PR
  (`head_branch`) solo va como entrada `with:`, nunca dentro de un `run:`.
  `HEAD_REPO`, `REPO`, `RUN_ID` y los demas datos llegan a los `run:` por
  `env:`, nunca como `${{ }}` dentro del script.
- Corre con cualquier resultado de `verificacion` y de `revision-ia` (sin
  condicionar a `conclusion`): el check `carril` no depende de que la
  verificacion salga en verde, y un `revision-ia` en rojo tambien recalcula.
- Del run de `verificacion` solo se usan `head_sha`, la base, la rama,
  `head_repository` y la lista de PR; del run de `revision-ia`, solo su `id`
  (el PR sale de la API). El reutilizable recalcula todo desde la base.
- `pull-requests: read` en los dos jobs que llaman al reutilizable: sin el,
  GitHub rechaza el run entero (el reutilizable lo pide para leer las
  reviews, D6a) y no hay `carril` en ningun PR.
- `revision-ia` en `workflows:` es el `name:` del llamador de
  [`revision-ia`](revision-ia.md); si se renombra, el camino de
  `revision-ia` no corre.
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

**Al subir el SHA a una version con TASK-237**, el llamador cambia entero a
la vez: `pull-requests: read` en `carril` (sin el, GitHub rechaza el run y
no hay `carril` en ningun PR), la entrada `pr`, `revision-ia` en
`workflows:` y los jobs `pr-de-revision` y `carril-revision`, con el mismo
SHA en los dos `uses:`. Un llamador viejo con el SHA nuevo y sin `pr` deja
D6a en rojo (`falta:d6a-sin-leer`), nunca en verde. La vuelta atras revierte
el bloque entero, no solo el `@sha`.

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
  llamador a la vez. Lo mismo con `revision-ia`: si se renombra su
  llamador, un hotfix se queda en el rojo del primer calculo (falla
  cerrado).
- **Cadena de `workflow_run`**: `verificacion` → `revision-ia` → `carril` son
  dos niveles de `workflow_run`. GitHub no encadena mas de tres: cabe un
  `workflow_run` mas delante de `verificacion`, dos no (el camino de
  `revision-ia` dejaria de correr).
- **El camino de `revision-ia` mira solo PR a `main`** (el unico caso en que
  `carril` mira `revision-ia`). Con 100 PR abiertos o mas, no enruta; con
  mas de 100 check-runs `revision-ia` en un head o 100 reviews en un PR,
  tc2 da `no-se-pudo-comprobar` (rojo).
- **La relectura de `publicar` solo cubre `revision-ia`**: no relee el
  approve ni las reviews. El hueco entre la relectura y el `POST` (segundos)
  lo cubre el `carril` del camino de `revision-ia`, que va en la misma cola.
- **`revision-ia` relanzado**: mientras corre el nuevo intento, `carril` y
  el ruleset ven el check anterior (`revision-ia` crea el suyo al final). Si
  era verde, el PR sigue en verde hasta que el nuevo termine.
- **Una ronda `ligera` de `revision-ia` cuenta como verde tambien en un
  hotfix**, igual que en `develop` (TASK-052). Endurecerlo es un
  seguimiento.
- **TaskCodeTwo** (`modo_revision: local`, sin `plataforma.revisor_id`) no
  puede sacar un hotfix con `carril` exigido en `main`: sale en rojo
  `falta:revision-ia-sin-origen`. Dar de alta la App del revisor es un
  ajuste de la persona y un seguimiento.
- **D6a no se prueba en real**: el E2E tiene una sola persona en la lista;
  el verde de D6a esta probado con fixtures.
- `carril` aparece cuando termina `verificacion` (minutos), no a los pocos
  segundos de abrir el PR.
- `verificacion` corre en `opened`, `synchronize` y `reopened`: cambiar la
  base de un PR sin empujar no recalcula `carril` hasta otro push o hasta
  relanzar el run de `verificacion` del PR.
- **Verde viejo.** `carril` solo se recalcula con cada run de
  `verificacion` (y, en un hotfix a `main`, de `revision-ia`). Tras un
  `tc2 approve`, un `approve-pedir-cambios`, una desaprobacion, una
  replanificacion o una review del PR sin commit nuevo, el check no cambia.
  Un rojo viejo solo bloquea, pero un verde viejo deja integrar un plan que
  ya no esta aprobado. Para refrescarlo, **empujar** a la rama del PR (vale
  `git commit --allow-empty`) o **relanzar el run de `verificacion` del
  PR**: los dos crean un `workflow_run` nuevo con el llamador actual de la
  rama por defecto. Con D6a (riesgo alto con dos o mas personas), **relanzar
  `verificacion`, no empujar**: el push retira la aprobacion del PR y D6a
  vuelve a rojo (relanzar `verificacion` relanza tambien `revision-ia` y
  gasta cuota). Una review del PR no dispara nada: tras aprobar, el rojo de
  `falta:d6a` sigue hasta refrescar. **No usar «Re-run» del run de
  `carril`**: relanza el llamador y el SHA del reutilizable del disparo
  original, y tras subir el SHA correria el reutilizable viejo, que puede
  publicar verde sin plan. Tampoco «Re-run failed jobs», que solo relanza
  `publicar` con las salidas viejas de `calcular`. El refresco automatico
  tras un approve o una review es un seguimiento con tarea propia.
- `concurrency` evita la carrera entre dos runs del mismo head; no refresca
  tras un approve, que no crea ningun run.
- **Release `develop`→`main` con codigo**: sin tarea en la rama, sale en
  rojo con `sin-tarea` (riesgo aceptado en TASK-236); es un seguimiento con
  tarea propia.
- **Tareas troceadas con rama compartida**: el PR de una parte exige el
  approve vigente de todas las partes que existan. Hay que planificar y
  aprobar todas las partes antes del primer PR.
- **Al subir el SHA de `carril.yml`** en un proyecto: funcionalidad y
  riesgo alto salen en rojo hasta tener el approve firmado; un hotfix a
  `main`, hasta tener el check `revision-ia` de la App del revisor en verde;
  riesgo alto con dos o mas personas, hasta la aprobacion del PR de otra
  persona de la lista; las releases con codigo, en rojo (`sin-tarea`). No
  subirlo en un proyecto con `carril` exigido en `main` si hay que sacar
  releases con codigo, ni sin cambiar el llamador entero (ver «Migracion»).
- Cola de merge (`merge_group`, F1-7): el `if:` del llamador descarta esos
  runs y no hay `carril` sobre el commit de la cola; con `carril` obligatorio
  la cola se atasca. Ya pasaba con el llamador viejo; el soporte es un
  seguimiento.
- `tc2 init --aplicar-puertas` y `tc2 doctor` leen los checks del PR que
  integro un merge commit (su segundo padre), asi que el `carril` publicado
  sobre el head del PR vale tras un merge commit sin fast-forward (TASK-254).