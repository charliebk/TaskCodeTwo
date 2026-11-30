# Salida brainstorm riesgos — TASK-122 (ronda 1)

## Riesgos, de mayor a menor dano
- **Se rompe el `ROADMAP.md` publicado de todos los repos** — si se toca `roadmap/mermaid.rs::bloque` (limites, orden de `classDef`, escapado, firma) cambian los bytes de los grafos por hito, `--comparar` da `desfasado` y cada transaccion regenera el fichero con commits de ruido — proteccion: los cambios en `bloque` solo anaden; la salida actual coincide byte a byte con `tests/fixtures/roadmap/referencia.md` sin regenerarla (`TC2_REESCRIBIR` prohibido en esta tarea).
- **Grafo completo sustituido por una nota con codigo 0** — `bloque` cambia el grafo por «_Grafo de este hito demasiado grande…_» a partir de 500 aristas o 50 000 caracteres (`mermaid.rs:102`); con ~170 tareas el proyecto se acerca; ademas «de este hito» es falso aqui. Disfraz — proteccion: en `--grafo` no se aplica el tope, o al pasarlo se avisa por stderr; nunca una nota silenciosa.
- **«Sin escribir nada» falso** — `situacion_en` llama a `estado::leer_fresco`, que hace `fetch` y escribe `refs/remotes/origin/taskcodetwo/tareas` y la marca de sincronizacion (`estado/lectura.rs:173-178`) — proteccion: escribir que cuenta como escribir (ni rama de estado, ni `tareas/`, ni indice, ni ficheros de trabajo; la ref remota y la marca si).
- **`--grafo` y `next` leen fotos distintas** — orden intermitente y prueba inestable — un solo `Situacion` por invocacion y la misma lectura que `siguiente.rs:67`.
- **Aristas a dependencias inexistentes o IDs no `TASK-`** — Mermaid crea nodos fantasma; `id_de` funde `raro-1` y `raro_1`; los duplicados se declaran dos veces — mismo criterio que `grafo_del_hito` (`generar.rs:346`): la inexistente no se dibuja y el duplicado sale una vez, el primero.
- **Combinaciones de argumentos** — hoy `orden` solo acepta uno (`mod.rs:259`); si se cuela `--escribir` una orden de solo lectura publica — cualquier combinacion con `--grafo` da `Uso`; `USO_ROADMAP` en los dos idiomas.
- **Duplicacion (4D)** — un segundo emisor o escapado Mermaid diverge con el tiempo — una sola hoja Mermaid; `flowchart TD`, `classDef`, `#quot;` solo en `roadmap/mermaid.rs`.

## Puntos sin retorno
- Ninguno: orden de solo lectura. Excepcion: un `ROADMAP.md` con otros bytes deja commits de regeneracion en la rama de estado de cada repo.

## Descartado a proposito
- Transaccion ajena durante la lectura: `Vista` lee una sola ref y un commit.
- Codificacion de la consola de Windows: `roadmap` sin opciones ya imprime esos caracteres.
- Ciclos en Mermaid: `flowchart` los dibuja; las atascadas tienen su clase.

## Desacuerdos previstos
- Con arquitectura: no cambiar el comportamiento por defecto de `bloque`; el grafo completo entra por parametro o funcion hermana en la misma hoja.
- Con arquitectura/testing: no quitar el `fetch` para cumplir «no tocar `.git`»; romperia la coincidencia con `next`.

## Suposiciones no verificadas
- Que significa «coincide con el orden de `next`» (orden de declaracion segun `orden.orden`, o solo listas y en marcha): confirmarlo con dominio.
- Donde van descartadas, atascadas, ilegibles y en pausa.
- Si el proyecto real esta cerca de 500 aristas / 50 000 caracteres (no medido).
- Que `lib.rs` quita `--json` a `roadmap --grafo` como a `roadmap` (`mod.rs:256`).
