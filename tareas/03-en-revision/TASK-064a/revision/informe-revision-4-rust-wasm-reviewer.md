# Informe de revision — TASK-064a (ronda 4)

- Commit revisado: 298db1a3d6ad83b34d79d21571a0f58f83492a80
- Revisor: rust-wasm-reviewer (agente general-purpose, haiku, independiente; verificacion acotada, ronda extra)
- Veredicto: aprobada

Entre 298db1a3 y la peticion (3ca1d744) solo cambia `tareas/`.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| NUEVO-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:104 | implementacion |
| NUEVO-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:115 | implementacion |
| NUEVO-3 | MENOR | aceptado | crates/tc2/src/migrar/formato2.rs:121 | implementacion |

**NUEVO-1 y NUEVO-2: corregidos.** Los 85 valores de una linea del oraculo coinciden con el lector real de la 0.16, salvo los dos de NUEVO-3. Cubren comillas, comentarios, multibyte, barras finales, listas, negativos y `~`.

**NUEVO-3: `entero` usa i64.** Un entero de 2^63 en adelante sale como texto; la 0.16 lo lee como numero, con el redondeo de JS. Solo afecta a claves que se conservan sin validacion numerica.

## Notas (anteriores a esta ronda; no abren ronda)

- N-1: `plana_016` descarta las lineas sangradas, y la 0.16 las lee como claves (sugerida IMPORTANTE).
- N-2: una linea sin `:` o con la clave vacia; la 0.16 rechaza la config (sugerida MENOR).
- N-3: un BOM al principio; la 0.16 lo quita con `trim` (sugerida IMPORTANTE).
- N-4: una clave repetida; la 0.16 la rechaza y `config()` toma la primera (sugerida MENOR).
- Faltan en el test: `+5`, `["a\"b", c]` y dos espacios antes de `#`. Los mutantes M2, M3 y M5 solo mueren con el oraculo.

## Regla 4D

- Duplicacion: cumple
- Desviacion: NUEVO-3
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- El informe de la ronda 3.
- `migrar.rs:253`, `:282-300` y `:405-446`.
- `config/claves.rs:198-210`.
- `config.js` y `frontmatter.js` del plugin 0.19, el lector de referencia.

## Reproduccion

En un clon propio en 298db1a3, ya borrado:
- `--lib formato2`: 7;
- `--test actualizar_proyecto`: 9;
- clippy y fmt limpios.

Oraculo contra `frontmatter.js` de la 0.16: 100 casos (85 valores y 15 lineas de estructura). Salen 91 iguales; de los 9 distintos, 2 son NUEVO-3 y 7 son las notas N-1 a N-4. Mutantes: 8 de 8 muertos.

## Estado de los hallazgos

- NUEVO-3: aceptado. Ningun valor real de la config de la 0.16 pasa de 2^63, y corregirlo obligaria a imitar el redondeo de JS (ciclo corto).
- Notas N-1 a N-4 y los tres casos que faltan en el test: pasan a la TASK-064b como criterio, porque es la parte que escribe la config.
