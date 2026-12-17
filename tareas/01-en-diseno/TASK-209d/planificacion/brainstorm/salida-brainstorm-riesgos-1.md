# Brainstorm — TASK-209d, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a9046447058295503

## Riesgos, de mayor a menor dano
- La rama revisada elige a su propio revisor — `finish` lee `modo` y `revisor_id` con `config::de_base` (`terminar/mod.rs:152` y `:422`), que lee la base remota tal como queda DESPUES del merge a mano; una tarea que cambie `plataforma.revisor_id` a otra App, o `revision` a `local`, se valida con la configuración que ella misma trae — cierre en falso con un check de otra App o por la vía `Local` sin ningún check — leer origen y modo del primer padre del merge (la base de antes), nunca de `origin/<base>` después.
- El camino que ya existe en `Ci` cierra sin leer ningún check — `integrar_con_puertas` (`terminar/mod.rs:335-339`): sin PR abierto y con la rama como ancestro de la base devuelve `Ok(None)`, y la Regla 4D (`ciclo/operacion.rs:364-369`, `informes_de_ultima_ronda`) acepta el informe de la ronda más alta aunque sea de otro head — hoy un merge a mano de un head B, revisado solo en A, ya cierra — 209d debe sustituir ese `Ok(None)` y no añadir una vía al lado; atar el informe al commit mergeado, como `con_merge` en `Local`.
- Head equivocado — después del merge se empuja algo a `origin/<rama>`, o el PR se mergeó con un head distinto del que se revisó — se guarda el check del sha que no entró, o se compara con la punta de la rama en vez de con el sha mergeado — el sha que cuenta es el segundo padre del merge de primer padre de `origin/<base>` (`git::merge_con_segundo_padre`); el check y el `head.sha` del PR tienen que coincidir exactamente con él.
- PR equivocado — la rama tiene varios PR (uno cerrado sin merge, uno contra otra base, el caso TASK-174, uno desde un fork con el mismo nombre de rama) y se toma el «más reciente», como hace `verificacion_de_rama` con `state=all` — se lee la revisión de otro PR — exigir `merged=true`, base igual a la base, rama del propio repo y que su `merge_commit_sha` sea ese merge de primer padre; si hay cero o más de uno, rechazo.
- Squash o rebase — el PR consta como mergeado en GitHub o GitLab pero el head no es ancestro de la base, o entra con commits reescritos — o bien no se ve nunca (y se queda en `rama-sin-mergear` para siempre), o bien se acepta por «PR mergeado» y el código que entró no es el que se revisó — rechazo explícito con un motivo propio, el mismo criterio que `sin-merge-de-la-rama` en `Local`.
- Check pendiente, cancelado o en rojo con el PR ya mergeado — un administrador que se salta la protección, o una ejecución cancelada por concurrencia al mergear — `revision_de_origen` (`hallazgos/ronda.rs:121`) devuelve `None` si el más nuevo no ha terminado, así que hay `esperando` eterno y `auto` reintenta sin fin; un rojo solo lo frena la conclusión, no la existencia del check — con el merge ya hecho, «pendiente» y «rojo» deben salir como `rechazada` con motivo propio, no como espera, y cerrar solo si la conclusión es verde.
- Muerte entre «guardar el informe» y «pasar a terminada» — son dos escrituras en la rama de estado — al repetir se guarda otro informe del mismo sha (una nueva ejecución del check) y la regla de empate de ronda da `regla-4d-sin-seccion`, o se elige el que no toca — guardar de forma idempotente por sha y por id del check, y que repetir la orden entera converja a `sin-cambios`.

## Puntos sin retorno
- Pasar la tarea a `terminada` en la rama de estado — no hay ninguna transición de vuelta desde `terminada`; un cierre en falso solo se corrige a mano en el historial de estado.
- Quitar el worktree en el paso 5 — si la persona mergeó desde la interfaz web con trabajo sin empujar en el worktree, se pierde; el riesgo ya existía, pero el merge a mano lo hace más probable.

## Descartado a proposito
- Un check igual en el mismo sha publicado desde otro PR o tarea — con el filtro por App y el sha atado al merge, el contenido revisado es el mismo; no merece una guarda propia.
- El orden de check-runs que da la API de GitHub — `revision_de_origen` no ordena por `id` (`elegir` sí lo hace); hoy afecta igual a `review` y no es nuevo de 209d; basta anotarlo.
- Un token de la persona sin permiso `checks:read` — falla cerrado por `leer` con su informe de permiso; no cierra en falso.

## Desacuerdos previstos
- Con arquitectura — sobre reutilizar `leer_revision(pr)` tal cual — `leer_revision` lee el head del PR, no el commit mergeado, y en GitLab es `no-soportada` por defecto (`plataforma/mod.rs:457-464`); hace falta una operación nueva atada al sha mergeado, no un parche sobre la que ya existe.
- Con dominio o con quien fijó el criterio — el E2E de GitLab — en GitLab `revision-ia` es un estado del commit con `author.id` (`gitlab.rs:866-876`), sin anotaciones `raw_details` ni sección de Regla 4D; o se define qué informe se guarda allí, o el criterio «cierra en GitLab» no puede cumplirse sin inventarse un informe.
- Con testing — que el doble y un E2E `#[ignore]` basten — un `#[ignore]` que nadie ejecuta es una guarda disfrazada; exijo al menos una ejecución real registrada por plataforma en el `## Resultado`.

## Suposiciones no verificadas
- `BASE` en `config/mod.rs:646` es `origin/develop` y no el primer padre — mirar la constante `BASE` y desde dónde la llaman en `finish`.
- `hotfix.rs:62` comparte `integrar_con_puertas`: cambiar su vía «sin PR» toca también el hotfix — revisar si la parte 209d debe excluir `main`.
- `auto` trata un `esperando` de `finish` como `Continuar` — revisar en `auto/mod.rs` cómo traduce los resultados de `finish`.
- `PrsDeCabeza` filtra por `owner:rama` y excluye los forks — revisar qué pasa como `cabeza` en `github.rs:107`.
- Las tareas en `en-revision` de los repos en `Ci` que hoy cierran por `Ok(None)` dejarán de cerrar tras el cambio — listar las que haya abiertas antes del despliegue.
