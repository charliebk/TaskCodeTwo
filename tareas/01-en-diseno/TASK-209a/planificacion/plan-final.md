# Plan — TASK-209: Revision local y cierre sin puertas

(Lo consolida el agente unificador a partir de 3 roles de brainstorm
lanzados en paralelo: arquitectura, riesgos, testing.
Los desacuerdos entre roles se senalan, no se promedian.)

## Enfoque propuesto

Duracion estimada: 140 min (parte a del troceo; la tarea entera estimaba 390 min)
Se crea `revision::modo(cfg, base)` -> `Ci{origen}` | `Local`, unica fuente que consultan `review`, `auto` y `finish` (arquitectura); con la recomendacion de abajo lee una marca explicita de la config y falla cerrado (riesgos, testing).
En `Local`, `review --informe <dir>` guarda la salida de `hallazgos veredicto` por el mismo `GuardarRevision`, misma ruta `revision-ia-<sha12>.json`, con origen marcado; `auto::tras_review` delega la revision local en vez de `Detener` (arquitectura).
`terminar::integrar` (no `integrar_pr`) mira `es_ancestro(origin/rama, origin/base)` antes del modelo de puertas; en `Local` con PR abierto, `esperando` «mergea tu el PR», nunca `merge_pr` (arquitectura, riesgos). Los dos `arreglo=` de la Regla 4D se separan en `terminar/mod.rs:110-122`.
Orden: a (modo + review local), b (auto), c (finish), d (TASK-206 en `Ci`, puerto ampliado), e (guias). Hecho leido por el unificador en `tareas/04-terminadas/TASK-195b/evidencia/registro-ensayo.md`: TASK-206 ocurrio en el E2E CON puertas (5 rulesets, App revisora); el bucle fue `finish regla-4d-sin-informe` / `review sin-commits`, no `puertas-sin-origen`.

## Reutilizacion (Regla 4D)

- `GuardarRevision` / `revision::guardar_informe` — `revision/mod.rs:478-517` — unico camino de escritura del informe, CI y local; `Terminar::aplicar` e `informes_de_ultima_ronda` no cambian (arquitectura).
- Parseo del check a `RevisionPublicada` — `plataforma/github.rs:951-969` — se extrae a una funcion pura de `hallazgos` que llaman el adaptador y `hallazgos veredicto` (`hallazgos/orden.rs:350-404`); sin segundo validador (arquitectura).
- Filtros `revisor_id != 0` — `revision/mod.rs:175`, `:350-351`, `plataforma/puertas.rs:306` — los dos de `revision` pasan a `revision::modo`; HUECO 4D: `lote/mod.rs:512` y `lote/paso.rs:211` tambien se paran con `sin-revisor` (los nombra riesgos, no arquitectura) y el plan no dice si consultan `modo`.
- Nuevo: `revision::modo` y la operacion del puerto para leer el check de un PR mergeado — no hay hoy fuente unica del modo, y `prs_abiertos` (`terminar/mod.rs:290-295`) solo lista abiertos; tests con `tests/fixtures/hallazgos`, `tests/comun/{plataforma,terminar}.rs`, `Doble`/`Apuntes` (testing).

## Desacuerdos entre roles, y como se resuelven

- Deteccion del modo — arquitectura: deducido de dos senales (sin `revisor_id` y sin `.github/workflows/revision-ia.yml` en `origin/develop`), clave explicita descartada por esquema cerrado F2-7 y segunda fuente de verdad / riesgos: marca explicita en la config de `origin/develop`, ausencia o error de lectura = rechazo; testing: senal explicita que la fixture pueda poner y quitar — GANA la marca explicita (riesgos, testing) — el dano de equivocarse es un punto sin retorno (`terminada` con informe local en un repo con puertas, riesgos) y hoy `integrar_pr` colapsa con `.ok()` config ilegible, sin `plataforma` y sin `revisor_id` en un unico `None` (riesgos); la objecion de arquitectura (dos fuentes) la contiene la regla de riesgos «con `revisor_id` presente, `review` no escribe informe local», que la carga de config convierte en rechazo. Anadir la clave al esquema cerrado lo decide Carlos.
- Donde va el atajo — riesgos preveia choque con arquitectura, pero arquitectura ya lo pone en `terminar::integrar` y deja `integrar_pr` intacto («puertas-sin-origen antes de conectar») — NO hay desacuerdo real: gana la posicion comun, atajo solo en `finish`, `release/mod.rs:144` y `terminar/hotfix.rs:116` intactos; se anade el test de `release` que pide riesgos.
- Deteccion del merge — arquitectura: `es_ancestro` sin conectar / riesgos: con squash o rebase-merge da `sin-pr` para siempre; leer el estado `merged` del PR o declarar que solo vale merge commit — GANA arquitectura para `Local` con la segunda opcion de riesgos (mensaje que dice «solo se detecta merge commit», nunca «relanza review») — no exige API en el modo pensado para repos sin puertas; leer `merged` del PR solo existe si entra la parte d.
- Origen del informe — riesgos: marcarlo (en la ruta o en un campo con `default` + `esquemas/hallazgos.schema.json`) / arquitectura: misma ruta, campo `origen` sin decidir / testing: coste de dos formatos — GANA campo con `default` en la misma ruta — conserva el invariante de ruta de arquitectura; un `tc2` anterior con `deny_unknown_fields` (`hallazgos/mod.rs:1936`) vera cero informes: se anota la version minima (riesgos).
- Parte d (TASK-206 en `Ci`) — arquitectura: entra si se acepta ampliar la lista cerrada del puerto (F1-4/F1-13), si no sale y queda un mensaje / testing: el doble no lo demuestra, hace falta E2E `#[ignore]` real / riesgos: PR mergeado cuyo head casa con la rama y check filtrado por la App de `revisor_id` como `estado_de_check` (`revision/mod.rs:186`) — RECOMENDADO que entre, con las condiciones de testing y riesgos — el criterio 2 lo nombra y el ensayo de 195b prueba que TASK-206 es un repo con puertas: el modo `Local` no lo arregla. Ampliar el puerto es adenda de ADR: decide Carlos.
- Coste de la parte d — arquitectura: 60 min / testing: cada operacion nueva del puerto toca `Parcial`, `Doble`, `Apuntes`, `Ci` y los dos adaptadores, y el MR de GitLab deja de ser opcional — GANA testing en el coste: la parte d se estima en 90 min.

