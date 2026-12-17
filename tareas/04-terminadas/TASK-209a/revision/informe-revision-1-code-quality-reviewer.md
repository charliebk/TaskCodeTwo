# Informe de revision — TASK-209a (ronda 1)

- Commit revisado: 1d8627340f3f98fa097b1d9f9a75ca41d81ca9e7
- Revisor: code-quality-reviewer (agente independiente general-purpose, sonnet; parte no Rust del diff, clon propio ya borrado)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | docs/plan/PLAN-TASKCODE-2.md:337 | especificacion |
| MEN-2 | MENOR | aceptado | docs/adr/F1-11-extensiones-declaradas.md:9-10 | implementacion |
| MEN-3 | MENOR | aceptado | docs/referencia.md (uso de `tc2 review`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

Verificacion ejecutada: `cargo test -p tc2 --test config --test referencia` en verde (11 + 7; incluye `esquema_publicado_es_el_generado`, `tabla_de_f1_11_igual_que_el_esquema`, `configs_hostiles_rechazadas_con_la_ruta`, `referencia_publicada_es_la_generada`, `cada_orden_de_la_referencia_existe_en_el_binario`): esquema y referencia estan regenerados. Sin mutacion propia sobre esquemas y documentacion: esos tests comparan con lo generado.

- MEN-1 (pre-existente agravado): la fila F2-7 del plan dice «<= 12 claves (13 desde TASK-081)»; no recoge el 14 de TASK-060b ni el 15 de esta tarea. El ADR F1-11 si es coherente (12, 13, 14, 15, cada adenda lo dice). Reproduccion: `grep -n "F2-7" docs/plan/PLAN-TASKCODE-2.md`.
- MEN-2: en la cabecera del ADR F1-11 la adenda de TASK-209a se lista antes que la de TASK-057 (posterior); la de TASK-060b no esta enlazada (ya venia asi). El ancla es correcta.
- MEN-3: la linea de uso de `tc2 review` en `referencia*.md` lleva prosa tras `;`; hay precedente (`desinstalar`, `seleccion`) y el test la acepta. Estilo.

Casa con el codigo: `modo_revision` (enum ci/local, default ci, no requerida) igual que `Campo::opcional` de `claves.rs`; `TOPE_CLAVES` 15 fijado por test; validacion cruzada local + `revisor_id != 0` = `config-invalida` con mensaje es/en. `origen` (`Ci|Local`, `skip_serializing_if es_ci`) declarado sin exigir; el test compara claves del esquema con el JSON local. La adenda casa con el codigo (`revision::modo`, `aceptados_de_check` compartido con `github.rs`, motivos `revision-no-local` e `informe-invalido`). es/en con los mismos marcadores.

Aviso de `taskctl review` (13 definiciones casi identicas, `CheckInvalido::texto` ~ `MarcasRaras::motivo`): falso positivo; mismo molde trivial de `match` a `&'static str` con otras variantes y textos, sin decision compartida. El diff va en sentido contrario: `github.rs` y `orden.rs` dejan de duplicar la lectura del check.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- Codigo Rust de `config/{claves,mod,validar}.rs`, `hallazgos/{mod,orden}.rs`, `i18n/catalogo/config.rs`, `tests/revision.rs` y un vistazo a `revision/mod.rs`: contrastar esquemas, adenda y documentacion con el codigo.
- `docs/plan/PLAN-TASKCODE-2.md` (fila F2-7), `docs/adr/F1-10*.md`, `docs/adr/F1-5*.md`: coherencia de la adenda.
- `crates/tc2/src/desinstalar/texto.rs`: resolver el aviso de duplicacion.
