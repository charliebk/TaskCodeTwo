# Informe de revision — TASK-054b (ronda 1)

- Commit revisado: 55e47d61e08c9e77fa9e514ea4be9d6ad3a78f8d
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/terminar.rs:1 | implementacion |
| MEN-1 | MENOR | aceptado | crates/tc2/src/terminar/mod.rs:142 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/terminar/mod.rs:455 | plan |
| MEN-3 | MENOR | aceptado | crates/tc2/src/terminar/mod.rs:46 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — Ningun test cubre `sin-pr` ni la guarda `es_ancestro` en negativo (mutante vivo)

El plan (T5b) declara la mutacion «quitar `es_ancestro`» como detectada, pero
`finish_con_el_merge_ya_hecho_termina_sin_mergear` solo ejerce la rama
positiva (rama ya en `develop`). Nadie prueba «sin PR abierto y rama NO
integrada -> `rechazada motivo=sin-pr`, tarea sigue `en-revision`». Es el
unico camino que lleva a `terminada` sin `merge_pr`, es decir, la salvaguarda
de RR-06 en el camino de convergencia.

Reproduccion (clon propio, `cargo test -p tc2 --test terminar`, 5 en verde):
sustituir en `terminar/mod.rs` la condicion de `es_ancestro` por una que lo
evalua y siempre da verdadero: los 5 tests siguen en verde. Con ese mutante,
una rama sin PR y sin integrar se marca `terminada` sin merge. El codigo
actual es correcto; falta la red. Correccion: un test con `en_revision`,
`Apuntes::default()` (sin PR) y sin merge en el remoto: espera `Rechazada`,
`motivo=sin-pr`, estado `en-revision`, rama de estado intacta.

### MEN-1 — `puertas-sin-origen` sin test y con la causa tragada

`integrar` encadena `config::de_base(..).ok()`, `.and_then(|c| c.plataforma)`
y `modelo_de_base(..).ok()`: config ilegible, sin seccion `plataforma`, sin
`revisor_id` y un check sin origen salen con el mismo `puertas-sin-origen` y
un texto generico; se pierde la causa (el `Err(Vec<&str>)` con los checks sin
origen se descarta). No pasa por `merge_pr` en ningun caso (falla cerrado,
correcto), asi que no es peligroso, pero el mensaje no orienta. Ademas ningun
test lo ejerce: cambiar el motivo a otra cadena deja los 5 tests en verde
(mutante vivo). Sugerido: un test «config sin plataforma -> rechazada
puertas-sin-origen, sin conectar» (con `Nada` como plataforma).

### MEN-2 — El PR se elige solo por rama; no se comprueba su base

`prs_abiertos` solo da `rama`, `sha` y `borrador`. `GitHub::merge_pr` llama a
`merge_con` con `lote=None` y no comprueba la base (solo `integrar_en_lote`
lo hace con `base_de_lote`). Si un PR de la rama se reapunto a mano a otra
base, `finish` evaluaria el modelo de `develop` y mergearia en la base real
del PR. Caso de borde (`review` abre el PR contra la base de la tarea), no
reproducido de extremo a extremo porque `PrAbierto` no lleva base. A tarea
aparte (ampliar `PrAbierto` o `merge_pr`).

### MEN-3 — Duplicacion del parseo de argumentos de `orden`

Ver `## Regla 4D`: decision tomada, MENOR y tarea aparte.

## Alcance

