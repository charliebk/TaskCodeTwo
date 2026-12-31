# Plan — TASK-298: T-D confirmacion remota: puerta del plan en carril con la review D4

(Ronda 1 en una sola pasada: un mismo agente de diseno cubre arquitectura [A] y riesgos [R] y unifica; no hay salidas de brainstorm separadas. Las tensiones van en «Desacuerdos», atribuidas.)

## Enfoque propuesto

Duracion estimada: 180 min

Senales: ~17 ficheros; `seleccion/carril.rs` +180 lineas, `git/estado.rs` +90, `plataforma/github.rs` +60, configuracion +30; `carril.yml` +40, `ci.yml` y `release.yml` 2-3 cada uno; arnes de `xtask/src/workflows.rs` +80; tests ~350; verificacion ~45-50 min por ronda (TASK-296, TASK-297). Heuristica del repo 98-152 min.

Base en `develop`: `confirmacion_remota.rs` (TASK-297: `derivar`, `verificar`, `Rechazo::motivo`, `MarcaConfirmacion::leer`, `BASE`, `PREFIJO_RAMA`, `es_hex`); `git/estado.rs` (`PlanCanonico`/`plan_canonico` con `expect(dead_code)`, `aprobacion_vigente`, `mensaje_de`); `seleccion/carril.rs` (`puerta_del_plan`, `puerta_d6a` que excluye `firmantes`, `Puertas`, dos pasadas con `pide` y `aprobaciones`); `carril.yml` (paso «Datos de la plataforma» unico con token, lista cerrada `revision|reviews`, tc2 compilado a la version del workflow); `ci.yml` con `push:` sin filtro; `release.yml` con `push.branches: ["**"]` y `paths`; `config/claves.rs` con `TOPE_CLAVES = 16` y 16 claves.

### Decisiones

**D1 [R]. Opt-in obligatorio en la CI.** La puerta solo mira D4 si la configuracion de la base (`config::de_base_o_suelo`) tiene `confirmacion: {remota: github}` (D11 del ADR). Sin opt-in, un commit con `Confirmacion*` se trata como hoy (firma o `falta:firma-no-vale`). Motivo: sin interruptor, T-D abriria el R1 del ADR en la CI mientras D7 este pendiente. Nueva clave de primer nivel `confirmacion` (objeto cerrado; `remota` con unico valor `github`, opcional, sin defecto), origen «F11-3 D11; F1-11 adenda de TASK-298». `Config` gana `confirmacion_remota: bool`. `TOPE_CLAVES` pasa a 17 con adenda en `docs/adr/F1-11-extensiones-declaradas.md` (decidido por lo recomendado; ver «Lo que necesita decision»).

**D2 [A]. Contrato de `tc2 carril`.** Argumentos `--confirmacion <fichero>` y `--repo <dueno/nombre>`: los dos o ninguno (`uso motivo=confirmacion-sin-repo` / `repo-sin-confirmacion`), con `--base` (si no `sin-base`), `--repo` validado con `plataforma::github::repo_valido` (`repo-invalido`). Primera pasada: por cada `approve` vigente, `mensaje_de` y `MarcaConfirmacion::leer`; con opt-in, marca y sin `--confirmacion`: `falta:confirmacion-sin-leer`, `pide` con `confirmacion` y `confirmaciones=[<pr>:<sha de S>,...]` sin repetidos, junto a `falta:firma-sin-leer` y `aprobaciones` como hoy (solo dos pasadas). Segunda pasada por sha approve, en orden: (1) firma que cuenta: vale, `committer` a `firmantes`; (2) si no, con opt-in y marca, D4 en verde: vale y entran en `firmantes` todos los `Verificada::aprobadores` (R295-N3); (3) D4 sin datos: `falta:confirmacion-sin-leer`; (4) D4 rechazado: `falta:confirmacion-no-vale` y `confirmacion-rechazo=[<pr>:<motivo>]`; (5) sin marca: las faltas de hoy. En 3 y 4 `firmantes` queda `None` y D6a no decide. Fichero ilegible, sobre tope o mal formado: `no-se-pudo-comprobar`; tambien con 100 o mas reviews o eventos (`POR_PAGINA`).

