# Informe de revision — TASK-212a (ronda 1)

- Commit revisado: cb5b7fdf6e664d5bf375b09f8b26ffdf9b8cb93b
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, clon propio ya borrado)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido (0f28d195) | docs/adr/F1-12-actualizacion-entre-versiones.md:910-911, 971-972, 979, 983 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/i18n/catalogo/config.rs:34-35, 178-179 | especificacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/migrar/legado.rs:268-282 | implementacion |
| MEN-4 | MENOR | corregido (0f28d195) | docs/adr/F1-12-actualizacion-entre-versiones.md (filas 83 y 84) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICOS ni IMPORTANTES: el catalogo `migrar/legado.rs` coincide con la tabla del ADR (filas 1-85) y no se pierde ninguna clave de la 0.16, ni de frontmatter ni de config.

### MEN-1 — celdas del ADR que describen el estado anterior

La adenda dice «Hecho en TASK-212a», pero las filas 25 y 26 siguen con «hoy se retira (`migrar.rs:64`)», la 33 con «hoy se conserva cruda como desconocida (`modelo.rs:723`, `:1141`)», las 37 y 38 citan `formato2.rs:19` (`RENOMBRADAS`, borrada) y las lineas 910-911 citan `formato2::Destino::Retirar` y `formato2.rs:41`/`:197`. Reproduccion: `Select-String 'migrar.rs:64|formato2.rs:19|formato2::Destino::Retirar'` sobre el ADR; `RETIRADAS` y `RENOMBRADAS` ya no existen en el codigo. Propuesta: anotar «(hecho en 212a)» o quitar la linea.

### MEN-2 — los textos i18n prometen «las guarda en legado» antes de la 212b

`ARREGLO_CLAVES_016` y `CLAVE_NO_ADMITIDA_016` (es y en) dicen que `tc2 actualizar` «las traduce o las guarda en legado»; en este commit las 28 claves `cfg:` de legado solo se dejan fuera de la config 2 (`legado/.taskcode/config.yml` es de TASK-212b, y el `## Resultado` lo reconoce). Aceptable porque 212a-d van en la misma rama y se integran juntas; anotar que 212a no debe salir sola.

### MEN-3 — `es_la_tabla_del_adr` no compara la ruta de destino ni el recuento

Compara numero, patron y tipo de las 85 filas, pero no la columna «Destino 2.0» de las filas 37-40 contra `Fila.ruta` ni la linea «Recuento: 85 filas, ... 35/43/3/4». Red parcial: la ruta la cubre `config_016_que_no_se_traduce_va_a_legado` y el plan asevera `renombrar a=verificacion.comando`. Recuento comprobado a mano: 35/43/3/4, 85 filas unicas.

### MEN-4 — citas `file:line` de las filas 83 y 84 apuntan a comentarios

`metricas.ts:127` es el comentario de `metricasFilePath` (la ruta se construye en la 129); `finish-verificacion.ts:116` es tambien un comentario, no el `append`. Los hechos son correctos; la fila 85 (`doctor-deploy.ts:13`, `:228`) apunta bien.

### Comprobaciones sin hallazgo

1. `es_la_tabla_del_adr` en verde; mutando la fila 84 de L a P, rojo.
2. `CLAVES_V1` (22) cubre las filas 11-32; ninguna clave 0.16 sin fila.
3. `CLAVES_016` (30): 28 legado (filas 41-68) y 2 renombradas (37, 38); 39 y 40 se conservan. Las 32 `CLAVES_CONFIG` del plugin 0.23.0 coinciden con las filas 37-68.
4. `finish.ts` escribe CHANGELOG, INDEX y BOARD; metricas, finish-verificacion y doctor-deploy las filas 83-85; ningun fichero de `docs/` del plugin sin fila.
5. Fila 18 coherente con el ADR; quitando la condicion de `estado` en `de_v1`, `tarea_016_a_formato_2` en rojo.
6. `claves-retiradas` a `claves-legado` cambiado en las tres salidas y en `tests/actualizar_proyecto.rs`; sin restos en `crates/`.
7. Filas 83-85 en el ADR y en `FILAS` con el mismo patron y tipo.
8. Caso limite: frontmatter con secuencia en columna 0 falla ya en `partir` (v1), previo a la tarea.

## Regla 4D

- Duplicacion: cumple (RETIRADAS, RENOMBRADAS y formato2::destino unificados en legado.rs; los candidatos de la peticion son nombres genericos sin relacion)
- Desviacion: cumple (contrato y fila 18 declarados en el Resultado)
- Diluvio: cumple (tabla const de 85 filas y tres helpers pequenos)
- Disfraz: cumple (asertos de contenido exacto y mutantes en rojo; red parcial en MEN-3)

## Lecturas fuera del contexto permitido

- `~/.claude/plugins/cache/taskcode-marketplace/taskcode-plugin/0.23.0/src/` (`core/config.ts`, `commands/finish.ts`, `metricas.ts`, `finish-verificacion.ts`, `doctor-deploy.ts`): para verificar que claves y ficheros de la 0.2x estan todos en la tabla.

## Comandos

- `cargo test -p tc2 --lib -- migrar tarea config` (target propio): 116 passed, 0 failed.
- Mutante 1 (fila 84 L a P) y mutante 2 (sin regla de `estado` en `de_v1`): ambos en rojo.
- Recuento del ADR por script: 85 filas, 35/43/3/4.
