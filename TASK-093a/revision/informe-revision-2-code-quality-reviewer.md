# Informe de revision — TASK-093a (ronda 2)

- Commit revisado: 484dfa9a4c4cd7b1176cf859727ebcfdd4675b29
- Revisor: code-quality-reviewer (agente general-purpose, haiku, verificacion de correcciones, clon propio en d31126c4, ya borrado)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| N1 | MENOR | corregido (c213a2c4) | docs/distribucion/instalar.md:233 | implementacion |
| N2 | MENOR | aceptado | crates/tc2/src/desinstalar/taskcode.rs:276 | implementacion |
| N3 | MENOR | aceptado | crates/tc2/src/desinstalar/mod.rs:485 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE nuevos.

### Verificacion de la ronda 1

- H1 (197df07c): verificado. `versionado_distinto_del_legado_se_conserva` (tests/desinstalar.rs:1267) asevera `decision=conserva motivo=distinto-del-legado` sin `orden=`; la mutacion `if true || en_legado.get(...)` lo pone FAILED (tests/desinstalar.rs:1284).
- H2 (bd25cd32): verificado. `motivo = if local.is_some() { CAMBIADO } else { SIN_COPIA }`; `cambiados` es subconjunto de `locales` (migrar/informe.rs:443-451); texto `NO_ESTA_EN_EL_LEGADO` cubierto.
- H3 (9db144d9): verificado. El comentario de modulo describe `--taskcode --proyecto --desde <sha>`, la puerta y la comprobacion de bytes.

### N1 — `instalar.md` sigue con `cambiado-tras-migrar` para lo no comparado

`docs/distribucion/instalar.md:233-234` dice que lo que cambio tras migrar «(o que el informe no comparo)» sale con `motivo=cambiado-tras-migrar`; tras H2, lo no comparado sale `no-esta-en-el-legado`.

### N2 — Nombre del test `cambiado_tras_migrar_bloquea`

Cubre ahora tambien `no-esta-en-el-legado`; el nombre no describe todo lo que prueba.

### N3 — Ruta repetida en el error de `FicheroSi`

«no se pudo quitar X: X cambio despues de hacer el plan». Cosmetico.

### Reproduccion

- `cargo test -p tc2 --test desinstalar`: 28 passed. `cargo test -p tc2 --lib -- desinstalar:: migrar::`: 76 passed.
- Candidato 4D `con_plan` frente a `desinstalar`: no es duplicacion; el cuerpo de `desinstalar` se movio a `con_plan` y `desinstalar` queda como envoltorio de 4 lineas para poder inyectar un plan en tests. `con_plan` de `importar` y `lote` son otras funciones privadas.

Resolucion: N1 corregido en c213a2c4 (instalar.md separa `cambiado-tras-migrar` y `no-esta-en-el-legado`). N2 y N3 aceptados (ciclo corto, cosmeticos).

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/plan_dato.rs` (`aplicar_en_orden`, `rechazar`); `migrar/informe.rs` 415-455; `importar/mod.rs` 430-458 y `lote/mod.rs` 530-550 (candidato 4D); `docs/distribucion/instalar.md` 231-237.
