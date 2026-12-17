# Plan — TASK-209d: TASK-206 en Ci (parte d de TASK-209)

(Consolidado de 3 roles en paralelo: arquitectura, riesgos, testing; 3 = el mayor entre la complejidad declarada, alta, y la heurística, simple. Los desacuerdos se señalan, no se promedian. No vale sin `taskctl approve`.)

## Enfoque propuesto

Duracion estimada: 200 min (de la rama abierta al cierre con merge; senales: unos 12 ficheros, entre ellos terminar, ciclo/operacion, revision, puerto, github, gitlab, 3 de tests, 2 E2E y el ADR; 4 capas; 1 criterio que junta finish, adaptador y E2E)
Más de 60 min y sin `## Troceo`: TASK-209d ya es una parte y `taskctl trocear` no admite volver a partirla. Además, quitar el `Ok(None)` sin la lectura nueva dejaría sin cierre las tareas de los repos en Ci (riesgos). Si la persona quiere aligerarla, puede pasar a una tarea nueva la lectura de la configuración desde la base de antes del merge (unos 40 min) o la parte de GitLab (ver decisiones).
Orden (arquitectura): 1) extraer `merge_de_la_rama` de `mergeado_sin_puertas` sin cambiar `Local`; 2) `Terminar` acepta `(_, Some(sha))` y el guardado de `revision` pasa a `pub(crate)`; 3) `Plataforma::pr_mergeado` con `no-soportada` por defecto, primero en el doble y luego en GitHub; 4) `integrar_con_puertas` SUSTITUYE el `Ok(None)` (`terminar/mod.rs:335`) y devuelve `Integrado::Commit`; 5) adenda en `docs/adr/F1-13-adaptador-de-plataforma.md`.
Lo que añaden los desacuerdos: `modo` y `revisor_id` se leen del primer padre del merge (riesgos). Con el merge ya hecho, un check pendiente o en rojo sale como `rechazada` (riesgos).

## Reutilizacion (Regla 4D)
- `leer_revision` (`github.rs:915`), con `revision_de_origen`, `aceptados_de_check` y `Endpoint::PrsDeCabeza`, sin tocarlos. El filtro de repo propio de `verificacion_de_rama` (`github.rs:984-986`) se saca a un helper privado y no se copia (arquitectura).
- `mergeado_sin_puertas` (`terminar/mod.rs:277-297`) → `merge_de_la_rama`, que comparten `Local` y `Ci`; `git::merge_con_segundo_padre`; `Integrado::Commit`; `guardar_informe`/`informe_de`/`guardar` (`revision/mod.rs:645-691`), que se suben de visibilidad sin copiarlos (arquitectura).
- Nuevo: `Plataforma::pr_mergeado(rol, rama, base, head) -> Option<u64>`, porque `prs_abiertos` solo ve los PR abiertos y `verificacion_de_rama` toma el más reciente sin mirar base ni head (arquitectura). Si la decisión 2 va en contra, también `Endpoint::MrsMergeados`.
- Sin cubrir (4D): ningún rol buscó todos los usos de `integrar_con_puertas` (riesgos apunta a `hotfix.rs:62`), de `config::de_base` (riesgos da `:152` y `:422`) ni de `impl Plataforma for`. Hay que buscarlos todos antes de implementar.

