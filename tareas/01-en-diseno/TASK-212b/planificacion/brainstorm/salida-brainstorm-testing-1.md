# Brainstorm — TASK-212b, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: a1cf9a2f374a06928

## Comprobabilidad del enfoque
Sin enfoque previo. Se puede demostrar desde fuera, con git real: comparar el oid del blob (`git rev-parse <base>:<ruta>` o `git hash-object <fichero>` frente a `rev-parse taskcodetwo/tareas:legado/<ruta>`) comprueba el «byte a byte» sin que el test tenga que decodificar nada. La línea `accion` de `--simular` es observable y ya se prueba así.

## Pruebas que hacen falta
- C1, test principal (amplía `repo_aplicable` de `tests/actualizar_proyecto.rs:1037`, en un test nuevo). Tras un verde, cada una de las 9 rutas del criterio tiene en `legado/` el mismo oid que en `<base>`. Las de `.git/taskcode/` reutilizan `COMUN_016` de `tests/convivencia_016.rs:25`, sin `cadena.lock`, y van a `legado/git-taskcode/<rel>`. Recurso: el bare y el marcador. Qué lo pone en rojo: quitar un patrón del código que copia.
- La lista esperada se escribe literal en el test, no se deriva de `legado::FILAS`. Si se deriva, quitar la fila del catálogo vacía los dos lados y el test sigue verde: es un disfraz. Quitar una fila ya lo detecta `es_la_tabla_del_adr`.
- Byte a byte de verdad. El fixture lleva un comentario `#` con CRLF en `config.yml` y un byte no UTF-8 (`0xF1`) en `gitflow-*.log`. Recurso: git real. Qué lo pone en rojo: copiar `plana_016` en vez del texto, o pasar el fichero por `String`. Hoy `Cambio.contenido` es `String` (`git/estado.rs:21-25`) y `leer_blobs` usa `from_utf8_lossy` (`git/estado.rs:235`), así que con los tipos actuales este test sale rojo.
- Mismo commit. `legado/**` aparece en el commit `m["estado"]` del marcador junto a los `tarea.md` (`git diff-tree -r --name-only estado^ estado`). No está en el padre aplanado, ni en `actualizar/formato-2`, ni en el árbol de `develop`. Qué lo pone en rojo: meter los `Cambio` de legado en `rama_formato2` (`historia.rs:238`) o en el aplanado.
- C2, una acción por fichero. Cada fila `legado` sale en el plan con `hash=` igual al sha256 de los bytes, calculado en el test. `.git/taskcode/*` sale con su ruta de origen. Recurso: `--simular` sobre `repo()`. Qué lo pone en rojo: hashear el texto decodificado (con el fixture `0xF1` cambia), o emitir una sola acción por carpeta.
- Misma lectura. Se añade una línea a `gitflow-*.log` entre `--simular` y `--plan <h>`. Resultado esperado: `rechazada motivo=plan-distinto`, las refs como antes (`como_antes`) y nada en el bare. Qué lo pone en rojo: que `construir` vuelva a leer el fichero sin comparar con el hash del plan.
- `CHANGELOG.md` conserva su oid entre `<base>` y `actualizar/formato-2`, no existe `legado/CHANGELOG.md` y ninguna acción lo nombra con `decision=legado`. Es un guardarraíl que sale verde desde el primer día, y se dice así. Qué lo pone en rojo: filtrarlo en `historia.rs:232` o meterlo en la lista de copia.

## Lo que se rompe de lo existente
- `simular_lista_el_plan_sin_tocar_nada` (`:145`): el prefijo exacto de la línea final cambia si se añade un recuento `legado=N` antes de `plan=`. Es legítimo si se añade la clave y se dice. `repo()` ya trae `config.yml`, así que aparece una acción nueva.
- `hecho_a_mano_y_sin_clasificar` y los recuentos `nombran`/`sin-clasificar`: cambian si `BOARD.md` e `INDEX.md` pasan a estar clasificados por el catálogo. Es legítimo si el catálogo los clasifica. Hay que comprobar que hoy los cuentan.
- `CLAVES_VERDE` (`:1110`): cambia solo si el criterio de salida gana una clave nueva. Eso es de la parte c, así que en la b no debería moverse; si se mueve, es una desviación.
- Los tests que usan `hash_simulado` se adaptan solos, porque el hash se calcula en el propio test. `reanuda_con_head_en_formato_2` deja de ser red si el fixture no tiene `.git/taskcode/`: hay que añadírselo para que el reanudar con legado quede cubierto.

## No cubierto a propósito
- Que alguien escriba en `.git/taskcode/` a mitad de la lectura: la carrera no se puede reproducir de forma determinista. La red es la prueba de plan-distinto.
- La ejecución real sobre Topoplanet: es evidencia de la parte d, fuera de la suite.
- `cadena.lock` (fila 77, precondición), `config-2.yml` (fila 35) y la regla `no-inventariado` para ficheros: no están en los criterios de la parte b. Si arquitectura los mete, que traigan su propio test.

## Coste de mantenimiento
La lista literal del test duplica a propósito una parte del catálogo: una fila de fichero nueva obliga a tocar el catálogo, el ADR y este test. Es el precio de que la mutación se pueda detectar; si no se acepta, no hay forma de probar el «quitar una ruta».
Cambiar `Cambio` a bytes, o crear un camino paralelo para blobs, toca todos los que construyen commits. Un segundo tipo de `Cambio` solo para legado sería duplicación 4D.

## Desacuerdos previstos
- Con arquitectura: el enunciado nombra `construir_commit_de_entradas`, pero el commit de formato 2 de la rama de estado se construye con `ge::construir_commit` (`historia.rs:220`). `construir_commit_de_entradas` construye el aplanado y `actualizar/formato-2`, que es el lado de `develop`. Mi posición: el test de mismo commit lo zanja, y lo que se escriba al pie de la letra en el enunciado no vale.
- Con riesgos: que `.git/taskcode/` cambie entre la simulación y la aplicación (los logs crecen) puede llevar a tolerar la diferencia. Mi posición: fallo cerrado con `plan-distinto`, con test; tolerarla rompe «en la misma lectura».
- Con arquitectura: si la lista de copia se deriva de `FILAS`, me parece bien en producción, pero el test no puede derivarla.

## Suposiciones no verificadas
- Que `Cambio`/`ge::construir_commit` rechaza rutas con `.git` (doc de `git/estado.rs:38`): si es así, `legado/.git/taskcode` sería imposible y el destino tiene que ser `legado/git-taskcode/` del ADR. Hay que mirar la validación de ruta.
- Que `tc2::distribucion::sha256::hex` es público para los tests de integración. Si no, hay que usar `sha256sum` o exponerlo.
- Que los lectores de la rama de estado (`criterio::evaluar`, `id_en_la_rama_de_estado` en `criterio.rs:335`, `estado/tareas.rs`) ignoran `legado/`. El test principal debe exigir además el verde actual, `diferencias=0`.
- Que `adopcion::sin_clasificar` cuenta hoy `docs/BOARD.md`. Hay que ejecutar `--simular` con ese fichero en el fixture.
- Que `Fixture` crea `.git/taskcode/` sin interferir con el cerrojo `.git/taskcodetwo/`. Hay que mirar `tests/comun/mod.rs:53`.
