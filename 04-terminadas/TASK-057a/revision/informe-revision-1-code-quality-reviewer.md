# Informe de revision — TASK-057a (ronda 1)

- Commit revisado: d4ad2f952b7d66fb7ce6f657a532c230edb4e8f7
- Revisor: code-quality-reviewer (agente independiente; dominio: esquema config.schema.json y textos)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | docs/adr/F1-11-extensiones-declaradas.md:566 | implementacion |

### MEN-1: el ADR F1-11 sigue listando solo `tareas/ROADMAP.md` como reservada

El esquema (`config.schema.json:30`), el catalogo (`i18n/catalogo/config.rs:260` y `:304`) y la validacion (`config/validar.rs:382`, que recorre `ROADMAP` y `CHANGELOG`) dicen lo mismo: `tareas/ROADMAP.md` y `tareas/CHANGELOG.md` son reservadas. La fila de `derivados[].escribe` del ADR F1-11 (linea 566) dice "las reservadas (`tareas/ROADMAP.md`, `tareas/TASK-NNN/`)" y no nombra el CHANGELOG. El ADR es el documento que describe esa regla, asi que queda desfasado. El test `tabla_de_f1_11_igual_que_el_esquema` solo compara las hojas del esquema con la tabla del ADR (rutas de claves), no las descripciones, por lo que no lo detecta. Reproduccion: `grep -n "ROADMAP.md" docs/adr/F1-11-extensiones-declaradas.md` y comparar con el esquema. Correccion sugerida: anadir `tareas/CHANGELOG.md` a esa lista (adenda o edicion de la fila).

Comprobado y sin hallazgo en mi dominio:
- Esquema y textos coinciden palabra por palabra (es) y el catalogo en ingles lleva el mismo cambio; el esquema se regenera del catalogo, y `esquema_publicado_es_el_generado` (`tests/config.rs:29`, `--test config`) ata el fichero publicado al generado.
- El renombrado `ROADMAP_RESERVADA` a `GENERADOS_RESERVADOS` no deja referencias colgantes (busqueda en `crates` y `docs`).
- La validacion rechaza `tareas/Changelog.md` sin distinguir mayusculas (unitario `rutas_de_escribe`, `validar.rs:458`); solo se bloquea en la raiz de `tareas/` (`resto.len() == 1`), igual que ROADMAP. El test de integracion `tests/config.rs:201` solo cubre ROADMAP, pero el unitario cubre la nueva ruta, suficiente.
- No ejecute la suite: valia la verificacion rapida en verde del commit dfb4f5a0 y mi parte es lectura cruzada de tres fuentes que coinciden.

## Regla 4D

- Duplicacion: cumple (la lista de reservadas sale de las constantes `estado::ROADMAP` y `estado::CHANGELOG`; el texto del catalogo y el del esquema son una sola fuente)
- Desviacion: MEN-1 (el ADR F1-11 no recoge la nueva reservada)
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/config/validar.rs`, `crates/tc2/src/i18n/catalogo/config.rs`, `crates/tc2/tests/config.rs`: para comprobar que el codigo de validacion, los textos y el test del esquema dicen lo mismo que el esquema.
- `docs/adr/F1-11-extensiones-declaradas.md` (solo busqueda de la regla de `escribe`): para detectar el desfase de MEN-1.

Veredicto propuesto: aprobada-con-correcciones (solo MEN-1, menor y trivial de corregir; el esquema, el codigo y los textos son coherentes y estan atados por test)

## Decisiones (orquestador)

- MEN-1: aceptado aqui; la fila de F1-11 con tareas/CHANGELOG.md entra con las adendas de ADR de TASK-057b.
