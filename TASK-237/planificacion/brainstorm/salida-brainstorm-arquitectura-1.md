# Brainstorm de arquitectura, TASK-237 (ronda 1)

Pregunta: dado lo que ya existe, ¿dónde encaja este cambio y qué forma tiene?

Fuentes leídas: `tareas/TASK-237/tarea.md`, la petición, `tareas/TASK-180b/planificacion/plan-final.md` (Troceo, parte c), `## Resultado` de TASK-236, TASK-255 y TASK-205, `.github/workflows/carril.yml`, `.github/workflows/revision-ia.yml`, `docs/ci/carril.md`, `docs/ci/revision-ia.md` (l. 133-168), `xtask/src/workflows.rs`, `crates/tc2/src/seleccion/carril.rs`, `crates/tc2/src/hallazgos/{ronda,orden}.rs`, `crates/tc2/src/plataforma/{mod,github,puertas}.rs`, ADR F1-8 (adendas TASK-255 y respuesta de TASK-236) y F1-10 (D6a). Evidencia de GitHub solo con `gh api --method GET` sobre `charliebk/taskcodetwo-e2e-github`.

## Enfoque propuesto, con rutas y nombres concretos

La forma es la de TASK-236: **el workflow trae datos en crudo y tc2 decide**. No hay lógica de puerta nueva en bash. Hay cuatro piezas y se construyen en este orden:

### 1. tc2: dos puertas nuevas en `crates/tc2/src/seleccion/carril.rs`

Las dos sustituyen a los rojos fijos de `puertas()` (l. 279-289): `falta:revision-ia-sin-imponer` y `falta:d6a-sin-imponer`.

- **Hotfix a `main`.** Se añade un flag `--revision <fichero>`: el volcado crudo de `GET commits/<head>/check-runs?check_name=revision-ia&filter=all`.
  - Lo decide `hallazgos::ronda::revision_de_origen(runs, revisor_id)` (`crates/tc2/src/hallazgos/ronda.rs:123`). Ya implementa la regla «el más nuevo de ese nombre publicado por la App `origen`, y solo si terminó», con `CheckRun::es_revision_de` (l. 108), que filtra por `app.id`. No se escribe otro filtro.
  - El `revisor_id` sale de la config de la base, que `paso()` ya carga (`config::de_base_o_suelo`). Se usa el mismo patrón que `hallazgos::orden::origen_y_config` (l. 524), donde 0 cuenta como ausente.
  - Motivos literales nuevos:
    - `falta:revision-ia` si no hay check o no ha terminado;
    - `falta:revision-ia-roja` si hay check y no está en verde;
    - `falta:revision-ia-sin-origen` si falta `revisor_id` o vale 0;
    - `no-se-pudo-comprobar` si el fichero no se lee.
  - Con check válido, la salida JSON gana la clave `revision` con el `id` del check usado. Es la que necesita la relectura (pieza 3).
- **D6a** (F1-10, l. 538-541: con dos o más personas en la lista, quien firma el `approve` no puede ser quien aprueba el PR). Se añade un flag `--reviews <fichero>`: el volcado crudo de `GET pulls/<pr>/reviews?per_page=100`.
  - La regla «última review decisiva de cada cuenta, por id» ya existe, pero metida dentro de `estado_puertas` (`crates/tc2/src/plataforma/github.rs:945-963`).
  - Se extrae a una función pura `aprobadores_de_json(texto) -> Vec<Usuario>`, junto a `firmas_de_json` (l. 349), que reutiliza `ReviewApi` (l. 283). `estado_puertas` pasa a llamarla. Así se cumple la Regla 4D: un solo sitio para la regla.
  - La puerta compara `Usuario::id` del `committer` de la firma del approve (`Firma`, `plataforma/mod.rs:109`) con los aprobadores que cumplen `es_persona` (mod.rs:90). Hace falta al menos uno distinto.
- **Qué pide tc2 en la primera pasada.** Hoy pide la firma con `claves.aprobaciones` (carril.rs:177). La propuesta es generalizarlo con una clave nueva `pide` (lista con `revision` y/o `reviews`), para que el paso con token lea solo lo que hace falta. Así no se leen reviews de PR que no son riesgo alto. La clave solo se añade: no cambia la forma de `aprobaciones`.

### 2. `carril.yml`: entrada nueva `pr` y un paso de lectura ampliado

- La entrada `pr` es de tipo número, opcional y por defecto vacía. El contrato del reutilizable dice que las entradas «solo se añaden» (cabecera, l. 34-36).
- El paso «Firma del approve» (l. 184-196) pasa a llamarse «Datos de la plataforma». Hace lo mismo para cada cosa que pida `pide`:
  - `revision.json`: `commits/<head>/check-runs?check_name=revision-ia&filter=all`;
  - `reviews.json`: `pulls/<pr>/reviews`;
  - el `pr` se valida como dígitos antes de usarlo, igual que hoy se valida el SHA.
