# Informe de revision — TASK-086 (ronda 1)

- Commit revisado: c31ec7a2fcd1f00135adbbca9dbe8f78247e069d
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lote/primer_padre.rs:62 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/lib.rs:555 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/plataforma/operaciones.rs:147 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — la guarda «segundo padre = sha revisado» de `primer_padre::integradas` no tiene test que la proteja

La comprobacion del primer padre exige, por cada commit de `lote/<nombre>`: merge, primer padre
el anterior, trailer `Tarea:` de una tarea del lote (una vez), **segundo padre el sha que el
diario anoto para ella** y arbol igual al de `git merge-tree`. Es la defensa de D3a/F1-16 frente
a un commit ajeno con trailer falsificado.

Reproduccion (mutante propio): en `primer_padre.rs` se sustituye
`&& revisadas.contains(&(tarea, *segundo))` por `&& true` (se acepta cualquier segundo padre).
`cargo test -p tc2 --locked --test lote` sigue en verde (3 passed). La mutacion sobrevive: ningun
test construye un merge con trailer `Tarea:` correcto, primer padre correcto y arbol correcto
pero cuyo segundo padre no sea el sha revisado (p. ej. un merge local de una rama no revisada).
`nunca_integra_en_rojo_ni_sobre_ajeno` solo cubre otros ajenos. Es el caso que la guarda existe
para parar y hoy quedaria sin red ante una regresion. Correccion: un caso de prueba (en
`tests/lote.rs` o unitario) con ese merge, que espere `lote-con-commits-ajenos`.

(El codigo de la guarda es correcto; el hallazgo es de cobertura, por eso no es CRITICO.)

### MEN-1 — `base_de_la_rama_actual` falla abierto si el `tarea.md` de la tarea es ilegible

En `lib.rs`, `find_map` ignora los documentos que no se leen (`_ => None`). Si el `tarea.md` de
la tarea de la rama no se entiende (p. ej. `base:` con un valor que no es `lote/<nombre>`, que
`leer` rechaza), la base cae al prefijo (`origin/develop`) y `actualizar-rama` mergea `develop`
en la rama de una tarea de lote y la publica. El resto del diff falla cerrado ante un error de
lectura; aqui no. No lo he ejecutado (sin fixture a mano): es lectura de codigo, la ruta es
`estado::tareas` -> `Leida = (ruta, Result<Documento, ErrorTarea>)` -> `_ => None`. Correccion:
si la tarea con esa `rama:` esta en una ruta ilegible o la lectura falla, devolver error en vez
de la base por defecto (o al menos ignorar solo los `Ok` de otras ramas).

### MEN-2 — `integrar_en_lote` solo exige «alguna» rama `lote/*`, no la del lote en curso

`base_de_lote` valida la forma `lote/<nombre>` de la base del PR, no que sea `lote/<nombre>` del
lote que se esta ejecutando (el trait no recibe el nombre). La barrera esencial (nunca develop
ni main) esta probada: el mutante que quita la comprobacion en `github.rs` pone en rojo
`integrar_en_lote_solo_contra_lote_y_con_sha`. El hueco solo importa si un PR de la tarea se
retargeta a otro lote; `lote::integrar` ademas exige que la rama de la tarea en `origin` este en
el sha revisado. No se corrige necesariamente; queda documentado. Documentado tambien por el
autor: el corte entre el merge y la escritura de `integrada` deja el lote parado en
`lote-con-commits-ajenos` (falla cerrado; reconciliacion en TASK-087).

## Alcance

