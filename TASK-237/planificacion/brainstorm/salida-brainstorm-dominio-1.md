# Brainstorm — TASK-237, rol dominio (ronda 1)

Pregunta: ¿qué sabe quien va a usar esto que no se deduce leyendo el código?

Fuentes leídas: `tareas/TASK-237/tarea.md` y su petición; plan-final de TASK-180b
(Troceo, parte c y «Lo que necesita decisión»); ADR F1-3, F1-5 (decisión 4 y
tabla «Quién aprueba»), F1-6 (D6a), F1-8 (adenda de TASK-255 y «Respuesta de
TASK-236»), F1-10 (tabla de política, decisiones 1, 3, 4 y 7: D1a, D5a, D6a);
`## Resultado` de TASK-236, TASK-255 y TASK-205 (descartada, troceada en 254 y
255); `.github/workflows/carril.yml`, `.github/workflows/revision-ia.yml`,
`docs/ci/carril.md`, `docs/ci/revision-ia.md`; `crates/tc2/src/seleccion/carril.rs`
(l. 241-349), `crates/tc2/src/plataforma/github.rs` (l. 911-949),
`crates/tc2/src/plataforma/puertas.rs` (l. 371-382).
GitHub real, solo `gh api --method GET` (2026-12-24): repo E2E
`charliebk/taskcodetwo-e2e-github` y `charliebk/TaskCodeTwo`.

---

## Vocabulario e invariantes que el enfoque tiene que respetar

### 1. Qué es un hotfix en tc2 (no es «un fix urgente»)

- **Es un `tipo` de tarea, no un carril** (F1-10 D1a). Los carriles son cuatro y
  ordenados (`errata < fix < funcionalidad < riesgo-alto`). `hotfix` y `release`
  solo eligen una fila de la tabla de política cuando la base real es `main`.
- **Forma exacta** (F1-3, F1-10 decisión 1): tarea `tipo: hotfix`, rama
  `hotfix/task-NNN-<slug>` que sale del **último tag de `main`** (o de su punta
  si no hay tags), PR `hotfix/*` → `main`. Cualquier otra combinación contra
  `main` no tiene fila y `carril` falla cerrado (M1). En código,
  `carril.rs:279` lo resume en `base == "main" && tipo == "hotfix"`; el tipo
  sale de la tarea leída de la rama de estado (texto no confiable, F1-8 A10)
  y solo vale con la base y la rama reales.
- **Tiene dos PR, y no son simétricos.** Tras integrar el PR a `main`, la
  persona pone el tag de parche y el CLI abre un **segundo PR de vuelta**
  `hotfix/*` → `develop` (F1-3, tabla de PR). En ese segundo PR el tipo se
  ignora y manda el carril efectivo (F1-10 decisión 1). Ahí `revision-ia` ya la
  exige el ruleset de `develop`; **la puerta de `revision-ia` impuesta por
  `carril` es solo del PR a `main`**. Si la parte c la aplicase también a la
  vuelta, sería redundante; si la quitase del PR a `main` porque «ya la exige
  el ruleset», dejaría el hotfix sin revisión (ver 2).
- **Las puertas de un hotfix son la unión** de su fila y de las del carril
  efectivo (F1-10 decisión 1, casos M3 y X1-X3 de la PoC C): un hotfix que toca
  `.github/`, `.taskcode/` o un `CODEOWNERS` es **hotfix + riesgo alto** (plan,
  `approve` firmado y, con 2+ personas, D6a); uno declarado funcionalidad
  lleva plan firmado. La puerta de `revision-ia` se suma, no sustituye.
- **Es de la persona al final**: el agente lo trabaja; `merge-pr` y
  `tag-anotado` son de la persona (F1-10, tabla de paradas; F1-6). No entra en
  lotes. `revision-ia` en verde **no es una aprobación** (docs/ci/revision-ia.md,
  «Límites»: un modelo inyectado puede dar 0 hallazgos): la aprobación de
  persona en el PR sigue siendo obligatoria.
- **No hay errata directa a `main`**: un cambio solo de `docs/` que tenga que ir
  a `main` va como hotfix (F1-10 decisión 4).

### 2. Por qué la puerta de `revision-ia` del hotfix la impone `carril` y no el ruleset

F1-5, tabla «Quién aprueba»: `main` exige `verificacion` y `carril`, **no**
`revision-ia`, porque la release (`develop` → `main`) no la lleva. En hotfix
`revision-ia` «lo exige `carril`». Consecuencia de dominio: en `main` GitHub no
mira el check `revision-ia`; **si `carril` no lo mira con rigor, nadie lo mira**.

