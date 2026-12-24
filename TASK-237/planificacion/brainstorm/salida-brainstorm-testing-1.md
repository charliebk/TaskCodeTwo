# Salida brainstorm-testing — TASK-237, ronda 1

Rol: testing. Pregunta: ¿cómo se demuestra que esto funciona, y cómo envejece?
Leído: `tareas/TASK-237/tarea.md`, el plan-final de TASK-180b (Troceo, parte c, y Plan de pruebas), el `## Resultado` de TASK-236, TASK-255 y TASK-205, `.github/workflows/carril.yml`, `.github/workflows/revision-ia.yml`, `docs/ci/carril.md`, `xtask/src/workflows.rs` (perfiles, `lint_con`, `forma_del_carril`, `Corrida`), `crates/tc2/tests/carril.rs` y `crates/tc2/src/seleccion/carril.rs` (`puertas`, `puerta_del_plan`). Lecturas por GET en el E2E (`charliebk/taskcodetwo-e2e-github`). No se ha ejecutado cargo.

## Qué es observable sin llamar a ningún agente

1. **La salida JSON de `tc2 carril`** (`claves.puertas`, `claves.motivo`, código 3/0). Hoy el hotfix a `main` da siempre `falta:revision-ia-sin-imponer` (`seleccion/carril.rs:279-281`), y el riesgo alto con 2 o más personas da `falta:d6a-sin-imponer` (l. 287-289). Lo observable de la parte c es que esas dos faltas fijas desaparecen y en su lugar hay una evaluación real que depende de unos ficheros de entrada, con el mismo patrón que `--firma`: JSON crudo de la API traído por un paso sin tc2 y decidido por tc2. Se observa con fixtures, sin red.
2. **El `GITHUB_OUTPUT` de los pasos de `calcular`** y **el `gh api` que lanza `publicar`**. Se observan con el arnés `Corrida` de `el_check_carril_falla_cerrado` (`xtask/src/workflows.rs:4048-4402`), con `gh`, `tc2` y `git` de pega y con bash y jq reales.
3. **El lint de lista blanca** (`lint_con` con su `Perfil`, `workflows.rs:419-500` y 673-873). Hoy `LECTURAS_ADMITIDAS` (l. 353) es **global**, no va por perfil: abrir `pull-requests` ahí lo abre en los cinco perfiles. El rechazo se ve hoy en `la_cache_por_arbol_respeta_las_clases` (l. 2240-2251, `lectura no admitida: pull-requests` en verificación).
4. **El texto de `docs/ci/carril.md`**, con el patrón de `la_doc_del_carril_explica_las_puertas_y_el_verde_viejo` (`crates/tc2/tests/carril.rs:866`).
5. **En GitHub real** (E2E): los check-runs del head del PR, con `name`, `app.id`, `conclusion` y `completed_at`, y los runs de `carril` con su `event`, `head_sha` y `referenced_workflows`. Datos reales leídos hoy por GET:
   - App del revisor en el E2E: **5846307** (`tc2-revisor-charliebk`). `revisor_id: 5846307` en `.taskcode/config.yml` de develop. El check `carril` lo publica la App de Actions, **15368**.
   - `personas.yml` del E2E tiene **una sola persona** (charliebk, 11063961).
   - **Hecho que condiciona todo el E2E**: los runs disparados por `workflow_run` traen `event=workflow_run`, `head_branch=main`, `head_sha` igual a la punta de main (36aa424e…) y `pull_requests` vacío. Se ve en los runs de `revision-ia` 51613200971, 51611382211 y 51603668126, y en los de `carril` 51613200991 y 51611382337. Si `carril` cuelga del `workflow_run` de `revision-ia`, `github.event.workflow_run` es el run de `revision-ia`, no el de `verificacion`: su `head_sha` no es el del PR y su lista de PR está vacía. El llamador actual descartaría ese run (`if: ... event == 'pull_request'`), o `base-unica` le daría `sin-pr`. Las pruebas tienen que demostrar que el disparo por `revision-ia` **publica en el head del PR**, y no basta con que «corra».

## Plan de pruebas, cada una con su mutación

Presupuesto: de 1 a 3 por criterio. D6a no tiene criterio propio (ver «Aserciones trampa», punto 1). Lo pongo aparte y que el unificador decida.

### C1 — el check carril sale en rojo en un hotfix sin revision-ia verde (test y E2E)