## Desacuerdos entre roles, y como se resuelven
- De qué base salen `modo` y `revisor_id`. Riesgos: del primer padre del merge, la base de ANTES, porque si no la rama revisada elige a su propio revisor. Arquitectura no lo trata, y testing da por bueno el «`revisor_id` de `develop`» de después del merge. Gana riesgos: nadie lo rebate, y un cierre en falso no tiene vuelta atrás. Lo que falta decidir es si entra aquí (decisión 3).
- Sustituir o añadir. Riesgos y testing: el `Ok(None)` se sustituye, y GitLab en Ci rechaza sin escribir. Arquitectura: sí lo sustituye en GitHub, pero en GitLab deja que `finish` siga por `informes_de_ultima_ronda`. Ganan riesgos y testing: esa vía es justo la que hoy cierra un head B revisado solo en A.
- Qué es «cierra en GitLab» si GitLab no publica `revision-ia`. Arquitectura: se localiza el MR pero el check no se lee. Riesgos: o se define qué informe se guarda o el criterio no se puede cumplir. Testing: el E2E solo demuestra `no-soportada`; que decida Carlos. No se decide aquí: va a la persona (decisión 2).
- Check pendiente, cancelado o en rojo tras el merge. Riesgos: `rechazada` con motivo propio, porque `esperando` sería eterno y `auto` reintentaría sin fin. Testing admite «`rechazada` o `esperando`» y arquitectura no lo trata. Gana riesgos: testing no defiende la espera, y su prueba tiene que fijar `rechazada`.
- Operación nueva o reutilizar `leer_revision`. Riesgos: hace falta una operación nueva atada al sha mergeado, porque `leer_revision` lee el head del PR. Arquitectura: `pr_mergeado` solo localiza el PR, y luego `leer_revision` sin tocar, exigiendo `sha == head`. Testing: rechaza copiar la lectura del check. Gana arquitectura, con testing: comprobar que `sha == head` del merge ya resuelve la objeción de riesgos sin duplicar el parseo. Los filtros de riesgos entran en `pr_mergeado`: `merged=true`, la misma base, el repo propio y `merge_commit_sha` igual al merge; con 0 o más de 1 candidatos, rechazo.
- Qué head es el que cuenta. Testing compara con la punta de `origin/<rama>`; riesgos, con el segundo padre del merge de primer padre de `origin/<base>`. Gana riesgos: la punta puede moverse si alguien empuja después del merge.
- Squash o rebase. Riesgos: rechazo explícito con motivo propio. Testing: no es de este criterio. Gana riesgos: el propio testing dice que con Git real sale barato, y sin ese rechazo la tarea se queda en `rama-sin-mergear` para siempre.
- Si basta con `#[ignore]`. Riesgos exige al menos una ejecución real por plataforma, apuntada en el `## Resultado`; testing no lo descarta. Gana riesgos: un `#[ignore]` que nadie ejecuta es una guarda disfrazada.

## Riesgos aceptados y que los contiene
- Un PR equivocado, por ser de un fork, de otra base o estar cerrado sin merge (riesgos). Lo contienen los filtros de `pr_mergeado` y el rechazo cuando no hay ningún candidato o hay más de uno.
- La muerte entre guardar el informe y pasar a `terminada` (riesgos). Lo contiene que, antes de conectar, se mire `informe_del_commit(head)`: si ya hay informe `Ci`, se cierra sin red (arquitectura), y repetir `finish` converge.
- La rama borrada tras el merge (arquitectura): se rechaza con `rama-sin-origen`, como en `Local`, y el head no se saca de la API. Riesgos no lo discutió.
- Se pierde trabajo sin empujar del worktree tras un merge web (riesgos). El riesgo ya existía, este cambio lo hace más probable y nada lo contiene en esta parte.
- `lote::fin` con el suelo `Ci{origen:None}` (MEN-2 de 209c) queda fuera, porque el lote no lee el modo (arquitectura, testing).
- Suposicion no verificada: `GET pulls/{n}` de un PR mergeado da el último head en `head.sha` (arquitectura). Lo confirma el E2E de GitHub.
- Suposicion no verificada: `GuardarRevision` acepta escribir desde `finish` y el `Plataforma` de `finish` lleva el rol `Agente` (arquitectura). Mirar `revision/guardar.rs` y `revision::Entorno`.
- Suposicion no verificada: `hotfix.rs:62` comparte la vía «sin PR», y `auto` trata `esperando` como `Continuar` (riesgos). Mirar `hotfix.rs` y `auto/mod.rs`.
- Suposicion no verificada: `Parcial` hace `panic!` por defecto y `http_mock` sirve `merged`/`merged_at` (testing). Mirar `tests/comun/plataforma.rs:1-58` y `PrApi`.
- Suposicion no verificada: hay tareas `en-revision` en repos en Ci que hoy cierran por `Ok(None)` y dejarán de hacerlo (riesgos). Listarlas antes de desplegar.