Ficheros del diff que casan con los patrones: los `.rs` de la peticion (`lote/*`, `auto/*`,
`carril.rs`, `git/*`, `plataforma/*`, `tarea/*`, `lib.rs`, catalogos i18n y tests). Sin cambios
de firma exportada con `#[wasm_bindgen]` (el crate `tc2` es nativo, sin limite JS-WASM), sin
`unsafe` nuevo.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-086-r1-rust`, rama
  `feature/task-086-f4-7-taskctl-lote-secuencia-de-tareas-si` (HEAD 111c315c), target propio.
- `cargo test -p tc2 --locked --test lote`: 3 passed (180 s).
- `cargo test -p tc2 --locked --lib lote::`: 4 passed.
- Adaptadores: `cargo test -p tc2 --locked --test plataforma --test plataforma_gitlab integrar`:
  `integrar_en_lote_solo_contra_lote_y_con_sha` ok en GitHub y en GitLab.
- No he repetido la suite completa ni fmt/clippy: la peticion trae la verificacion de la ronda.
- Mutante 1 (`if tarea.is_some()` -> `if false && tarea.is_some()` en `github.rs::merge_con`):
  el test de adaptador falla (mutante muerto). Restaurado con `git checkout --` y `touch`.
- Mutante 2 (`primer_padre.rs`, quitar `revisadas.contains(..)`): `--test lote` verde, mutante
  vivo (IMP-1). Restaurado igual.

## Revisado sin hallazgos

- `integrar_en_lote` (GitHub y GitLab): sha completo y ID validados antes de llamar; estado del
  PR leido antes; base `lote/<nombre>` comprobada antes de escribir; CAS por sha del head; merge
  `merge_method=merge` / `squash=false`, con trailer `Tarea:`; develop y main rechazados.
- `lote::integrar`: la rama de la tarea en `origin` tiene que estar en el sha revisado, y todo
  fallo de git o de plataforma para sin integrar (`unwrap_or_default` da `origin/` y falla
  cerrado).
- `comprobar_primer_padre` (`primer_padre::integradas`): una sola vez por tarea, trailer unico
  (dos trailers dan `A,B` y se rechaza), numero de padres, arbol de `git merge-tree`; sin diario
  con rama creada para (`rama-de-lote-ajena`); manifiesto cambiado para.
- Clave `base:`: solo `lote/<nombre>` (minusculas, cifras, `-_.`, <=64, sin `..`, sin `/`),
  validada al leer `tarea.md`; sin ruta de entrada para `develop`/`main`. Un nombre que acabe en
  `.lock` o `.` pasa la validacion y lo rechaza git al publicar (falla cerrado).
- `--nombre`: validado antes de formar `lotes/<nombre>.yml` y la rama.
- Guarda de credencial de la persona en `orden_lote`; modo `automatico` solo en lote.
- Diario: YAML estricto con `deny_unknown_fields`, ilegible para, CAS del nombre.
- Panics: sin `unwrap`/`expect`/indexado sobre entrada en el codigo nuevo.

## Regla 4D

- Duplicacion: cumple. De los 18 avisos, todos son nombres genericos (`nuevo`, `leer`, `texto`,
  `json`, `nombre`, `aplicar`...) o implementaciones de trait; `merge_con` de GitHub y GitLab
  son adaptadores de proveedor distintos (y unifican `merge_pr` y `integrar_en_lote`, sin
  copiar); `integradas` de `diario.rs` (lee eventos) y de `primer_padre.rs` (lee Git) no hacen
  lo mismo; `Paso`/`paso` y `Anotar`/`anotar` son tipo y funcion que lo usa. `base_de_rama` se
  sustituye por `tarea::base_de` (sitio unico), no se duplica.
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: cumple (IMP-1 es una red que falta, no un test que finja).

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estado/tareas.rs` (firma de `estado::tareas`/`Leida`): para MEN-1, comprobar
  que los `tarea.md` ilegibles vuelven como `Err` y no se omiten.
- `crates/tc2/src/tarea/modelo.rs` (ya en el diff como `tarea/modelo.rs`) y
  `crates/tc2/tests/plataforma.rs` / `plataforma_gitlab.rs`: dentro del contexto.

## Veredicto propuesto

cambios-solicitados. IMP-1 es IMPORTANTE (la guarda de seguridad del lote queda sin test:
la mutacion sobrevive); es una correccion pequena (un caso de prueba). Si el coordinador
prefiere el ciclo corto, la alternativa defendible es aprobada-con-correcciones con IMP-1
corregido en la misma ronda; MEN-1 y MEN-2 pueden aceptarse.

## Estado de los hallazgos (ronda 1)

- IMP-1: corregido. Tests unitarios con un repo git real en `lote/primer_padre.rs` (`segundo_padre_no_revisado_es_ajeno`, `trailer_repetido_es_ajeno`, `arbol_distinto_del_merge_es_ajeno`, mas el camino bueno `dos_merges_del_lote`); el mutante `revisadas.contains(..)` -> `true` sale en rojo.
- MEN-1: corregido. `base_de_la_rama_actual` usa `base_de_leidas`, que da `rechazada motivo=tarea-ilegible` si el `tarea.md` de la tarea cuyo ID lleva la rama no se entiende (no cae a `develop`); test `tests::base_de_leidas_falla_cerrado` (mutante sin el `Err` en rojo).
- MEN-2: aceptado. El trait `integrar_en_lote(pr, sha, tarea)` no lleva la base del lote; exigirla obliga a cambiar la firma en el trait, GitHub, GitLab y los dobles, o a que el adaptador lea la rama de estado: no es trivial. La barrera esencial (nunca `develop` ni `main`) esta probada y `lote::integrar` exige ademas la rama de la tarea en el sha revisado.
