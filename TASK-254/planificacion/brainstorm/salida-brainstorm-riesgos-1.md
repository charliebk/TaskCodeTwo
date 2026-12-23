> Nota: TASK-254 es la parte a del troceo de TASK-205. Se reutiliza la salida del rol riesgos de TASK-205 (ronda 1) sin relanzar el brainstorm; aplica aqui lo relativo a github.rs (segundo padre, preparar_puertas, puertas_de_rama).

# Salida del brainstorm de TASK-205: rol de riesgos, ronda 1

[leÃ­do] = visto en el repo; [supuesto] = no comprobado.

## Modos de fallo, ordenados por gravedad

1. **El arreglo del segundo padre afloja la Ãºnica guarda contra un `develop` bloqueado para siempre.** `preparar_puertas` (`github.rs:1236`) encuentra un `carril` de la App 15368 en el segundo padre o en un commit anterior, pero lo publicÃ³ el llamador viejo con `pull_request_target`, que hoy da `startup_failure`. `init --aplicar-puertas` aplica rulesets con `bypass_actors: []` (`puertas.rs:414`) que exigen un check que nadie publica: `develop` y `main` bloqueados. MitigaciÃ³n: aceptar solo el segundo padre de la cabeza, nunca bajar mÃ¡s.
2. **Un `carril` calculado en `pull_request` y solo transportado por `workflow_run` se puede falsificar** (amenaza A8, `F1-8:77`, ALTA). MitigaciÃ³n: `workflow_run` recalcula todo desde la base; del run disparador solo `head_sha` e ids.
3. **Los PR desde forks se quedan sin `carril`.** `workflow_run.pull_requests` llega vacÃ­o para forks (F1-15 decisiÃ³n 7, `:819`); con el `if:` de revision-ia no corre y el PR queda en `esperando falta=carril` sin diagnÃ³stico. MitigaciÃ³n: otra fuente de base o decidir y documentar que los forks no tienen carril (desacuerdo con dominio, no lo cierro yo).
4. **Base equivocada en un SHA que comparten dos PR** (hotfix a `main` y `develop`, F1-3): `pull_requests[0]` arbitrario; el diff de `carril.yml:149` sale contra la otra base y el mÃ­nimo puede bajar. MitigaciÃ³n: un `carril` por PR o fallar cerrado si hay bases distintas.
5. **Llamador con escritura y `secrets: inherit` por copiar el de revision-ia.** Solo existe `LLAMADOR_REVISION` (`xtask/src/workflows.rs:464`). MitigaciÃ³n: perfil propio que exija `checks: write` y nada mÃ¡s, sin `secrets`, sin checkout del head, sin `head_branch` en `run:`, con tests negativos.
6. **El PR suprime `carril` cambiando el workflow disparador** (renombrar, borrar o `paths`). Falla cerrado pero sin explicaciÃ³n. Condicionar a `conclusion == success` confunde una `verificacion` roja con un fallo del carril.

## Estados intermedios y fallos parciales

- Orden obligatorio en el E2E: primero el llamador nuevo, luego un run verde, por Ãºltimo borrar la polÃ­tica 33943.
- Convivencia: `workflow_run` toma el llamador de la rama por defecto (`main` en el E2E, `revision-ia.md:204`); el viejo vive en `develop`. Mientras convivan habrÃ¡ dos check-runs `carril`; gana el Ãºltimo.
- Huevo y gallina: el PR que mete el llamador nuevo no lo estrena; con rulesets aplicados sin bypass puede quedar atascado.
- `develop` se mueve entre lecturas: falso `puertas-sin-origen` tolerable; repetible sin efectos.
- Relanzar `workflow_run` es seguro (gana el Ãºltimo); `preparar_puertas` solo lee.

## Compatibilidad hacia atrÃ¡s

- Proyectos con el llamador viejo fijado por SHA siguen funcionando en privado o con polÃ­tica. No quitar ni renombrar entradas de `carril.yml`, solo aÃ±adir (precedente `revision-ia.md:198`).
- La versiÃ³n del llamador pasa a ser la de la rama por defecto.
- Mismo patrÃ³n en `puertas_de_rama` (`github.rs:1385`) y en GitLab `leer_para_aplicar` (`gitlab.rs:1231`): arreglar solo `preparar_puertas` deja a `doctor` diciendo Â«carril no publicadoÂ».
- Los rulesets ya aplicados exigen `carril` con `integration_id` 15368; el check de `workflow_run` es de la App de Actions: no cambia.

## Vuelta atrÃ¡s

- Bajar el `@sha` del llamador; el viejo necesita `pull_request_target`, que en pÃºblico solo vuelve recreando una polÃ­tica a mano.
- tc2 no tiene orden para quitar rulesets (D3); un `init` con guarda floja solo se deshace a mano por un admin.
- Borrar la polÃ­tica 33943 se deshace recreÃ¡ndola, con otro id; las notas que citen 33943 quedan obsoletas.

## El riesgo que mÃ¡s me preocupa

Que el arreglo del merge commit convierta la guarda D2 de `preparar_puertas` en una guarda aparente: si acepta un `carril` de cualquier commit anterior o del llamador viejo, `init --aplicar-puertas` sale `ok` y aplica rulesets sin bypass que exigen un check que nadie publica. Solo el segundo padre directo de la cabeza.

## Suposiciones no verificadas

- [supuesto] `git fetch origin <sha>` (`carril.yml:135`) trae commits de forks en `workflow_run`.
- [supuesto] `workflow_run.pull_requests` lista todos los PR abiertos con ese head.
- [supuesto] Con check-runs duplicados, el ruleset usa el Ãºltimo.
- [supuesto] La rama por defecto de los proyectos de usuario es `main`.
- [leÃ­do] Merge solo por merge commit (`puertas.rs:375`); [supuesto] el segundo padre es siempre el head del PR al mergear por API.
