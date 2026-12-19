# Informe de revision — TASK-177 (ronda 2)

- Commit revisado: aea55fd1ca8835635da2cce19dd0cb61fd569961
- Revisor: code-quality-reviewer (agente general-purpose, haiku, verificacion acotada)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-6 | MENOR | aceptado | crates/tc2/src/hallazgos/orden.rs:716 | implementacion |
| MEN-7 | MENOR | aceptado | crates/tc2/src/regla4d/auditoria.rs:150 | implementacion |
| MEN-8 | MENOR | abierto | crates/tc2/src/regla4d/auditoria.rs:107 | implementacion |

Verificacion de IMP-1 de la ronda 1: corregido.
- Con el codigo de la ronda 1 la orden real da `cerrados=65 abiertos=51`; ahora da `63/53`, y cerrados + abiertos = 116, tambien por D.
- El mutante que solo empareja la primera cita mata tres tests.
- Invertir el orden de las filas reales da el mismo resultado.

**MEN-6: la ayuda de la suborden no explica que `abiertos` cuenta anteriores.** Por eso `nuevos + abiertos` (116) no es `nueva` (114).

**MEN-7: el emparejamiento es voraz.** Si dos filas nuevas citan el mismo anterior, el recuento depende del orden. No pasa con los datos reales.

**MEN-8: un anterior con ID vacio "cita" cualquier fila.**

Reproduccion del revisor: clon propio. Pasan `--lib regla4d` (16) y `--test hallazgos` (12), y la orden real da 116/114/63/63/53.

## Regla 4D

- Duplicacion: cumple. `auditoria::celdas` frente a `tabla_md::celdas` es MENOR y preexistente; no abre ronda.
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- Las dos auditorias, el informe de calidad de la ronda 1, `orden.rs`, el catalogo de hallazgos y `tabla_md.rs`, `config/claves.rs` y `lote/informe.rs` como candidatos 4D.

## Estado de los hallazgos

- MEN-6, aceptado: la definicion esta en el doc de `comparar`, y la clave `anterior=` ya permite cuadrar cerrados + abiertos.
- MEN-7, aceptado: se toma la primera fila que cita, en el orden de la auditoria. Con los datos reales no cambia nada (lo comprobo el revisor).
- MEN-8, corregido en e1f936b6: una fila con ID vacio no entra en `leer`. Esta en `bom_y_rutas`, y el mutante muere.