- «Carril efectivo» (l. 197-248) añade `--revision` y `--reviews` a la segunda pasada, que hoy solo corre si existe `firmas.json`. Pasa a correr si existe cualquiera de los tres ficheros.
- `calcular` necesita `checks: read`, que ya está en `LECTURAS_ADMITIDAS`, y `pull-requests: read`, que es lo que abre el lint (pieza 4).
- Precedente directo: el paso «Ronda anterior» de `revision-ia.yml` (l. 271-330), que vuelca los check-runs en crudo y deja la decisión a tc2.

### 3. Relectura antes de publicar, en el job `publicar` de `carril.yml`

- `calcular` exporta dos salidas nuevas: `revision` (el id del check usado) y `revisor` (el `app.id`), las dos validadas como dígitos.
- `publicar` ya tiene `checks: write`, que con el GITHUB_TOKEN incluye lectura. Justo antes del `POST`, vuelve a leer los check-runs `revision-ia` del head, se queda con el más nuevo de esa App y, si su id no es el que usó `calcular`, publica en rojo con el título «carril: revision-ia cambió durante el cálculo».
- Así se cierra la carrera que TASK-236 dejó abierta con `cancel-in-progress: false` (carril.yml, l. 66-68; F1-8, «Respuesta de TASK-236»). `concurrency` ya pone en cola los runs del mismo head; el run siguiente publicará el valor bueno.
- Los datos llegan a `publicar` por `env:`, nunca como `needs.` dentro de `run:` (el perfil `CARRIL` tiene `sin_head`).

### 4. Llamador (bloque `carril` de `docs/ci/carril.md`) y lint F1-8 (`xtask/src/workflows.rs`)

- **Disparador.** Pasa de `workflows: [verificacion]` a `workflows: [verificacion, revision-ia]`. `revision-ia` es el `name:` del llamador de `docs/ci/revision-ia.md:133`.
- **La cabeza del PR no llega en el evento.** Un run disparado por `workflow_run` no trae la cabeza del PR. Lo he comprobado con GET en el E2E:
  - los runs de `revision-ia` 51613200971, 51611382211 y 51603668126 tienen `event=workflow_run`, `head_branch=main`, `head_sha=36aa424` (el de `main`) y `pull_requests=[]`, y `display_title` es solo `revision-ia`;
  - por tanto, el `if: event == 'pull_request'` y `base-unica` de hoy no sirven para ese origen.
- **Job nuevo `head-de-revision`** en el llamador, con `if: github.event.workflow_run.event == 'workflow_run'`, permisos `{ pull-requests: read, checks: read }` y sin secretos:
  - lee los PR abiertos (`pulls?state=open`) y, de cada cabeza, los check-runs `revision-ia`;
  - se queda con el PR cuyo check tiene `details_url` igual a `$SERVIDOR/$REPO/actions/runs/$RUN_ID`, con `RUN_ID` pasado por `env:`. Esa correspondencia está comprobada: el check 159531699586 apunta a `.../actions/runs/51613200971`;
  - da `head-sha`, `base`, `rama` (`head.ref`) y `pr` como salidas, que van al `with:` del segundo job `carril` (o a un job hermano con el mismo `uses:`);
  - con 0 coincidencias no se publica (el rojo calculado por `verificacion` sigue en pie); con varias bases, `motivo-rojo=varias-bases`.
  - Este job **enruta, no decide**. Un check falso con ese `details_url` solo provoca un recálculo, porque el reutilizable vuelve a filtrar por `revisor_id`.
- **Rama de `verificacion`.** Gana `pr: ${{ github.event.workflow_run.pull_requests[0].number }}`.
- **Niveles de `workflow_run`.** La cadena `verificacion` → llamador de `revision-ia` → `carril` tiene tres niveles. La documentación de GitHub dice: «You can't use `workflow_run` to chain together more than three levels». Cabe, pero justo en el límite (ver «Límites que cruza»).
- **Lint.** `workflow_run` ya está admitido en `LLAMADOR_CARRIL` (l. 481-488, desde TASK-255). Lo nuevo es `pull-requests: read`, que hoy rechaza `LECTURAS_ADMITIDAS` (l. 353), una constante global para todos los perfiles:
  - se añade a `struct Perfil` (l. 419) el campo `lecturas_extra: &'static [&'static str]`;
  - vale `&["pull-requests"]` en `CARRIL` (l. 493) y en `LLAMADOR_CARRIL`, y `&[]` en `VERIFICACION`, `REVISION` y `LLAMADOR_REVISION`;
  - la comprobación de l. 758-765 mira `LECTURAS_ADMITIDAS` más `perfil.lecturas_extra`;
  - el negativo que ya existe (l. 2240-2251, `job buscar: lectura no admitida: pull-requests` en `verificacion`) sigue siendo la prueba de «solo en el perfil carril».
  - Es la misma forma que usó TASK-255 con `escritura_solo`: un campo del perfil, no una excepción por nombre de job.

