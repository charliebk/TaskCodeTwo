# Informe de revision — TASK-212b (ronda 1)

- Commit revisado: 16133af5d0e057b51aee7dee7b3a81f74d4ed768
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, clon propio en edba7b83, codigo identico a 16133af5)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| R1-01 | IMPORTANTE | corregido (a11a25e6) | crates/tc2/tests/actualizar_proyecto.rs:1470 | implementacion |
| R1-02 | MENOR | aceptado | crates/tc2/src/migrar.rs:104 | implementacion |
| R1-03 | MENOR | aceptado | crates/tc2/src/migrar/legado.rs:675 | implementacion |
| R1-04 | MENOR | aceptado | crates/tc2/src/migrar.rs:154 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO. C1 y C2 cumplidos; tests de lo tocado en verde.

### R1-01 (IMPORTANTE): el bloqueo por token en ficheros versionados no tiene test

`legado_de_ficheros` (migrar.rs:224-226) busca el token de lo versionado con `textos.get(&e.ruta).is_some_and(|t| legado::tiene_token(t.as_bytes()))`; el de `.git/taskcode/` va aparte (linea 244). Es la decision 3 de Carlos para `.taskcode/config.yml`, `docs/**` y `doctor-deploy`. Mutante: linea 226 a `.is_some_and(|t| false && legado::tiene_token(t.as_bytes()))`; `cargo test -p tc2 --lib --test actualizar_proyecto -- migrar legado token` da 59 y 4 passed, el mutante sobrevive. `token_y_ruta_invalida_bloquean` solo pone el token en `.git/taskcode/puertas.log`; `tokens` prueba `tiene_token`, no el cableado. Correccion: anadir al test un fichero versionado con token (p. ej. `.taskcode/config.yml` con `https://ana:x@host`) y exigir `precondicion bloquea motivo=token` con su ruta y `precondiciones=` uno mas.

### R1-02 (MENOR): `Accion::valor` repite `Hallazgo::valor` y queda un uso a mano

`Accion::valor` (migrar.rs:104) y `Hallazgo::valor` (doctor/mod.rs:107) tienen el mismo cuerpo sobre tipos distintos. Ademas `historia.rs:661` (test) sigue con `a.extra.iter().find(|(k, _)| *k == "hash")` en vez del `valor` nuevo.

### R1-03 (MENOR): falsos positivos de URL con usuario

`tiene_token` (legado.rs:675-683) no corta en `?`, `#` ni `,` tras `://`: `https://host.com?mail=a@b.com` o `https://host.com,ana@x.com` bloquean sin ser credencial (falla cerrado). Por lectura, sin reproducir: un fichero versionado no UTF-8 podria quedar sin mirar si `leer_varios` descarta su contenido.

### R1-04 (MENOR): casos sin test o sin cota ya reconocidos

Gitlink o symlink bajo `docs/doctor-deploy/**` copiado con su modo; `leer_git_taskcode` sin cota de tamano y con los bytes duplicados en `plan.locales`; symlink a fichero en `.git/taskcode/` se sigue con `fs::read`; `cadena.lock` (fila 77) ni se copia ni bloquea (desviacion decidida). Por lectura, sin reproducir.

### Reproduccion

- `cargo test -p tc2 --lib migrar`: 52 passed, 0 failed.
- `cargo test -p tc2 --test actualizar_proyecto --test convivencia_016`: 39 y 2 passed, 0 failed.
- Mutante de R1-01: sobrevive. Restaurado.
- Sin hallazgos en `blobs_de_bytes`, `de_legado`, `destino-repetido` ni en `construir_commit_de_entradas` con aplanado mas legado. Adenda del ADR coherente con el codigo.

Resolucion: R1-01 corregido en a11a25e6 (`token_y_ruta_invalida_bloquean` mete tambien un token en `docs/BOARD.md` versionado y exige su `motivo=token` y `precondiciones=3`; el mutante `false &&` de la linea del token versionado lo pone en rojo). R1-02 aceptado (la duplicacion con `doctor` pide un tipo compartido; el uso a mano de `historia.rs:661` se cambio a `valor` en a11a25e6). R1-03 aceptado (falla cerrado). R1-04 aceptado (pendientes ya declarados; la lectura de `.git/taskcode/` ya solo carga lo que va al legado, a11a25e6).

## Regla 4D

- Duplicacion: R1-02
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: R1-01 (el test de token no discrimina el cableado de lo versionado)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/estado/lectura.rs` y `git/estado.rs`: si `leer_varios` descarta lo que no es UTF-8 (R1-03).
- `migrar/aplicar.rs` y `i18n/catalogo/actualizar.rs`: mensaje de precondiciones.
- `doctor/mod.rs`: candidato 4D `valor`.