Ficheros del diff que casan: `ciclo/mod.rs`, `ciclo/operacion.rs`,
`i18n/catalogo/{mod,terminar}.rs`, `lib.rs`, `plataforma/puertas.rs`,
`revision/mod.rs`, `terminar/mod.rs` y los tres de `tests/`. No hay
`#[wasm_bindgen]`, ni cambios de firma exportada del limite JS-WASM, ni
`Cargo.toml`/`Cargo.lock` en el diff: el limite JS-WASM no aplica.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-054b-r1`, rama de la
  tarea (HEAD cb6d48f5), `CARGO_TARGET_DIR` propio. No se repitio la
  verificacion rapida (en verde segun la peticion); no se compilo para wasm32.
- `cargo test -p tc2 --test terminar`: 5 en verde. `--test revision`: 7 en
  verde. `--lib -- puertas:: ciclo:: revision::`: 35 en verde.
- Mutantes sobre `terminar/mod.rs` (solo en el clon):
  - M1 quitar el corte `puertas.resultado != Ok`: 2 tests rojos (T1, T2). Detectado.
  - M3 `merge_pr` con un sha distinto del evaluado: rojo (T4). Detectado.
  - M6 `estado_puertas` con `Rol::Agente`: rojo (T1b). Detectado.
  - M7 quitar el atajo «ya terminada» (`!cambios.is_empty()` a `true`): rojo (T5). Detectado.
  - M4 `es_ancestro` siempre verdadero: 5 en verde. SOBREVIVE (IMP-1).
  - M5 cambiar los motivos `sin-pr` y `puertas-sin-origen`: 5 en verde. SOBREVIVE (IMP-1, MEN-1).
- Clon y target borrados al terminar.

## Revisado sin hallazgos

- Correccion: el unico camino a `merge_pr` pasa por `estado_puertas`, y solo
  `Resultado::Ok` sigue (`rechazada`, `esperando`, `error` y cualquier otro
  salen sin merge ni escritura). El `sha` que se mergea es el del PR listado
  y la plataforma lo compara con el head (`mismo_head`).
- Convergencia por `es_ancestro`: marca `terminada` sin PR solo si la punta de
  `origin/<rama>` ya esta en `origin/<base>`. Una rama sin commits propios
  (punta ya ancestra de `develop`) acabaria `terminada` sin merge, pero no hay
  nada que integrar y no es alcanzable por el ciclo normal (`review` exige PR,
  que GitHub no abre sin diferencias); rama borrada en el remoto o fallo de
  git salen como error propagado, no como exito. Un merge por squash no
  converge (sale `sin-pr`), pero `merge_pr` usa `merge_method: merge`.
- Sin plataforma en la config: `rechazada puertas-sin-origen` antes de
  conectar, sin merge (ver MEN-1 solo por el test y el texto).
- Orden merge, estado, worktree, `develop`: un fallo de escritura de estado
  tras el merge es recuperable repitiendo (convergencia). `develop`
  desactualizado se informa (`develop=no-actualizado develop-motivo=`), no se
  traga.
- `modelo_de_base` por objetivo y no por nombre (MEN-1 de 054a): test unitario
  correcto con bases que se llaman como una puerta sin checks.
- `rama_y_base`: la salida de `review` no cambia (`tests/revision.rs` en verde).
- Sin `unwrap`/`expect`/`panic!` en codigo nuevo no-test.

## Regla 4D

- Duplicacion: MEN-3. El candidato `orden` de `terminar` ~ `auto` 100 % /
  `revision` 95 % es el patron `[id] => ..., [_] => id-invalido, [] => sin-id,
  _ => argumentos-de-mas`, que ya estaba repetido antes de esta tarea en
  `review`, `auto`, `toma` y `ciclo`. No es IMPORTANTE para esta tarea: son
  cuatro brazos de un `match` con un texto de uso y una funcion destino
  distintos por orden, sin divergencia de comportamiento entre copias; y la
  tarea si reutiliza lo duplicable (`rama_y_base` extraida de `review`,
  `con_worktree`, `modelo_de_base`). Unificarlo toca cinco ordenes ajenas:
  tarea aparte de limpieza (p. ej. un `orden_de_un_id(args, uso, destino)`
  comun). `terminar_en` ~ `review_en` 88 % son dos lineas de `como_orden`, no
  duplicacion real; `integrar` ~ `integrar` de `lote` solo comparte nombre.
- Desviacion: cumple. El orden de pasos difiere del ADR F1-3 punto 2, decidido
  por una persona y anotado en el plan.
- Diluvio: cumple.
- Disfraz: IMP-1 (los tests no detectan la guarda de `sin-pr` y `es_ancestro`
  en negativo; el resto de tests si prueban, comprobado por mutacion).

## Lecturas fuera del contexto permitido

- `crates/tc2/src/plataforma/github.rs` (`merge_pr`, `merge_con`,
  `estado_puertas`), `plataforma/mod.rs` (`PrAbierto`, trait `Plataforma`),
  `git/mod.rs` (`es_ancestro`) y grep de `argumentos-de-mas` en
  `crates/tc2/src`: comprobar que hace `merge_pr` con la base y el sha, el
  codigo de salida de `es_ancestro` y juzgar el candidato de duplicacion.

Veredicto propuesto: aprobada-con-correcciones (IMP-1: anadir el test negativo de `sin-pr`; MEN-1 a MEN-3 aceptables o a tarea aparte).

## Correcciones y decisiones (orquestador)

- IMP-1: corregido en 984a65f7 (test `finish_sin_pr_ni_merge_o_sin_origen_rechaza_sin_escribir`: sin PR y rama sin integrar sale `rechazada motivo=sin-pr` sin escribir); mutante `es_ancestro || true` en rojo.
- MEN-1: aceptado. El mismo test cubre ahora `puertas-sin-origen` sin conectar (mutante del motivo en rojo), pero las causas (config ilegible, sin plataforma, sin revisor) siguen saliendo con el mismo motivo; falla cerrado. Se deja asi por ciclo corto.
- MEN-2: aceptado, a tarea aparte (comprobar la base del PR antes de `merge_pr`).
- MEN-3: aceptado, a tarea aparte (helper comun para el parseo de las ordenes de una tarea en review, auto, toma, ciclo y finish).
