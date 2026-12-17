# Brainstorm — TASK-209e, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: ad0a968e650c7388b

## Comprobabilidad del enfoque
Sin enfoque previo. Sí se puede comprobar desde fuera: es un cambio de documentación, y `crates/tc2/tests/referencia.rs` ya lee `docs/guia.md` y `docs/guia.en.md` como texto. Hoy ningún test asevera nada sobre el modo sin puertas ni sobre «merge a mano», así que si no se añade una aserción nueva, el criterio «dos mutaciones en rojo» no tiene nada que poner en rojo.

## Pruebas que hacen falta
- Cada guía explica el modo sin puertas en su sitio: dentro del tramo de `## 5` aparecen `modo_revision: local` y `--informe`, y `finish` sin PR. Se comprueba contra los ficheros reales de `docs/`, recorriendo `GUIAS`. Mutación que la pone en rojo: borrar ese párrafo solo en `guia.en.md`. Si sigue en verde, el bucle no recorre los dos idiomas.
- Ninguna guía conserva la afirmación antigua: ni «un merge a mano lo deja sin cerrar» ni «a manual merge leaves it unclosed». Se comprueba contra los mismos ficheros. Mutación: devolver la frase literal a una de las dos guías.
- Lo que dice ahora la guía sobre el merge a mano coincide con 209d. En GitHub cierra y en GitLab sale `no-soportada`, así que se asevera el código `no-soportada` en el tramo de `finish`. Se comprueba contra la guía. Mutación: quitar la mención a GitLab. Es la red positiva que tapa el hueco de la negativa de la línea anterior.
- Cada orden nueva que se meta en un bloque (`tc2 review TASK-001 --informe ...`, `tc2 hallazgos veredicto --salida ...`) pasa el parser real. No hace falta test nuevo: ya lo cubre `ordenes_de_las_guias_pasan_el_parser`. Se comprueba contra el binario. Mutación: escribir `--informes` en la guía y ver que sale `uso`.
- Comprobación por mutación de las dos primeras: cuatro ejecuciones de `cargo test -p tc2 --test referencia` (2 aserciones × 2 idiomas), todas en rojo. Se dejan anotadas en el `## Resultado`.

## Lo que se rompe de lo existente
- `guias_caben_en_el_tope_y_estan_enlazadas` (`TOPE = 100`): las dos guías tienen ya exactamente 100 líneas (verificado: el aviso de convivencia ocupa las líneas 99 y 100). Una línea neta más la pone en rojo. Subir `TOPE` relaja la decisión 1 del plan de TASK-062b: solo vale si se explica. Mi posición es comprimir, no subir.
- `guias_dicen_lo_que_exige_a_la_persona`: el tramo que va desde `tc2 finish TASK-001` hasta el siguiente `#` tiene que seguir conteniendo `revision-ia`, `regla-4d-sin-informe`, `](ci/revision-ia.md` y `revision-ia=ok`. El párrafo justo antes del bloque de `finish` tiene que seguir llevando `TC2_TOKEN_PERSONA`. Se rompe si el modo sin puertas se mete con un encabezado justo detrás de `finish`. No hay motivo legítimo para relajarlo: se reordena el texto.
- `ordenes_de_las_guias_pasan_el_parser`: rompe si el texto nuevo menciona `taskctl` fuera del aviso, o cita una `/skill` que no existe. No cambia ninguna expectativa.

## No cubierto a propósito
- Que la explicación sea clara o correcta para una persona: no se puede aseverar. Lo cubre la revisión por pares, leyendo las dos guías.
- Que el «Atajo: el modo automático» («para solo en las dos puertas») siga siendo cierto en `Local`: es regla de dominio. Si dominio decide cambiar la frase, la prueba se añade a la misma función, no aparte.

## Coste de mantenimiento
Las aserciones buscan fragmentos literales de prosa en dos idiomas: cada vez que se reescriba la guía, toca el test, y la negativa se esquiva con solo parafrasear. Para que envejezcan mejor, conviene anclarlas a identificadores del código (`modo_revision: local`, `--informe`, `no-soportada`) y no a frases. Con `TOPE` en 100 y sin margen, la siguiente tarea que toque las guías vuelve a chocar.

## Desacuerdos previstos
- Con arquitectura y dominio, sobre si se añade una sección o un párrafo a cada guía. El margen es cero líneas: o se comprime, o se sube `TOPE` con su motivo escrito. Lo que no vale es subirlo sin decir por qué.
- Con quien proponga un test aparte que duplique el cierre `pos` y la lectura de `GUIAS`. Para no duplicar (Regla 4D), mejor extender `guias_dicen_lo_que_exige_a_la_persona` o sacar el helper común.
- Con una lectura literal del criterio: las «dos mutaciones» se hacen sobre la guía, no sobre el código Rust. En cada idioma tienen que salir en rojo, o el criterio queda a medias.

## Suposiciones no verificadas
- Que «modo sin puertas» es `modo_revision: local` (209a-c) más el cierre tras un merge a mano de 209d. Para confirmarlo, mirar el plan de TASK-209 en la rama.
- Que 209e no toca `referencia::markdown`. Si lo toca, `referencia_publicada_es_la_generada` exige regenerar con `TC2_ESCRIBIR_REFERENCIA=1`.
- Que `tc2 hallazgos veredicto --salida x`, lanzado fuera de un repo, no sale con código 2. Hay que lanzarlo en la fixture antes de citarlo en la guía.
- Que `crates/tc2/src/regla4d/alcance.rs` (cita `docs/guia.md`) no depende del contenido de la guía. Hay que leer sus tests en las líneas 150-220.
- Ejecución: `cargo test -p tc2 --test referencia`, con cerrojo o `target` propio para no solaparse con otras verificaciones.
