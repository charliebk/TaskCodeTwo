# Informe de revision — TASK-175 (ronda 1)

- Commit revisado: 1ebdb8f02758ea8e82939478cddfde2414cd2ec4
- Revisor: code-quality-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/tarea/cuerpo.rs:450 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/ciclo/autorrevision.rs:78 | implementacion |
| MEN-3 | MENOR | abierto | crates/tc2/src/ciclo/autorrevision.rs:120 | implementacion |

### Reproduccion

- Clon de la rama (HEAD 62225803) con `CARGO_TARGET_DIR` propio: `cargo test -p tc2 --lib autorrevision` 7 de 7; `tras_tc2_autorrevision` (C2) 1 de 1; `--test terminar autorrevision` (C1, repos reales) 1 de 1; `referencia` sin fallos. Suite completa no ejecutada.
- Mutacion por lectura: quitar el control del salto, admitir `en-diseno`, quitar la deduplicacion o no devolver cambios rompen algun test.

**MEN-1.** `cuerpo.rs:450-452`: dos comentarios `///` seguidos para la constante `AUTORREVISION`; el diff anadio uno nuevo en vez de ampliar el que habia. Borrar el antiguo.

**MEN-2.** `AnotarAutorrevision::aplicar` reescribe la seccion entera: relee las lineas previas, quita las vacias y las vuelve a escribir. Con una sonda temporal: se pierden las lineas en blanco entre las existentes, y con la seccion en CRLF quedan finales mezclados. No se pierde texto y `review` sigue leyendo la ultima 4D, pero la orden toca contenido que no es suyo. Correccion: conservar `s.texto` tal cual y concatenar la linea.

**MEN-3.** En los tests, `motivo` copia el de `ciclo/resultado.rs` y `md` repite `estado::prueba::md`; `estado::prueba::motivo` ya existe. Sin incoherencia demostrable.

## Regla 4D

- Duplicacion: MEN-3
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- El codigo de la orden (`ciclo/autorrevision.rs`, `ciclo/mod.rs`, `ciclo/resultado.rs`, `lib.rs`, `tarea/cuerpo.rs`) y los diffs de `revision/operacion.rs`, `tests/terminar.rs` y el catalogo: C1, C2 y la validacion no se revisan sin el.
- `crates/tc2/src/estado/prueba.rs`, para MEN-3.

## Estado de los hallazgos

- MEN-1, corregido en 752fc13d: borrada la linea de doc antigua.
- MEN-2, corregido en 752fc13d: la seccion se conserva tal cual (lineas en blanco, notas y finales CRLF) y la linea va detras; test conserva_la_seccion_tal_cual, que mueren dos mutantes (salto siempre LF, compactar las previas).
- MEN-3, corregido en 752fc13d: los tests usan md, estado y motivo de estado::prueba.
