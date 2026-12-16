# Brainstorm — TASK-209, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a25312ec0a6a41ab6

## Riesgos, de mayor a menor dano

- Puerta trasera en `release` y `hotfix`: si el modo sin puertas se mete dentro de `integrar_pr` (`terminar/mod.rs:266-288`), lo heredan `release/mod.rs:144` y `terminar/hotfix.rs:116` — se dispara al relajar `puertas-sin-origen` en la funcion compartida — `release`/`hotfix` mergean en `main` sin evaluar checks — el atajo va solo en el `sin_pr` de `finish` (`:187-196`); `integrar_pr` sigue fallando cerrado y un test de `release` sin `revisor_id` da `puertas-sin-origen`.
- «Sin puertas» deducido de un fallo: `integrar_pr` reduce con `.ok()` (`terminar/mod.rs:275-277`) a un unico `None` tres casos (config ilegible, sin `plataforma`, sin `revisor_id`) — un fallo de lectura de `origin/develop` o una config rota en un repo CON puertas activaria el modo — se cerraria con informe local donde F1-6 exige `revision-ia` — el modo se declara explicito en la config de `origin/develop`; error de lectura o config invalida = rechazo, nunca modo sin puertas.
- `finish` mergea el un PR abierto en modo sin puertas — si el atajo se aplica antes de `prs_abiertos` y llega a `merge_pr` sin modelo — tc2 integra codigo que la persona no ha mergeado — en modo sin puertas, con PR abierto: `esperando`/`rechazada` («mergealo tu»); `merge_pr` nunca sin modelo.
- El informe local no se distingue del de CI: misma ruta `revision-ia-<sha12>.json` (`revision/guardar.rs:79-81`) y `finish` solo mira si existe y tiene la Regla 4D (`ciclo/operacion.rs:329-343`) — un `review` local en un repo con `revisor_id` deja el fichero — `finish`, `metricas`, `tablero` y `huella` lo toman por revision IA — con `revisor_id` presente, `review` no escribe informe local; el informe lleva su origen.
- Compatibilidad del JSON: `InformeTarea` lleva `#[serde(deny_unknown_fields)]` (`hallazgos/mod.rs:1936`) y `informes_de_ultima_ronda` salta en silencio el JSON ilegible (`guardar.rs:106`) — al anadir un campo `origen`, un `tc2` anterior ve cero informes (`regla-4d-sin-informe`, rondas vacias en `metricas`) — la marca de origen va en la ruta o en un campo con `default`, y `esquemas/hallazgos.schema.json` a la vez; anotar la version minima.
- Check leido de un PR ya mergeado (caso TASK-206): `prs_abiertos` solo lista abiertos (`:290-295`) — con varios PR cerrados de la misma rama o el check en otro sha, se lee el check equivocado, y sin filtrar por la App de `revisor_id` cualquiera con permiso de checks lo falsifica — PR mergeado cuyo merge_commit/head casa con la rama, y check filtrado por origen como en `estado_de_check` (`revision/mod.rs:186`); sin `revisor_id`, esta via no existe.
- Deteccion del merge por ancestro: `sin_pr` exige que la rama sea ancestro de `origin/<base>` (`terminar/mod.rs:189`) — con squash o rebase-merge en la interfaz, `sin-pr` para siempre (otra vez el bucle de TASK-206) — leer el estado `merged` del PR o decir que solo vale merge commit; nunca «relanza review».

## Puntos sin retorno

- Escribir `terminada` en la rama de estado con informe local en un repo que si tenia puertas: `TERMINADA` corta toda repeticion (`operacion.rs:317`) y el commit `Operacion: finish` ya lo consumen panel y `metricas`; se corrige con otro commit.
- Merge de un PR hecho por `finish` sin modelo de puertas: solo cabe revertir.

## Descartado a proposito

- Que una persona quite `revisor_id` con un PR para bajar el nivel del repo: ese PR pasa por las puertas que intenta quitar; es gobierno.
- Que el agente se fabrique un informe local favorable: en el modo sin puertas F1-10 lo acepta; el control es el merge de la persona.
- Dos `finish` a la vez: `Terminar` ya converge.

## Desacuerdos previstos

- Con arquitectura: no basta «no hay `revisor_id`» para detectar repo sin puertas; hay que declararlo explicito (ausencia o error = falla cerrado).
- Con arquitectura: el atajo va fuera de `integrar_pr`, solo en `finish`, con `release`/`hotfix` intactos.
- Con testing: el doble no reproduce squash, el PR mergeado ni el 403 de rulesets en repo privado; si `finish` mira la plataforma, hace falta E2E real.

## Suposiciones no verificadas

- Que TASK-206 fue un merge commit en la interfaz y el bucle fue `puertas-sin-origen`/`sin-pr` (no se pudo leer `git show 61022dcf^:...`).
- Que la API de rulesets con el token del agente da 403/404 en repo privado gratuito: «no puedo leer» no es «no hay puertas»; probar en Topoplanet.
- Si `lote` (`lote/mod.rs:512`, `lote/paso.rs:211`), que tambien se para con `sin-revisor`, entra en el alcance o se deja fuera explicito.
- Que `tablero.rs`, `huella.rs` y `metricas/fuente.rs` leen `revision-ia-*` con el mismo `InformeTarea` estricto.
- Que el informe local tiene `pr` y `sha` del head al guardarse y que `ronda` le pondria `review`.