**T1.1 (tc2, fixture, `crates/tc2/tests/carril.rs`): hotfix a `main` según el JSON de check-runs de `revision-ia`.** El hotfix sale de `carriles_sin_plan_sin_base_sin_tarea_y_hotfix` (l. 531-542). Se pasa `--base main --rama hotfix/x` y el fichero nuevo, por ejemplo `--revision-ia <f>`, con un helper `check_run(id, app_id, conclusion, completed_at)` que copie la forma de `GET commits/{sha}/check-runs`, como hace `commit_api` (l. 268). Casos, en una tabla:
   - a) `success` de la App 5846307 con `revisor_id: 5846307` en la config: sin falta de revisión, es decir, `puertas=ok` si no falta otra cosa;
   - b) `success` de la App 15368 (Actions) o de la 5832411 (la del agente): rojo;
   - c) `revisor_id` ausente o 0 en la config: rojo aunque el check sea de 5846307;
   - d) `failure` de 5846307: rojo;
   - e) dos checks de 5846307, el más reciente por `completed_at` en `failure` y uno anterior en `success`: rojo;
   - f) lista vacía, fichero ilegible o un objeto en vez de un array: rojo `no-se-pudo-comprobar`, distinto de «falta revision-ia»;
   - g) sin el flag: rojo con un motivo del tipo `falta:revision-ia-sin-leer`, nunca verde.
   - Mutaciones que lo ponen rojo:
     - quitar la comparación con `revisor_id` (b y c pasan a verde);
     - tratar `revisor_id = 0` como valor válido (c);
     - `any(conclusion == success)` en vez del último por `completed_at` (e);
     - ordenar por `id` o tomar el primero del array, porque la API no garantiza el orden (e, si el fixture pone el `success` al final);
     - `unwrap_or(ok)` o `?`, que convierten el error en verde (f, g);
     - dejar la línea `p.falta("falta:revision-ia-sin-imponer")`, porque a deja de estar en verde.
**T1.2 (xtask, arnés `Corrida` ampliado): las tuberías de `calcular` y la relectura en `publicar`.**
   - (i) El paso nuevo con token, «Checks de revision-ia» o como se llame, pide `GET repos/o/r/commits/<HEAD_SHA>/check-runs` con `check_name=revision-ia` y `filter=all`. `filter=all` es el patrón de revision-ia.yml l. 293: con `latest` se pierde el `failure` más reciente de otra suite. Pasa el fichero a la segunda pasada de tc2 por ruta absoluta, y tc2 no recibe el token.
   - (ii) `publicar` relee antes de publicar. Con `CONCLUSION=success` y un `gh` de pega que en el GET devuelve un último `revision-ia` en `failure`, o de otra App, publica `failure`. Con `success` de la App buena, publica `success`.
   - (iii) Si el GET de la relectura falla (gh devuelve 1), publica `failure` con «no se pudo comprobar», nunca el `success` calculado.
   - (iv) El `head-sha` en el que se publica es el del PR, que llega por la entrada; se comprueba que no es el `head_sha` del run disparador.
   - Mutaciones:
     - `|| true` en el GET (iii);
     - quitar la relectura de `publicar` (ii);
     - `filter=latest` (i, con un fixture de dos suites);
     - mover el token al paso de tc2 (lo cubre ya `forma_del_carril`, ver abajo);
     - quitar `--revision-ia` de la segunda pasada (i, con `tc2` de pega que exige el fichero, como hace hoy con `--firma`: `return 97`).
**T1.3 (E2E real, mínimo). Ver la sección E2E más abajo.**
   - Mutación que lo pone rojo: dejar el llamador del E2E con `workflows: [verificacion]`. No hay segundo `carril` tras `revision-ia` y el PR se queda en rojo para siempre. Otra mutación: un llamador que pase `github.event.workflow_run.head_sha`, con lo que el check se publica en main 36aa424 y no en el head.

### C2 — el lint F1-8 acepta `pull-requests: read` y `workflow_run` solo en el perfil carril (test)

