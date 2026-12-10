# Informe de revision — TASK-185a (ronda 1)

- Commit revisado: 4c442a10
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/tarea/modelos.rs:87 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/ciclo/modelos.rs:44 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/ciclo/mod.rs:200 | implementacion |
| MEN-4 | MENOR | aceptado | crates/tc2/src/tarea/modelos.rs:33 | plan |

Sin CRITICOS ni IMPORTANTES.

**MEN-1: con una `## Modelos` editada a mano, la orden deja de ser idempotente.** Hay dos casos:
- sin las columnas `fuente` y `modelo`, cada ejecucion anade una fila que nadie lee;
- sin la linea separadora, la primera fila hace de separador y la siguiente ejecucion la duplica.

**MEN-2: el mutante que quita `sesion_valida` en la rama `sesion:` sobrevive.** Falta un test con un id de sesion hostil.

**MEN-3: la orden no tiene test de integracion.** El mutante que no imprime `sin-modelo=` sobrevive. El revisor lo comprobo con el binario real.

**MEN-4: `modelo_valido` no casa con todos los ids.** Admite `-` y `.`, y rechaza `:` y `@`, que llevan los ids de Bedrock y Vertex. Con un id asi la fuente queda en `sin-modelo=`, que es honesto.

Reproduccion del revisor:
- Clon propio. `fmt` y `clippy` limpios; `cargo test -p tc2 --lib` da 707 pasados.
- Prueba con el binario real, con la `Fixture` del repo, `tc2 start`, un `## Coste` sintetico y `CLAUDE_CONFIG_DIR` falso:
  - la primera ejecucion anota el agente y la sesion y nombra las fuentes que faltan;
  - la segunda da `sin-cambios`;
  - `## Coste` queda identico byte a byte.
- Ids hostiles de agente: se rechazan sin leer nada fuera de la carpeta.
- `<synthetic>`: no se anota.
- Mutantes: 11. Mueren 8 y sobreviven 3 (MEN-2, MEN-3 y uno casi equivalente).

## Regla 4D

- Duplicacion: cumple. El parseo de lineas de asistente se comparte entre `sumar_uso` y `modelo_de`.
- Desviacion: cumple. Sigue la decision de Carlos de seccion aparte.
- Diluvio: cumple
- Disfraz: cumple, salvo la cobertura de MEN-3

## Lecturas fuera del contexto permitido

- `tabla_md.rs`, `tarea/cuerpo.rs` y `lib.rs` (`dir_claude`), para MEN-1 y `CLAUDE_CONFIG_DIR`.
- `tests/comun/*` y `tests/ciclo.rs`, para montar la sonda de integracion.

## Estado de los hallazgos

- MEN-1, corregido en 78e09c08: si la tabla no tiene las columnas `fuente` y `modelo`, no se escribe en ella; hay test y su mutante muere. El caso sin separador es una tabla rota a mano que tampoco lee `## Coste`; se acepta.
- MEN-2, corregido en 78e09c08: el test de `leer_modelos` lleva `sesion:../p/s1`, que apunta a una transcripcion real, y queda sin modelo; el mutante muere.
- MEN-3, aceptado: el comportamiento lo comprobo el revisor con el binario. El test de integracion (fixture con remoto y `CLAUDE_CONFIG_DIR`) queda para cuando la orden se use en el flujo.
- MEN-4, aceptado: tc2 se usa con la API de Anthropic; admitir ids de Bedrock o Vertex es otro alcance, y hoy esos casos salen como `sin-modelo`, sin inventar nada.
