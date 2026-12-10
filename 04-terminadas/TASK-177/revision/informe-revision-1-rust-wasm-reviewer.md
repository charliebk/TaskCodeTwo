# Informe de revision — TASK-177 (ronda 1)

- Commit revisado: 57021fdaf24ad7362655526b944d564df34d0b69
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/regla4d/auditoria.rs:113 | implementacion |
| MEN-1 | MENOR | aceptado | crates/tc2/src/regla4d/auditoria.rs:36 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/regla4d/auditoria.rs:84 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/regla4d/auditoria.rs:65 | implementacion |
| MEN-4 | MENOR | corregido | crates/tc2/src/regla4d/auditoria.rs:51 | implementacion |
| MEN-5 | MENOR | corregido | crates/tc2/src/regla4d/auditoria.rs:190 | implementacion |
| MEN-6 | MENOR | corregido | crates/tc2/tests/hallazgos.rs:1102 | implementacion |

Veredicto del revisor: aprobada-con-correcciones. Se registra `cambios-solicitados`, junto con el IMP-1 del informe de calidad, para que una ronda 2 verifique las dos correcciones IMPORTANTES.

**IMP-1: el ID propio de la fila nueva cuenta como cita.** `n.texto` era la fila entera. Con la numeracion `4D-NN` en las dos auditorias, `4D-01` nuevo citaba a `4D-01` anterior. Reproduccion: anterior `4D-01 Duplicacion a.rs`, `4D-02 Diluvio b.rs`; nueva `4D-01 Disfraz z.rs`, `4D-02 Desviacion y.rs`: `abiertos=2`, cuando lo correcto es 2 nuevos y 2 cerrados.

**MEN-1: filas con D no reconocida (`**D2**`, `D1 Duplicación`, `Duplicacion.`) se descartan sin avisar.** Ademas, `replace('í')` era codigo muerto.

**MEN-2: un BOM al principio da `sin-tabla`.**

**MEN-3: una `|` dentro de una celda desplaza las columnas.**

**MEN-4: `split_once(':')` rompe `C:\x\a.rs:10`, y `./crates/a.rs` no empareja con `crates/a.rs`.**

**MEN-5: mutantes vivos.** Sin guion pegado en `cita`, sin uno a uno por cita, sin D en el emparejamiento por fichero, y `break` cambiado por `continue` al acabar la tabla.

**MEN-6: el test de integracion no distingue `nuevos` de `cerrados`** (1 y 1).

Reproduccion del revisor:
- Clon propio. Pasan `--lib auditoria` (4), `--lib despacha` (1) y `--test hallazgos auditorias` (1).
- Con las auditorias reales: 116 y 114 filas, igual que las filas con ID contadas a mano; la salida `--json` es valida.
- 20 mutantes manuales.

## Regla 4D

- Duplicacion: cumple (`celdas` frente a `tabla_md::celda` sin comprobar; no se declara duplicacion)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-5 y MEN-6

## Lecturas fuera del contexto permitido

- `docs/auditoria-4d.md` y `docs/auditoria-4d-2026-11-25.md`, pedidos por el encargo.

## Estado de los hallazgos

- IMP-1, corregido en 127b4929: `texto` es la fila sin su celda ID. Lo prueba `el_id_propio_no_es_una_cita`, con el caso del revisor (2 nuevos y 2 cerrados), y el mutante que deja la celda ID muere. Con las auditorias reales no cambia nada, porque usan esquemas de ID distintos.
- MEN-1, aceptado en parte. El `replace('í')` muerto se quita (127b4929). Las D en negrita o con sufijo no se toleran: las auditorias usan `D1`..`D4` o el nombre, y una D que no se entiende no debe adivinarse.
- MEN-2, corregido en 127b4929: se quita el BOM al leer. Test `bom_y_rutas`; muere el mutante sin BOM.
- MEN-3, aceptado: el doc de `celdas` deja escrita la limitacion. Las auditorias no llevan `|` en las columnas de ID, D y fichero.
- MEN-4, corregido en 127b4929 y 13355c93: `ruta_sin_linea` quita el `./` y solo el `:<cifras>` o `:<a-b>` final. `bom_y_rutas` cubre `./`, `C:\x\a.rs:10-12`, una ruta sin linea y `C:\x\b.rs` sin linea. Mueren los mutantes sin `./` y de cortar cualquier `:`.
- MEN-5, corregido en 127b4929:
  - test `uno_a_uno_por_cita_d_por_fichero_y_fin_de_tabla` (dos filas citan el mismo ID; mismo fichero con otra D; una fila despues de la tabla);
  - caso `A4-12-b` en `la_cita_es_palabra_entera`.
  Mueren los mutantes de uno a uno por cita, del fichero sin D y del guion pegado.
- MEN-6, corregido en 127b4929: el fixture lleva 2 nuevos y 1 cerrado. Muere el mutante `nuevos=total(cerrados)`.