### 3. Qué significa «`revision-ia` verde» para el check `carril`

Juntando F1-5 (decisión 4), F6-5 (docs/ci/revision-ia.md, «Veredicto») y lo
que publica `revision-ia.yml` (job `publicar`, l. 704-816):

1. Un check-run llamado exactamente `revision-ia`…
2. …publicado por la App del revisor: `app.id == plataforma.revisor_id` de la
   configuración de `origin/develop` (en el E2E, 5846307 = `tc2-revisor-charliebk`,
   comprobado en los check-runs del PR 56). Sin `revisor_id`, o 0, **no hay
   verde posible** (plan de TASK-180b, desacuerdo 3: forma estricta).
3. …sobre el **head actual del PR**, no sobre un commit anterior ni sobre el
   SHA del run de `verificacion` si el PR avanzó (`revision-ia.yml` admite un
   `head-sha` que ya no sea el head: seguimiento de TASK-044).
4. …el **último** de esa App en ese head. En el E2E hay varios `revision-ia` del
   mismo head (PR 56, head `d32605b8`: 159525539035 a las 15:10:13 y
   159531699586 a las 15:20:54). Un `failure` posterior anula un `success`
   anterior (la «relectura antes de publicar» del objetivo).
5. …`status: completed` y `conclusion: success`, **y nada más**. `revision-ia`
   solo publica `success` o `failure` y nunca `neutral`, a propósito: «GitHub
   da por cumplido un check obligatorio en `neutral`, y una revisión que no
   ocurrió pasaría la puerta» (F6-5, decisión 1 de TASK-051). Ver la trampa 1
   del apartado siguiente.

Lo que **no** es verde, con su nombre en el dominio:

| Lo que hay | Nombre en el dominio | ¿Es un hotfix «bloqueado»? |
|---|---|---|
| `failure` con título `revision-ia: rojo (...)` | hallazgos CRITICO o IMPORTANTE abiertos | **No**: la puerta funciona; se corrige el código |
| `failure` con título `revision-ia: tope (...)` | pasado `tope_rondas` con graves abiertos | No del todo: ya hay escape, `## Rondas extra` en la tarea, que decide la persona (F1-16 D6a) |
| `failure` con título `revision-ia: incompleta (...)` | no hubo revisión: cuota agotada (`http-429`), token caducado, sin `CLAUDE_CODE_OAUTH_TOKEN`, respuesta sin bloque | **Sí** |
| ningún check `revision-ia` de la App | sin App o sin secretos en el entorno `revisor` (`publicar` sale limpio y no publica), PR desde fork (el llamador lo descarta), `verificacion` que no corrió | **Sí** |
| `success` de otra App, o `neutral`/`skipped` | no cuenta | — |

Matiz que la persona tiene que conocer: una ronda **`ligera`** da `success` sin
que ningún modelo mire el cambio (docs/ci/revision-ia.md, «Rondas» y
«Límites»: «si la ligera es el último push antes de integrar, ese cambio se
integra sin revisión IA»). Para un hotfix que va directo a producción eso
puede no ser aceptable (pregunta 3).

### 4. D6a, con las palabras de quien aprueba

- **«Firmante del plan»**: la persona que firmó el commit `Operacion: approve`
  vigente de la tarea en la rama de estado (firma verificada por la plataforma
  y persona de `.taskcode/personas.yml` de `origin/develop`; lo que ya impone
  TASK-236).
- **«Aprobador del PR»**: una persona de la lista cuya **última review**
  decisoria en el PR es `APPROVED` (F1-6 regla 6, ya implementada en
  `github.rs:945-949`: la última de cada cuenta, **por id**, no por login).
- **D6a** (F1-10 decisión 7; F1-6 D6a): en **riesgo alto efectivo** y con **2 o
  más personas** en la lista, firmante del plan ≠ aprobador del PR. Con 1
  persona, D4a de F1-5: la misma persona firma el plan y aprueba el PR. No
  aplica a funcionalidad. **Sí** aplica a hotfix + riesgo alto.
- La identidad se compara por **id numérico de GitHub** (`personas.yml` lleva
  `id` y `login`; un login se puede renombrar).
- La lista de personas la mantiene la persona por PR bajo CODEOWNERS
  (F1-6 D6a). Pasar de 1 a 2 personas cambia en caliente la puerta de todos
  los PR de riesgo alto abiertos (pasan a exigir un segundo humano).
- Los rulesets de tc2 llevan `dismiss_stale_reviews_on_push: true` y
  `require_last_push_approval: true` (`puertas.rs:376-378`): **cualquier push
  retira la aprobación del PR**.

