# Informe de revision — TASK-185b (ronda 1)

- Commit revisado: a17ea6fa2e43486b518af2aec6b1ce1203f98764
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/tarea/modelos.rs:142 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/metricas/mod.rs:633 | implementacion |

Sin CRITICOS ni IMPORTANTES.

**MEN-1: una fase con filas `manual` y filas de agente con modelo sale como «usado».** Medido: `diseno` con `manual` mas `agente:d1` (opus) da `Some("opus")`. Los tokens manuales, de modelo desconocido, se cuentan como si fueran de ese modelo, y la doc no lo dice.

**MEN-2: el mutante que emite `fuente_modelo` en todas las dimensiones sobrevive.** Ningun test comprueba que los grupos de agente o skill no llevan la clave.

Reproduccion del revisor:
- Clon propio. `fmt` y `clippy` limpios; los tests de la lib y `tests/metricas` pasan.
- Test temporal con `manual` mezclado en la fase (MEN-1).
- Mutantes: 9. Mueren 7 y sobreviven 2: uno equivalente (`n_usado` solo se emite en la dimension modelo) y MEN-2.

## Regla 4D

- Duplicacion: cumple. El parecido del 99 % entre `anotada` y `eleccion` es una falsa alarma: `anotada` es el cuerpo antiguo renombrado y `eleccion` lo envuelve. `fuentes_de` se extrae y `fuentes_de_coste` la reutiliza.
- Desviacion: cumple. No se renombra ningun campo del JSON ni se toca `CABECERA_ACIERTO`.
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `tarea/coste.rs` (`costes()` y `FilaCoste`), para confirmar los nombres de fase y que `manual` no da ninguna fuente.
- Busqueda de usos de `Eleccion.modelo`: solo lo consume `muestras_de`. La suposicion del plan queda verificada.

## Estado de los hallazgos

- MEN-1, corregido en d6cb0724: una fila sin fuentes (`manual`) en la fase devuelve `None`, asi que se usa el anotado. La doc lo dice y hay test; el mutante muere.
- MEN-2, corregido en d6cb0724: el test del informe da un agente a cada tarea y comprueba que su grupo no lleva `fuente_modelo`. El mutante muere.