**T2.1 (xtask): lectura por perfil.** Una tabla `(perfil, texto, ¿acepta?)` con `pull-requests: read` inyectado:
   - `lint_carril` en `calcular`: acepta;
   - `lint_llamador_carril` en `permissions` del job `carril`: acepta, porque el llamador tiene que conceder lo que pide el job reutilizable;
   - `lint_github`, `lint_revision` y `lint_llamador_revision`: rechazan con `lectura no admitida: pull-requests`;
   - `lint_carril` con `pull-requests: read` en `publicar`: rechaza, porque solo `calcular` lee PR;
   - `pull-requests: write` en cualquier perfil: rechaza, en el llamador por `escritura_solo` y en `carril` por una regla nueva si hace falta.
   - Mutaciones:
     - añadir `"pull-requests"` a `LECTURAS_ADMITIDAS` global (`lint_revision` y `lint_llamador_revision` aceptan, rojo). Ojo: el negativo de `lint_github` ya existe (l. 2240-2251) y se queda como red;
     - no añadirlo al perfil `CARRIL` (el positivo, rojo);
     - admitirlo por job en vez de por perfil, sin mirar el job (el caso de `publicar`).
**T2.2 (xtask): `workflow_run` y de qué workflow.** Hoy `workflow_run` ya lo admiten `LLAMADOR_REVISION` y `LLAMADOR_CARRIL`, y lo rechazan `VERIFICACION` (`cada_mutacion_prohibida_da_su_error`, l. 1888-1889), `REVISION` y `CARRIL`. «Solo en el perfil carril» solo es comprobable si el lint mira **la lista `workflows:`**:
   - `LLAMADOR_CARRIL` admite `[verificacion, revision-ia]`;
   - `LLAMADOR_REVISION` rechaza `revision-ia` en su lista, porque `revision-ia` se dispararía a sí misma;
   - un nombre fuera de la lista (`[verificacion, otro]`) se rechaza;
   - el reutilizable `carril.yml` sigue rechazando `workflow_run` (perfil `CARRIL`).
   - Mutaciones:
     - quitar la comprobación de `workflows:`, con lo que el negativo de `LLAMADOR_REVISION` con `revision-ia` pasa;
     - poner `eventos: &["workflow_call", "workflow_run"]` en `CARRIL` (el negativo, rojo).
**T2.3 (xtask, cambia un test existente): los permisos de los jobs de `carril.yml`.** `el_workflow_del_carril_pasa_el_lint` (l. 3880) pasa a `permisos("calcular") == ["contents", "actions", "pull-requests"]` (o el orden que salga) y `permisos("publicar") == ["checks"]`. `forma_del_carril` (l. 3991) pasa de `con_token == ["Firma del approve"]` a la lista nueva de pasos con token, ninguno con `tc2 `.
   - Mutaciones: el token en el paso «Carril efectivo», o `tc2` dentro del paso que lee reviews o checks. Son los mismos negativos de `el_carril_se_encola_por_head_y_el_token_no_llega_a_tc2`, ampliados a los pasos nuevos.

### C3 — `docs/ci/carril.md` describe la vía de escape de un hotfix bloqueado

**T3.1 (tc2, doc, ampliar `la_doc_del_carril_explica_las_puertas_y_el_verde_viejo` o uno nuevo).**
   - Positivo: la sección de la vía de escape existe, nombra los tres bloqueos del plan (sin App del revisor, cuota agotada, PR desde un fork; plan-final de 180b, «Riesgos aceptados») y dice el paso concreto. El texto exacto lo fija dominio o riesgos.
   - Negativos:
     - la doc ya no contiene `revision-ia-sin-imponer` ni `d6a-sin-imponer`;
     - no contiene «hasta TASK-237» (hoy en las l. 61, 62, 64, 213 y 219), ni «El refresco automatico es de TASK-237» (l. 209) salvo que 237 lo haga.
   - Invariante, para que la vía de escape no se convierta en un verde: **ninguna entrada de `carril.yml` da verde a un hotfix sin `revision-ia`**. Va en T1.2: con un `motivo-rojo` o una entrada nueva cualquiera, el hotfix nunca sale `success`.
   - Mutaciones:
     - borrar la sección (positivo, rojo);
     - dejar la fila `falta:revision-ia-sin-imponer` en la tabla (negativo, rojo);
     - añadir una entrada `escape`/`forzar` a `carril.yml` que salte la puerta (rojo en el invariante).

### D6a (en el objetivo, sin criterio propio)

