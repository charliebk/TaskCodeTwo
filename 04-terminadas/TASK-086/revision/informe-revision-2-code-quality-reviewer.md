# Informe de revision — TASK-086 (ronda 2)

- Commit revisado: 293ef754abad54cb3821124ec9803ba7c9be43a3
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lote/primer_padre.rs:58 y :70 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/lib.rs:371 (base_de_leidas) y crates/tc2/src/solape.rs:68 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

sin hallazgos nuevos

Reproduccion (clon en ca790895; `git diff 293ef754 ca790895 -- crates` vacio, es el mismo codigo):

- Suite: `cargo test -p tc2 --locked --lib` -> 520 passed, 0 failed, 2 ignored. `cargo test -p tc2 --locked --test solape` -> 16 passed, 0 failed.
- IMP-1 (guardas de procedencia de `primer_padre.rs`), un mutante por guarda, cada uno pone en rojo su test: trailer repetido (`&& !hechas...` -> `&& true`) -> `trailer_repetido_es_ajeno` FAILED; arbol del merge (`!= Some(*arbol)` -> `if false`) -> `arbol_distinto_del_merge_es_ajeno` FAILED; segundo padre (`revisadas.contains(...)` -> `true`) -> `segundo_padre_no_revisado_es_ajeno` FAILED. Restaurado con `git checkout`.
- IMP-1 (`manifiesto-cambiado` en `lote/mod.rs:262` e `interferida-rama` en `lote/mod.rs:417`, tests en `tests/lote.rs::nunca_integra_en_rojo_ni_sobre_ajeno`): NO verificado por ejecucion, el E2E `--test lote` quedo fuera del encargo. Lei el test y el codigo y las aserciones son las correctas, pero no he visto el mutante en rojo. Para cerrarlo: `cargo test -p tc2 --locked --test lote nunca_integra_en_rojo_ni_sobre_ajeno` con mutantes en esas dos lineas.
- IMP-2 (base en `en_curso`, `solape.rs:68`): mutante `t.base.clone()` -> `None::<String>` -> `solape::tests::en_curso_filtra_por_estado` FAILED. Restaurado.
- IMP-2 (base en `base_de_leidas`, origen de la base de `actualizar-rama` desde `lib.rs`): mutante `return Ok(t.base.clone())` -> `return Ok(None)` -> `tests::base_de_leidas_falla_cerrado` FAILED. Restaurado. La aserción E2E de `tests/lote.rs` (`base=origin/lote/noche`) no la he ejecutado (E2E excluido).
- IMP-2 (base en `calcular`, `solape.rs:244`): `tests/solape.rs::tarea_de_lote_se_compara_con_su_lote` pasa; no lo he mutado.
- MENORES de ronda 1 (no requeridos; comprobados de paso): `rango` con `demasiadas-tareas` y `rama_de_lote_valida` con los casos nuevos pasan en los tests unitarios. `RAMA_AJENA` (catalogo `lote.rs`, usado en `lote/mod.rs:286`) tiene texto correcto, pero ningun test lo provoca (igual que en ronda 1).

## Regla 4D

- Duplicacion: cumple. `base_de_leidas` extrae la busqueda que estaba inline en `base_de_la_rama_actual`; no duplica nada.
- Desviacion: cumple. El diff de correcciones solo toca lo que pedian IMP-1, IMP-2 y MENORES.
- Diluvio: cumple.
- Disfraz: cumple. Las aserciones nuevas comparan valores concretos (`Ok(Some("lote/noche"))`, `Err(sha)`, `motivo=...`), y los tres mutantes probados en `primer_padre` y los dos de `solape`/`base_de_leidas` las ponen en rojo.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/lote/mod.rs` (tramos 85-130, 250-275, 400-425), `crates/tc2/src/solape.rs` (236-252, grep de `base`), `crates/tc2/src/lote/primer_padre.rs` (20-80): codigo de las lineas que cita el hallazgo. El fichero entero no se leyo.
- `crates/tc2/src/lib.rs` y `crates/tc2/tests/lote.rs`: solo sus hunks de `git diff c31ec7a2..ca790895`; no se leyo el fichero completo.
- `tareas/03-en-revision/TASK-086/revision/informe-revision-1-code-quality-reviewer.md` y `peticion-revision-2-code-quality-reviewer.md`: leidos para el alcance de la ronda.
- Ningun `tarea.md` ni `planificacion/` leido: no hizo falta para verificar las correcciones.

## Veredicto propuesto

aprobada. No hay hallazgos nuevos CRITICO ni IMPORTANTE, y no he encontrado ningun caso que la correccion rompa. IMP-1 e IMP-2 estan corregidos y sus tests unitarios se ponen en rojo con sus mutantes. Quedan sin ejecutar, por encargo, las aserciones E2E de `tests/lote.rs` (`manifiesto-cambiado`, `interferida-rama` y `base=origin/lote/noche` en `actualizar-rama`): si la persona quiere cerrarlas sin reserva, debe correr `cargo test -p tc2 --locked --test lote` con sus mutantes. Por si solo no justifica cambios-solicitados.

## Estado de los hallazgos (ronda 2)

- Los hallazgos de la ronda 1 quedan corregidos o aceptados (ver la tabla). Los mutantes de `manifiesto-cambiado` (lote/mod.rs:262) e `interferida-rama` (:417) contra `tests/lote.rs::nunca_integra_en_rojo_ni_sobre_ajeno` los ejecuto en rojo el agente de correccion (f3674e72, 13 mutantes); esta ronda los verifico por lectura. Sin hallazgos nuevos.