### 5. Invariantes que ningún tipo impone

- **Fallo cerrado siempre**: lo que no se puede decidir es rojo con motivo, nunca
  verde ni ausencia silenciosa (F1-5 decisión 4; plan de TASK-180b). Ningún
  `|| true` nuevo.
- **Las puertas leen el quién, nunca el qué**: la App por `app.id`, la persona
  por firma o por review con id; nunca un título, un campo de `tarea.md` o la
  tabla de Transiciones.
- **La configuración solo endurece** (F1-10 decisión 2): ninguna clave de
  `.taskcode/config.yml` puede quitar la `revision-ia` del hotfix ni D6a; el
  esquema rechaza `hotfix` o `release` como carril de `politica_carriles`.
- **Sin `bypass_actors`** en ningún ruleset (F1-5): no existe «la persona se lo
  salta». Por eso la vía de escape no puede ser «el admin integra igual».
- **Ninguna IA aprueba ni dispensa** (F1-6): ni el agente ni el revisor IA
  pueden abrir una vía de escape; solo una persona de la lista.
- **`main` solo recibe releases y hotfix** (F1-3, RR-06).
- **Sin gasto extra**: la revisión va con la suscripción de la persona, no con
  la API de pago; «se acabó la cuota» es un estado normal, no un fallo raro.

---

## Donde una solución técnicamente correcta sería incorrecta aquí

### Trampa 1 — Reutilizar el estado de checks de `estado-puertas` para «revision-ia verde»

`github.rs:923-929` da por `Ok` un check `success`, **`neutral` o `skipped`**,
porque imita lo que hace GitHub con un check *obligatorio*. Para la puerta del
hotfix es justo lo contrario: en `main` el check no es obligatorio y el
`neutral` se prohibió en F6-5 para que «una revisión que no ocurrió» no pase.
Reutilizarlo cumpliría la Regla 4D y abriría el hueco. Para el hotfix: **solo
`success`**, con `app.id` y sobre el head actual.

### Trampa 2 — Refrescar `carril` con un commit vacío rompe D6a

`docs/ci/carril.md` («Límites, verde viejo») y la adenda de F1-8 recomiendan
empujar un `git commit --allow-empty` para refrescar `carril`. Con
`dismiss_stale_reviews_on_push` y `require_last_push_approval`, **ese push
retira la aprobación del PR**, que es justo la prueba de D6a. La aprobación del
PR es el **último** acto humano antes del merge; con el llamador actual (solo
`workflow_run` de `verificacion`, que corre en `opened`/`synchronize`/`reopened`)
una review no recalcula `carril`. Resultado para el usuario: aprueba el PR,
`carril` sigue rojo por D6a; si empuja para refrescar, pierde la aprobación.
La única vía manual que no lo rompe es **relanzar el run de `verificacion`**.
La guía de la parte c tiene que dejar de recomendar el commit vacío en riesgo
alto con 2+ personas, y quien diseñe el disparador tiene que saber que el
dato de D6a llega **después** del push (el cómo es de arquitectura).

### Trampa 3 — El «head» de un run de `workflow_run` no es el head del PR

Comprobado en el E2E: los runs de `revision-ia` (los dispara `workflow_run`)
tienen `event=workflow_run`, `head_branch=main`, `head_sha=36aa424e` (la punta
de `main`) y `pull_requests` vacío (runs 51613200971, 51611382211, 51603668126;
igual para `carril`). Si `carril` cuelga del `workflow_run` de `revision-ia`,
`github.event.workflow_run.head_sha/head_branch/pull_requests` describen la
rama por defecto, **no el PR**. Leerlos como hoy hace el llamador de
`verificacion` daría `motivo-rojo=sin-pr` en todos los PR o, peor, el carril de
`main`. Es un hecho del dominio GitHub que el diseño tiene que conocer; cómo
recuperar el PR es de arquitectura.

### Trampa 4 — «Sin revision-ia verde» como un solo caso

En código, «no hay `success`» es un único `if`. Para quien lo usa son tres
situaciones distintas y el título del check tiene que decir cuál, porque la
acción es distinta (y solo una admite escape):

- `falta:revision-ia-pendiente` (aún no terminó): esperar; se refresca sola al
  terminar `revision-ia`.
- `falta:revision-ia-roja` (hallazgos o `tope`): corregir, o `## Rondas extra`.
- `falta:revision-ia-sin-revision` (`incompleta`, sin check de la App, sin
  `revisor_id`): el «hotfix bloqueado» de la vía de escape.

