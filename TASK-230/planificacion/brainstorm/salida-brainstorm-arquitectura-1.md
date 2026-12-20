## Enfoque propuesto, con rutas y nombres concretos

- **Criterio 1 (Atajo de las guías).** El «Atajo» es una sola línea en cada guía:
  - `docs/guia.md:93`: «Con el plugin de TaskCode 2, `/auto TASK-001` encadena los pasos 3 a 5 y para solo en las dos puertas; …».
  - `docs/guia.en.md:93`: la misma frase en inglés.
  - Hoy promete que para «solo en las dos puertas». En `modo_revision: local`, `/auto` también para en el merge, que hace la persona. Lo dice la skill `plugin/skills/auto/SKILL.md:37-47` («nunca merges: el merge lo hace la persona») y `:85-86` (sin lote en modo local).
  - Propuesta: alargar esa misma línea con una cláusula. Ejemplo en es: «…y para solo en las dos puertas; con `modo_revision: local` para también en el merge, que haces tú». La misma en en.
  - Las dos guías tienen exactamente 100 líneas (medido) y `crates/tc2/tests/referencia.rs:150` fija `TOPE = 100`. Una línea nueva no cabe, así que se alarga la existente.
- **Test del criterio 1.** Va en `crates/tc2/tests/referencia.rs`, extendiendo `guias_dicen_lo_que_exige_a_la_persona` (línea 291), que ya trocea las guías por secciones (`pos`, `find("\n#")`).
  - Toma el tramo que empieza en la línea que contiene `` `/auto TASK-001` `` y llega hasta el siguiente `\n#`.
  - Exige que contenga `modo_revision: local` y `merge`.
  - Se ancla en `/auto TASK-001` y no en el título «Atajo»/«Shortcut» porque el ancla es igual en los dos idiomas.
  - No vale buscar en toda la guía: el paso 5 ya contiene `modo_revision: local` (`guia.md:87`), y eso sería un falso verde.
- **Criterio 2 (test de `revisado_en_ci`).** El atajo está en `crates/tc2/src/terminar/mod.rs:452-456`: con un informe guardado del commit `head` de origen `Ci` y veredicto `Verde`, devuelve `Ok(())` sin llamar a `(e.conectar)()` (línea 457).
  - El test nuevo va en `crates/tc2/tests/terminar.rs`, junto a `finish_en_ci_tras_merge_a_mano_lee_el_check_del_pr_mergeado` (línea 1242), y se monta solo con piezas que ya existen:
    - `en_revision(&f, &g, repo(&f), &FEATURE)` (línea 101): tarea en revisión con `CONFIG_REVISOR` (modo `ci`, `revisor_id: 99001`) y el informe verde de la cabeza ya guardado. `guardar_informe_verde` llama a `guardar_informe_de(.., (&sha, false))` (`tests/comun/terminar.rs:58-68`), y `InformeTarea::nuevo` deja `origen: Origen::Ci` (`src/hallazgos/mod.rs:2063`).
    - `mergear_a_mano(&f, &bare, "persona")` (línea 513): merge `--no-ff` publicado.
    - `finish(&g, &clon, &Nada)`: `Nada` (`tests/comun/plataforma.rs:200`) hace `panic!` si se conecta.
  - Asserts: `Resultado::Ok`, `rama=RAMA`, sin `pr=`, y `estado_en(&f, &bare) == "terminada"`.
  - Sin tocar producción.
- **Precedente interno:**
  - `finish_sin_puertas_cierra_la_rama_mergeada_sin_conectar` (`terminar.rs:543`) es el mismo test en modo `local`, con `en_revision_local` y `Nada`. Este es su gemelo en `ci`.
  - Para la guía, el precedente es TASK-209e, que añadió el tramo `paso5` al mismo test (`referencia.rs:360-367`).

## Que se extiende y que se crea

- Se extienden `docs/guia.md:93` y `docs/guia.en.md:93`: una cláusula en la misma línea, sin líneas nuevas.
- Se extiende `guias_dicen_lo_que_exige_a_la_persona` (`tests/referencia.rs:291`) con el tramo del Atajo. No se crea un test aparte: la función ya recorre `GUIAS` y tiene el `pos` con mensaje.
- Se crea un test en `tests/terminar.rs`, p. ej. `finish_en_ci_tras_merge_a_mano_con_el_informe_ya_guardado_no_conecta`. No hace falta ningún ayudante nuevo.
- No se toca `src/`, ni `plugin/skills/auto/SKILL.md` (ya dice lo correcto), ni `docs/referencia*.md` (no tienen el Atajo).

## Limites que cruza

- Contrato de documentación: las guías están vigiladas por cuatro tests de `referencia.rs`. La cláusula nueva tiene que respetarlos:
  - el tope de 100 líneas (líneas 385-400);
  - sin `git -C` (línea 215);
  - cada `` `/x` `` citada es una skill que existe (líneas 242-259); `/auto` existe;
  - un solo bloque `>` (línea 273);
  - sin marcas de migración (TASK-218, líneas 405-444).
- Orden con TASK-229: esa parte alarga la línea 97 de las mismas guías y añade un test a `referencia.rs`. Esta parte va después (`dependencias: ["TASK-229"]`) y toca la línea 93 y otro tramo del test. El merge no debería chocar, pero la rama sale de un `develop` con 229 ya integrada.
- No cruza ningún contrato de salida del CLI: ningún informe ni clave cambia.

## La decision de diseño que mas te preocupa

- Dónde se ancla la aserción del criterio 1. Si se busca `modo_revision: local` en toda la guía, el test sale en verde sin tocar el Atajo, porque el paso 5 ya lo dice (`guia.md:87`, `guia.en.md:87`). Tiene que medirse en el tramo que empieza en `` `/auto TASK-001` `` y termina en el siguiente encabezado, y comprobarse que borrar la cláusula lo pone en rojo. Suposición no verificada: que la sección «Si algo falla» siga empezando por `\n## ` tras TASK-229 (229 solo alarga una línea, no cambia encabezados).