**TD.1 (tc2, fixture).** `aprobada_con` con dos personas (ana 1001 firma el plan y beto 1002), y un fichero de reviews con la forma de `GET pulls/{n}/reviews`:
   - beto `APPROVED`: verde;
   - solo ana `APPROVED`: rojo, mismo firmante;
   - `APPROVED` de una cuenta fuera de la lista: rojo;
   - beto `APPROVED` y después `CHANGES_REQUESTED` o `DISMISSED`: rojo, porque cuenta el último estado de cada usuario;
   - una persona: no se piden reviews (`riesgo_alto_con_una_persona_no_da_d6a`, l. 662, sigue igual).
   - Mutaciones:
     - quitar la comparación firmante ≠ aprobador (el plan ya la nombra);
     - `any(state == APPROVED)` sin mirar el último por usuario;
     - comparar `login` en vez de `id`. Con un renombrado de cuenta cambia el login; el fixture usa un login distinto con el mismo id;
     - pedir reviews también con una sola persona.
**TD.2 (xtask, `Corrida`).** El número de PR (entrada nueva) se valida como entero antes del GET de `pulls/<n>/reviews`. `"1;touch pwned"`, vacío y `01a` tiran el paso sin llamar a `gh`, igual que hoy con los SHA (l. 4287-4304). Mutación: quitar la validación.

### E2E mínimo (charliebk/taskcodetwo-e2e-github), PoC mínima

Lo que toca `.github/workflows` lo sube Carlos (la App del agente no tiene `workflows`, ADR F1-10 D7a, Resultado de TASK-236), y el approve es suyo y va firmado.

- **E0, Carlos:** el llamador nuevo de `carril` con el reutilizable fijado al SHA de la rama (`workflows: [verificacion, revision-ia]` y los `permissions` con `pull-requests: read`), en develop **y en main**. Los hotfix van a main, y `workflow_run` corre el llamador de la rama por defecto: hay que comprobar cuál es la rama por defecto del E2E antes de suponer nada. Antes y después se leen por GET los ajustes de Actions y los rulesets, que no deben cambiar, como en TASK-236.
- **E1, hotfix, rojo y luego verde en un solo PR.** Una tarea `hotfix` con su approve firmado por Carlos, rama `hotfix/task-NNN-...` y PR a `main` que solo toca `e2e/carril-237.md`. Hay que ver en orden:
  1. un `carril` del run disparado por `verificacion`, en `failure` con el motivo nuevo de revisión, porque `revision-ia` aún no ha terminado;
  2. `revision-ia` en `success`, app 5846307;
  3. un `carril` de un run cuyo disparador es `revision-ia`, en `success`, **sobre el head del PR** y no sobre la punta de main.
  - Evidencia: los ids de los runs, el `workflow_run.name` del disparador y `referenced_workflows`, y en el log la segunda pasada con el fichero de check-runs.
  - El paso 1 es el rojo «sin revision-ia verde» del criterio y no cuesta nada extra.
  - Esto demuestra además, en real, la cadena de tres niveles `verificacion` → `revision-ia` → `carril` (suposición no verificada del plan de 180b). Si el paso 3 no aparece, la cadena no corre y el diseño cae.
- **E2, opcional y barato.** Si la App del agente (5832411) tiene `checks: write` en el E2E, se publica con ella un check `revision-ia` en `success` sobre un head nuevo del mismo PR. `carril` tiene que quedar en rojo: es el filtro `app.id` en real. Si no tiene ese permiso, se queda en fixture (T1.1 b).
- **D6a en E2E: solo la mitad roja, y opcional.** Con una sola persona en `personas.yml` del E2E, D6a no se activa. Para el rojo habría que dar de alta una segunda entrada, un PR bajo CODEOWNERS que hace Carlos, y que la misma persona firme el plan y apruebe el PR. Pero GitHub no deja aprobar el PR propio, así que el PR lo tiene que abrir la App del agente. El verde de D6a necesita una segunda cuenta humana que no existe: **no se puede hacer en E2E y queda en fixture (TD.1)**. Hay que decirlo en el Resultado y no darlo por probado.
- **Limpieza:** cerrar el PR sin integrar y descartar la tarea de prueba. La rama se queda hasta que Carlos confirme el borrado, como en TASK-236.

## Aserciones trampa que hay que evitar en esta tarea concreta