Los nombres son propuesta; lo que importa es que el motivo literal distinga
«no la hubo» de «dijo que no», como ya hace `revision-ia` con `incompleta`
frente a `rojo`.

### Trampa 5 — Una vía de escape que lo es para todos los hotfix

Cualquier escape global (una clave de configuración, una variable del
workflow, una entrada nueva del llamador, «si no hay `revisor_id` no se
exige») cumple el criterio «sin tocar ajustes de GitHub» y destruye la
puerta: el agente edita configuración y ramas; la configuración solo endurece.
El escape tiene que ser **por PR, por head SHA y de una persona**, y tiene que
**seguir viéndose** en el check (nunca un verde normal).

### Trampa 6 — «Vete por develop y release» como escape, hoy, no existe

La salida natural de dominio para un hotfix sin revisión es no hacer hotfix:
tarea normal a `develop` (donde `revision-ia` la exige el ruleset, igual de
bloqueada si no hay cuota) y release `develop` → `main`. Pero la release con
código sale hoy en **rojo `sin-tarea`** «hasta TASK-237» (docs/ci/carril.md,
«Límites»; seguimiento de TASK-236). Una release casi siempre toca `.github/`
o `.taskcode/`, así que su carril efectivo es riesgo alto, que pide plan, y
una release no tiene tarea (`tc2 start` la rechaza con `tipo-release`). Si la
parte c no resuelve la release, **no hay ningún camino a `main`** con
`carril` exigido: ni hotfix bloqueado ni release.

### Trampa 7 — TaskCodeTwo no tiene `revisor_id`

`.taskcode/config.yml` de TaskCodeTwo no tiene `plataforma.revisor_id` (grep
sin resultados) y su `personas.yml` tiene una persona. Con la forma estricta,
**cualquier hotfix de TaskCodeTwo sale rojo para siempre** (sin revisión
posible). Hoy no hace daño: GitHub no tiene rulesets en TaskCodeTwo (GET
`rulesets` = `[]`) y `main` no tiene `.github/workflows/`. Pero el proyecto
que se desarrolla con tc2 no podría sacar un hotfix con su propia puerta. La
documentación lo tiene que decir.

### Trampa 8 — El E2E del criterio 1 no puede ni empezar en el estado actual

Repo E2E (GET, 2026-12-24): rama por defecto `main`, público, **rulesets
`[]`**, `main` sin proteger, **sin tags**. En `main` solo hay
`.github/workflows/carril.yml` (llamador a `9a2c19f2`), `revision-ia.yml`
(llamador a `ad81e38c`), `README.md` y `e2e/`; **no hay `verificacion.yml`,
ni `scripts/verificar.sh`, ni `.taskcode/`**. Una rama `hotfix/task-9NN-*`
sale de `main` (sin tags, de la punta), así que su PR a `main` **no dispara
`verificacion`** (`pull_request` usa el workflow de la rama) y, por tanto, ni
`revision-ia` ni `carril`: no hay check, y un check ausente no es «rojo».
Añadir `verificacion.yml` desde la rama del hotfix sube el carril a riesgo
alto (toca `.github/`) y el agente no puede empujar workflows (F1-10 D7a).
`.taskcode/personas.yml` de `develop` tiene **una** persona (`charliebk`, id
11063961) y `revisor_id: 5846307`: D6a no se puede probar en real sin una
segunda persona humana (pregunta 5). El entorno `revisor` existe y solo
admite despliegues desde `main` (política de ramas `main`), lo que cuadra con
`workflow_run`.

---

## Vía de escape razonable sin tocar ajustes de GitHub (propuesta de dominio)

Primero, qué **no** es bloqueo: `revision-ia` en rojo por hallazgos (se
corrige) y `tope` (ya existe `## Rondas extra`, decisión de la persona). La
vía de escape es solo para «no hubo revisión», en este orden de preferencia:

1. **Reintentar, que no rebaja nada.** Cuota agotada o token caducado:
   esperar a que vuelva la cuota (o renovar el token, ver pregunta 4) y
   **relanzar el run de `revision-ia`** del head, o el de `verificacion`. No
   un commit vacío si hay D6a (trampa 2). Documentarlo con el título literal
   `revision-ia: incompleta ... http-429` que verá la persona.