### 5. Vía de escape (solo tc2 y docs)

Evidencia: el ruleset de `main` exige solo `verificacion` y `carril` (`plataforma/puertas.rs:209-216`), no `revision-ia`. Por eso, en hotfix, la puerta de `revision-ia` vive **entera** en `carril`, y la vía de escape «sin tocar ajustes de GitHub» puede vivir también ahí. Dos niveles:

- **Bloqueo pasajero** (cuota agotada, App caída un rato): relanzar el run de `revision-ia`. Su `completed` dispara `carril` por la rama nueva del llamador y el check se recalcula. No hace falta código; solo va en `docs/ci/carril.md`.
- **Bloqueo duradero** (sin App, PR desde fork): un commit firmado por una persona de la lista en la rama de estado, que tc2 lee como hoy lee el approve.
  - `aprobacion_vigente` (`git/estado.rs`) más un trailer propio. El SHA va en `aprobaciones`, así que el paso «Datos de la plataforma» lo trae sin cambios y `cuenta_como_aprobacion` lo valida.
  - El workflow no cambia: la vía de escape es una puerta alternativa en `puertas()`.
  - Quién puede usarla, para qué tarea y si cuenta también para D6a son reglas de negocio: son del rol de dominio.

## Qué se extiende y qué se crea

**Se extiende** (no se duplica):

| Pieza | Dónde | Cómo |
|---|---|---|
| `puertas()` | `seleccion/carril.rs:262` | las dos faltas fijas pasan a ser puertas reales |
| `Args` / `args()` | `seleccion/carril.rs:66-109` | `--revision` y `--reviews`; con la misma regla que `--firma`, no valen sin `--base` |
| `revision_de_origen`, `CheckRun` | `hallazgos/ronda.rs:65-123` | se reutilizan tal cual desde `seleccion` |
| regla de reviews | `plataforma/github.rs:945-963` | se extrae a `aprobadores_de_json`, que usan `estado_puertas` y `carril` |
| `Firma`, `Usuario::es_persona` | `plataforma/mod.rs:80-130` | sin cambios; D6a compara `committer.id` |
| `carril.yml` | pasos «Firma del approve», «Carril efectivo» y job `publicar` | entrada `pr`, lectura por `pide`, relectura |
| `Perfil` del lint | `xtask/src/workflows.rs:419` | campo `lecturas_extra` |
| llamador de la guía | `docs/ci/carril.md`, sección «Llamador» | segundo disparador y job `head-de-revision` |
| `docs/ci/carril.md` | tabla «Puertas» y «Límites» | motivos nuevos, vía de escape y límites nuevos |
| adenda F1-8 | `docs/adr/F1-8-seguridad-modelo-de-amenazas.md` | «Respuesta de TASK-237»: `pull-requests: read` y el segundo `workflow_run` en el perfil carril; la fila de `carril` en «Cómo se ve en GitHub» (l. 362) ya anticipaba `pull-requests: read` |

**Se crea**:

- `aprobadores_de_json` (extraída, no nueva).
- La clave `pide` del JSON de `tc2 carril`.
- Los motivos `falta:revision-ia`, `falta:revision-ia-roja`, `falta:revision-ia-sin-origen` y `falta:d6a` (o el nombre que fije dominio).
- El job `head-de-revision` del llamador.
- El trailer y la lectura de la vía de escape duradera.
- Los textos de diagnóstico van en `crates/tc2/src/i18n/catalogo/seleccion.rs`. Hay que regenerar `docs/referencia*.md` si cambia el uso de `tc2 carril`, como hizo TASK-255.

**Orden:**

1. tc2 (puertas, `aprobadores_de_json`, `pide`), con sus tests de fixture.
2. Lint (`lecturas_extra`). Va antes del YAML para que el YAML nuevo pase.
3. `carril.yml`: entrada `pr`, lectura y relectura.
4. Llamador de la guía y docs.
5. Subir el SHA del llamador en el E2E y hacer el E2E.

La App del agente no tiene permiso `workflows`: el push de los pasos 3 y 4 lo hace Carlos, como en TASK-236.

## Límites que cruza

