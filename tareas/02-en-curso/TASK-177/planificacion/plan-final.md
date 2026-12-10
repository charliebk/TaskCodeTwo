# Plan — TASK-177: medicion de la Regla 4D entre auditorias

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 60 min (de la rama abierta al cierre con merge; senales: 3 ficheros de codigo — `crates/tc2/src/regla4d/auditoria.rs` nuevo, `crates/tc2/src/hallazgos/orden.rs`, `crates/tc2/src/i18n/catalogo/hallazgos.rs` —, una capa, 2 criterios)

Criterio 8 de TASK-170: medir la evolucion de los hallazgos 4D entre dos auditorias.

1. `crates/tc2/src/regla4d/auditoria.rs` (nuevo, puro):
   - `leer(md) -> Vec<Hallazgo>`, con `Hallazgo { id, d, fichero, texto }`. Toma la primera tabla Markdown cuya cabecera tiene una columna `ID`, una de regla (`D` o `Regla`) y una de fichero (`Fichero` o `fichero:línea`). Lee los dos formatos que existen:
     - `docs/auditoria-4d.md` (TASK-138): `| [A1-01](#a1-01) | IMPORTANTE | D1 | \`ruta:linea\` | ...`;
     - `docs/auditoria-4d-2026-11-25.md`: `| 4D-01 | Duplicacion | IMPORTANTE | ruta:linea | ...`.
     Normaliza el ID (sin enlace), la D (`D1`..`D4`, o el nombre con o sin tilde, a `duplicacion`, `desviacion`, `diluvio`, `disfraz`) y el fichero (sin comillas invertidas ni `:linea`).
   - `comparar(anterior, nueva) -> Comparacion`: por D, `nuevos`, `cerrados` y `abiertos`. Emparejamiento (decision de Carlos, 2026-12-09):
     1. Si una fila nueva cita el ID de una anterior (como «Caso A4-12» en la segunda auditoria), es el mismo hallazgo.
     2. Si no, el mismo fichero (sin linea) con la misma D, uno a uno, en el orden de las tablas.
     - Un emparejado es abierto y cuenta en la D de la nueva. Uno anterior sin pareja es cerrado; uno nuevo sin pareja es nuevo.
2. `crates/tc2/src/hallazgos/orden.rs`: suborden `auditorias --anterior <md> --nueva <md>` en `SUBORDENES`, con `opciones` y `leer_entrada` (tope de 4 MiB, como `TOPE_VALIDADOS`).
   - Linea: `hallazgos ok anterior=<n> nueva=<n> nuevos=<n> cerrados=<n> abiertos=<n> duplicacion-nuevos=... duplicacion-cerrados=... duplicacion-abiertos=...`, y asi las cuatro D. El `--json` lleva las mismas claves, porque sale del mismo `Informe`.
   - Un fichero sin tabla reconocible da `rechazada motivo=sin-tabla fichero=<anterior|nueva>`; si falta una opcion, `uso`.
3. `USO_HALLAZGOS` en `i18n/catalogo/hallazgos.rs` gana la suborden, en es y en. Se regenera `docs/referencia.md` y `docs/referencia.en.md`.

## Reutilizacion (Regla 4D)

- `opciones`, `Opciones::una` y `Opciones::ruta`, `leer_entrada` y `uso` (`crates/tc2/src/hallazgos/orden.rs:111-231`): las usan todas las subordenes. `SUBORDENES` (`:274`) es el sitio de una suborden que devuelve `Informe`.
- `crate::regla4d` (`crates/tc2/src/regla4d/mod.rs`): el modulo de la Regla 4D, junto a `duplicacion` y `alcance`.
- Ayuda y referencia salen de `USO_*` (`TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia`).
- Lo que se crea nuevo: tc2 no lee ninguna tabla de auditoria. `informe::leer` es el JSON del revisor IA y no sirve para una tabla Markdown.

## Riesgos aceptados y que los contiene

- Sin ID citado, el emparejamiento por fichero es aproximado: dos hallazgos distintos del mismo fichero y la misma D se emparejan en orden. Lo decidio Carlos.
- Un formato de tabla futuro con otras cabeceras da `sin-tabla`, no un resultado falso.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 (comparacion por D): unitario `leer_los_dos_formatos`, con las dos tablas reales recortadas como cadenas; unitario `comparar_por_id_citado_y_por_fichero`, con nuevos, cerrados y abiertos en dos D, una cita que gana al fichero y un fichero repetido uno a uno.
- C2 (linea y `--json`): integracion en `crates/tc2/tests/hallazgos.rs` (o en el fichero de tests de `hallazgos` que haya), `auditorias_en_linea_y_json`, con dos ficheros temporales: la linea, el JSON y el `rechazada motivo=sin-tabla`.
- Mutantes: quitar la cita, quitar el uno a uno, la D de la anterior en vez de la de la nueva, la linea sin quitar.
- Ninguno pesado.

## Lo que necesita decision de una persona

Decidido por Carlos (2026-12-09): emparejar por el ID citado y, si no lo hay, por D y fichero; leer los dos formatos de tabla que existen.

## Troceo

No hace falta: 60 minutos.
