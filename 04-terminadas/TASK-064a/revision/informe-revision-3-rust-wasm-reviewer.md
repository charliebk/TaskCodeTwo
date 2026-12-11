# Informe de revision — TASK-064a (ronda 3)

- Commit revisado: 1fd984ebf0e165f0abeaf417f3b916c60f12877d
- Revisor: rust-wasm-reviewer (agente general-purpose, haiku, independiente; verificacion acotada, ronda extra)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| NUEVO-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:70 | implementacion |
| NUEVO-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:69 | implementacion |

**NUEVO-1: corregido.** `"x" # nota` da `x`, y `"a # b" # c` da `a # b`. El mutante muere.

**NUEVO-2: lo abre la correccion de NUEVO-1.** Con otra comilla del mismo tipo dentro del valor, `find` toma la primera, el resto no es un comentario y el valor sale con las comillas exteriores:
- `"cmd /c \"scripts\verificar.bat\""` da el valor con las comillas;
- `"echo "hola""` y `"a"b"`, lo mismo.

La version anterior (7e7d8300) si las quitaba. Es una regresion para un `comando_verificacion` de Windows.

Nota sobre la regla de la 0.16: el ADR F1-12 dice que la 0.16 quita las comillas dobles y conserva las simples, y `valor_016` quitaba tambien las simples.

## Regla 4D

- Duplicacion: cumple
- Desviacion: NUEVO-2
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- El informe de la ronda 2.
- `formato2.rs` entero, `adopcion.rs:30-40` y `migrar.rs:238-250`.
- El ADR F1-12 (lineas 51, 167, 400 y 600-615).
- `.taskcode/config.yml`.

## Reproduccion

En un clon propio en 1fd984eb:
- `--lib formato2`: 7;
- `--test actualizar_proyecto`: 9;
- `--lib importar`: 15;
- clippy y fmt limpios;
- suite completa: 1262 pasados y 13 ignorados.

Un mutante (M1) y una sonda de 21 entradas, comparada con 7e7d8300. El revisor no pudo borrar el clon (el clasificador se lo denego); lo borra el coordinador.

## Estado de los hallazgos

- NUEVO-2: corregido en 677b3dd0. `valor_016` copia las reglas del lector de la 0.16: `parseBloqueClaveValor`, `stripInlineComment`, `parseScalarOrArray`, `unquote` y `splitTopLevelCommas` de `core/frontmatter.js` (el mismo que usa su `config.js`).
  - Las comillas dobles llegan hasta el cierre no escapado y `\"` es una comilla.
  - Las simples quedan literales, como dice el ADR, lo que resuelve tambien la nota.
  - `~` es nada; los enteros pueden llevar signo (`0123` es 123, como en la 0.16); hay listas en flujo.
  - Los casos de la tabla del revisor estan en el test `plana_016_lee_como_la_016`.
  - Mutantes: 7 de 7 muertos.