2. **Dispensa firmada por una persona, por PR y por SHA** (necesita ADR).
   Un commit en la rama de estado, firmado como el `approve` (misma
   verificación de plataforma y misma lista de `personas.yml` de
   `origin/develop`), con un trailer que nombra la tarea, **el head SHA
   exacto** del PR y el motivo (`sin-cuota`, `sin-app`...). `carril` lo
   acepta solo si: el tipo es hotfix a `main`; el SHA casa con el head
   actual (un push nuevo la invalida); no hay un `revision-ia` en rojo por
   hallazgos en ese head (dispensa la falta de revisión, nunca un «no»); y
   el check sale verde con un título que lo delata (por ejemplo
   `carril: hotfix (revision-ia dispensada por <login>)`). La dispensa queda
   en `## Resultado` de la tarea. Encaja con RR-04 (lo hace la persona con
   su clave, como `approve` y `finish`) y con «revisión IA no es aprobación»:
   la persona asume lo que la IA no pudo mirar. No toca ajustes de GitHub.
   Residuo: A5/RN-06 (agente y persona en la misma máquina), el mismo que el
   del `approve`.
3. **Ir por `develop` y release**: solo si la parte c (u otra tarea) arregla
   la release `sin-tarea` (trampa 6).

Lo que el escape nunca puede ser: una clave de configuración, una entrada del
llamador, un `revisor_id` ausente que «apaga» la puerta, una acción del
agente, ni un verde indistinguible del normal.

---

## Lo que hace falta preguntarle a una persona antes de implementar

1. **Alcance de la release `sin-tarea`.** `docs/ci/carril.md` y el seguimiento
   de TASK-236 dicen que la release con código sale en rojo «hasta TASK-237»,
   pero el objetivo de TASK-237 no la nombra. ¿Entra en esta tarea, va a otra,
   o se acepta que hasta entonces no hay release posible con `carril`
   exigido en `main`? ¿Qué puerta tiene que llevar una release que toca
   `.github/`/`.taskcode/`, dado que no tiene tarea ni plan propio (F1-10 dice
   «lleva lo de riesgo alto», pero no qué plan)?
2. **Alcance del «refresco automático».** La adenda de F1-8 y
   `docs/ci/carril.md` dicen «el refresco automático es de TASK-237». El
   objetivo solo nombra el disparo por `revision-ia`. ¿Entra también el
   refresco tras un `approve` sin push y tras la review del PR (necesario para
   que D6a pueda salir en verde sin retirar la aprobación)?
3. **¿Una ronda `ligera` vale como «revision-ia verde» en un hotfix?** Da
   `success` sin modelo. Para `develop` se aceptó (TASK-052); para lo que va
   directo a `main`, ¿sí o no?
4. **¿Qué cuenta como «tocar ajustes de GitHub»?** Rulesets y políticas de
   Actions, sin duda. ¿Renovar el secreto `CLAUDE_CODE_OAUTH_TOKEN` del entorno
   `revisor` también? De eso depende si el reintento (vía 1) cumple el
   criterio.
5. **La dispensa firmada (vía 2)**: ¿la quieres? Si sí, abre una adenda al ADR
   F1-5 (tabla «Quién aprueba»: hotfix exige `revision-ia`) y lleva su propia
   orden de persona (`tc2 ...` con TTY, `TC2_TOKEN_PERSONA` y clave de firma).
   Con 2+ personas, ¿quien dispensa tiene que ser distinto de quien aprueba
   el PR, como en D6a? Si no la quieres, el documento tiene que decir que un
   hotfix sin revisión posible no sale por hotfix y solo queda la vía 3.
6. **D6a con tareas troceadas** que comparten rama (como TASK-180b): hay
   varios firmantes de `approve`, uno por parte. ¿El aprobador del PR tiene
   que ser distinto de **todos** ellos, o basta con que lo sea de alguno?
7. **Segunda persona para el E2E de D6a.** El E2E tiene una sola persona en
   `personas.yml`. Probar D6a en real exige otra cuenta **humana** de GitHub
   con clave de firma (una App o la cuenta de servicio no son personas). ¿Hay
   una? Si no, D6a queda con tests de fixture y sin E2E, y el `## Resultado`
   lo dice.
8. **Preparar `main` del E2E para un hotfix.** Hace falta que `main` tenga
   `verificacion.yml` y `scripts/verificar.sh` (y, si se quiere tag de base,
   un tag), empujados por ti como en E0 de TASK-236, porque el agente no
   tiene `workflows` y `main` solo recibe releases y hotfix. ¿Lo haces tú
   antes del E2E, o se acepta otra forma?
9. **Hotfix en TaskCodeTwo**: sin `revisor_id`, cualquier hotfix del propio
   tc2 saldría rojo para siempre en cuanto `main` exija `carril`. ¿Se da de
   alta la App del revisor en TaskCodeTwo (ajuste de GitHub, decisión tuya) o
   se documenta como límite?
