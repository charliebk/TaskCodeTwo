# Plan — TASK-063b: bloques de adopcion (uso, hecho a mano, sin clasificar)

(Rol unico: arquitectura, sin unificador. Lo que no cubrio esta en «Lo que el rol no cubrio».)

## Enfoque propuesto

Duracion estimada: 45 min

Va de la rama abierta al cierre con merge. Señales: 1 fichero nuevo de codigo y 1 ampliado, 1 capa, 3 criterios. Son 10 min mas que los 35 del troceo por la medicion manual en la copia de OpenDockTrading.

Los tres bloques son mas acciones del mismo plan de `planificar` en `crates/tc2/src/migrar.rs`, con el formato `accion ruta=... clase=... dueno=taskcode-0.16 decision=...` (`Accion` y `LineaAccion`). Asi `--json`, el hash del plan y la salida funcionan sin tocar el contrato.

Lineas nuevas, tras las de `estado_real`:
1. **Uso (F1-9):** una por campo de `CLAVES_V1`: `accion ruta=tareas#<campo> clase=uso dueno=taskcode-0.16 decision=informar distintas=N de=T`.
   - N son las tareas de formato 1 con un valor distinto del defecto de la 0.16; T, las tareas de formato 1 leidas.
   - Los campos con N=0 salen tambien.
2. **Hecho a mano (F1-11 y F1-12 punto 8):** una por parche y por resto propio: `accion ruta=<fichero>:<lineas> clase=hecho-a-mano ... decision=<accion sin 2.0> con-2.0=<accion con la 2.0.0 prevista> cubierto-por=<capacidad> lineas=N de=TOTAL`.
   - Acciones: `retirar`, `retirar-con-sustitucion`, `hueco`, `hueco-bloqueante` y `queda-propio`, las del PoC de TASK-013.
3. **Sin clasificar:** una por fichero fuera de `tareas/` que nombra `taskctl` (como palabra entera), `TaskCode` o `taskcode`, y que no esta en el inventario ni es `.taskcode/config.yml`. Formato: `accion ruta=<fichero> clase=sin-clasificar decision=informar lineas=<n> en=<las primeras>`.
4. **Linea final:** se añaden, antes de `plan=`, `retiran`, `quedan`, `retiran-2.0`, `quedan-2.0`, `huecos-bloqueantes`, `nombran` y `sin-clasificar`. Los totales de la 063a no cambian. Los huecos bloqueantes no cuentan como precondicion: el codigo 5 es de F9-2, que es quien aplica.

De donde salen los datos (todo de HEAD, por `Vista`, sin escribir):
- **Uso:** se calcula en el bucle de `movimientos`, que ya parte el frontmatter (`yaml::partir`), asi que cada tarea se lee una sola vez.
  - Se compara `valor_plano` con la tabla de defectos de la 0.16 (ADR F1-9 y `DEFECTOS_016` del PoC), escrita una sola vez y cruzada con `CLAVES_V1` en un test.
  - `id`, `titulo` y `creado` cuentan siempre; `actualizado`, si es distinto de `creado`.
  - `rama` cuenta si no esta ausente ni es `null` (decision de Carlos).
- **Hecho a mano:** del inventario declarado con `--inventario <fichero>`, fuera del repo (decision de Carlos). Es YAML leido con `crate::yaml::opciones`: una lista de `fichero`, `alcance` (`entero` o bloques `a-b:texto`), `cubierto_por` y `motivo`.
  - Las capacidades son constantes. Las actuales: `estado-descartada` y `config-formato-2`. Las previstas añaden `tareas-json`, `puertas-en-ci`, `cli-2` y `roadmap-nativo`.
  - Un hueco de `tareas-json` es bloqueante.
  - Las lineas se cuentan en el texto leido. Un bloque sin su `texto`, o una capacidad desconocida, da un error con `motivo=inventario`.
  - Sin `--inventario` sale una sola linea `clase=hecho-a-mano decision=sin-inventario`.
- **Sin clasificar:** un solo `leer_varios` sobre las rutas fuera de `tareas/`; las que no son texto se saltan.

Que se crea y que se extiende:
1. Se amplian `movimientos` y `Plan` con el uso.
2. Fichero nuevo `crates/tc2/src/migrar/adopcion.rs`, con la tabla de defectos, el inventario, las capacidades y la busqueda de lo que nombra TaskCode. `migrar.rs` solo llama a `adopcion`.
3. `leer_opciones` acepta `--simular [--inventario <ruta>]`; el fichero se lee en `orden`.
4. i18n: `USO_ACTUALIZAR` y los mensajes de inventario invalido, en es y en.
5. Medicion en la copia de OpenDockTrading.

## Reutilizacion (Regla 4D)

En `crates/` no hay ningun calculo de uso de campos ni de inventario: solo esta en los ADR y en el PoC de TASK-013, en Python.

Se reutilizan:
- `Accion`, `LineaAccion`, `Plan::hash` e `Informe`;
- `Vista::rutas` y `leer_varios`;
- `yaml::partir`, `valor_plano` y `tiene`;
- `CLAVES_V1`, `crate::config::RUTA` y `crate::yaml::opciones`;
- los ayudantes de `tests/actualizar_proyecto.rs` y de `tests/comun`.

Los datos de OpenDockTrading no se compilan: van en el inventario.

## Lo que el rol no cubrio

- El trato de los valores entre comillas en `valor_plano`: se mira al implementar.
- Las reglas de dominio de parche frente a propio se copian del ADR, sin reinterpretarlas.
- Las cifras 91/973 y 0/1064 se miden, no se diseñan, y dependen de un inventario con las 7 filas del PoC.

## Riesgos aceptados y que los contiene

- El hash depende del inventario: sus lineas entran en el plan. F9-2 tendra que recibir el mismo fichero.
- Leer todos los blobs de HEAD fuera de `tareas/` es un solo `cat-file --batch`; se mide en las copias.
- La linea final cambia respecto a la 063a: se ajustan los tests. No hay contrato publico consumido.
- Un inventario mal escrito da un error y no un plan a medias.

## Plan de pruebas

En `tests/actualizar_proyecto.rs`, con una fixture propia `repo_adopcion`; el inventario de prueba va en la carpeta de la Fixture.
1. Criterio 1: `uso_de_campos_fuera_del_defecto` (lista en bloque, una tarea ilegible y `rama`) y un test unitario que cruza la tabla de defectos con `CLAVES_V1`.
2. Criterio 2:
   - `hecho_a_mano_con_y_sin_2_0`: fichero entero, bloque, `decision` y `con-2.0`, y los totales;
   - `nombran_taskcode_sin_clasificar`: comprueba que `mitaskctl` no cuenta;
   - `sin_inventario_y_inventario_invalido`.
3. Criterio 3: los totales de la linea final y que `simular_lista_el_plan_sin_tocar_nada` sigue sin escribir. Se mide a mano en la copia de OpenDockTrading (96, 2, 192, 91/973 y 0/1064). Las diferencias se explican, no se tapan.

Mutantes: comparar con el defecto equivocado, ignorar `cubierto_por`, no respetar el limite de palabra y aceptar una capacidad desconocida.

## Lo que necesita decision de una persona

Decisiones de Carlos, 2026-12-10:
1. El inventario sale de `--inventario <fichero>`, fuera del repo.
2. `rama` se mide en el bloque de uso: cuenta si no esta ausente ni es `null`.

Por defecto, sin pregunta:
- el inventario es YAML con el parser existente;
- las funciones de Python se declaran como bloques `a-b:texto`, sin detector;
- el inventario de OpenDockTrading para medir vive fuera del repo y se cita en `## Resultado`.
