# Plan final: TASK-297. T-B de la confirmacion remota: verificacion D4 pura y claves `Confirmacion*` reservadas

Ronda 1, en una sola pasada (arquitectura, riesgos y unificacion por un mismo agente; las tensiones se escriben en «Desacuerdos»). Fuentes: ADR F11-3 (D1, D3, D4, D5, D6, D10, D12 y T-A..T-G) y R295-N2.

## Enfoque propuesto

Base comprobada (solo lectura, `develop`):

- `presencia::Desafio` con campos publicos `verbo`, `tareas`, `nonce` (`presencia.rs:186-193`); `Desafio::texto()` (`:239`); `MAX_LOTE = 5` (`:97`); `Verbo::nombre` (`:155`); `version_valida` (`:635`). El nonce sale de `panel::aleatorio_hex(16)`: 32 hex en minuscula.
- `ReviewApi` (`plataforma/github.rs:283-291`) lee `state`, `user`, `commit_id`, no `submitted_at`. `aprobadores` (`:369`) se queda con la ultima review que decide de cada cuenta y devuelve las `APPROVED`. `Aprobador = (Usuario, Option<String>)` (`:361`) con tres usos (`:377/:383`, `estado-puertas` `:985`, `puerta_d6a` `seleccion/carril.rs:420`). `aprobadores_de_json` en `:391`.
- `Usuario::es_persona` (`plataforma/mod.rs:90`).
- `fijo_valido(clave, valor, trailers)` (`git/estado.rs:810-820`, TASK-290) con su unica llamada en `construir_commit_sellado` (`:865-871`); `trailer_de` (`:825`), `leer_blob` (`:162`), `mensaje_de` (`:280`), `aprobacion_vigente` (`:300`), `objeto_de` (`git/mod.rs:139`), `ruta_plan_final` (`plan/plantillas.rs:124`).
- Precedentes: `MarcaLote::trailers`/`leer` (`plan/aprobar.rs:92-128`), `puerta_d6a` (`carril.rs:409-426`).
- Texto no confiable: `tablero::sanear(t, max)` (`tablero.rs:278`). Fechas: `fecha::segundos_de` (`fecha.rs:20`), forma `AAAA-MM-DDTHH:MM:SSZ` de `submitted_at`.
- La CI tiene la historia entera de la rama de estado (`carril.yml:125`, `:159`).

Cambios, en orden:

1. **`plataforma/mod.rs`:** `pub struct Aprobador { pub usuario: Usuario, pub commit: Option<String>, pub enviada: Option<String> }` sustituye a la tupla. **`github.rs`:** `ReviewApi` gana `#[serde(default)] submitted_at: Option<String>`; `aprobadores` rellena `enviada` sin cambiar la regla. Se ajustan los usos de `:985` y `carril.rs:420`.
2. **Modulo nuevo `crates/tc2/src/confirmacion_remota.rs`** (`pub mod confirmacion_remota;` en `lib.rs` y una linea en la doc del crate), puro (sin red, git ni i18n): constantes `BASE = "tc2/confirmaciones"`, `PREFIJO_RAMA = "tc2/confirmacion/"`, `FRASE`, `CONFIRMACION`, `CONFIRMACION_PR`, `CONFIRMACION_COMMIT`, `VALOR_GITHUB = "github"`, `CLAVES: [&str; 3]`, `MAX_TITULO = 60`; tipos `TareaRemota { id, version, titulo, enlace: Option<String>, ultima_decision: Option<i64> }`, `Derivado { titulo, cuerpo, mensaje }`, `PrLeido { titulo, cuerpo, base, rama, eventos }`, `CommitS { sha, mensaje }`, `Entrada<'a> { verbo, tareas, repo, pr, s, aprobadores: &[Aprobador], personas, citas_de_s: &[String], commit_propio: Option<&str> }`, `Verificada { nonce, aprobadores: Vec<u64> }`, `enum Rechazo { DesafioInvalido, SinNonce, RamaDistinta, BaseDistinta, MensajeDistinto, TituloDistinto, CuerpoDistinto, Renombrado, YaUsado, SinAprobacion, FechaIlegible, AprobacionAnterior }` con `motivo()` en kebab; `fn derivar(verbo, tareas, nonce, repo) -> Result<Derivado, Rechazo>`; `fn verificar(&Entrada) -> Result<Verificada, Rechazo>`; `MarcaConfirmacion { pr: u64, commit: String }` con `trailers()` y `leer(mensaje)`.
3. **`git/estado.rs`:** `fijo_valido` encadena `confirmacion_remota::CLAVES` (misma comparacion sin mayusculas; docs de `fijo_valido` y `Sello::Firmado::fijos` actualizadas). Nueva `pub(crate) fn plan_canonico(git, dir, referencia, id, version) -> Paso<Option<PlanCanonico { commit, titulo }>>` junto a `aprobacion_vigente`: `git log --reverse --format=%H --find-object=<version> --end-of-options <referencia> -- <ruta_plan_final(id)>`, primera linea sin `-n1`, comprobada con `objeto_de("<c>:<ruta>") == version`; titulo del `tarea.md` de ese commit (`leer_blob` y `tarea::leer`); exige `version` de 40 hex antes de llamar a git.
4. **Documentacion:** «Nota TASK-297» al final de D4 en `docs/adr/F11-3-confirmacion-remota.md` (commit canonico, origen del titulo, formato exacto de D1, tolerancia del salto final de S, tests `t297_*`) y doc del modulo.