- **Contrato del reutilizable `carril.yml`.**
  - Solo se añaden la entrada `pr` y las salidas de `calcular`.
  - Un llamador viejo sin `pr` sigue funcionando, pero sus PR de riesgo alto con dos o más personas salen en rojo. Ese rojo no puede ser verde silencioso: sin reviews no hay D6a.
  - Subir el SHA es el punto en el que los PR abiertos cambian de estado (ya era un riesgo aceptado en el plan de TASK-180b).
- **Contrato JSON de `tc2 carril`.** Claves nuevas `pide` y `revision`, y motivos literales nuevos. Los lee `carril.yml` (l. 172, 215-238) y la tabla «Puertas» de la guía. `aprobaciones` no cambia.
- **CLI `tc2 carril`.** Dos flags nuevos. Afectan a la referencia generada y al catálogo `QUE_CARRIL`.
- **Formatos de la API de GitHub** que se pasan a tc2 en crudo: `check-runs` (ya lo parsea `PaginaChecks`, `hallazgos/orden.rs:510`) y `pulls/<n>/reviews` (ya lo parsea `ReviewApi`). No hay formatos nuevos que mapear.
- **Llamador del proyecto.**
  - Depende de **dos** nombres de workflow (`verificacion` y `revision-ia`).
  - El test `carril_y_revision_ia_cuelgan_del_mismo_verificacion` (`xtask/src/workflows.rs:3613`) fija hoy `workflows: [verificacion]` para los dos llamadores: hay que cambiar su expectativa para `carril`.
  - Renombrar el llamador de `revision-ia` deja el hotfix siempre en rojo. Falla cerrado, pero hay que escribirlo en «Límites».
- **Lint F1-8 y ADR.** El ADR se abre por decisión de Carlos (plan de TASK-180b, «Lo que necesita decisión de una persona»). La adenda tiene que decir que `pull-requests: read` entra solo en los perfiles `CARRIL` y `LLAMADOR_CARRIL`.
- **Tope de `workflow_run`.** La cadena `verificacion` → `revision-ia` → `carril` está en el límite de tres niveles. Si un proyecto mete otro `workflow_run` delante de `verificacion`, el `carril` de origen `revision-ia` no corre, y el hotfix se queda en el rojo del primer cálculo (falla cerrado).
- **Lo que la guía promete a TASK-237 y el objetivo no nombra.** Lo tiene que decidir el unificador: o entra, o se reescribe la guía.
  - `docs/ci/carril.md` (l. 64, 209, 212-213) y F1-8 (l. 1272) dicen que TASK-237 trae el **refresco automático** y las **releases con código** (`sin-tarea`).
  - Con este enfoque, solo el hotfix gana un refresco automático (el disparo por `revision-ia`).
  - Tras un `tc2 approve` o una **review del PR** (lo que necesita D6a) no hay ningún disparador: `pull_request_review` corre el workflow del PR (F1-8, decisión 1) y queda fuera.
  - D6a se recalcula solo al empujar o al relanzar `verificacion`. Una review aprobatoria no pone el check en verde por sí sola.

## La decisión de diseño que más me preocupa (UNA sola)

**Cómo encuentra `carril` el PR cuando el disparo viene de `revision-ia`.**

El objetivo pide «carril por `workflow_run` de `revision-ia`», pero ese evento no trae ni la cabeza, ni la base, ni el PR. Lo he comprobado en tres runs reales del E2E: `head_sha` es el de `main` y `pull_requests` está vacío. Y el grupo de `concurrency` del reutilizable (`carril-<repo>-<head-sha>`, l. 66-68) necesita la cabeza **antes** de llamarlo. Por eso la correspondencia tiene que resolverla el llamador (job `head-de-revision`), buscando el check `revision-ia` cuyo `details_url` apunta al run que disparó.

Es la única pieza de la parte c en la que bash, y no tc2, elige un dato. Su seguridad depende de que solo enrute y nunca decida.

Alternativa descartada, con motivo: `on: check_run` (completed). Su payload trae `head_sha`, `app.id` y la lista de PR directamente. Pero la documentación de GitHub dice que «does not trigger workflows if the check run's check suite was created by GitHub Actions or if the check suite's head SHA is associated with GitHub Actions», y la cabeza de un PR siempre tiene suites de Actions (las de `verificacion`). Además añadiría un evento nuevo al lint, que el objetivo no pide.

Si el unificador acepta el riesgo de esa frase ambigua, `check_run` simplificaría el llamador. Si no, el job de correspondencia necesita un test que ejecute su `run:` real con bash y jq: es el precedente N1 de TASK-255 en `base_unica_del_llamador_de_carril_da_el_motivo`, `xtask/src/workflows.rs:3736`.
