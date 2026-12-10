# Plan — TASK-179: descartar el codigo movido en los candidatos 4D

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 45 min (de la rama abierta al cierre con merge; senales: 3 ficheros de codigo previstos (`git/diff.rs`, `regla4d/duplicacion.rs`, `hallazgos/orden.rs`), 1 capa, 3 criterios)

Hoy un fichero movido se reconoce por los renombrados de git (`diff -M`). Esa heuristica falla en los dos casos de IMP-3 e IMP-4 de TASK-170c:
- con una copia exacta que ordena antes, git empareja el renombrado con la copia;
- con mas de la mitad reescrita, git no da renombrado.

Se deja de depender de ella:

1. **`git::borrados(git, dir, op, desde, hasta)`** sustituye a `renombres`. Da los ficheros de `desde` que ya no estan, del worktree o de `hasta`, con `diff --name-only -z --no-renames --diff-filter=D`.
2. **`duplicacion::sin_movidos(lista, borrados)`**, funcion pura. Para cada ruta borrada `o` que aparece como original de algun candidato, elige un unico destino entre las rutas nuevas que la copian. Se queda con la primera que cumpla, en este orden:
   - el mismo nombre de fichero (el movimiento tipico conserva el nombre);
   - mas bloques compartidos con `o`;
   - la primera por ruta.
   Solo se quita el par `(o, destino)`; un candidato que se queda sin originales desaparece. Las demas copias de `o` siguen saliendo (criterio 3).
3. `leer_candidatos` usa `borrados` y `sin_movidos` en lugar del filtro con `renombres`.

Asi:
- Criterio 1: el movido conserva el nombre y gana a la copia exacta, aunque esta ordene antes.
- Criterio 2: el reescrito es el unico que copia a `o`, o el de su nombre, y se descarta aunque comparta menos de la mitad.
- Criterio 3: la copia real con otro nombre sigue.

## Reutilizacion (Regla 4D)

- Se reutilizan `exigir` y `Subcomando::Diff` de `git/diff.rs`, `Candidato` y el `hasta` de TASK-178.
- `renombres` se sustituye: queda sin usos, asi que se borra, no se duplica.
- Se reutilizan los tests de `orden.rs` (`repo_con_copias`, `candidatos_con_prefijos_mnemonicos_y_fichero_movido` y `candidatos_del_head_sin_checkout`), que deben seguir en verde.

## Riesgos aceptados y que los contiene

- Si un fichero borrado se parte en dos ficheros nuevos, solo uno cuenta como destino; el otro sale como candidato. Es una pista que la revision comprueba, no un hallazgo.
- Si el destino real tiene otro nombre y hay una copia exacta con el mismo nombre que el original, se descarta la copia y sale el movido. Hay una sola pista en cualquier caso.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1: test de unidad de `sin_movidos` con una copia exacta `a/copia.sh`, que ordena antes, y el movido `z/b.sh`. Sale solo la copia.
- Criterio 2: test de unidad con el movido reescrito, que comparte un bloque, como unico candidato de `o`. No sale nada.
- Criterio 3: test de unidad con el movido y una copia real con otro nombre. Sale la copia. Ademas, un test de `orden.rs` en un repo real: movido y reescrito en el commit, con `--head`.
- Ninguno es pesado.

## Lo que necesita decision de una persona

Nada: no hay decisiones abiertas y el plan cabe en una hora.