**D3 [A]. Una sola regla D4.** `carril` reune entradas; la regla vive en `confirmacion_remota::verificar`. Por cada S (cacheado en lote): `verbo = Approve`; `tareas` con `id` de la anotacion y `version` del trailer `Plan-Blob`; `enlace` y `titulo` de `plan_canonico` (si `None`, `derivar` rechaza con `DesafioInvalido`); `ultima_decision` (D5); `repo` de `--repo`; `pr`, `s`, `aprobadores` del fichero; `personas` de `identidad::personas_de_base`; `citas_de_s` de D5; propios segun D6. Se quitan los `expect(dead_code)` de `PlanCanonico` y `plan_canonico`.

**D4 [A]. Lectura de la API en un solo sitio.** `pub(crate) fn confirmaciones_de_json(texto)` en `plataforma/github.rs`, junto a `firmas_de_json` y `aprobadores_de_json`: array de `{pr, s, pull, reviews, eventos, commit}` en crudo de `GET pulls/{n}` (`title`, `body` null a vacio, `base.ref`, `head.ref`, `number`), `GET pulls/{n}/reviews?per_page=100` (por la `aprobadores()` privada), `GET issues/{n}/timeline?per_page=100` (`event`) y `GET git/commits/{sha}` (`sha`, `message`). Da `PrLeido`, `CommitS` y `Vec<Aprobador>` con contadores. Si `pull.number != pr` o `commit.sha != s`: `no-se-pudo-comprobar`. Tope `TOPE_CONFIRMACION` de 16 MiB.

**D5 [A+R]. Lectores de git nuevos (los reutilizara T-C).**
- `citas_de_confirmacion(git, dir, referencia, s)`: `git log --fixed-strings --grep="Confirmacion-Commit: <s>" --format=%H%x1f%B%x1e --end-of-options <referencia>`, solo commits con anotacion `approve` o `finish` y `MarcaConfirmacion::leer(..).commit == s`.
- `ultima_decision(git, dir, referencia, desde, id, sprint, excluir)`: `git log --format=%H%x1f%ct%x1f%B%x1e <desde>^`, primer commit fuera de `excluir` que decide sobre `id` (`approve`/`approve-pedir-cambios` de `id`, o `approve-hito` del sprint que toca `<id>/tarea.md`; un commit `Confirmacion: github` es un approve).
- El predicado «decide sobre id» se saca de `aprobacion_vigente` a `decide_sobre(...)` privada que usan las dos; no se copia.

**D6 [A, con tension R]. Lote remoto = un desafio.** `Entrada::commit_propio: Option<&str>` pasa a `propios: &[String]`; `YaUsado` salta si alguna cita no esta en `propios`. En `carril`, `propios_del_lote(citas, auditado)` pura: sin `MarcaLote`, `[auditado]`; con `MarcaLote {id, k, n}`, las citas del mismo lote ordenadas por `k`. Lote incompleto o `k` repetido da otra lista y `MensajeDistinto` lo rechaza. Formato fijado para T-C: cada commit de un lote remoto lleva `MarcaLote` con `id = nonce` y `MarcaConfirmacion` con el mismo `pr` y S. Se ajustan las `t297_*` con `propio`.

**D7 [A]. `carril.yml`.** «Puertas sin firma»: lista cerrada `revision|reviews|confirmacion`; cada entrada de `.claves.confirmaciones` debe casar `^[1-9][0-9]{0,18}:[0-9a-f]{40}$` o el paso cae sin llamar a `gh`; se escriben en `confirmaciones.txt`. «Datos de la plataforma»: por cada `pr:sha` las cuatro llamadas de D4 con `gh api --method GET` a ficheros en `$RUNNER_TEMP/carril`, unidas con `jq` en `confirmacion.json`; `set -euo pipefail` (falla cerrado). «Carril efectivo»: `REPO: ${{ github.repository }}` y `--confirmacion <ruta> --repo "$REPO"`; tc2 sin token. `calcular` gana `issues: read` (timeline), salvo que la cabecera `X-Accepted-GitHub-Permissions` muestre que basta `pull_requests=read`; si se anade, `lecturas_extra` de `CARRIL` y `LLAMADOR_CARRIL` en `xtask/src/workflows.rs` incluye `issues` y el ejemplo de llamador de `docs/ci/carril.md` lo pide.

