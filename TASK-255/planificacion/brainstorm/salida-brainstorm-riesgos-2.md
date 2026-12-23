> Nota (ronda 2, re-planificacion por carril riesgo-alto): se reutiliza la salida de ronda 1 de este rol (a su vez de TASK-205) sin relanzarlo; no cambia lo que este rol aporta.

> Nota: TASK-255 es la parte b del troceo de TASK-205. Se reutiliza la salida del rol riesgos de TASK-205 (ronda 1) sin relanzar el brainstorm; aplica aqui lo relativo al llamador workflow_run, el perfil del lint, docs, adenda F1-8 y el E2E. La parte de github.rs ya se hizo en TASK-254 (develop 98e3aa68).

# Salida del brainstorm de TASK-205: rol de riesgos, ronda 1

[leído] = visto en el repo; [supuesto] = no comprobado.

## Modos de fallo, ordenados por gravedad

1. **El arreglo del segundo padre afloja la única guarda contra un `develop` bloqueado para siempre.** `preparar_puertas` (`github.rs:1236`) encuentra un `carril` de la App 15368 en el segundo padre o en un commit anterior, pero lo publicó el llamador viejo con `pull_request_target`, que hoy da `startup_failure`. `init --aplicar-puertas` aplica rulesets con `bypass_actors: []` (`puertas.rs:414`) que exigen un check que nadie publica: `develop` y `main` bloqueados. Mitigación: aceptar solo el segundo padre de la cabeza, nunca bajar más.
2. **Un `carril` calculado en `pull_request` y solo transportado por `workflow_run` se puede falsificar** (amenaza A8, `F1-8:77`, ALTA). Mitigación: `workflow_run` recalcula todo desde la base; del run disparador solo `head_sha` e ids.
3. **Los PR desde forks se quedan sin `carril`.** `workflow_run.pull_requests` llega vacío para forks (F1-15 decisión 7, `:819`); con el `if:` de revision-ia no corre y el PR queda en `esperando falta=carril` sin diagnóstico. Mitigación: otra fuente de base o decidir y documentar que los forks no tienen carril (desacuerdo con dominio, no lo cierro yo).
4. **Base equivocada en un SHA que comparten dos PR** (hotfix a `main` y `develop`, F1-3): `pull_requests[0]` arbitrario; el diff de `carril.yml:149` sale contra la otra base y el mínimo puede bajar. Mitigación: un `carril` por PR o fallar cerrado si hay bases distintas.
5. **Llamador con escritura y `secrets: inherit` por copiar el de revision-ia.** Solo existe `LLAMADOR_REVISION` (`xtask/src/workflows.rs:464`). Mitigación: perfil propio que exija `checks: write` y nada más, sin `secrets`, sin checkout del head, sin `head_branch` en `run:`, con tests negativos.
6. **El PR suprime `carril` cambiando el workflow disparador** (renombrar, borrar o `paths`). Falla cerrado pero sin explicación. Condicionar a `conclusion == success` confunde una `verificacion` roja con un fallo del carril.

## Estados intermedios y fallos parciales

- Orden obligatorio en el E2E: primero el llamador nuevo, luego un run verde, por último borrar la política 33943.
- Convivencia: `workflow_run` toma el llamador de la rama por defecto (`main` en el E2E, `revision-ia.md:204`); el viejo vive en `develop`. Mientras convivan habrá dos check-runs `carril`; gana el último.
- Huevo y gallina: el PR que mete el llamador nuevo no lo estrena; con rulesets aplicados sin bypass puede quedar atascado.
- `develop` se mueve entre lecturas: falso `puertas-sin-origen` tolerable; repetible sin efectos.
- Relanzar `workflow_run` es seguro (gana el último); `preparar_puertas` solo lee.

## Compatibilidad hacia atrás

- Proyectos con el llamador viejo fijado por SHA siguen funcionando en privado o con política. No quitar ni renombrar entradas de `carril.yml`, solo añadir (precedente `revision-ia.md:198`).
- La versión del llamador pasa a ser la de la rama por defecto.
- Mismo patrón en `puertas_de_rama` (`github.rs:1385`) y en GitLab `leer_para_aplicar` (`gitlab.rs:1231`): arreglar solo `preparar_puertas` deja a `doctor` diciendo «carril no publicado».
- Los rulesets ya aplicados exigen `carril` con `integration_id` 15368; el check de `workflow_run` es de la App de Actions: no cambia.

## Vuelta atrás

- Bajar el `@sha` del llamador; el viejo necesita `pull_request_target`, que en público solo vuelve recreando una política a mano.
- tc2 no tiene orden para quitar rulesets (D3); un `init` con guarda floja solo se deshace a mano por un admin.
- Borrar la política 33943 se deshace recreándola, con otro id; las notas que citen 33943 quedan obsoletas.

## El riesgo que más me preocupa

Que el arreglo del merge commit convierta la guarda D2 de `preparar_puertas` en una guarda aparente: si acepta un `carril` de cualquier commit anterior o del llamador viejo, `init --aplicar-puertas` sale `ok` y aplica rulesets sin bypass que exigen un check que nadie publica. Solo el segundo padre directo de la cabeza.

## Suposiciones no verificadas

- [supuesto] `git fetch origin <sha>` (`carril.yml:135`) trae commits de forks en `workflow_run`.
- [supuesto] `workflow_run.pull_requests` lista todos los PR abiertos con ese head.
- [supuesto] Con check-runs duplicados, el ruleset usa el último.
- [supuesto] La rama por defecto de los proyectos de usuario es `main`.
- [leído] Merge solo por merge commit (`puertas.rs:375`); [supuesto] el segundo padre es siempre el head del PR al mergear por API.
