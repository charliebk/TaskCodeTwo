# Informe de revision — TASK-086 (ronda 1)

- Commit revisado: c31ec7a2fcd1f00135adbbca9dbe8f78247e069d
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lote/primer_padre.rs:58 y :70, crates/tc2/src/lote/mod.rs:262 y :417 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/lib.rs:371 (base_de_la_rama_actual) y crates/tc2/src/solape.rs:244 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/tarea/modelo.rs:79 (rama_de_lote_valida) | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/lote/mod.rs:277 y crates/tc2/src/i18n/catalogo/lote.rs (AJENOS) | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/lote/mod.rs:88 y :110 | implementacion |
| MEN-4 | MENOR | aceptado | crates/tc2/src/toma/operacion.rs:200 | plan |

### IMP-1 — Las guardas de procedencia de D5a no tienen ningun test que se ponga rojo al quitarlas

Cuatro comprobaciones nuevas, todas del criterio «nunca se integra sobre algo ajeno», no las ejerce ningun test:

- `primer_padre.rs:70`: el arbol del merge tiene que ser el de `git merge-tree` de sus dos padres.
- `primer_padre.rs:58`: el trailer `Tarea:` solo una vez (`!hechas.iter().any(..)`).
- `lote/mod.rs:417`: `interferida-rama` (la rama de la tarea en `origin` sigue en el `sha` revisado).
- `lote/mod.rs:262`: `manifiesto-cambiado`.

Reproduccion (mutante propio, en mi clon): las cuatro lineas neutralizadas a la vez (`!= Some(*arbol)` -> `== Some("x")`, `!hechas...` -> `true`, `remota != Some(sha)` -> `false`, `d.tareas != self.plan.orden` -> `false`) y `cargo test -p tc2 --locked --test lote`: `3 passed; 0 failed` (162 s). Sobrevive. El Resultado de la tarea declara «10 de 10 en rojo», pero ninguno de los 10 mutantes toca estas guardas; el unico test de «ajeno» (`nunca_integra_en_rojo_ni_sobre_ajeno`) mete un commit de un solo padre, que cae en la comprobacion de dos padres, mas basta que cualquiera de las otras cuatro falle para no enterarse. Lo mismo para `interferida-cas`, `rama-de-lote-ajena` y `lote-ya-existe` (sin test de integracion que los provoque; no mutados).

Correccion sugerida: un test (en `tests/lote.rs` o unitario con repo git real) por guarda: merge con segundo padre distinto del `sha` del diario, merge con arbol distinto (merge «malo» con un cambio extra), mismo trailer dos veces, empujar a la rama de la tarea tras `review` y antes de integrar, y cambiar la lista de tareas del plan entre dos llamadas.

### IMP-2 — La base de una tarea de lote en `actualizar-rama` y en el solape no la prueba ningun test

`base_de_la_rama_actual` (lib.rs, nueva, lee la rama de estado para dar la base de la rama actual) y la base por tarea del solape (`solape.rs:244`) son la mitad de «la base vive en la tarea» (D2a) que usa un agente en el dia a dia: sin ellas, `actualizar-rama` de una tarea de lote mergearia `origin/develop` en una rama que sale de `origin/lote/<n>`.

Reproduccion (mutante propio): en `lib.rs:371` `t.base.clone()` -> `None::<String>` (la base siempre sale del prefijo) y `cargo test -p tc2 --locked --test git_binario --test git_conflicto`: `2 passed` y `2 passed`, sobrevive. No hay ningun test de `actualizar-rama` con una tarea con `base:` (solo el camino sin rama de estado, `git_binario.rs`). El mutante analogo en `solape.rs:244` (`base_de(t.base..)` -> `"develop"`) lo lance con `--test solape --test toma` pero mi ejecucion se corto (maquina cargada) y no lo doy por verificado: lo mas probable es que tambien sobreviva, porque `tests/solape.rs` solo pone `base: None`.

Correccion sugerida: un test que de a `actualizar-rama` (como proceso, como `git_binario.rs`) una tarea con `base: "lote/x"` y compruebe `base=origin/lote/x` en la linea; y uno de solape con una tarea de lote.

### MEN-1 — `rama_de_lote_valida` admite nombres que git rechaza

Acepta `lote/a.` y `lote/x.lock`, y `git check-ref-format refs/heads/lote/a.` / `.../x.lock` los da por invalidos (comprobado). `--nombre x.lock` pasa `pedido_de`, `crear_rama` escribe el diario (`lotes/x.lock.yml`, reserva el nombre) y despues `publicar` falla con `push`: queda un diario huerfano y el nombre reservado. Es de borde, pero el fallo llega despues de escribir estado. Correccion: rechazar en `rama_de_lote_valida` el final `.` y el sufijo `.lock`.

### MEN-2 — `rama-de-lote-ajena` usa el mensaje de `lote-con-commits-ajenos`

