# Brainstorm de riesgos — TASK-237, ronda 1

Pregunta: ¿por dónde se rompe esto? Base: develop c70df7d5. Solo lectura; GitHub solo con `gh api --method GET` (repo E2E `charliebk/taskcodetwo-e2e-github` y `charliebk/TaskCodeTwo`).

Hechos que he comprobado y que condicionan todo lo demás:

- **H1. Un run disparado por `workflow_run` no lleva el PR.** El run de carril 51611382337 y los runs de `revision-ia` 51613200971, 51611382211 y 51603668126 tienen `event: workflow_run`, `head_branch: main`, `head_sha: 36aa424e…` (la cabeza de la rama por defecto del E2E) y `pull_requests: []`. `display_title` es `revision-ia` y no hay ningún campo que apunte al run de `verificacion` ni al head del PR. Así que un `carril` que cuelgue de `workflow_run` de `revision-ia` recibe en `github.event.workflow_run` la cabeza de `main` y una lista de PR vacía, no el PR.
- **H2. La carrera ya pasó en el E3 de TASK-236.** En el head d32605b8 del PR 56, el `calcular` del run A (intento 2) corrió de 15:20:01 a 15:20:55. El check `revision-ia` de la App 5846307 se publicó a las 15:20:54 y el `carril` de A a las 15:21:01. Si A hubiera mirado `revision-ia`, habría leído el estado de antes y publicado después.
- **H3. Los check-runs `carril` que crea el `GITHUB_TOKEN` cuelgan del check suite del run de `verificacion` del PR.** Los tres check-runs `carril` del head d32605b8 (159530315458, 159531091014 y 159531766714) están en el suite 139467977486, que es el del run 51611280970 (`verificacion`, `pull_request`, intento 2). Además, GitHub reescribe el `details_url` a `/runs/<id>`: el enlace al run que manda `publicar` se pierde. El check «extra» del E3 (159530315458) es un verde «carril: funcionalidad» con `started_at` igual a `completed_at` (15:18:29). Apareció 3 s después del `verificacion` del intento 2 (15:18:26) y 2 s antes de que se creara el run B (15:18:31). Ningún run de carril pudo publicarlo. **Hipótesis, sin verificar:** al relanzar `verificacion`, GitHub reabre el suite y copia el `carril` anterior.
- **H4. Las puertas que pone tc2 descartan las reviews viejas.** `plataforma/puertas.rs:376-379` pone `dismiss_stale_reviews_on_push: true` y `require_last_push_approval: true`.
- **H5. El lint deja pasar lecturas por igual en todos los perfiles.** `LECTURAS_ADMITIDAS` (`xtask/src/workflows.rs:353`) es una constante común a todos los perfiles. El perfil `CARRIL` (l. 493) tiene `escritura_solo: None`; solo `LLAMADOR_CARRIL` (l. 481) restringe la escritura a `checks`.
- **H6. Sin la App, `revision-ia` sale en verde.** Sin `TC2_APP_REVISOR_ID` o sin `TC2_APP_REVISOR_CLAVE`, `publicar` sale con `exit 0` y no publica nada (`revision-ia.yml:728-731`): el run de `revision-ia` acaba en `success` sin check. Su job `publicar` se llama `revision-ia` (l. 705).
- **H7. TaskCodeTwo usa `modo_revision: "local"` y no tiene `revisor_id`** (`.taskcode/config.yml`). Ni este repo ni el E2E tienen rulesets. La rama por defecto es `develop` en TaskCodeTwo y `main` en el E2E.

## Modos de fallo, ordenados por gravedad

### CRÍTICO

**R1. Verde falso: se acepta un `revision-ia` que no es de la App del revisor.** Escenario: un hotfix cuyo PR cambia `verificacion.yml`; el run `pull_request` usa el workflow del head, y en él hay un job de primer nivel llamado `revision-ia` que sale bien. Eso crea un check-run `revision-ia` de la App 15368. Otra vía: un paso con `GITHUB_TOKEN` y `checks: write` que hace POST de un check `revision-ia`. Lo mismo pasa si el filtro mira el nombre (`endswith("revision-ia")`): el check-run de Actions «revision-ia / revision-ia» de `publicar` sale en `success` también sin App (H6). Y si se usa `filter=latest` y se filtra la App después, un impostor más reciente tapa el check real y el resultado depende del orden.
Lo que lo evita:
- El filtro por `app.id == plataforma.revisor_id` lo hace tc2, no el bash.
- Se piden todos los check-runs con `filter=all` y `check_name=revision-ia` exacto; de los de la App se queda el más reciente por `completed_at` y, si empatan, por `id`.
- Solo cuenta `conclusion == success`. `neutral` (lo que publicaban los reutilizables de F6-3, decisión D4, aún fijados por SHA en algún proyecto), `skipped` o `stale` dan rojo.
- Un `revisor_id` ausente o 0 da rojo.

