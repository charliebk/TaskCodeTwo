## Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno

- **Un test del atajo que sale en verde sin probar el atajo (falso verde).** `revisado_en_ci` (`crates/tc2/src/terminar/mod.rs:444`) solo llega al atajo de las líneas 452-456 en este camino:
  - modo `Ci` en la base de antes del merge (`tras_el_merge`, línea 424);
  - la rama ya mergeada con merge commit;
  - la tarea aún `en-revision`.
  
  Escenarios del fallo:
  - Si el test deja la tarea `terminada` antes de la segunda llamada, `finish` sale antes con `SinCambios` y el atajo no se ejecuta. Es lo que pasa hoy en `finish_en_ci_tras_merge_a_mano_lee_el_check_del_pr_mergeado` (`tests/terminar.rs:1277-1278`), y por eso existe el MEN-1 de TASK-209d.
  - Si el informe guardado es de origen `local` (`guardar_informe_de(.., true)`) o de otro commit, la condición de la línea 454 es falsa y `Nada` hace `panic!`: el test cae en rojo por la razón equivocada.
  - Mitigación:
    - comprobar en el mismo test que antes de `finish` la tarea está `en-revision` (`estado_en`) y que el informe guardado es del `HEAD` de la rama (`guardar_informe_verde`, `tests/comun/terminar.rs:58-68`, que guarda origen `Ci`);
    - mutar a mano la línea 454 a `if false` y ver el rojo por el `panic!` de `Nada`.
- **La aserción de la guía mide el sitio equivocado.** `modo_revision: local` ya aparece en el paso 5 (`docs/guia.md:87`, `docs/guia.en.md:87`). Un `guia.contains(..)` global no detecta que el Atajo (línea 93) siga prometiendo «solo en las dos puertas». Mitigación: tramo acotado desde `` `/auto TASK-001` `` hasta el siguiente encabezado, y la mutación de borrar la cláusula tiene que ponerlo rojo.
- **La guía pasa del tope.** Las dos tienen 100 líneas y `TOPE = 100` (`tests/referencia.rs:150`). Una línea nueva rompe `guias_caben_en_el_tope_y_estan_enlazadas` (línea 385). Mitigación: alargar la línea 93, no subir el tope (subirlo es relajar una decisión de TASK-062b).
- **La frase choca con otras reglas de las guías:**
  - un segundo bloque `>` (`referencia.rs:273`, `avisos <= 1`);
  - citar `` `/merge` `` u otra skill que no existe (líneas 242-259);
  - nombrar `taskctl` fuera del aviso (línea 269).
  - Mitigación: texto plano en la misma línea, sin `>` y sin citar más skills que `` `/auto` ``.
- **La frase promete algo que el plugin no hace.** Si dice que `/auto` «mergea» o «cierra» en modo local, es falso: `plugin/skills/auto/SKILL.md:46-47,55-56` prohíbe mergear y lanzar `finish`. Mitigación: decir que para y que el merge lo hace la persona, con las palabras de la skill.

## Estados intermedios y fallos parciales

- Cierre cortado tras guardar el informe: es justo el caso que el atajo protege. `revisado_en_ci` guarda el informe (línea 500) y el cierre posterior falla, p. ej. por un corte de red en la transacción. Con el atajo, un `finish` repetido no vuelve a conectar. El test reproduce ese estado sin simular el corte: guarda el informe con la transacción de `GuardarRevision` (`tests/comun/terminar.rs:88-91`), como haría la primera pasada.
- Merge publicado y estado sin adelantar: `mergear_a_mano` (`tests/terminar.rs:513`) publica `develop` desde otro clon. El `clon` del test no ha hecho `fetch`. Hay que contar con que `finish` traiga `origin/develop`, como en el test gemelo de la línea 1242 (que pasa con el mismo montaje).
- TASK-229 a medias: si 229 no está integrada cuando empieza esta, su línea 97 y su test nuevo de `referencia.rs` faltan. No rompe esta parte, pero el merge de las dos ramas puede chocar en `referencia.rs` si las dos extienden el mismo test. Mitigación: `dependencias: ["TASK-229"]` ya obliga al orden; esta rama sale de un `develop` con 229 dentro.

## Compatibilidad hacia atras

- Sin cambios en `src/`: ningún contrato de salida, formato de informe ni estado persistido cambia.
- Las guías son documentación pública: la cláusula nueva no puede nombrar las marcas de migración ocultas por TASK-218 (`tests/referencia.rs:405-411`). Esta frase no las necesita.
- La versión inglesa tiene que decir lo mismo. Si solo se arregla `guia.md`, el test por guía (bucle `for (_, fichero) in GUIAS`) cae en rojo en `guia.en.md`, que es lo que se busca.

## Vuelta atras

- Todo se revierte con el commit: dos líneas de documentación y dos tests. No queda nada persistido ni en la rama de estado.
- Si el test nuevo de `finish` resultara frágil, p. ej. por depender del `fetch` del clon, se revierte solo ese test sin tocar las guías.

## El riesgo que mas te preocupa

- Que el test del atajo pase sin ejecutarlo. Bastaría que la tarea ya no estuviera `en-revision`, o que el informe guardado no fuera de origen `Ci` del `HEAD`. Así se cerraría otra vez el MEN-1 con un falso verde, como el test de la línea 1277 que lo originó. El test tiene que fijar las precondiciones con asserts antes de `finish`, y la mutación de la línea 454 tiene que dar rojo.
- Comprobado en el código, no ejecutado: `Terminar` exige el informe de la CI del commit mergeado con la sección de la Regla 4D (`src/ciclo/operacion.rs:1060-1075`, `regla-4d-sin-seccion`). El informe de `guardar_informe_verde` la cumple, porque `finish_en_verde_mergea_termina_y_repetir_converge` (`tests/terminar.rs:354-357`) cierra en modo `ci` con `en_revision`, que lo guarda. Aun así, si el test nuevo diera `regla-4d-sin-seccion`, el fallo estaría en el montaje del test, no en el atajo.
