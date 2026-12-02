# Informe de revision — TASK-057b (ronda 1)

- Commit revisado: 2748f86d7fe6261bfb98dea40be881be4027ad3f
- Revisor: rust-wasm-reviewer (agente independiente, clon propio en %LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-057b-rust, rama en 74fe45a1)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/release/mod.rs:180 | implementacion |

### MEN-1 — el resultado de `publicar` viaja como cadena y se compara por texto

`changelog::publicar` devuelve `Result<&'static str, Informe>` con dos valores posibles
(`ESCRITO`, `SIN_CAMBIOS`) y `con_changelog` decide si promueve el informe a `ok` con
`v == changelog::ESCRITO` (`release/mod.rs:180`). Funciona y esta cubierto por T4 (el mutante
que quita la promocion lo mata), pero la decision de control depende de comparar un `&str`: una
tercera cadena o un cambio del literal romperia la promocion en silencio sin que el compilador
avise. Ademas `ESCRITO` es `pub(crate)` y `SIN_CAMBIOS` privada (asimetria sin motivo). Un enum
de dos variantes con `como_str()` (o un `bool escrito`) lo haria tipado. No afecta al
comportamiento observable; se acepta salvo que se quiera tipar ahora.

### Lo reproducido (sin hallazgos de mayor gravedad)

Preguntas del encargo, todas contrastadas con el codigo y con tests/mutantes en el clon:

- ¿Puede el hotfix abrir la vuelta sin haber escrito el CHANGELOG? No. En `hotfix::integrar`
  el `changelog::publicar(...)` va tras el tag y antes del bloque c; un `Err` sale con
  `con(i, &claves)` antes de `integrar_pr`/`abrir_esperando`. Mutante M1 (sustituir la llamada
  por `"escrito"` fijo): `ciclo_release_hotfix_release_reproducible` falla en
  `tests/terminar.rs:663` (T1, seccion de `v0.1.1` ausente). Muerto.
- ¿Repetir duplica la seccion? No. `con_seccion` detecta el encabezado del tag con cualquier
  fecha (`es_de`) y devuelve `None`; T2 comprueba `changelog=sin-cambios` y el fichero
  byte a byte tras repetir `finish`, y T3 que `v0.2.0` no toca las secciones previas.
- ¿Pasar `sin-cambios` a `ok` en release puede ocultar un fallo o dar `ok` sin escribir? No.
  Solo se promueve cuando `publicar` devolvio `ESCRITO` (la transaccion dio `Ok`); cualquier
  otro resultado de la transaccion es `Err(informe)` y se propaga (`?`). Un `release` repetido
  con la seccion ya puesta devuelve `sin-cambios` y conserva el resultado del tag (sin
  promocion). Mutante M2 (quitar la promocion): `release_con_el_tag_a_mano_y_sin_seccion_la_escribe`
  (T4) falla. Muerto. Mutante M3 (`SinCambios` -> `ESCRITO`): `ciclo_release_hotfix_release_reproducible`
  falla en `tests/terminar.rs:615`. Muerto.
- El tag y el CHANGELOG no son atomicos (el tag ya esta publicado si la transaccion falla);
  es el comportamiento documentado ("repetir rehace la etapa") y converge: el paso 2 de
  `release` y la repeticion de `finish` reescriben la seccion que falte. No es hallazgo.

### Ejecucion

- `cargo build -p tc2 --examples`: verde.
- `cargo test -p tc2 --lib -- release:: terminar::`: 4 passed.
- `cargo test -p tc2 --test terminar`: 12 passed (83 s; el ciclo y el paralelo tardan mas de 60 s).
- `cargo test -p tc2 --test release`: 6 passed.
- Entorno: al fallar un test mutado, el binario de test `terminar` no terminaba solo (quedaba un
  `git-upload-pack` vivo) y hubo que matarlo a mano; con el codigo sin mutar no ocurre. No es del
  diff. No se vio «Acceso denegado».

## Regla 4D

- Duplicacion: cumple (`publicar` unifica la traduccion resultado -> `escrito|sin-cambios` que
  antes estaba en `release/mod.rs`; hotfix y release la comparten, sin segunda copia)
- Desviacion: cumple (D1 `changelog=` en la linea del hotfix y D2 paso 2 `ok` al escribir, como
  decide el plan; el diff no toca TASK-170, check carril ni el CHANGELOG.md de la raiz)
- Diluvio: cumple
- Disfraz: MEN-1 (resultado tipado como cadena; sin codigo muerto ni fachada)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/terminar/mod.rs` (`tag_sobre_merge`) y `crates/tc2/src/git/tag.rs`
  (`tag_anotado`): comprobar que repetir el tag converge y que las notas devueltas son las
  del mensaje; sin hallazgos.

Veredicto propuesto: aprobada-con-correcciones (solo MEN-1, MENOR, aceptable sin corregir; sin CRITICOS ni IMPORTANTES).

## Decisiones (orquestador)

- MEN-1: aceptado: la promocion a ok compara con la constante ESCRITO; tiparlo con un enum queda como mejora aparte.
