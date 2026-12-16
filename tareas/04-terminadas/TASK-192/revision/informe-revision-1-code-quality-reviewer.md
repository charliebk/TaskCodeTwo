# Informe de revision — TASK-192 (ronda 1)

- Commit revisado: ff736919805cbcad365f42d9e9772d4f1864222c
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido (5c4c7011) | crates/tc2/tests/git_binario.rs:105 | implementacion |
| IMP-2 | IMPORTANTE | corregido (5c4c7011) | crates/tc2/src/git/puerto.rs:872 | implementacion |
| MEN-1 | MENOR | aceptado | tareas/03-en-revision/TASK-192/tarea.md (criterio 2) | especificacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

### IMP-1 — el test de integracion con `subst` no distingue `/dev/null` del valor nuevo (disfraz)

Reproduccion (clon propio, `cargo test -p tc2 --locked --test git_binario`): en verde (3 passed). Mutacion: en `ruta_sin_hooks` se cambia `if !cfg!(windows)` por `if true`, de modo que en Windows se vuelve a `core.hooksPath=/dev/null`. Resultado: `un_hook_en_la_raiz_de_la_unidad_no_corre_con_guardar ... ok`, 3 passed. El test pasa igual con el valor viejo y con el nuevo. El motivo es el que la adenda ya admite: con Git 2.56 `/dev/null` no se resuelve en `X:\dev\null`, asi que el hook nunca corre con ninguno de los dos valores. La unica mutacion que lo pone rojo (la de la autorrevision: poner `X:\dev\null` con letra) no es la que importa: nadie pondria eso. El control positivo si es honesto (git con la ruta absoluta de la unidad ejecuta el hook y el test lo comprueba con el testigo), pero solo demuestra que el montaje funciona, no que el cambio protege. El nombre y el comentario del test prometen proteger contra N3; no lo hace. Accion: reetiquetarlo como prueba de humo/regresion que no discrimina (y decirlo en el Resultado), o dejarlo solo como control; la unica red real del cambio es el test unitario.

### IMP-2 — el test unitario falla en Linux/macOS (no verificado)

`los_hooks_se_buscan_bajo_un_fichero` no lleva `#[cfg(windows)]`. Fuera de Windows el valor es `/dev/null`, que es un dispositivo de caracteres: `Path::is_file()` (metadata.is_file) devuelve false, asi que `assert!(padre.is_file())` fallaria. Lo que si se verifico en Windows: con la mutacion de IMP-1 el test cae con `/dev/null/pre-commit: el padre no es un fichero` (esto confirma que la asercion trata `/dev/null` como no-fichero). `ci.yml` corre `ubuntu-latest` y `macos-latest`. No ejecutado en Linux (no hay entorno): marcado como no verificado; caso a ejecutar: `cargo test -p tc2 --lib git::puerto::tests::los_hooks_se_buscan_bajo_un_fichero` en Linux, esperado: fallo en la asercion `is_file`. Correccion: `#[cfg(windows)]` o aceptar `exists() && !is_dir()`.

Mutacion util: el unitario SI discrimina en Windows (rojo al volver a `/dev/null`, como arriba) y es la red real de regresion. Su limite: comprueba la ruta que devuelve `rev-parse`, no que git deje de ejecutar hooks; sustituye la prueba de comportamiento que la realidad no permite reproducir.

### MEN-1 — el criterio 2 pide algo que la realidad desmiente

Criterio 2: "Un hook pre-commit en la ruta que resolvia /dev/null no se ejecuta con tc2 guardar". Con Git 2.56 ese hook tampoco se ejecutaba antes del cambio (la adenda y el comentario de puerto.rs lo dicen), asi que el criterio se cumple de forma trivial y no demuestra el arreglo. Hay que decirlo en el `## Resultado` de la tarea (no marcarlo como cumplido sin matiz): el criterio 1 es el que sostiene el cambio. Es defecto de especificacion: el criterio asumia que el ataque de N3 se reproducia.

### Texto de la adenda y del comentario

Cierto en lo comprobable: el unitario confirma que bajo `/dev/null` `rev-parse` devuelve `/dev/null/pre-commit` en esta maquina (no `C:\dev\null\...`); la adenda afirma que "lo resuelve en la raiz de la unidad (`C:\dev\null\pre-commit`)" como hecho de N3 y a la vez que no se reprodujo: ambas frases conviven sin contradiccion, pero la primera esta redactada como hecho y deberia decir "segun la auditoria". No lo cuento como hallazgo aparte. No se encontro otro defecto de correccion: el valor es un fichero que existe, hay fallback a `ntdll.dll`, y `Git::comando` es el unico uso.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple (OnceLock + dos funciones pequenas, proporcionado)
- Disfraz: IMP-1 (el test de integracion pasa igual con el valor viejo); IMP-2 relacionado

## Lecturas fuera del contexto permitido

Ejecucion unicamente en el clon propio; ninguna lectura fuera del contexto, salvo `git diff` de crates/ y `.github/workflows/ci.yml` (para ver la matriz de SO de IMP-2).