`mod.rs:277` (`None if rama_creada`) para con el texto `AJENOS`, que habla de «un commit que no es un merge del lote (commit=)», y no pone `commit=`. El caso real es otro (la rama `lote/<n>` ya existia sin diario). Mensaje que dice algo distinto de lo que paso; texto propio.

### MEN-3 — `demasiadas-tareas` inalcanzable por rango

`rango()` devuelve `None` si el rango pasa de 100, asi que `TASK-001..TASK-300` sale `rango-invalido` (comprobado a mano) y `demasiadas-tareas` solo sale por lista. Cosmetico: el motivo no dice lo que esta mal.

### MEN-4 — `start` lee `lote::diario` (la pregunta del encargo)

`toma/operacion.rs:200` llama a `crate::lote::diario::integradas_en`. Veredicto: la desviacion esta justificada y bien acotada, no es una dependencia al reves peligrosa. Sin ella la segunda tarea con dependencia dentro del lote no arranca (la primera sigue `en-revision`, no `terminada`); el criterio 1 (TASK-004 depende de TASK-002) lo exige. `diario.rs` es una hoja (solo usa `estado`, `tarea`, `i18n`) y para tareas sin `base:` devuelve vacio sin leer nada (`integradas_en(.., None)`), asi que las tareas normales no cambian de comportamiento ni de coste. Reparo menor: el modulo bajo (`toma`) conoce el formato del modulo alto (`lote`) y, para una tarea con `base:`, un diario ilegible hace fallar `start` con `diario-ilegible`; la dependencia se confia al diario sin cruzarla con Git (eso lo hace `lote` con `primer_padre`, no `start`). Mas limpio seria que el cumplimiento viviera en la propia tarea (por ejemplo, una marca escrita por `Anotar` al integrar) o que `integradas_en` estuviera en `estado`/`tarea`. Se acepta como esta.

## Comprobaciones pedidas

- **Criterios de aceptacion.** Reproducidos: `cargo test -p tc2 --locked --test lote` 3 passed (181 s) con git real y dobles de plataforma/agente/revisor: 5 tareas con una dependencia terminan en `etapa=final ... pr=6`, 5 merges con trailer en el primer padre, un solo PR contra `develop`, repetir da `etapa=fin`; en rojo hasta el tope para sin integrar (con `modo_flujo: manual` tratado como automatico); un commit ajeno para con `lote-con-commits-ajenos` sin PR final. Lo que el Resultado declara como no verificado (modelo y plataforma reales, `merge-tree` frente al merge de la plataforma) sigue siendolo; lo declara honestamente. Las guardas de IMP-1 no estan cubiertas, de ahi el hallazgo.
- **Migracion de la base y tareas normales.** Sin regresion: `base_de(None, rama)` devuelve `develop` o `main` (hotfix) igual que `base_de_rama`; `revision` mantiene `carril-no-soportado` para `main`; `tarea.md` solo escribe `base:` si hay valor (ida y vuelta probada en `base_de_la_tarea`); `integradas_en` sin base no lee. Ejecutado en verde: `--lib` 515 (2 ignorados), `auto` 5, `ciclo` 15, `git_casos_limite` 7, `git_ciclo` 2, `git_conflicto` 2, `revision` 7, `solape` 15, `tarea` 9 (1 ignorado), `toma` 14, `lote` 3. Unico punto nuevo para tareas normales: `actualizar-rama` ahora lee la rama de estado (`base_de_la_rama_actual`) y falla cerrado si no puede; el caso sin rama de estado cae al prefijo y esta probado, el caso con rama de estado ilegible no.
- **Entrada real.** `tc2 lote` a mano con argumentos invalidos: sin args / sin `--nombre` -> `uso motivo=sin-nombre` (2); `--nombre n` -> `sin-tareas`; `TASK-002..TASK-001` y `TASK-1..TASK-0003` y `TASK-001..TASK-300` -> `rango-invalido`; `TASK-001 TASK-001` -> `id-repetido`; `--nombre A` -> `nombre-invalido`; `--nombre` sin valor -> `sin-nombre`; fuera de un repo -> `rechazada motivo=no-es-repo` (3); con `TC2_TOKEN_PERSONA` -> `rechazada motivo=credencial-de-persona` (3). Todo coherente (MEN-3 aparte).
- **Segunda mirada de seguridad.** `--nombre` y los IDs se validan antes de llegar a rutas (`lotes/<n>.yml`) o refspecs (sin `/`, `..` ni mayusculas); el diario se lee con el YAML estricto y falla cerrado; `integrar-en-lote` lee la base del PR antes de escribir y hace CAS del `sha`.

## Regla 4D