1. **«D6a probado» sin criterio que lo pida.** Los tres criterios no nombran D6a. Si no se añade TD.1, la parte c puede cerrar con D6a sin probar y con las faltas fijas quitadas, que es lo contrario del fallo cerrado. Y si el E2E de D6a sale «verde», con una sola persona en el E2E ese verde no prueba D6a: prueba que no se activa.
2. **Un `carril` verde en el PR de hotfix no prueba nada por sí solo.** Puede venir del run disparado por `verificacion` (si la relectura no existe o lee mal) o de un run viejo. La aserción buena nombra el disparador (`revision-ia`), el `head_sha` del check igual al head del PR y el `app.id` del `revision-ia` que lo justifica.
3. **Comprobar el `head_sha` contra `github.event.workflow_run.head_sha`.** En un run disparado por `revision-ia`, ese valor es la punta de main (36aa424e…, leído por GET). Un test que compare contra él da verde publicando en el commit equivocado.
4. **`contains("revision-ia")` sobre los check-runs.** Hay un `revision-ia` de la App 5846307 y puede haber otro con el mismo nombre de cualquier App con `checks: write`. La aserción es sobre `app.id == revisor_id` y sobre el último por `completed_at`, nunca sobre el nombre o la existencia.
5. **El lint con el texto del workflow real como único caso.** `assert_eq!(lint_carril(&texto), [])` no prueba que el perfil sea estrecho: hace falta el negativo en los otros cuatro perfiles (T2.1). Y el negativo que ya existe en `lint_github` (l. 2240) no basta: una apertura global la detecta, pero una apertura en `REVISION` no.
6. **Tests de la doc que buscan una palabra suelta** («escape», «hotfix»). Pasan con cualquier párrafo. Tienen que ser frases enteras normalizadas, el patrón de l. 867-870, más los negativos de «hasta TASK-237».
7. **Fixture de check-runs ordenado a favor.** Si el `success` va siempre el último del array, la mutación «tomar el último elemento» sobrevive. El fixture de e) pone el `success` el último en el array y el `failure` como el más reciente por `completed_at`.
8. **Medir el rojo con el código de salida de `publicar`.** `publicar` acaba en `[ "$conclusion" = success ]` (l. 300), así que el rojo «sale» como error de bash. La aserción tiene que mirar `conclusion=failure` en el POST y el motivo, como hace hoy `publica_con` (l. 4381-4387), no solo `is_err()`, que también da un `set -u` roto.
9. **Concurrency.** La cola de GitHub guarda **un** pendiente por grupo y cancela el pendiente anterior. Con dos disparadores por head (`verificacion` y `revision-ia`) y un relanzado puede cancelarse un run. No hay que afirmar «ninguno se cancela» como en E3 de TASK-236: lo que vale es que el **último check publicado** sea coherente con la relectura.

## Qué pruebas existentes cambian de expectativa

Cambian:
- `crates/tc2/tests/carril.rs`
  - `riesgo_alto_con_dos_personas_da_d6a_sin_imponer` (l. 343): ya no se impone «sin imponer». Pasa a TD.1 o se renombra.
  - `carriles_sin_plan_sin_base_sin_tarea_y_hotfix` (l. 541-542): el `contains("falta:revision-ia-sin-imponer")` pasa al motivo nuevo sin fichero.
- `xtask/src/workflows.rs`
  - `el_workflow_del_carril_pasa_el_lint` (l. 3880): permisos de `calcular`.
  - `forma_del_carril` y su test (l. 3991): la lista de pasos con `GH_TOKEN`.
  - `el_check_carril_falla_cerrado`:
    - `pasos` de tres nombres (l. 4081);
    - el caso `falta:d6a-sin-imponer` (l. 4321-4337);
    - el `tc2` de pega, que hoy solo conoce `--firma`;
    - `publica_con`, que gana un `gh` que responde al GET de la relectura. Hoy `gh` de pega hace eco y nada más, así que la relectura vería texto en vez de JSON.
  - `carril_y_revision_ia_cuelgan_del_mismo_verificacion` (l. 3613-3624): exige `workflows == [verificacion]` exacto para `carril`. Pasa a `[verificacion, revision-ia]` y la parte de `revision-ia` sigue igual. Añadir que el nombre `revision-ia` es el `name:` del llamador de `docs/ci/revision-ia.md`, porque si se renombra, `carril` no se dispara.
  - `el_llamador_de_carril_pasa_el_motivo_rojo` (l. 3665-3678) y `base_unica_del_llamador_de_carril_da_el_motivo` (l. 3736): el filtro `event == 'pull_request'` y `pull_requests` no valen para el run de `revision-ia` (`event=workflow_run`, lista vacía, leído por GET). O cambian de expectativa, o el diseño los deja intactos para la rama de `verificacion` y añade otra. En los dos casos, hace falta un caso nuevo con el payload de un run de `revision-ia`.

