# Brainstorm — TASK-209e, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a5ed37a79b2783305

## Riesgos, de mayor a menor dano
- La guía promete más de lo que hace `finish`: se quita «un merge a mano lo deja sin cerrar» como si cualquier merge a mano cerrara ya. Lo dispara redactar el cierre en general, sin las condiciones. La persona mergea con squash o rebase, o en GitLab con `ci`, y la tarea se queda en `en-revision` sin que la guía avise. He leído que squash y rebase no se detectan (`crates/tc2/src/i18n/catalogo/terminar.rs:57`) y que en GitLab con `ci` da `no-soportada` (`tests/terminar.rs:1417`). Mitigación: escribir en las dos guías «con merge commit» y nombrar sin rodeos el límite de GitLab con `ci`. Este punto es del rol de dominio; lo marco aquí por el daño que hace.
- Se rompe el tope de 100 líneas. Lo he medido: `docs/guia.md` y `docs/guia.en.md` tienen ya 100 líneas cada una, justo el tope `TOPE` (`tests/referencia.rs:150`). Cualquier línea nueva pone en rojo `guias_caben_en_el_tope_y_estan_enlazadas`. Consecuencia: hay que recortar texto que ya está protegido, o subir el tope. Mitigación: compensar línea por línea en las dos guías; subir `TOPE` solo con decisión explícita, nunca para salir del paso.
- Se rompen los tramos que ya están comprobados. `guias_dicen_lo_que_exige_a_la_persona` busca `revision-ia`, `regla-4d-sin-informe`, `](ci/revision-ia.md` y `revision-ia=ok` entre `tc2 finish TASK-001` y el siguiente `\n#`. También exige `TC2_TOKEN_PERSONA` en el párrafo justo antes del bloque de `finish`. Lo dispara meter un encabezado o un párrafo del modo sin puertas en medio. Mitigación: poner el modo sin puertas después del tramo de `finish` o al final de ese párrafo, sin encabezado nuevo entre medias.
- `ordenes_de_las_guias_pasan_el_parser` da rojo, o peor, un verde falso. Lo dispara meter en un bloque de código órdenes como `tc2 review TASK-001 --informe <dir>` o `tc2 hallazgos veredicto --salida <dir>`. El test ejecuta cada línea `tc2 ...` en una carpeta vacía y exige que salga sin `uso`, y que con una opción inventada sí salga `uso`. Si esa orden no lo cumple, hay que añadirla a `SIN_CONTROL`, y eso diluye la protección. Mitigación: comprobar antes las dos salidas de cada orden nueva; si no se puede, citarla en línea y no en un bloque.
- Rompe el aviso único. Un `>` nuevo para destacar el modo sin puertas cuenta como segundo aviso (`avisos <= 1`); además `git -C` está prohibido (`tests/referencia.rs:215`). Mitigación: escribirlo en prosa, y si hace falta git, `git merge --no-ff origin/<rama>` sin `-C`.
- Las dos guías divergen: una dice el modo sin puertas y la otra no, o cada una con otras condiciones (merge commit, GitLab, el `/auto` del «Atajo», que en modo local para en el merge). Lo dispara editar una sola o traducir libremente. Consecuencia: quien lee en inglés no cierra. Mitigación: cambiar las dos en el mismo commit y comprobar que cada aserción nueva recorre las dos con `GUIAS`.
- Las «dos mutaciones en rojo» acaban siendo un disfraz (regla 4D). Lo dispara una aserción que busca una palabra suelta («local», «merge») que la guía ya contiene por otro motivo: la mutación no pone el test en rojo, o lo pone por la causa equivocada. Mitigación: cada aserción ata un texto exclusivo al tramo de `finish`, y cada mutación se ejecuta y se ve fallar con el mensaje de su aserción.

## Puntos sin retorno
- ninguno: solo cambian documentación y tests, y se deshace con `git revert` en `develop`.

## Descartado a propósito
- La referencia generada (`docs/referencia*.md`) desfasada: la frase no sale ni en `referencia.rs` ni en el catálogo (lo he buscado); solo hay riesgo si se toca el catálogo.
- Concurrencia o dos ejecuciones: en una tarea solo de documentación no hay estado que corromper.
- CRLF en la copia de trabajo: los tests existentes ya normalizan `\r\n`, aunque `ordenes_de_las_guias_pasan_el_parser` lee sin normalizar. Ojo si se busca con `\n` en un test nuevo.

## Desacuerdos previstos
- Con arquitectura: si propone una sección o un encabezado propio para el modo sin puertas. Mi posición: no cabe (100/100) y además corta los tramos comprobados; tiene que ir dentro del paso 5.
- Con testing: si las mutaciones borran solo la frase nueva. Mi posición: una de las dos tiene que reintroducir «un merge a mano lo deja sin cerrar», o su equivalente en inglés, y verse en rojo; si no, nada impide que la frase vuelva.

## Suposiciones no verificadas
- Que el criterio «dos mutaciones» se refiere a dos aserciones nuevas en `tests/referencia.rs`, no en `src/referencia.rs`. Mirar `plan-final.md` de TASK-209e.
- Que en GitHub con `ci`, el merge a mano con merge commit ya cierra en `develop` (TASK-209d mergeada). Lo deduzco de `finish_en_ci_tras_merge_a_mano_lee_el_check_del_pr_mergeado`; no lo he ejecutado.
- Que `tc2 review --informe <dir>` en una carpeta vacía no sale con código 2. Para confirmarlo, ejecutarla en una fixture aislada.
- Que ninguna skill del plugin (`plugin/skills/*/SKILL.md`) repite la frase vieja con otras palabras. La búsqueda literal no la encontró; queda por buscarla por sentido.