Duracion estimada: 140 min

(Implementacion ~70 min: ~220 lineas de modulo, ~40 entre `github.rs`, `carril.rs` y `estado.rs`, ~300 de tests. Verificacion completa ~50 min. Revision y cierre ~20 min.)

### Decisiones

- **D1.** Modulo propio `confirmacion_remota` en la raiz del crate, puro; lo usan el PC (T-C) y la CI (T-D). La unica pieza con git (commit canonico) va en `git/estado.rs`.
- **D2. Formato exacto, unico en `derivar`:** titulo de una tarea `tc2 <verbo> <ID> v<8 de version> (<titulo saneado con tablero::sanear(.., MAX_TITULO)>)` (vacio = `DesafioInvalido`); lote (n >= 2, solo approve) `tc2 approve <ID1>,<ID2>,... (lote de <n>)`; enlace en approve `plan <ID>: https://github.com/<repo>/blob/<enlace>/<ruta_plan_final(ID)>`, en finish `punta <ID>: https://github.com/<repo>/commit/<version>`; `mensaje = "{titulo}\n\n{desafio.texto()}\n{enlaces}"` sin salto final; `cuerpo = "{FRASE}\n\n{desafio.texto()}\n{enlaces}"` con `FRASE = "Confirmacion remota de tc2 (ADR F11-3): aprobar este PR confirma exactamente lo de abajo. No se mergea."`. El `Desafio` se construye con sus campos y su texto sale de `texto()`. Literales ASCII fuera del catalogo i18n.
- **D3. Validacion de la entrada de `derivar`** (si no, `DesafioInvalido`): `Approve` con 1..=`MAX_LOTE` tareas o `Finish` con 1; `id_valido`; `version` 40 hex minuscula; `enlace` 40 hex en approve y `None` en finish; `repo` `dueno/nombre`; `nonce` 32 hex minuscula.
- **D4. Orden fijo de `verificar`:** (1) validar tareas, repo y verbo; (2) nonce: unica linea `nonce=` de S con 32 hex (`SinNonce`), unico dato tomado de fuera; (3) `pr.rama == PREFIJO_RAMA + nonce` (`RamaDistinta`); (4) `pr.base == BASE` (`BaseDistinta`); (5) `derivar` y `s.mensaje` igual al derivado o al derivado con un solo `\n` final (`MensajeDistinto`); (6) titulo exacto (`TituloDistinto`); (7) cuerpo exacto (`CuerpoDistinto`); (8) ningun evento `renamed` (`Renombrado`); (9) un solo uso: toda cita de S es `commit_propio` (`YaUsado`); (10) candidatos `es_persona` con `commit == Some(s.sha)` (`SinAprobacion`); (11) umbral = maximo de `ultima_decision`; se quedan los candidatos con `segundos_de(enviada) > umbral` estricto; si ninguno, `FechaIlegible` si alguno no tiene fecha legible, si no `AprobacionAnterior`; (12) `Ok(Verificada)` con **todos** los ids validos ordenados (R295-N3).
- **D5.** `verificar` recibe `&[Aprobador]` ya reducidos (la regla de la ultima review vive solo en `github.rs`). `Aprobador` pasa a struct publico.
- **D6.** La ultima decision cuenta sea quien sea la persona y el camino (approve, lote, pedir-cambios, hito o un commit con `Confirmacion: github`) anterior al commit que se verifica; lo calcula quien llama; comparacion estricta `>`.
- **D7.** Un solo uso con `citas_de_s` y `commit_propio` (en la CI el commit auditado; en el PC `None`).
- **D8. Commit canonico (R295-N2):** el primer commit de la rama de estado que introduce el blob `version` en `TASK-NNN/planificacion/plan-final.md` (`plan_canonico`, unica definicion para T-C y T-D); el titulo sale del `tarea.md` de ese commit. En finish (T-E) el titulo sale de `plan_canonico` sobre el `Plan-Blob` de la aprobacion vigente.
- **D9.** Claves `Confirmacion*` reservadas en `fijo_valido`; T-C las escribe en el mensaje con `MarcaConfirmacion::trailers()` (como `Operacion:`), no como fijos. `leer` exige `Confirmacion: github`, `pr` > 0 y sha de 40 hex.
- **D10.** Solo en S se tolera un `\n` final; titulo y cuerpo exactos; sin `trim` ni comparacion sin mayusculas. Si P1 muestra que GitHub cambia el cuerpo, se ajusta la derivacion.
- **D11. Fuera de alcance:** leer `citas_de_s` y `ultima_decision` en git (lo escribe la primera de T-C/T-D), pedir/recoger, linea de tiempo, CLI, workflow; comprobar autor o estado del PR.
- **D12.** Sin cambios de catalogo: `Rechazo::motivo()` da codigos estables.
- **D13.** No se trocea.