**D8 [R]. Ramas de confirmacion sin CI.** `ci.yml`: `push: {branches-ignore: ['tc2/confirmacion/**', 'tc2/confirmaciones']}`. `release.yml`: `branches: ["**", "!tc2/confirmacion/**", "!tc2/confirmaciones"]` (no se admiten `branches` y `branches-ignore` juntos; `paths` en rama huerfana no verificado, se excluye igual). `tc2 init` no genera workflows (`init/inventario.rs:199-206`, `sin-plantilla`): nada que cambiar; la nota del ADR lo deja para cuando exista plantilla. GitLab fuera (D9 del ADR).

**D9 [A]. Catalogo y documentacion.** `USO_CARRIL` (es/en) con `[--confirmacion <fichero> --repo <dueno/nombre>]`; `CARRIL_PUERTA` nombra la confirmacion remota que no vale o sin leer; regenerar `docs/referencia*.md`; los `falta:*` siguen siendo codigos. `docs/ci/carril.md`: puerta D4, opt-in, datos, `issues: read`, mover el SHA fijado del llamador y que hacer ante cada falta. Nota TASK-298 en el ADR F11-3. Regenerar `crates/tc2/esquemas/config.schema.json` (`TC2_ESCRIBIR_ESQUEMA=1`).

**D10 [R]. Secretos.** tc2 nunca recibe token; `GITHUB_TOKEN` solo en «Datos de la plataforma»; el resumen solo lleva numeros de PR, shas y codigos.

### Ficheros previstos

Cambian: `crates/tc2/src/seleccion/carril.rs`, `git/estado.rs`, `plataforma/github.rs`, `confirmacion_remota.rs`, `config/claves.rs`, `config/mod.rs`, `crates/tc2/esquemas/config.schema.json`, `i18n/catalogo/seleccion.rs`, `docs/referencia.md`, `docs/referencia.en.md`, `crates/tc2/tests/carril.rs`, `crates/tc2/tests/config.rs` (si el tope se fija ahi), `.github/workflows/carril.yml`, `ci.yml`, `release.yml`, `xtask/src/workflows.rs`, `docs/ci/carril.md`, `docs/adr/F11-3-confirmacion-remota.md`, `docs/adr/F1-11-extensiones-declaradas.md`. Ninguno nuevo.

### Orden de construccion

1. Opt-in, `TOPE_CLAVES`, adenda F1-11 y esquema. 2. `propios` en `Entrada` y `t297_*`. 3. `decide_sobre`, `citas_de_confirmacion`, `ultima_decision` con test. 4. `confirmaciones_de_json`. 5. `carril.rs` (argumentos, pasadas, `firmantes`, `propios_del_lote`). 6. Catalogo y referencia. 7. Tests de `tests/carril.rs`. 8. Workflows, lint y arnes de xtask. 9. Documentacion y nota del ADR. 10. Verificacion, clippy y fmt.

## Reutilizacion (Regla 4D)

| Pieza | Donde | Papel |
|---|---|---|
| `verificar`, `derivar`, `Rechazo::motivo`, `MarcaConfirmacion::leer`, `es_hex` | `confirmacion_remota.rs` | toda la regla D4 |
| `plan_canonico`, `PlanCanonico` | `git/estado.rs` | enlace y titulo; se quita `expect(dead_code)` |
| `aprobacion_vigente` | `git/estado.rs` | approves vigentes; predicado a `decide_sobre` |
| `mensaje_de`, `trailer_de`, `anotacion_de`, `AnotacionConDueno::leer`, `ficheros_entre` | `git/estado.rs`, `estado` | mensaje, Plan-Blob, anotacion, hito |
| `MarcaLote::leer` | `plan/aprobar.rs` | lote remoto |
| `aprobadores()`, patron de `firmas_de_json`/`aprobadores_de_json` | `plataforma/github.rs` | regla de la ultima review |
| `repo_valido` | `plataforma/github.rs` | `--repo` |
| `Puertas`, `pide`, `aprobaciones`, `firmantes`, `POR_PAGINA`, `NO_SE_PUDO`, `leer_texto`, `texto_con_tope_lossy` | `seleccion/carril.rs` | mismas pasadas y topes |
| `puerta_d6a` | `seleccion/carril.rs` | sin cambios |
| `personas_de_base`, `referencia_de_lectura`, `de_base_o_suelo` | `identidad`, `estado`, `config` | personas, referencia, opt-in |
| arnes `el_check_carril_falla_cerrado` y lint de perfiles | `xtask/src/workflows.rs` | se extienden |
| helpers `commit_falso`, `firmas`, `fichero`, `review_api`, `con_puertas` | `tests/carril.rs` | fixtures |
| mecanismo «workflows los sube la persona» | `git/remoto.rs`, `plan/mod.rs` | push de la rama |

