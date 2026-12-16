# Informe de revision — TASK-201a (ronda 1)

- Commit revisado: 3a04a036fd060bb22fc20dbd43501cad4e5fcf9d
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md | implementacion |
| MEN-2 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md | implementacion |
| MEN-3 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md | implementacion |
| MEN-4 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md | implementacion |
| MEN-5 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md | implementacion |
| MEN-6 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md | implementacion |
| MEN-7 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md | implementacion |
| MEN-8 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md | implementacion |
| MEN-9 | MENOR | aceptado | crates/tc2/src/migrar/aplicar.rs | implementacion |

Todas las citas `fichero:linea` de las notas apuntan a lo que dicen y el diff del ADR solo anade (51 + 5 lineas). Omisiones de la nota del punto 4:
- MEN-1: `--plan` con la rama de estado remota en otro commit da `rechazada motivo=no-fast-forward` con `ESTADO_PUBLICADO_DISTINTO` (repetir no converge).
- MEN-2: no cita `rechazada motivo=ref-ocupada` (contencion; repetir si arregla).
- MEN-3: la nota de TASK-187e («el ensayo sigue tambien al reanudar») queda igual de obsoleta y no se nombra.
- MEN-4: no dice que los textos de la rama de estado no proponen borrar (F1-5) y `RAMA_REMOTA_DIVERGE` si, para `actualizar/*`.
- MEN-5: omite la congelada de dos padres sobre una congelada vieja.
- MEN-6: `--deshacer` exige tambien la SHA de la rama de estado.
- MEN-7: la nota del punto 9 no precisa que parte sustituye (cabecera, fila RR-13, frase de OpenDockTrading); lo cubre la adenda de TASK-171.
- MEN-8: «codigo 6» de la PoC M2 (l.145) y «--deshacer no se ha ejecutado» (l.813-814) sin puntero a la nota.
- MEN-9: doc de `cierre` mal ajustado.

Aceptados por ciclo corto: la nota es cierta en todo lo que afirma; las omisiones las recoge la medida de TASK-201b, que actualiza la fila RR-13 y anota `--deshacer` sobre la copia.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Reproduccion

Clon propio: `verde_publica_las_dos_ramas_y_pide_pr` en verde; mutacion `Some(_) => i` -> rojo en `publicada` (actualizar_proyecto.rs:1126). Citas contrastadas una a una.

## Lecturas fuera del contexto permitido

- Codigo de `migrar/`, `contrato.rs`, `huella.rs`, `git/`, catalogo y tests (pedido por la peticion para contrastar las citas).
