# Plan — TASK-174: tc2 finish comprueba la base del PR

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 45 min (de la rama abierta al cierre con merge; senales: 4 ficheros de codigo, `plataforma/mod.rs`, `operaciones.rs`, `github.rs`, `gitlab.rs`, mas `terminar/mod.rs` y el catalogo; 2 criterios; una capa)

`terminar::integrar_pr` (lo comun de `finish` y `release`) elige hoy el PR
abierto solo por la rama de origen. Se anade la base:

- `PrAbierto` y `PrLeido` ganan `base: String`: en GitHub `base.ref` de la
  lista (ya se deserializa en `PrListaApi`), en GitLab `target_branch`
  (campo nuevo en `MrListaApi`; las respuestas de la API y los fixtures lo
  traen).
- En `integrar_pr`: de los PR abiertos de la rama, el que tenga base igual a
  la de la tarea. Si hay PR de la rama pero ninguno contra esa base:
  `rechazada motivo=base-distinta` con `rama=`, `pr=`, `base=` (la esperada)
  y `base-pr=` (la del PR), sin pedir puertas ni merge. Sin PR de la rama,
  lo de hoy (`sin_pr`).
- Los constructores de `PrAbierto` en los tests ganan `base`.

## Reutilizacion (Regla 4D)

- Se reutiliza: `prs_abiertos` de los dos adaptadores y su paso comun
  `operaciones::prs_abiertos`, `Fallo::rechazada`/`informe`, el doble
  `Apuntes` de `tests/comun/plataforma.rs` y los fixtures de `terminar.rs`.
- Se crea: el campo `base` y el texto `BASE_DISTINTA` del catalogo. No hay
  otra comprobacion de base de PR que reutilizar en `finish` (la de
  `base_de_lote` es del lote y compara con `lote/*`).

## Riesgos aceptados y que los contiene

- `prs-abiertos` (la orden) no muestra la base: no cambia su salida.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 y C2 (PR contra otra base no se mergea; un test cubre el rechazo): 1
  test en `tests/terminar.rs` con el doble: PR de la rama contra `main`,
  `finish` da `rechazada motivo=base-distinta` con `base-pr=main`, sin
  merge ni escritura; con un segundo PR de la misma rama contra `develop`,
  mergea ese.
- La base leida de cada plataforma: las aserciones de `tests/prs_abiertos.rs`
  (GitHub y GitLab) comprueban el campo nuevo.
- Ningun test pesado.

## Lo que necesita decision de una persona

Nada abierto.
