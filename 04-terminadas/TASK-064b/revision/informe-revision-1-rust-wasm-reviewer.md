# Informe de revision — TASK-064b (ronda 1)

- Commit revisado: 6fa97dca13ef0325c2f414957c7ff84b5b9e94db
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, independiente; revision completa)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/migrar/formato2.rs:62 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/git/puerto.rs:655 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/git/puerto.rs:522 | implementacion |
| MEN-4 | MENOR | aceptado | crates/tc2/src/migrar/formato2.rs:63 | implementacion |
| MEN-5 | MENOR | aceptado | crates/tc2/src/migrar/formato2.rs:121 | implementacion |

- **MEN-1:** la 0.16 solo rechaza repetidas las claves que conoce (`config.js:451-462`); `plana_016` rechaza todas. El mensaje «la 0.16 tampoco arranca con ella» es falso para una clave desconocida repetida.
- **MEN-2:** `git switch -q solo-remota` crea la rama local en modo DWIM. El comentario promete «ni crea ni descarta». Hoy no tiene llamador.
- **MEN-3:** el mutante `rama.nombre()` → `RAMA_ESTADO` en la ref que borra `borrar_rama` sobrevive. Ningun test borra una rama real.
- **MEN-4:** U+0085 (NEL) es blanco para `char::is_whitespace` y no para el `trim` de JS.
- **MEN-5:** `99999999999999999999` sale como texto y en la 0.16 como numero. Viene de TASK-064a (NUEVO-3).

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (el hueco de cobertura es MEN-3)

## Lecturas fuera del contexto permitido

- `frontmatter.js` y `config.js` del plugin 0.19.0, el lector de la 0.16 (los pedia la peticion).
- `config/mod.rs`, lineas ~440-525.
- `git/puerto.rs` entero.
- Grep de `Subcomando::`, `borrar_rama` y `plana_016` en todo el repo.

## Reproduccion

En un clon propio en 6fa97dca, ya borrado:
- `--lib puerto`: 8;
- `--lib formato2`: 7;
- `--test actualizar_proyecto`: 10;
- clippy y fmt limpios;
- suite completa: 0 fallos.

Fuzz diferencial contra `parseBloqueClaveValor` (4000 documentos):
- de los 2282 comparables, 1478 salen iguales y 754 con error en los dos;
- 50 difieren, todos por MEN-5.

Puerto:
- `subtree` y `switch` no admiten `=`, `--` ni opciones agrupadas;
- el unico uso del borrado es `desinstalar`.

Mutantes: 5 de 6 muertos; sobrevive el de MEN-3.

## Estado de los hallazgos

- MEN-1: aceptado. Las claves que la 0.16 no conoce las ignora; repetidas, la conversion no sabria cual conservar. El doc comment de `plana_016` ya lo dice; el mensaje generaliza.
- MEN-2: aceptado aqui. Pasa como criterio a TASK-187, el primer llamador de `switch`: `--no-guess` en la forma, o comprobar que la rama es local antes del `switch`.
- MEN-3: aceptado aqui. Pasa como criterio a TASK-187, que borra `actualizar/formato-2` en la vuelta atras con un repo real.
- MEN-4: aceptado. Ninguna config real lleva NEL.
- MEN-5: aceptado. Es NUEVO-3 de TASK-064a, ya aceptado.