Se crea: `citas_de_confirmacion` y `ultima_decision` (TASK-297 las dejo a T-C/T-D), `confirmaciones_de_json`, `propios_del_lote`, la clave `confirmacion`. Nada se copia.

## Desacuerdos entre roles, y como se resuelven

1. Opt-in en T-D o en T-C: gana [R] (D1), sin el T-D rebaja RR-04 en la CI. Coste: clave 17.
2. Lote en T-D: gana [A] (D6) con `MarcaLote` existente; si T-C elige otro formato, se ajusta `propios_del_lote`.
3. `propios` frente a filtrar en carril: se cambia el campo; la regla de un solo uso sigue en `verificar`.
4. `issues: read`: se anade salvo que la cabecera demuestre que basta `pull-requests: read`.
5. `release.yml`: gana [R], se excluye tambien.
6. Firmantes de D6a: gana [A], solo `Verificada::aprobadores`.
7. Firma y D4 para un commit con marca: se piden las dos en la primera pasada; la firma manda y D4 es la alternativa.

## Riesgos aceptados y que los contiene

| # | Riesgo | Contencion |
|---|---|---|
| R1 | D4 en la CI sin D7 | Opt-in D1; test con opt-in apagado |
| R2 | La App no puede empujar workflows | Los empuja Carlos con `git push` (QUE_HACER_SIN_WORKFLOWS) |
| R3 | Llamador sin `issues: read` da 403 | `set -euo pipefail`: rojo; documentado |
| R4 | `%ct` falsificable en commit sin firmar | S de un solo uso y nonce propio |
| R5 | 100 o mas reviews/eventos | `no-se-pudo-comprobar` |
| R6 | La API normaliza el mensaje de S | tolerancia de un `\n` final; si no, `mensaje-distinto` |
| R7 | Repo con otras mayusculas en T-C | S distinta da rojo; anotado para T-C |
| R8 | Llamador con SHA viejo de `carril.yml` | sin actualizar, D4 no existe y sale el rojo de hoy |
| R9 | `Confirmacion-Commit` falso en otro commit | solo cuentan anotaciones approve/finish |
| R10 | Entrada `confirmaciones` maliciosa | regex antes de cualquier `gh`; caso en el arnes |
| R11 | `paths` en rama huerfana | exclusion explicita en release.yml |
| R12 | T-C elige otro formato de lote | una sola funcion a ajustar |

Vuelta atras: revertir; sin opt-in no cambia nada y hasta T-C no hay commits con marca.

## Plan de pruebas

**Criterio 1** (approve remoto valido da verde; mismos trailers sin review dan `falta:confirmacion-no-vale`; sin datos pide confirmacion), 3 tests:
- `t298_approve_remoto_en_la_puerta_del_plan` (integracion, `tests/carril.rs`): TASK-001 planificada, config de base con opt-in, commit de estado con anotacion approve, `Plan-Blob` y `MarcaConfirmacion::trailers()` (pr 7, S), firma que no cuenta; fichero `--confirmacion` montado con `derivar`. Casos: (a) valido, codigo 0 y `puertas=ok`; (b) reviews `[]`: `falta:confirmacion-no-vale` y `confirmacion-rechazo=["7:sin-aprobacion"]`; (c) sin `--confirmacion`: `falta:confirmacion-sin-leer`, `pide=["confirmacion"]`, `confirmaciones=["7:<S>"]`; (d) sin datos: las dos faltas; (e) `renamed`: no vale; (f) S reutilizada tras `approve-pedir-cambios`: no vale; (g) sin opt-in: `falta:firma-no-vale` sin `pide`; (h) `--confirmacion` sin `--repo` y al reves: `uso` (filas en `usos_de_carril`).
- `t298_citas_y_ultima_decision_de_la_rama_de_estado` (unitario, `git/estado.rs`): citas exactas, excluye `Confirmacion-Commit` en otra anotacion, `ultima_decision` anterior a `desde`, salta `excluir`, `None` sin decisiones.
- `t298_lote_remoto_es_un_solo_desafio` (unitario, `carril.rs`): lote de 2 completo ordenado por `k`, incompleto, `k` repetido, sin `MarcaLote`.
Mutantes: marca sin `verificar`; no pedir confirmacion; `firma-no-vale` en vez de `confirmacion-no-vale`; ignorar timeline; `propios` = todas las citas; `ultima_decision` siempre `None`; ignorar opt-in; enlace con el commit del approve en vez de `plan_canonico`; en git sin filtro de anotacion, sin `excluir`, desde `desde` en vez de `desde^`, sin `--fixed-strings`; lote sin ordenar por `k` o sin comprobar `n`.

