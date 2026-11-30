# Informe de revision — TASK-086 (ronda 2)

- Commit revisado: 293ef754abad54cb3821124ec9803ba7c9be43a3 (codigo; la rama llega a ca790895 solo con la peticion de revision, sin cambios en crates)
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lote/primer_padre.rs:62 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/lib.rs (`base_de_leidas`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Reproduccion de los corregidos:

- IMP-1 `corregido`: con el mutante `revisadas.contains(..)` -> `true` en `primer_padre.rs:59`,
  `cargo test -p tc2 --locked --lib primer_padre` sale en rojo: `segundo_padre_no_revisado_es_ajeno`
  FAILED (3 passed, 1 failed). Restaurado con `git checkout --`; sin el mutante, 4 passed.
  El resto de tests de `lote::` (8 passed) en verde.
- MEN-1 `corregido` en el caso de la ronda 1 (el `tarea.md` cuyo ID lleva la rama no se entiende):
  `base_de_leidas_falla_cerrado` ok, y devuelve error en vez de caer a `develop`.
  Residuo (no bloquea, ver nota): si la `rama:` de la tarea ilegible no empieza por su ID
  (`feature/otra-rama` en `TASK-005`), `base_de_leidas` devuelve `Ok(None)` y se cae al prefijo.
  Reproducido con un test temporal en el clon (revertido despues): `RESULTADO=Ok(None)`.

sin hallazgos nuevos

Notas (no abren ronda, no van en la tabla):

- MEN-1 residual: la rama de una tarea la genera taskctl a partir de su ID, asi que el hueco solo
  aparece si alguien edita `rama:` a mano con un nombre sin el ID y ademas rompe el `base:`.
  Se puede cerrar con un criterio mas simple (cualquier `Err` de una tarea cuya `rama:` coincida
  con la pedida) cuando se toque el codigo; MENOR.
- MEN-2 (ronda 1, `aceptado` por el autor): motivo razonable. La barrera esencial (nunca `develop`
  ni `main`) sigue probada y `lote::integrar` exige la rama de la tarea en el sha revisado.
- Revisado sin problemas en el diff de la ronda: `rango` (MAX_TAREAS 100, sin desbordamiento al
  restar porque `desde <= hasta` se comprueba antes; sin asignacion antes del tope),
  `pedido_de` (`demasiadas-tareas` y `rango-invalido` son `motivo=` de uso, sin catalogo que
  falte), `rama_de_lote_valida` (`.`, `.lock` y `..` cubiertos), `RAMA_AJENA` (el texto coincide
  con la rama del lote sin diario), tests nuevos de `primer_padre` con repo git real.
- Ningun `unwrap`, `expect` ni `panic!` en las lineas anadidas. Sin `unsafe`. Sin `wasm_bindgen`
  en el diff (tc2 es nativo): el limite JS-WASM no aplica.

## Regla 4D

- Duplicacion: cumple. `base_de_leidas` y `base_de_rama` no se solapan (una sustituye a la otra);
  `rango` no repite lo de otros modulos.
- Desviacion: cumple. Sin cambios de firma publica ni de contrato.
- Diluvio: cumple. Funciones pequenas, sin trait nuevo.
- Disfraz: cumple. Los tests comparan el resultado con expectativa fija; el mutante de IMP-1 se
  pone en rojo.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estado/lectura.rs` y `crates/tc2/src/estado/tareas.rs`: para comprobar la forma
  de las rutas `Leida` (`<TASK-NNN>/tarea.md`) que usa `base_de_leidas` al partir por `/`.
- `crates/tc2/src/lote/mod.rs` (linea 57 `MAX_TAREAS`, y `orden`): para el tope de `rango` y el
  motivo de uso.
- Lectura de `tareas/03-en-revision/TASK-086/revision/peticion-revision-2-rust-wasm-reviewer.md`
  y del informe de ronda 1: parte del alcance.

## Reproduccion (resumen)

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-086-r2-rust`, rama
  `feature/task-086-f4-7-taskctl-lote-secuencia-de-tareas-si`, target propio dentro del clon.
- `cargo test -p tc2 --locked --lib lote::`: 8 passed.
- `cargo test -p tc2 --locked --lib primer_padre`: 4 passed.
- `cargo test -p tc2 --locked --lib base_de_leidas`: 1 passed.
- `cargo test -p tc2 --locked --lib en_curso_filtra_por_estado`: 1 passed.
- `cargo fmt --all -- --check`: sin diferencias.
- No ejecutada: suite completa, clippy y `--test lote` (la peticion trae la verificacion de la
  ronda; el E2E pesado no se pidio).

## Veredicto propuesto

aprobada. Ningun hallazgo IMPORTANTE o CRITICO nuevo. IMP-1 queda cubierto por un mutante que sale
en rojo; MEN-1 cubierto en su caso de ronda 1, con el residuo anotado como MENOR no bloqueante.

## Estado de los hallazgos (ronda 2)

- IMP-1: corregido en f3674e72 (`segundo_padre_no_revisado_es_ajeno`); el mutante `revisadas.contains(..)` -> `true` cae.
- MEN-1: corregido en f3674e72 (`base_de_leidas_falla_cerrado`). El residuo (una `rama:` editada a mano que no empieza por el ID de la tarea cae al prefijo) se acepta por el ciclo corto: taskctl genera la rama desde el ID; queda para TASK-087 junto a la reconciliacion.
