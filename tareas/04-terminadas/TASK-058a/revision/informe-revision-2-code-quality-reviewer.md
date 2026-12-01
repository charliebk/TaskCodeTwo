# Informe de revision — TASK-058a (ronda 2)

- Commit revisado: dfb23a0097e3c0ab19643525921d1ec45244dc1b (HEAD de la rama b4669196 solo anade el commit de la peticion; `git diff dfb23a00 HEAD -- crates` vacio)
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Sin hallazgos nuevos. Los dos IMPORTANTES de la ronda 1 quedan verificados como
resueltos (ver «Verificacion de la ronda 1»). El MENOR de la ronda 1 (MEN-1) queda
tambien cubierto por el diff de la correccion; no es hallazgo de esta ronda.

## Verificacion de la ronda 1

Clon limpio en la rama de la tarea, fuera del repo original. Solo se han corrido los
tests de lo que se verifica (`cargo test -p tc2 --lib -- metricas`: 13 ok, 0 fallos;
`cargo test -p tc2 --test metricas`: 4 ok, 0 fallos). La suite completa de `tc2` no se
ha ejecutado en esta ronda.

Cada mutante se aplico en el clon, se corrieron ambas suites y se revirtio con
`git checkout`:

- IMP-1, `hasta_el_dia` con `d < h` (`crates/tc2/src/metricas/mod.rs:105`): ROJO.
  Falla `metricas::tests::hasta_por_el_ultimo_finish_en_el_tiempo`. La suite de
  integracion sigue en verde (no cubre este filtro).
- IMP-1, sin filtro `--hasta` (`retain` quitado, `mod.rs:105`): ROJO en el mismo test.
- IMP-1, `dia_cierre` por el ultimo `finish` del fichero y no del tiempo
  (`crates/tc2/src/metricas/fila.rs:146`): ROJO en el mismo test.
- IMP-2, mediana sustituida por media (`crates/tc2/src/metricas/agregado.rs:81`): ROJO
  en `metricas::agregado::tests::mediana_y_no_media` (los datos 10, 90, 20 dan 20 con
  la mediana y 40 con la media).

Resultado: IMP-1 `corregido` (verificado), IMP-2 `corregido` (verificado).

Correccion MEN-1 (repos homonimos y `--repo` repetido): cubierta por
`etiquetas_de_repos_homonimos` (unit) y `proyecto_por_la_raiz_y_repos_repetidos`
(integracion), ambas en verde. No se ha construido un caso de mutacion para ella.

## Busqueda de fallos nuevos en la correccion

Revisado el diff de la ronda: `fuente::abrir` ahora resuelve la raiz principal antes
de leer el estado (`crates/tc2/src/metricas/fuente.rs:118`), el orden deduplica
`--repo` por raiz canonica (funcion `orden` en `crates/tc2/src/metricas/mod.rs`), y las etiquetas
distinguen repos homonimos. No se ha encontrado un caso que rompa la correccion ni un
CRITICO. No se ha reproducido nada contra los repos reales de la evidencia.

## Notas fuera de la tabla (MENOR, no abren ronda)

- La etiqueta de un repo homonimo es su ruta entera (`etiquetas`, `mod.rs:81`). Con
  rutas de `git worktree list` (barras hacia delante) queda mezclado en Windows.
  Cosmetico, sin efecto sobre las cifras. No reproducido en esta ronda.
- `fuente::abrir` ahora llama a `localizar_principal` antes que a `estado::leer`, asi
  que un directorio que no es repo puede dar el motivo `no-es-repo` en vez del error
  previo. No se ha comprobado cual de los dos mensajes es el esperado.

## Regla 4D

- Duplicacion: cumple. Las etiquetas, `Abierto` y `abrir` tienen nombres parecidos a
  otros del crate, pero hacen cosas distintas y no hay incoherencia nombrable.
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: cumple. Los dos tests nuevos aseveran valores concretos (20 frente a 40, 2
  frente a 1,5, el conjunto de filas que quedan), y los mutantes lo confirman.

## Lecturas fuera del contexto permitido

- `tareas/03-en-revision/TASK-058a/revision/informe-revision-1-code-quality-reviewer.md`:
  para saber que hallazgos verificar.
- `crates/tc2/src/git/rama.rs`: para entender `localizar_principal`, que usa
  `fuente::abrir`.
- `crates/tc2/src/metricas/fila.rs` (lineas 136-150) y `agregado.rs` (lineas 70-86):
  para situar los mutantes sobre las lineas exactas.
- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-058a-r2-calidad`: borrado al
  terminar; no tenia commits nuevos ni cambios sin guardar.