## Reutilizacion (Regla 4D)

| Pieza | Donde | Papel |
|---|---|---|
| `Desafio`, `texto`, `Verbo`, `MAX_LOTE`, `version_valida` | `presencia.rs` | texto firmado dentro de S y del cuerpo; topes |
| `aprobadores`, `aprobadores_de_json`, `ReviewApi` | `plataforma/github.rs` | regla de la ultima review; se anade `submitted_at` |
| `Usuario::es_persona`, `Personas` | `plataforma/mod.rs:90` | persona de la lista |
| `puerta_d6a` | `seleccion/carril.rs:409` | precedente; solo cambia el acceso a campos |
| `tablero::sanear` | `tablero.rs:278` | titulo no confiable |
| `fecha::segundos_de` | `fecha.rs:20` | `submitted_at` |
| `tarea::id_valido`, `tarea::leer`, `ruta_plan_final` | | ids, titulo, ruta |
| `fijo_valido`, `trailer_de`, `MarcaLote` | `git/estado.rs`, `plan/aprobar.rs` | reservas y formato de la marca |
| `objeto_de`, `leer_blob`, `aprobacion_vigente` | `git/` | patron de `plan_canonico` |

Nuevo: el modulo (no hay derivacion ni verificacion compartida PC+CI), `plan_canonico` (`aprobacion_vigente` busca otra cosa) y `MarcaConfirmacion`.

## Desacuerdos entre roles, y como se resuelven

1. Donde vive el commit canonico: una sola funcion git en `git/estado.rs`, fuera del modulo puro (D8).
2. Igualdad estricta frente a tolerancia: un `\n` final solo en S, con mutante (D10).
3. Tupla o struct para `Aprobador`: struct publico (D5); regresiones de D6a y `estado-puertas`.
4. Ultima decision de esa persona o de cualquiera: de cualquiera (D6), mas estricto.

## Riesgos aceptados y que los contiene

| # | Riesgo | Contencion |
|---|---|---|
| R1 | GitHub normaliza cuerpo o mensaje | Falla cerrado; D10; P1 de T-C lo mide |
| R2 | Reloj del PC frente al de GitHub | `>` estricto; nonce propio y S de un uso; documentado en la nota del ADR |
| R3 | Historia de la rama de estado incompleta o reescrita | Fetch completo en la CI; si no se encuentra, falla cerrado |
| R4 | `--reverse` con `-n1` o sin ruta | Primera linea sin `-n1` y con `-- <ruta>`; test con el mismo blob en otra tarea y reversion A-B-A |
| R5 | `git/puerto.rs` rechaza `--find-object` | Alternativa con `log -- <ruta>` y `objeto_de`, mismo test |
| R6 | Titulo hostil (bidi, salto, `nonce=`) | `tablero::sanear`; caso en el test |
| R7 | Cambio de `Aprobador` rompe D6a o `estado-puertas` | Regresiones; `serde(default)` |
| R8 | Reservas bloquean a un escritor legitimo | Solo `Origen` y `Lote` hoy; asertos positivos |
| R9 | Un mutante tapado por otra comprobacion | Una fila por condicion con la variante exacta de `Rechazo` |
| R10 | Varios aprobadores fuera de `firmantes` | `Verificada::aprobadores` devuelve todos; caso con dos personas |
| R11 | Linea `Confirmacion-Commit:` falsa en otro mensaje | Anotado para T-D: solo en commits con anotacion approve/finish |
| R12 | Carlos rechaza D7 y `verificar` sobra | `derivar` y `plan_canonico` siguen valiendo; riesgo aceptado por prioridad |

Vuelta atras: revertir el commit; nadie consume el modulo hasta T-C/T-D.

## Plan de pruebas