- Duplicacion: cumple. De los 18 avisos de la peticion ninguno es duplicacion real. `merge_con` de `github.rs`/`gitlab.rs` es un refactor que unifica el cuerpo antes repetido de `merge-pr`/`integrar-en-lote` dentro de cada adaptador (API distinta; lo compartido, `base_de_lote`, `mensaje_integracion` y `entrada_integrar`, esta en `operaciones.rs`); `integrar_en_lote` es el metodo del trait y sus dos implementaciones; `toma::base_de` envuelve `tarea::base_de` para el tag de hotfix, no la repite; `auto::paso`, `lote::paso`/`Paso` y `TrasAuto`/`tras_auto` son cosas distintas (paso de `auto`, adaptador y tipo); `integradas` (diario, primer padre) e `integradas_en` leen cosas distintas (eventos del diario, commits de Git, diario de la base). Los «por cuerpo» al 100 % (`diff_tarea`, `Diario`, `args`...) son estructuras o cuerpos triviales sin relacion. La busqueda de helpers ya existentes no encontro ninguno reimplementado (`planificar` reutiliza `grafo::orden_de_trabajo`).
- Desviacion: cumple. El diff toca solo lo que el plan migra (`base_de_rama`/`BASE` -> `tarea::base_de`); `config::BASE` queda, justificado en el Resultado. La desviacion `integrar_en_lote(pr, sha, tarea)` y la de `start` leyendo el diario estan declaradas y justificadas (MEN-4).
- Diluvio: cumple. Sin capas ni abstracciones gratuitas: `Lote` es un contexto de una llamada, `paso`/`planificar`/`primer_padre` son funciones puras o de un solo cometido.
- Disfraz: IMP-1 e IMP-2. El Resultado dice «10 de 10 mutantes en rojo» y «nunca se integra sobre algo ajeno» como cubierto, pero cuatro guardas de esa garantia y la base en `actualizar-rama`/solape pasan en verde cuando se quitan.

## Lecturas fuera del contexto permitido

- crates/tc2/src/lote/*.rs, plataforma/{github,gitlab,mod,operaciones}.rs, tarea/modelo.rs, toma/*, solape.rs, carril.rs, auto/*, revision/mod.rs, lib.rs y tests/lote.rs: el diff de codigo estaba excluido de la peticion (solo traia el ADR y la skill) y es lo que hay que reproducir; los leo con `git diff origin/develop..HEAD` en mi clon.
- Fixture de tests/comun y `plugin` no leidos mas alla de lo anterior.

## Veredicto propuesto

aprobada-con-correcciones. Los dos IMPORTANTE (IMP-1, IMP-2) son tests que faltan sobre protecciones que existen y funcionan en el camino probado; no he demostrado un comportamiento incorrecto en un caso real, y el cumplimiento de los criterios de aceptacion y la migracion no rompen a las tareas normales, asi que no justifican cambios-solicitados por si solos. Si la persona prefiere cerrar la red de regresion antes de integrar (las guardas de D5a son lo que sostiene «nunca se integra sobre algo ajeno»), el veredicto es cambios-solicitados hasta que IMP-1 tenga sus mutantes en rojo.

## Estado de los hallazgos (ronda 1)

- IMP-1: corregido. Segundo padre, trailer una vez y arbol de `git merge-tree`: tests unitarios con repo git real en `lote/primer_padre.rs`; `manifiesto-cambiado` e `interferida-rama`: `tests/lote.rs::nunca_integra_en_rojo_ni_sobre_ajeno` (lote de dos; otra lista de tareas tras integrar la primera, y un empuje a la rama de TASK-002 tras su revision en verde con la plataforma doble). Los cinco mutantes, cada uno por separado, en rojo.
- IMP-2: corregido. `actualizar-rama` por el binario en el worktree de TASK-005 al final de `lote_de_cinco_termina_con_un_pr` (`base=origin/lote/noche`) y `tests::base_de_leidas_falla_cerrado`; solape: `tests/solape.rs::tarea_de_lote_se_compara_con_su_lote` (`calcular` frente a `origin/lote/x`) y `solape::tests::en_curso_filtra_por_estado` (la `base:` pasa a `EnCurso`). Mutantes `t.base` -> `None` en `lib.rs`, en `en_curso` y en `calcular` en rojo.
- MEN-1: corregido. `rama_de_lote_valida` rechaza acabar en `.` o en `.lock` (`..`, `@{` y componentes con `.` inicial ya no pasaban); casos en `tarea::modelo::tests::base_de_la_tarea`, mutantes en rojo.
- MEN-2: corregido. Mensaje propio `RAMA_AJENA` en el catalogo `lote` para `rama-de-lote-ajena`.
- MEN-3: corregido. `rango` devuelve el motivo: un rango de mas de 100 da `demasiadas-tareas` sin crear la lista; caso `TASK-001..TASK-300` en `pedido_y_guarda_de_persona` (mutante en rojo).
- MEN-4: aceptado. Desviacion justificada por el propio revisor: sin ella la tarea dependiente no arranca dentro del lote; `diario.rs` es una hoja y sin `base:` no lee nada.
