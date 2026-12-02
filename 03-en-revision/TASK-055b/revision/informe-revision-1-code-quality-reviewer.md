# Informe de revision — TASK-055b (ronda 1)

- Commit revisado: dbb64dad3123895ef1a2f1f804de5b3a3c5db1d6
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/esquemas/hallazgos.schema.json:59 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/esquemas/hallazgos.schema.json:87 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

Alcance: esquema, fixture `diff.txt` y `docs/ci/revision-ia.md` (mi dominio). Clon propio en la rama, commit 8077aac6, `cargo test -p tc2 --lib -- hallazgos::` en verde (31 pasan, 0 fallan). No repeti la verificacion rapida completa (ya en verde segun la peticion).

Coherencia esquema, doc y codigo: el enum del esquema (`duplicacion|desviacion|diluvio|disfraz`) coincide con `Regla4d::TODAS`; `regla_4d` esta fuera de `required`; `VERSION` y el `const` del esquema siguen en 3; el doc dice version 3 y los cuatro valores. El fixture anade `src/promedio.rs` (lado nuevo, 3 lineas) sin mover las lineas ya fijadas.

Mutaciones del esquema en el clon (restauradas despues):
- quitar `disfraz` del enum: rojo en `el_esquema_y_el_codigo_dicen_lo_mismo`.
- reordenar el enum: rojo.
- borrar la propiedad `regla_4d`: rojo.
- `const` de la version 3 a 4: rojo.
- anadir `regla_4d` a `required` del hallazgo (linea 59): VERDE, la deriva no se detecta.

### MEN-1 — el test no ata la opcionalidad de `regla_4d`
Reproduccion: `sed -i '59s/"evidencia"\]/"evidencia", "regla_4d"]/'` sobre el esquema y `cargo test -p tc2 --lib -- hallazgos::` da 31 pasan, 0 fallan. El esquema pasaria a exigir un campo que el codigo trata como opcional (un hallazgo sin `regla_4d`, valido para el codigo, seria invalido para quien valide contra el esquema) y ninguna prueba se pone roja. El criterio de la tarea y el plan dicen "fuera de `required`". Arreglo: asertar `required` de `$defs/hallazgo` contra las claves obligatorias del codigo (o que `regla_4d` no este en el).

### MEN-2 — el esquema rechaza `regla_4d: null` y el codigo lo acepta
`Cabecera.regla_4d` es `Option<Regla4d>`: `null` se lee como ausente (el test `regla_4d_desconocida_se_rechaza` lo fija, divergencia declarada en la tarea). El esquema solo tiene `enum` de cuatro cadenas, asi que un validador de esquema rechaza `null`, y `docs/ci/revision-ia.md` dice "Otro valor, `hallazgo-invalido`", que tampoco es cierto para `null`. Contrato y codigo dicen cosas distintas en ese caso. Arreglo: anadir `null` al `enum` del esquema o rechazar `null` en el codigo (y ajustar el doc); minimo, anotarlo en la descripcion del esquema.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

Notas 4D: los candidatos de duplicacion de la peticion (`texto`, `ficha` en `hallazgos/mod.rs`) son helpers de otros modulos de nombre parecido, sin decision duplicada que yo haya podido demostrar (esa parte es del revisor de Rust). Sin desviacion: los cambios en `tests/hallazgos.rs` e `tests/inyeccion.rs` son consecuencia directa del tercer hallazgo del EJEMPLO y del titulo fijo de la seccion de la Regla 4D.

## Lecturas fuera del contexto permitido

ninguna

Veredicto propuesto: aprobada-con-correcciones (solo MENORES; MEN-1 y MEN-2 se pueden aceptar o corregir en un commit).

## Correcciones y decisiones (orquestador)

- MEN-1: corregido en 68cad08f: el test exige que `regla_4d` no este en `required` de `$defs/hallazgo`; la mutacion que la hace obligatoria sale en rojo.
- MEN-2: aceptado: `regla_4d: null` se lee como ausente (serde con Option), divergencia ya declarada; el esquema solo documenta los cuatro valores.