**Criterio 1** («verificar acepta el caso positivo y rechaza cada condicion de D4 por separado»): 3 nuevos en `confirmacion_remota.rs`, con fixture `valida()` construida con `derivar` y reviews pasadas por `aprobadores_de_json`.
- `t297_derivar_titulo_cuerpo_y_s_del_desafio`: textos literales para approve de 1, lote de 2 y finish; `texto()` byte a byte dentro; titulo con `\n`, bidi y 80 caracteres saneado; `DesafioInvalido` para verbo `Criterios`, 6 tareas, finish con 2, version `-`, enlace `None` en approve, repo con espacio, nonce de 31. Mutantes: sin `sanear`; sin linea en blanco; `v` con mas caracteres; `MAX_LOTE + 1`; finish en lote.
- `t297_verificar_acepta_el_caso_valido`: 1 tarea y lote de 2; S con `\n` final; `commit_propio` citado; dos personas `[1001, 1002]`; `CHANGES_REQUESTED` vieja seguida de `APPROVED`.
- `t297_verificar_rechaza_cada_condicion_de_d4`: tabla de 22 filas (Bot, fuera de lista, web-flow, aprobada y luego cambios, dismissed, otro commit_id, byte cambiado en S, `\n\n` final, enlace a otro blob, sin o con dos `nonce=`, otra rama, base `develop`, titulo con otra mayuscula o espacio final, cuerpo cambiado, `renamed`, `citas_de_s` ajena, `submitted_at` igual al umbral, decision B1 posterior, lote con segunda tarea posterior, `submitted_at` ausente o `+00:00`), cada una con su variante exacta. Mutantes por cada condicion de D4 (lista en la tabla), mas tolerancia, umbral `min`, `>=` y devolver solo el primer aprobador.

**Criterio 2** («Commit canonico del enlace definido y probado (R295-N2)»): 2 nuevos.
- `tests_stdin::t297_plan_canonico_es_el_primer_commit_con_el_blob` (repo real: c0 raiz TASK-002 plan A; c1 TASK-001 plan A titulo «Uno»; c2 plan B; c3 vuelta a A titulo «Dos»; c4 otro fichero): `(c1, "Uno")` para A, `c2` para B, `None` para blob desconocido, `None` y sin `git log` para version no hex. Mutantes: sin `--reverse`; sin `-- <ruta>`; `-n1`; titulo de `referencia`; sin validacion hex.
- `t297_enlace_de_otro_commit_con_el_mismo_blob_no_vale`: linea de enlace exacta; S derivada con `c3` verificada con `c1` da `MensajeDistinto` (tambien con el titulo de c3). Mutante: enlace con `version`.

**Objetivo sin criterio propio** (reservas y marca): 1 nuevo, por encima del presupuesto porque el enunciado lo pide.
- `tests_stdin::t297_claves_de_confirmacion_reservadas_y_marca_ida_y_vuelta`: `trailer-invalido` con `clave=` para las tres claves y `CONFIRMACION-COMMIT`, sin `git commit-tree`; `Origen` sigue valido; `MarcaConfirmacion` ida y vuelta; `leer` da `None` con `Confirmacion: so`, `pr` 0 o no numerico, sha de 39. Mutantes: sin `CLAVES`; sin una de las tres; sin exigir `github`.

Regresiones: `d6a_exige_un_aprobador_distinto_de_todos_los_firmantes`, `t290_fijo_con_clave_reservada_no_se_firma`, `fijo_con_salto_de_linea_no_se_firma`, `estado-puertas` de `github.rs`, `presencia`, `carril` en `tests/`, `i18n::guarda`.

Verificacion: `tc2 verificar --perfil rapida`, clippy y fmt; mutantes con `cargo test -p tc2 --lib t297_`.

## Lo que necesita decision de una persona

Nada abierto: D1-D13 toman lo recomendado. D7 del ADR (P5) sigue pendiente de Carlos y no bloquea esta tarea.

## Troceo

### Parte a: criterio 1 y objetivo

`Aprobador` con `submitted_at`, el modulo (`derivar`, `verificar`, `Rechazo`, `MarcaConfirmacion`), reservas y sus tests.

### Parte b: criterio 2

`plan_canonico`, sus tests y la nota del ADR.

Motivo para no trocear: se pasa de 60 min por la verificacion completa (~50 min) y el cierre, fijos por entrega. El commit canonico es entrada de `derivar` y fija los bytes que compara `verificar`; partir anadiria otra verificacion, revision y cierre (~70 min) y retrasaria T-C y T-D, que Carlos necesita para aprobar desde el movil. Se aplica lo recomendado (no trocear), segun la instruccion vigente de Carlos de seguir en automatico con lo recomendado.