## Riesgos aceptados y que los contiene

- Puerta trasera en `release`/`hotfix` si el atajo entra en `integrar_pr` — riesgos — atajo solo en `finish`; test de `release` sin `revisor_id` que sigue dando `puertas-sin-origen`.
- «Sin puertas» deducido de un fallo de lectura o config rota — riesgos — marca explicita; error = rechazo, nunca `Local`.
- `finish` mergea un PR abierto en `Local` — riesgos — `esperando`/`rechazada` «mergealo tu»; `merge_pr` nunca sin modelo; el doble `Nada` hace panic (testing).
- Check equivocado o falsificado al leer un PR mergeado — riesgos — head casa con la rama, filtro por App de `revisor_id`; sin `revisor_id` esta via no existe.
- El informe local no refleja una revision de verdad (`validar` solo mira la forma) — testing; riesgos lo descarta a proposito — aceptado: en `Local` el control es el merge de la persona (F1-10).
- Tests existentes que cambian (`finish_sin_pr_ni_merge_o_sin_origen_rechaza_sin_escribir`, `sin_revisor_para`, unitario de `auto/mod.rs:567`, `review_empuja_abre_el_pr_y_pasa_a_en_revision`) — testing — se renombran, no se borran; «sin-revisor nunca es verde» se queda; el cambio de linea se dice en la tarea.
- Sin cubrir: `lote` se para con `sin-revisor` y ningun rol lo diseno (riesgos solo lo nombra) — recomendado fuera explicito y anotado en el Resultado; ver decision.
- Suposicion no verificada: que Topoplanet mergee con merge commit, y que TASK-206 lo fuera (el registro no dice el metodo) — riesgos — mirar la config de merge del repo antes de la parte c.
- Suposicion no verificada: los `.md` locales pasan `regla_4d_completa` (arquitectura); `tablero.rs`, `huella.rs`, `metricas/fuente.rs` leen con el `InformeTarea` estricto (riesgos); GitLab sin `leer_revision` propio (arquitectura) — mirar antes de cerrar la parte a.
- Suposicion no verificada: rulesets con el token del agente dan 403/404 en repo privado gratuito, «no puedo leer» no es «no hay puertas» (riesgos); si `finish` comprueba que el `sha12` del informe es la cabeza mergeada (testing) — lo prueba el piloto 069b.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- C1: en `Local`, `review --informe` con fixtures de `hallazgos` deja `TASK-001/revision/revision-ia-<sha12>.json` en el bare con origen local y `auto` no acaba en `sin-revisor` — git real + `Ci` de `tests/auto.rs` — rojo si se repone `("sin-revisor", _) => Detener` (`auto/mod.rs:402`) — testing.
- C1: informe en prosa o hallazgo sin evidencia sale rechazado y la rama de estado queda intacta — git real — rojo si se guarda sin pasar por `validar` — testing.
- C1: marca `Local` con `revisor_id` presente, o config ilegible, da rechazo y no escribe informe local — fixture que pone y quita la marca — rojo si vuelve el `.ok()` que colapsa el error en `None` o se ignora la marca — riesgos, testing.
- C2: finish en `Local`, rama mergeada por otro clon, informe local: `ok`, `terminada`, sin `puertas-sin-origen`, con `Nada`; con PR abierto, `esperando` sin `merge_pr`; `release` sin `revisor_id` sigue en `puertas-sin-origen` — git real + doble — rojo si el ancestro va detras de `modelo_de_base` (`terminar/mod.rs:274-288`) o el atajo se mueve a `integrar_pr` — testing, riesgos (3 en uno por el presupuesto).
- C2 (parte d): PR mergeado sin informe; finish lee `revision-ia` del PR mergeado, lo guarda por `GuardarRevision` y cierra; mas E2E `#[ignore]` en `plataforma_e2e.rs` con PR mergeado a mano (`TC2_E2E_*`) — `Apuntes` ampliado y adaptador real — rojo si solo lista abiertos, lee el sha del merge commit o no filtra por App — testing, riesgos.
- C3: dos fixtures que solo cambian el modo: `Ci` da `arreglo=tc2 review TASK-001`; `Local`, revision local y `docs/ci/revision-ia.md`; se asevera `motivo`/`arreglo`, no prosa — rojo si se juntan las dos ramas del `if` de `ciclo/operacion.rs:330` — testing.
- C4: `referencia.rs::guias_dicen_lo_que_exige_a_la_persona` exige el modo sin puertas en las dos guias y la ausencia de «un merge a mano lo deja sin cerrar» (`guia.md:86`, `guia.en.md:86`) — rojo si se quita el texto del modo de `guia.en.md` o vuelve la frase — testing.