**R2. Verde falso: se toma como puerta la `conclusion` del run de `revision-ia`.** Escenario: sin la App, el run acaba en `success` sin check (H6), y `github.event.workflow_run.conclusion == 'success'` parece una puerta barata. Pasa lo contrario cuando `publicar` publica el check y después falla un PATCH de anotaciones (l. 808-815): el run queda en `failure` con el check en verde. La puerta es siempre el check-run, nunca el run.

**R3. Verde falso o rojo en otro commit: el camino de `revision-ia` no sabe a qué PR pertenece (H1).** Hay tres implementaciones tentadoras y las tres se rompen:
- (a) Reutilizar `head-sha: ${{ github.event.workflow_run.head_sha }}` como en el llamador actual. Se calcula y se publica sobre la cabeza de la rama por defecto. Con `pull_requests: []`, `base-unica` da `sin-pr` y sale un rojo sobre la cabeza de `main`. Ese SHA es justo el head del PR de vuelta `main→develop` tras un hotfix, que queda bloqueado (gana el último check).
- (b) Añadir `revision-ia` a `workflows: [verificacion]` sin tocar el `if:`. El `if: github.event.workflow_run.event == 'pull_request'` descarta todos los runs de `revision-ia` (su `event` es `workflow_run`). No se refresca nada y el hotfix queda en rojo para siempre, aunque el E2E «de verde» parezca pasar por casualidad, si alguna vez `carril` termina después que `revision-ia`.
- (c) Sacar el head y la base de un artefacto de `revision-ia` (`contexto.txt`: «PR #N, commit SHA, contra BASE») o del `details_url` de su check. Lo primero se salta `base-unica`, y con él vuelve el fallo abierto de `varias-bases` de TASK-255: un verde calculado contra `develop` sobre un SHA que también tiene un PR a `main`. El `details_url` no sirve: GitHub lo reescribe en los checks de Actions (H3), y el de la App apunta al run, no al PR. Si el head se resuelve dentro del reutilizable, el grupo de `concurrency` (`inputs.head-sha`) no es el del PR y los dos caminos dejan de ir en cola (R6).

Cualquiera que sea el diseño, el head y la base del camino de `revision-ia` tienen que salir de una fuente de GitHub, no del autor. La comprobación de una sola base tiene que repetirse en ese camino, y el head tiene que conocerse antes de llamar al reutilizable, para que el grupo de `concurrency` sea el mismo.

**R4. Vía de escape abusable.** Un hotfix lleva `plan: false` (`carril.rs:363-372`): sin `revision-ia`, la puerta que queda es una sola review del PR. Cualquier escape quita la única revisión independiente. Formas concretas en que se abusa de él:
- Una etiqueta (la pone cualquiera con triage y no dispara `verificacion`), un trailer en la descripción o en el commit (los controla el autor) o una entrada `with:` del llamador.
- Un commit de escape en la rama de estado que no esté atado al head. Se reutiliza en todos los push posteriores de la misma rama, que dejan de pasar por la revisión. Atarlo al SHA del commit choca con el refresco por `git commit --allow-empty`, que cambia el SHA (punto muerto). Atarlo al **árbol** del head lo resuelve: un commit vacío no lo cambia y un cambio real lo invalida.
- Un escape firmado por la App del agente. GitHub firma como `verified` los commits del bot; si la comprobación mira `verified` y no la persona de la lista por `id` (como la puerta del plan de TASK-236), el agente se abre la vía a sí mismo.
- Un escape «por configuración»: si `modo_revision: local` o la falta de `revisor_id` apagan la puerta del hotfix en vez de dejarla en rojo, un PR a `develop` que cambie `.taskcode/config.yml` apaga la puerta en todos los hotfix siguientes (H7: TaskCodeTwo ya está en `local`).
- Un escape que también salte el plan cuando el hotfix sube a riesgo alto (toca `.github/` o `.taskcode/`): solo debe quitar `revision-ia`, nunca la puerta del plan ni D6a.

### IMPORTANTE

**R5. Verde falso en D6a por una review vieja o mal leída.**
- Una review `APPROVED` sobre un commit anterior (`commit_id != head`). Sin rulesets que descarten reviews viejas (el E2E y TaskCodeTwo no tienen ninguno, H7), sigue en `APPROVED` tras un push con código nuevo.
- «Hay alguna `APPROVED`» en vez de «el último estado de cada usuario». Si alguien aprueba y luego pide cambios, sigue contando.
- Una review `DISMISSED` que se cuenta.
- El revisor se compara por `login` y no por `id` (`Persona.id` es «el que se compara», `plataforma/personas.rs:39`).
- El revisor no está en la lista de personas: cuenta un bot o la App del agente.
- En una tarea troceada hay varios approve con firmantes distintos (`aprobaciones` es una lista, `seleccion/carril.rs:228`). Que el aprobador del PR sea distinto de «el» firmante no está definido: hay que exigir que sea distinto de **todos**.

**R6. Carrera entre la relectura y la publicación, y runs que no releen.** La cola de `concurrency` (`cancel-in-progress: false`) guarda **un** pendiente: el siguiente que llega cancela el pendiente anterior, y eso es seguro solo si cada run vuelve a leer el estado. Se rompe así:
- Con «Re-run failed jobs» solo se relanza `publicar`, con las salidas viejas de `calcular`. Como `publicar` sale con código distinto de cero en cada rojo y en cada fallo de la API (l. 300), ese botón aparece a menudo. Un `calcular` en `success` cuyo POST falló por un 5xx publica el verde horas después, aunque `revision-ia` ya esté en rojo. La relectura en `publicar` lo cierra para `revision-ia`, pero solo si compara el **id** del check que vio `calcular` (pasado por `env:`) con el último de la App en ese momento. Si no coinciden, o si la API falla, el resultado es `failure` («no se pudo comprobar»). Nunca se deja de publicar: no publicar deja vivo el `carril` anterior, que puede ser verde.
- Entre la relectura y el POST quedan segundos. Lo cubre el run que dispara la publicación de `revision-ia`, si existe y si está en el mismo grupo (ver R3).
- El approve y la review de D6a no se vuelven a leer en `publicar`. Para ellos el verde viejo sigue siendo un límite.

**R7. Punto muerto de D6a con el refresco.** Una review no dispara `verificacion`, así que tras aprobar el PR `carril` sigue en rojo `falta:d6a`. El refresco documentado es empujar un commit vacío, pero con las puertas de tc2 (H4) ese push descarta la review y vuelve a faltar D6a; además `require_last_push_approval` impide que apruebe quien empujó. Queda relanzar `verificacion`, que también relanza `revision-ia`: cuota del modelo, otra ronda completa (la ronda anterior solo se busca en commits anteriores, `revision-ia.yml:291`) y, en hotfix, otra ocasión de rojo por cuota. Y si H3 es cierto, aparece la copia del `carril` anterior entre el relanzado y el `carril` nuevo: si la copia es un verde, hay una ventana de unos 80 s (E3: de 15:18:29 a 15:19:52) con un verde viejo.

**R8. El llamador pide un permiso que no concede y no se publica ningún check.** Al subir el SHA, el `calcular` del reutilizable pide `pull-requests: read` (D6a) y `checks: read` (`revision-ia`). Si el llamador fijado del proyecto no los da, GitHub rechaza el run entero antes de arrancar (el mismo caso que documenta `docs/ci/revision-ia.md:158-166` con `checks: read`). No hay `carril` en ningún PR, tampoco en los hotfix. Es un fallo cerrado, pero bloquea todo, y solo lo arregla la persona (la App del agente no tiene `workflows`). Hoy el llamador da `checks: write` (que incluye leer) pero no `pull-requests`.

**R9. La lista blanca de F1-8 se abre más de lo debido.**
- Añadir `pull-requests` a `LECTURAS_ADMITIDAS` lo abre en `VERIFICACION`, `REVISION` y los llamadores (H5). El test de las l. 2240-2251 lo detecta para `buscar`, pero no para `revision-ia.yml`. Hace falta un campo por perfil.
- `CARRIL` sin `escritura_solo` deja pasar `pull-requests: write` o `contents: write` en `publicar`.
- Poner `workflow_run` en los `eventos` de `CARRIL` (el reutilizable) cuando el criterio dice «perfil carril»: `workflow_run` ya está en `LLAMADOR_CARRIL`. Si `carril.yml` lo declarara, correría solo en TaskCodeTwo con `inputs` vacíos (rojos de ruido) y dejaría de ser un reutilizable puro.
- Dar `pull-requests: read` a un paso que corre tc2, para que tc2 lea las reviews. Va contra la regla de TASK-236, y el test `forma_del_carril` solo mira los nombres `GH_TOKEN` y `TOKEN` (M1 de TASK-236, abierto).

### MENOR

**R10. El hotfix queda en rojo para siempre.** Pasa sin la App (H6), con la cuota agotada, desde un fork (el llamador de `revision-ia` descarta forks), con `modo_revision: local` (H7) o si `revisor_id` cambia. Hay un caso más fino: `revision-ia` lee la configuración de la **base del PR** (`main` en un hotfix) y `carril` la de `origin/develop`. Tras rotar la App, si solo se cambió `revisor_id` en `develop`, el check lo publica la App vieja y `carril` espera la nueva. Es un rojo sin salida, salvo por el escape.

**R11. Límite de tres niveles de `workflow_run`.** `verificacion` → `revision-ia` → `carril` está justo en el límite que documenta GitHub (no lo he probado aquí; el plan de 180b lo dejó como suposición sin verificar). Si `revision-ia` pasa a colgar de otro `workflow_run` (F1-8 ya habla de `revision-reproducir`), `carril` deja de dispararse en silencio. Renombrar el llamador `revision-ia` tiene el mismo efecto.

**R12. Promesas huérfanas en la guía.** `docs/ci/carril.md` dice que el «refresco automático es de TASK-237» (l. 209) y que las releases `develop→main` con código salen en rojo `sin-tarea` «hasta TASK-237» (l. 64 y 213). Ninguno de los dos está en los criterios. Si la tarea cierra sin hacerlos, la guía miente.

## Estados intermedios y fallos parciales

- **`calcular` lee `revision-ia` mientras su run sigue en curso.** `revision-ia` solo crea el check al final, ya completado, sin pasar por `in_progress`. `carril` ve «no hay check» (rojo) o, si se relanzó, el check del intento anterior. Con el intento 1 en verde y el 2 en curso, `carril` y el ruleset ven un verde viejo hasta que acaba el intento 2. Ese hueco es de `revision-ia` y `carril` no lo puede cerrar; hay que decirlo como límite.
- **Llega un push con `revision-ia` aún en marcha sobre el head anterior.** Ese `revision-ia` publica sobre el SHA viejo y dispara un `carril` sobre ese SHA. No afecta al PR (el ruleset mira el head), pero, por R3 (a), ese `carril` no debe publicar en la cabeza de la rama por defecto.
- **Se cancela el pendiente.** Un run pendiente cancelado no corre ningún job, tampoco `publicar` (no hay `always()` que valga sin arrancar). Es seguro solo porque el que lo sustituye vuelve a leer.
- **La API falla a medias.** Los check-runs se leen, las reviews no (o al revés). Tiene que salir el rojo «no se pudo comprobar», distinto de «falta». Ningún paso nuevo con `|| true` ni `|| sha=""` que se convierta en «sin revision-ia → no aplica».
- **Pasos a medias en el proyecto.** La persona sube el llamador nuevo a la rama por defecto pero no a la otra rama larga, o sube el SHA del reutilizable sin `pull-requests: read` (R8), o añade `revision-ia` a `workflows:` con el reutilizable viejo. En el último caso, los runs que llegan de `revision-ia` acaban en `sin-pr` sobre la cabeza de la rama por defecto (R3 a).
- **Escape a medias.** Si el commit de escape entra en `taskcodetwo/tareas` y nadie refresca, `carril` sigue en rojo (cerrado, pero confunde). Si se refresca con un push y el escape está atado al SHA del commit, el escape se invalida (R4).

## Compatibilidad hacia atrás

- **Llamadores fijados a 9a2c19f2 (E2E) o anteriores.** No cambian hasta que suban el SHA. Al subirlo, el llamador tiene que cambiar a la vez: permisos (R8), disparador e `if:` (R3). La entrada nueva que haga falta, si se añade, cumple el contrato de «solo añadir». Pero un llamador viejo con el reutilizable nuevo no puede fallar en abierto: si falta la entrada del camino de `revision-ia`, el resultado es rojo, no se salta la puerta.
- **Test N4** (`carril_y_revision_ia_cuelgan_del_mismo_verificacion`, `workflows.rs:3613`). Si `carril` pasa a colgar de `[verificacion, revision-ia]`, ese test falla. Su intención (renombrar `verificacion` deja sin check a los dos) tiene que seguir cubierta, no borrarse.
- **Ronda 2 de `revision-ia` en modo `ligera` o `tope`.** No consulta al modelo y el veredicto sale de `ronda.json`. `carril` aceptará ese `success` como revisión del hotfix. Es correcto si la ronda incremental cubre lo nuevo, pero hay que decirlo: en el hotfix la revisión de la ronda N no siempre es de un modelo.
- **Proyectos con `modo_revision: local`** (TaskCodeTwo, H7). Con la puerta impuesta, sus hotfix a `main` dan rojo siempre. Hoy no bloquea porque no hay rulesets, pero un proyecto `local` con `carril` exigido en `main` no puede sacar hotfix sin escape.
- **Escapes históricos.** Los commits de escape que queden en la rama de estado tienen que seguir sin valer para cualquier árbol o head distinto del suyo, también después de una vuelta atrás y una nueva subida.
- **Tareas aprobadas con la 0.16** y con una sola persona en la lista: sin cambios (D6a no aplica con una persona, F1-10 D6a).

## Vuelta atrás

- **Cómo.** La persona vuelve a fijar el llamador a 9a2c19f2, en la rama por defecto y en la otra rama larga. Hay que revertir el llamador entero, no solo el `@sha`: si deja `revision-ia` en `workflows:`, el reutilizable viejo publica `sin-pr` sobre la cabeza de la rama por defecto (R3 a). Los permisos de más (`pull-requests: read`) se pueden quedar: el reutilizable viejo no los pide.
- **Qué queda.** Los hotfix vuelven a `falta:revision-ia-sin-imponer` y el riesgo alto con dos o más personas a `falta:d6a-sin-imponer`: en rojo, nunca en verde. Los PR que estaban en verde con el reutilizable nuevo mantienen su `carril` verde hasta el siguiente push (verde viejo) y se pueden integrar sin que la vuelta atrás los toque. Antes de revertir hay que mirar los PR abiertos a `main`.
- **Qué no se deshace solo.** Los commits de escape en `taskcodetwo/tareas` (la rama de estado no se reescribe) y las adendas de F1-8 (hay que añadir otra, no borrar la anterior). El lint se revierte con el código. «Re-run» de runs viejos de `carril` sigue usando el SHA de su disparo (límite ya escrito).
- **Lo que no tiene vuelta atrás desde el agente.** Todo cambio en `.github/workflows/` de los proyectos lo sube la persona (la App del agente no tiene `workflows`). Si la persona no está, el bloqueo de R8 dura hasta que vuelva.

## El riesgo que más me preocupa

**R3: el camino de `revision-ia` no lleva el PR (H1, comprobado en el E2E).** Para resolver la carrera de H2, `carril` tiene que dispararse también cuando termina `revision-ia`. Pero ese run trae `head_sha` de la rama por defecto y `pull_requests: []`. Cada atajo para recuperar el head y la base se rompe de forma distinta:
- con `head_sha`, se publica en el commit equivocado;
- con el `if:` actual, el refresco no ocurre nunca;
- desde un artefacto o un enlace, se salta `base-unica` y vuelve el verde por `varias-bases`, o se rompe el grupo de `concurrency`.

Esto hay que resolverlo en el diseño, con un run real que lo demuestre antes de escribir la relectura o D6a: todo lo demás se apoya en que el `carril` correcto se calcula sobre el head correcto y en el mismo grupo de cola.
