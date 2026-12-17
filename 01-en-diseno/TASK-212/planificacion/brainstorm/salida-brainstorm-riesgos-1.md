# Brainstorm — TASK-212, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a469e0be8ef5b3028

## Riesgos, de mayor a menor dano
- Un segundo `legado:` o una clave repetida deja ilegibles las 1200 tareas de Topoplanet — la recuperación hace «añadir bajo `legado:` solo las que falten» (adenda, paso 2) añadiendo texto en lugar de fusionar, y la tarea ya trae un `legado:` o se ejecuta dos veces — `tarea/mod.rs:86` rechaza las claves duplicadas, así que todas las órdenes de tc2 fallan sobre la rama de estado compartida y con el commit ya publicado — fusionar sobre el bloque ya leído y validar con el lector de tc2 todas las tareas reescritas antes del commit; repetir debe salir `claves-a-anadir=0`.
- Un «0 datos perdidos» que es falso (disfraz) — `--informe` contra una base equivocada (`80a9f67^2` da `tareas-en-pre=0`, según la adenda) o contra un origen vacío — no hay nada que comparar y sale verde; la persona da la pérdida por descartada para siempre — que el informe se pare con motivo si la base no tiene `tareas/*/tarea.md` ni una config plana, y que muestre los recuentos del origen junto al resultado.
- Los ficheros que pide el criterio 1 se quedan sin cubrir — `docs/METRICAS.md`, `docs/registro-puertas.md` y `docs/doctor-deploy/` no están entre las 82 filas, y la regla por defecto solo recorre `tareas/`, `.taskcode/` y `.git/taskcode/` (leído en la adenda, líneas 1035-1037) — el informe no los ve, no los cuenta y sale verde — añadirlos al recorrido del origen antes de implementar, no después.
- La config migrada no la lee la 2.0 — una clave de la 0.2x fuera de `CLAVES_016` cae hoy en `Destino::Conservar` y `config::leer` falla cerrado (adenda, líneas 1041-1042) — tras el merge, todas las órdenes del proyecto fallan — toda clave que no esté en la tabla va a `legado/.taskcode/config.yml` y nunca a la config de formato 2.
- Falsos rojos o falsos verdes en el hash por campo — finales de línea CRLF/LF (autocrlf en Windows), `null`/`~`/vacío, comillas y claves que cambian de sitio (`modelo_sugerido` → `roles.implementacion.modelo`) — si el comparador normaliza poco, todo sale rojo; si normaliza demasiado, tapa un valor alterado; la mutación del criterio 2 solo prueba que se ve un campo quitado, no uno cambiado — comparar blobs de git en los dos lados con una normalización explícita y listada; añadir una mutación de valor alterado (eso lo decide testing).
- La copia de `.git/taskcode/` es inconsistente o se pierde — taskctl escribe `gitflow-*.log` o `puertas.log` mientras se copia (la precondición de `cadena.lock` solo cubre `cadena`); el antivirus o un bloqueo de Windows deja un fichero sin leer; cada clon tiene el suyo — el hash del informe no corresponde a lo copiado, o falta un fichero sin que nadie lo note — hashear lo que se copia, en la misma lectura; un fichero ilegible para la orden, no se salta; el informe dice de qué clon sale.
- El commit de recuperación choca con el trabajo vivo del H9 — otro clon u otra orden de tc2 publica en `taskcodetwo/tareas` entre la lectura y el push — push rechazado (bien) o, si se reintenta sobre una lectura vieja, se pisa trabajo posterior — tomar el cerrojo del clon, volver a calcular sobre la punta remota y abortar si la ref ya no es la guardada (`19050dc`).

## Puntos sin retorno
- La copia de `.git/taskcode/` del clon de Carlos — no está en ningún commit (adenda, paso 4); reclonar, limpiar o desinstalar antes de copiarla la pierde sin recuperación posible.
- El push del commit de recuperación a `origin/taskcodetwo/tareas` — como está prohibido `--force`, no se borra: se deshace con otro commit, que deja el primero en la historia compartida.

## Descartado a propósito
- Reanudar una migración a medias hecha con un tc2 anterior — el cambio de `retirar` a `legado` cambia el hash del plan y sale `plan-distinto` (`migrar.rs:958`), pero falla cerrado y hoy no hay ninguna migración a medias.
- Que `--deshacer` no sepa qué hacer con `legado/` — revierte el merge y congela la rama de estado sin borrar nada (`deshacer.rs:1-28`), así que el legado sobrevive.
- Datos distintos por tarea en Topoplanet — en las 1200 tareas son el valor por defecto (`false`/`null`); el daño de equivocarse ahí es bajo, salvo el del primer riesgo.

## Desacuerdos previstos
- Con arquitectura — si la recuperación se hace escribiendo texto sobre `tarea.md` — mi posición: hay que reescribir con el serializador de tc2 y volver a leer el resultado; pegar líneas es justo lo que dispara el primer riesgo.
- Con testing — si basta una prueba con una copia de Topoplanet — mi posición: falta además una prueba de repetición (dos ejecuciones seguidas) y otra con una base equivocada que tenga que pararse, no salir verde.

## Suposiciones no verificadas
- Que los lectores de la rama de estado (tablero, doctor, `estado/`) ignoran una carpeta `legado/` en la raíz — mirar cómo recorre `estado/mod.rs` las entradas de la raíz.
- Que el serializador mantiene un `legado:` anidado byte a byte cuando una orden de la 2.0 reescribe la tarea — leído en `modelo.rs:936` (lo desconocido se reescribe crudo y al final), no ejecutado.
- Que ninguna tarea de la rama de estado de Topoplanet tiene ya un `legado:` — el ensayo de la adenda da `claves-a-anadir=2400`, lo que sugiere que no, pero no lo he comprobado.
- Que taskctl 0.2x no tiene otros ficheros fuera de las tres raíces que cubre la regla por defecto, aparte de los tres de `docs/` — habría que mirar en el plugin 0.22 qué rutas escribe.
- Que `git show` devuelve el blob con el mismo hash que el fichero en disco de TaskCodeTwo — depende de autocrlf y de `.gitattributes` de cada repo.