## Lo que necesita decision de una persona

- Anadir una clave de modo de revision al esquema cerrado de config (F2-7), recomendado por riesgos y testing; si no, queda la deduccion de dos senales de arquitectura con rechazo ante error de lectura — cambia el contrato de configuracion, no lo decide un rol.
- Ampliar la lista cerrada del puerto `Plataforma` (adenda F1-4/F1-13, ambos adaptadores) para que entre la parte d; si no, el criterio 2 se reescribe sin el caso de TASK-206 y queda solo un mensaje claro — es una decision de ADR.
- Trocear (390 min) en las partes de abajo o no — lo decide Carlos.
- Alcance: `lote` fuera explicito y en `Local` solo se detecta merge commit (squash da mensaje, no cierre) — recorta lo que promete el modo sin puertas. Este plan no vale hasta que una persona lo apruebe con `taskctl approve`.

## Troceo

### Parte a: modo de revision y review local
Duracion estimada: 140 min
Crea `revision::modo` con la marca explicita (o las dos senales, segun decida Carlos), extrae el parseo del check a `hallazgos`, y `review --informe` guarda el informe local con origen por `GuardarRevision`.
- [ ] `review` en `Local` guarda el informe validado en la rama de estado; prosa o sin evidencia, rechazo sin escribir
- [ ] Config ilegible o marca `Local` con `revisor_id` da rechazo; esquemas de config y de hallazgos al dia

### Parte b: auto sin parada
Duracion estimada: 50 min
`auto::tras_review` delega la revision local en `Local` (variante nueva de `Delegado`, `auto/fase.rs:13`) y trata el informe local como `ok`/`fallo`; skill `auto` al dia.
- [ ] `tc2 auto` no se para con `sin-revisor` en `Local`; `sin_revisor_para` renombrado, invariante intacto

### Parte c: finish con la rama ya mergeada
Duracion estimada: 70 min
`terminar::integrar` comprueba el ancestro antes del modelo de puertas, da `esperando` en `Local` con PR abierto y separa los dos `arreglo=` de la Regla 4D.
- [ ] `finish` cierra en `Local` con la rama mergeada, sin `puertas-sin-origen` y sin conectar
- [ ] `release` sin `revisor_id` sigue en `puertas-sin-origen`; `regla-4d-sin-informe` distingue `Local` de `Ci`

### Parte d: TASK-206 en Ci
Duracion estimada: 90 min
Amplia el puerto para leer el check `revision-ia` de un PR mergeado (head que casa, filtro por App), lo guarda y cierra; adenda de ADR y E2E ignorado. Solo si Carlos acepta ampliar el puerto.
- [ ] `finish` cierra tras un merge a mano en un repo con puertas; doble y E2E `#[ignore]` en GitHub y GitLab

### Parte e: guias
Duracion estimada: 40 min
`docs/guia.md` y `docs/guia.en.md` explican el modo sin puertas y quitan «un merge a mano lo deja sin cerrar».
- [ ] `referencia.rs` ajustado con sus dos mutaciones en rojo

## Decidido por la persona

- Carlos (2026-12-16): el modo sin puertas se declara con una clave explicita en `.taskcode/config.yml` (se amplia el esquema cerrado de F2-7); si falta, no se puede leer o la config es incoherente, se rechaza (nunca «sin puertas» por accidente).
- Carlos (2026-12-16): la parte d (caso de TASK-206 en Ci) entra: se amplia el puerto `Plataforma` (GitHub y GitLab, adenda F1-4/F1-13) para leer el check de un PR ya mergeado, filtrado por la App revisora, con E2E `#[ignore]`.
- Carlos (2026-12-16): `lote` queda fuera (anotado para despues); sin puertas solo se detecta el merge commit, y con squash o rebase el mensaje lo dice.
- Carlos (2026-12-16): trocear en a-e y aprobar.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-16: TASK-209a, TASK-209b, TASK-209c, TASK-209d, TASK-209e, todas en la misma rama. Este plan es el de TASK-209a; las demas partes se planifican al empezarlas.

Motivo para no trocear mas: Carlos aprobo el troceo de TASK-209 en a-e con esta parte de 140 min (2026-12-16).