Siguen valiendo como red de regresión, y no hay que tocarlas:
- `la_cache_por_arbol_respeta_las_clases`, l. 2240-2251: verificación rechaza `pull-requests`.
- `cada_mutacion_prohibida_da_su_error`, l. 1888: verificación rechaza `workflow_run`.
- `llamador_de_carril_rechaza_lo_que_no_es_suyo` y `llamador_de_revision_ia_hereda_solo_hacia_revision_ia`.
- `el_llamador_de_carril_usa_entradas_del_reutilizable`: atrapa una entrada nueva `required` (por ejemplo, el número de PR) que el llamador de la guía no pase.
- `riesgo_alto_con_una_persona_no_da_d6a`.
- `puertas_cumplidas_dan_verde` y toda la puerta del plan de TASK-236.
- `el_carril_se_encola_por_head_y_el_token_no_llega_a_tc2`.
- `la_doc_del_carril_nombra_los_tipos_de_rama_de_tarea`.

## Cómo envejece

- **Acoplamiento por nombre.** `carril` cuelga de `name: verificacion` y ahora también de `name: revision-ia`. Renombrar el llamador del revisor deja los hotfix en rojo para siempre, sin error visible. Lo cubre el test N4 ampliado, pero solo en la guía: un proyecto que renombre el suyo no lo nota.
- **Límite de tres niveles de `workflow_run`.** `verificacion` → `revision-ia` → `carril` ya usa los tres. El primero que cuelgue algo de `carril` (por ejemplo, un aviso o un lote) no se dispara, y GitHub no avisa. Conviene dejarlo en los Límites de la doc con un test de frase.
- **Orden y paginación de la API.** Más de 100 check-runs `revision-ia` en un head (relanzados), o más de 100 reviews: sin paginar, se pierde el último. `completed_at` con empates al segundo. Que la API no ordene es la razón de la trampa 7.
- **`revisor_id` que cambia.** Si se rehace la App del revisor, el id nuevo deja todos los hotfix en rojo hasta tocar la config de la base, que queda bajo CODEOWNERS. Es fallo cerrado y está bien, pero la vía de escape de C3 tiene que cubrir este caso o la doc envejece.
- **`personas.yml` que crece de 1 a 2.** El día que entre una segunda persona, todos los PR de riesgo alto abiertos pasan a exigir la review de otra persona. Hoy nadie lo ve, porque el E2E y probablemente TaskCodeTwo tienen una sola. TD.1 es la única defensa: sin el fixture de dos personas, D6a se pudre sin que nadie lo ejecute.
- **Proyectos fijados al SHA viejo del reutilizable.** Siguen con `*-sin-imponer` en rojo, y la doc tiene que decir desde qué SHA se imponen. Si el llamador de la guía exige `pull-requests: read` y un proyecto sube el SHA sin cambiar sus `permissions`, el job falla al arrancar. Es rojo, pero con un mensaje de GitHub y no de tc2.
- **Texto «hasta TASK-237» en la doc.** Release `develop`→`main` con `sin-tarea` y «refresco automatico es de TASK-237» (l. 209 y 212-213): si 237 no los hace, la doc miente el día del merge. El negativo de T3.1 obliga a mover esas referencias a una tarea nueva.
- **Seguimientos M1 y M2 de TASK-236.** `forma_del_carril` solo reconoce `GH_TOKEN` y `TOKEN` por nombre. Con más pasos con token (checks y reviews), crece la superficie que M1 deja abierta: `TC2_TOKEN_AGENTE: ${{ github.token }}` en el paso de tc2 pasaría. Si se toca `forma_del_carril`, hay que cerrar M1 a la vez, buscando `github.token` en el valor y no por la clave.
- **Concurrency con dos disparadores.** Con un pendiente por grupo y cancelación del anterior, añadir un tercer disparador (`pull_request_review` para D6a, por ejemplo) hace las cancelaciones habituales. El diseño solo aguanta si la relectura en `publicar` lee **todo** lo que decide, revision-ia y reviews, y no solo revision-ia.