## Plan de pruebas
Tests nuevos por criterio: 6 sin red y 2 E2E ampliados. Se pasa del presupuesto porque el único criterio junta tres capas (testing) y riesgos añade guardas que no se pueden deshacer.
- Ci, merge a mano, check verde: `ok pr=`, `terminada`, informe `ci` del segundo padre, `origen` = `revisor_id` de la base de antes. Recurso: `tests/terminar.rs`, con Git real y doble. Mutación: quitar el guardado o pasar `origen` fijo o `None`. Lo piden testing y riesgos.
- La rama cambia `revisor_id` a otra App o `revision` a `local`: `rechazada` y rama de estado intacta. Recurso: `tests/terminar.rs`. Mutación: leer de `origin/<base>` después del merge. Lo pide riesgos.
- El head del PR no casa con el segundo padre, o hay un push posterior, o el check está pendiente o en rojo, o se hizo squash: `rechazada` con motivo propio y estado intacto. Recurso: `tests/terminar.rs`. Mutación: borrar la comparación de head o traducir pendiente a `esperando`. Lo piden testing y riesgos.
- GitHub contra `http_mock`: se rechazan el PR cerrado sin `merged`, el de otra base, el de un fork, el de otro `merge_commit_sha` y el caso de dos candidatos; el válido devuelve su número. Recurso: `tests/plataforma.rs`. Mutación: quitar el filtro de mergeado. Lo piden testing y riesgos.
- GitLab: la operación da `no-soportada`, y `finish` en Ci rechaza sin escribir, nunca da `error` ni cierra. Recurso: `tests/plataforma.rs:1132` y `tests/terminar.rs`. Mutación: que el valor por defecto devuelva `Ok`. Lo pide testing, y depende de la decisión 2.
- Regresiones: T5b y `finish_sin_informe_rechaza_sin_merge` siguen igual, y repetir `finish` da `sin-cambios`. Recurso: `tests/terminar.rs`. Mutación: leer el check siempre o comprobar 4D después de conectar. Lo piden testing y riesgos.
- E2E `#[ignore]`: se amplía `plataforma_e2e.rs:773` (mergear y leer el PR mergeado: mismo `sha` y mismo `titulo`) y se añade en GitLab un MR mergeado que da `no-soportada`, con una ejecución real de cada uno en `## Resultado`. Recurso: red real. Mutación: quitar el filtro de `head.sha`. Lo piden testing y riesgos.

## Lo que necesita decision de una persona
- Ampliar el puerto con `pr_mergeado`: el objetivo dice «solo si Carlos acepta», y ningún rol puede aceptarlo por él. Recomendada: sí, solo esa operación, y la lectura del check se queda en `leer_revision`.
- Qué significa «cierra en GitLab»: los tres roles discrepan y hay que cambiar el criterio o inventar un informe. Recomendada: en GitLab, `finish` en Ci rechaza con `no-soportada` sin escribir y el E2E lo demuestra; se cambia la redacción del criterio, y leer el status de GitLab queda para una tarea nueva.
- Leer `modo` y `revisor_id` del primer padre dentro de TASK-209d o en una tarea nueva: está en juego un cierre en falso sin vuelta atrás frente a unos 40 min más. Recomendada: dentro, porque es lo que hace segura la vía nueva.
- Aceptar 200 min sin trocear, con el gasto de cuota IA del E2E de GitHub (que se reutiliza, no se duplica), y aprobar el plan con `taskctl approve`. Recomendada: aceptar la tarea entera; si no, sacar solo lo del punto anterior.

## Decidido por la persona

- Carlos (2026-12-16, en la parada): esta parte entra y amplia el puerto `Plataforma`; se concreta en una sola operacion nueva, `pr_mergeado`.
- Carlos (2026-12-17): en GitLab, `finish` en `ci` tras un merge a mano rechaza con `no-soportada` sin escribir, y el E2E de GitLab lo demuestra; el criterio se reescribe asi. Leer el status `revision-ia` de GitLab queda para una tarea nueva.
- Carlos (2026-12-17): `modo` y `revisor_id` se leen de la base de antes del merge (primer padre) en esta parte.
- Carlos (2026-12-17): se aprueba entera (200 min), sin trocear. Motivo para no trocear mas: TASK-209d ya es una parte de TASK-209 y `taskctl trocear` no permite volver a trocear una parte; quitar el `Ok(None)` de `ci` sin la lectura nueva dejaria sin cierre las tareas en `ci`.