**Criterio 2** (la misma persona por D4 y por D6a da `falta:d6a`, tambien con varios aprobadores), 1 test:
- `t298_aprobadores_d4_entran_en_firmantes_de_d6a`: riesgo alto con ana, beto y carla; D4 por ana y PR aprobado por ana: `falta:d6a`; por carla: verde; D4 por ana y beto, PR por beto: `falta:d6a`; por carla: verde; D4 rechazado: solo `falta:confirmacion-no-vale`.
Mutantes: no extender `firmantes`; solo el primer aprobador; `Some(vec![])` con D4 rechazado.

**Criterio 3** (empujar ramas de confirmacion no lanza ci), 1 test:
- `t298_ramas_de_confirmacion_no_lanzan_ci`: lee con `serde_yaml` cada `.github/workflows/*.yml`; todo `on.push` excluye `format!("{PREFIJO_RAMA}**")` y `BASE` (`branches-ignore` o `!`-patrones); todo `on.pull_request` con `branches` no incluye `BASE` ni `**`. Constantes de `tc2::confirmacion_remota`.
Mutantes: quitar cualquiera de los patrones de `ci.yml` o `release.yml`; `tc2/confirmacion/*`; `push` sin filtro.

Regresiones: arnes `el_check_carril_falla_cerrado` (gh de pega para pulls, timeline y git/commits; `pide=confirmacion` hace cuatro llamadas; entradas malas tiran el paso sin gh; otro `pide` sigue cayendo); lint de perfiles con `issues`; `t297_*` con `propios`; tope de claves a 17; `esquema_publicado_es_el_generado`; `d6a_exige_un_aprobador_distinto_de_todos_los_firmantes`, `riesgo_alto_con_dos_personas_exige_d6a`, `trailer_en_linea_entera_y_anotacion_exacta`; guarda `ningun_literal_fuera_del_catalogo`. Verificacion: `tc2 verificar --perfil rapida`, clippy y fmt.

## Lo que necesita decision de una persona

1. Aprobar este plan (`tc2 approve`).
2. Subir `TOPE_CLAVES` a 17 para la clave `confirmacion` (D11 del ADR), con adenda en F1-11: tomado por lo recomendado (instruccion vigente de Carlos de seguir en automatico con lo recomendado); se puede revertir al aprobar. Si se rechaza, T-D se queda solo con `branches-ignore` y la parte D4 espera.
3. Push de la rama: cambia `.github/workflows/carril.yml`, `ci.yml` y `release.yml` y la App 5832411 no tiene permiso `workflows`. `tc2 review` dara `denegada` con QUE_HACER_SIN_WORKFLOWS y Carlos hace `git push` de la rama desde su terminal y se relanza `tc2 review`. El agente nunca usa credenciales de Carlos. Si Carlos ya cambio gh a un PAT fine-grained (D7.1), ese PAT necesita `Workflows: write`.
4. Aceptar `issues: read` en los llamadores de `carril.yml`, si la comprobacion lo confirma necesario (cambio que solo anade).
5. Informativo: el formato de lote remoto (D6) queda fijado para T-C; D7 sigue pendiente y no bloquea T-D porque el opt-in no se activa antes.

## Troceo

Pasa de 60 min (180). Corte posible: parte a (puerta D4 en tc2, la empuja el agente) y parte b (workflows, lint, arnes, `docs/ci/carril.md` y criterio 3; los empuja Carlos), b dependiendo de a. Recomendacion: no trocear, se aprueba entera: el criterio 1 solo se cumple de punta a punta con el workflow, el arnes de xtask fija el contrato `confirmaciones`/`pide` contra su unico consumidor, otra tarea anade otra verificacion, revision y cierre (60-70 min), y Carlos tiene que hacer un `git push` de todos modos.
