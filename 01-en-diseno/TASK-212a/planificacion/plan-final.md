# Plan — TASK-212: actualizar conserva todo y demuestra que no pierde datos

(Lo consolida el unificador a partir de 3 roles lanzados en paralelo: arquitectura, riesgos y testing. Son 3 porque la complejidad declarada, alta, gana a la que da la heurística, media; dominio no se lanzó. Este plan no vale hasta que una persona lo apruebe con `taskctl approve`.)

## Enfoque propuesto
Duracion estimada: 120 min (parte a del troceo; la tarea entera estimaba 480 min)
- Se crea `migrar/legado.rs`, un catálogo sin E/S que reúne las 82 filas, la regla por defecto `legado motivo=no-inventariado` y los 3 ficheros de `docs/` (arquitectura). `Destino::Retirar` pasa a `Legado` y `Tarea` gana un campo `legado` con el texto crudo (arquitectura).
- Se extienden el plan y `historia::construir`: `legado/**` entra en el tercer commit, el de formato 2, sin añadir un commit nuevo (arquitectura). Se extiende `criterio.rs` con dos capas nuevas, `campos` y `ficheros`, y `--informe` (arquitectura). La recuperación es una `Operacion RecuperarLegado` que pasa por `estado::transaccion` (arquitectura).
- El orden es el de arquitectura: catálogo y modelo → plan e historia → informe → recuperación. Los textos de los avisos van con el catálogo (ver Troceo).

## Reutilizacion (Regla 4D)
- `estado::transaccion::Operacion` (`estado/transaccion.rs:94`), con `toma/operacion.rs` como precedente: la usa `RecuperarLegado` para hacer un solo commit sin `--force` (arquitectura).
- `Fixture` (`tests/comun/mod.rs:53`, no `actualizar_proyecto.rs` como dijo testing) y `repo_aplicable` (`tests/actualizar_proyecto.rs:1037`): son la base de los tests con git real (testing). Las lecturas por lotes de `criterio::evaluar` sirven a la capa `campos` (arquitectura).
- Nuevo: `migrar/legado.rs`. Ninguno de los sitios actuales tiene la tabla entera. Hueco 4D: arquitectura nombra `RETIRADAS` (`migrar.rs:64`, que también se usa en `:317`) y `formato2::destino` (`:38-44`), pero no nombra `modelo.rs:681` (`desde_v1`, que «se retiran»), `adopcion.rs:30-35` (los valores por defecto de las dos claves) ni `claves-retiradas` en `migrar.rs:332` y `:826` ni en `tests/actualizar_proyecto.rs:128-145`. Lo ha buscado el unificador, y todos esos sitios se unifican o se ajustan.

## Desacuerdos entre roles, y como se resuelven
- Si `--informe` escribe — arquitectura: `--informe` solo lee y la recuperación escribe con `--desde <sha> --plan <hash>` / criterio 3, al pie de la letra: «`--informe` [...] recupera» — no lo decide el unificador y sube a la persona. El plan se construye sobre la forma de arquitectura, porque riesgos clasifica el push de la recuperación como punto sin retorno.
- Base `80a9f67^2` — testing: debe dar `claves-anadidas=0` / riesgos: tiene que pararse con motivo, porque una base sin tareas que sale verde es un «0 perdidos» falso — gana riesgos. El criterio 2 dice «o se para con motivo», y salir verde con 0 es justo el disfraz que el criterio quiere impedir.
- Cómo se escribe la recuperación — arquitectura: valores crudos, línea a línea desde `Partes`, sin reserializar desde `TareaV1` / riesgos: reescribir con el serializador de tc2 y volver a leer el resultado, nunca pegar líneas — gana cada uno en lo suyo, porque no hablan de lo mismo. El valor se guarda crudo, como dice arquitectura. El bloque se fusiona sobre el `legado:` ya leído, se escribe con `Tarea::escribir` y se vuelve a leer antes del commit, como dice riesgos. Que esto funcione depende de la suposición del serializador (ver Riesgos).
- De dónde sale el destino que mira `--informe` — testing: de la rama escrita (`git show`), nunca recalculado / arquitectura: de lo que ya lee `evaluar` (`tareas(vista_estado)`) según el catálogo — gana testing en el lado del destino, y la lectura de arquitectura vale si lee la rama. Testing pide además que el informe use el mismo mapa que la conversión. Si el catálogo es lo que se muta, eso choca con su propia regla, así que el origen se enumera desde sus bytes y no desde el catálogo.
- Reintentos en `taskcodetwo/tareas` — arquitectura: `transaccion` con fetch y reintentos / riesgos: recalcular sobre la punta remota y abortar si la ref ya no es la guardada (`19050dc`) — gana riesgos para la recuperación, porque el push no se puede deshacer sin dejar rastro.
- `docs/METRICAS.md`, `docs/registro-puertas.md`, `docs/doctor-deploy/` — arquitectura: no los menciona / riesgos: añadirlos al recorrido antes de implementar / testing: o se añaden filas a la adenda o el test 3 es la única red — gana la primera vía de testing, con el momento que pide riesgos. Entran en el catálogo como filas 83-85, con el mismo patrón que las filas 69-70: `legado/docs/...` y `develop` sin tocar. La adenda se amplía en esta tarea (ver Decisión).
- Prueba de repetición — riesgos: dos ejecuciones seguidas / testing: no la incluye — gana riesgos. Es barata y cubre el riesgo de más daño.

## Riesgos aceptados y que los contiene
- Un `legado:` duplicado o una clave repetida deja ilegibles las 1200 tareas de Topoplanet, y en la rama compartida — riesgos — lo contienen fusionar, validar con el lector de tc2 antes del commit y que la segunda ejecución dé `claves-a-anadir=0`.
- Un «0 perdidos» falso, porque la base es equivocada o está vacía — riesgos — el informe se para con motivo y muestra los recuentos del origen.
- Una clave de config de la 0.2x que no está en `CLAVES_016` cae en `Conservar` y `config::leer` falla cerrado — riesgos y arquitectura — toda clave fuera de la tabla va a `legado/.taskcode/config.yml`.
- Falsos rojos o falsos verdes por CRLF, `null`/`~`, comillas o claves movidas — riesgos — una normalización explícita y listada, y una mutación de valor alterado.
- `.git/taskcode/` sale inconsistente, ilegible o de otro clon — riesgos — se hashea en la misma lectura que se copia; si un fichero es ilegible, la orden se para; el informe dice de qué clon sale. Punto sin retorno: la copia tiene que hacerse antes de reclonar o desinstalar.
- El hash del plan cambia y una migración a medias sale `plan-distinto` — arquitectura y riesgos lo aceptan — falla cerrado, y no hay migraciones a medias vivas.
- `--informe` lento con Topoplanet (más de 2400 `git log --follow`) — arquitectura — `--informe` no llama a `seguidos`, y la historia se queda en `--plan`.
- Sin cubrir: el punto de vista de dominio (no se lanzó). La posición de arquitectura, legado crudo, no tiene contraparte, y solo la respalda el «byte a byte» de la adenda.
- Suposicion no verificada: que `Partes` trae la línea cruda y que `escribir` conserva un `legado:` anidado byte a byte — la plantean los tres roles — hay que mirar `tarea/yaml.rs:98-140` y `modelo.rs:936` y hacer un ciclo con tc2.
- Suposicion no verificada: que `.git/taskcode/` es UTF-8 y `transaccion` aguanta 1200 `Cambio`, y dónde avisa doctor de las claves desconocidas (arquitectura, testing); que los lectores ignoran `legado/`, que Topoplanet no trae ya un `legado:`, que el plugin 0.22 no escribe otras rutas y el efecto de autocrlf en los hashes (riesgos); que `Fixture` crea la rama de estado sin red (testing).

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- C1: una tarea 0.16 con las 22 claves fuera de su valor por defecto y con `extra:` sale con `legado.{revision_codex,ultimo_commit_revisado,extra}`, y se vuelve a leer sin claves desconocidas — en memoria (`formato2.rs`) — mutación: volver a meter `RETIRADAS` en el camino de escritura — testing.
- C1: recorrer `CLAVES_016` entera da `decision=legado`, y `legado/.taskcode/config.yml` tiene el mismo hash, con los comentarios `#` — git real (`Fixture`) — mutación: una clave vuelve a `Retirar`, o se copia la salida de `plana_016` — testing.
- C1: `--informe` sobre un fichero por cada fila de tipo fichero, con los 3 de `docs/`, `.git/taskcode/` y la regla por defecto (`zonas:`, una clave de config inventada, `raro.bin`), termina en `perdidos=0`, y `CHANGELOG.md` conserva su hash — git real y rama real — mutación: quitar una ruta de la copia, o cambiar la regla por defecto a «descartar» — testing y riesgos.
- C2: un convertidor inyectado suelta un campo, y la orden sale con código distinto de 0, `perdidos=1` y `TASK-NNN#campo` — mismo fixture — mutación: `--informe` imprime siempre 0 — testing.
- C2: un convertidor inyectado altera un valor sin quitarlo, y la línea sale roja — mismo fixture — mutación: normalizar de más en el comparador — riesgos.
- C3: un fixture con la forma de Topoplanet (base en formato 1, merge a formato 2 sin legado y un commit posterior) da `claves-anadidas=2×N`; el cuerpo posterior queda igual, la ref se guarda, y la segunda ejecución da 0 y todas las tareas se leen — git real — mutación: añadir texto sin fusionar — testing y riesgos.
- C3: con la base `^2` o con un origen vacío, la orden se para con motivo y nunca sale verde — git real — mutación: aceptar una base sin tareas — riesgos (sustituye la expectativa de testing).
Evidencia aparte, fuera de la suite (testing): en la copia de Topoplanet en `%LOCALAPPDATA%\pruebas-claude\topoplanet\task-212` tienen que salir 1200/2400/0. Testing dice qué tests existentes cambian de expectativa: `formato2.rs:311,316,439` y `actualizar_proyecto.rs:666`.

## Lo que necesita decision de una persona
- Si `--informe` escribe, como dice el criterio 3 al pie de la letra, o solo lee y escribe `--desde <sha> --plan <hash>`, como propone arquitectura. Si es lo segundo, hay que reescribir el criterio — cambia el contrato público de la orden y lo que se acepta.
- Si se acepta un interruptor mínimo, solo para tests, en el código de producción para inyectar la mutación del criterio 2, como pide testing — afecta a la Regla 4D (disfraz), y testing pide que se diga si no cabe así.
- Confirmar las filas 83-85 de la adenda (`docs/METRICAS.md`, `docs/registro-puertas.md` y `docs/doctor-deploy/` van a `legado/docs/...`, y `develop` no se toca) — la adenda es una decisión de Carlos, y el unificador no la amplía por su cuenta.
- Aprobar el plan entero y el troceo en 4 partes (480 min frente a la complejidad «media» de la heurística) — ningún rol aprueba, y sin aprobación no se implementa.

## Troceo
### Parte a: catálogo y modelo (120 min)
Duracion estimada: 120 min
`migrar/legado.rs` con las filas 1-85 y la regla por defecto; `Destino::Legado`; `Tarea.legado` con lectura y escritura; unificar los sitios 4D listados; los textos «en legado» (`config/validar.rs:188`, `config/mod.rs:468`). Se entrega sola: `desde_v1` deja de perder nada. Tests: los dos primeros de C1.
- [ ] `migrar/legado.rs` es la unica tabla de destinos (filas 1-85 de la adenda TASK-211 de F1-12 y regla por defecto `legado motivo=no-inventariado`); `RETIRADAS` de `migrar.rs` y `Destino::Retirar` desaparecen, con test que recorre `CLAVES_V1` y `CLAVES_016` enteras
- [ ] Una tarea 0.16 con las 22 claves fuera de su valor por defecto y una clave desconocida sale en formato 2 con `revision_codex`, `ultimo_commit_revisado` y la desconocida bajo `legado:` con su valor crudo, y tc2 la vuelve a leer y reescribir sin avisos ni cambios (test; mutacion: reponer `RETIRADAS` lo pone en rojo)
- [ ] Toda clave de config de la 0.16 que no se renombra va a legado (`decision=legado` en el plan), nunca a la config de formato 2, con test
### Parte b: plan e historia (120 min)
Duracion estimada: 120 min
Una acción de legado por fichero, con su hash; `legado/**` en el commit de formato 2 (`construir_commit_de_entradas`); la copia de `.git/taskcode/` hasheada en la misma lectura. Test: el tercero de C1, sin la parte de `--informe`.
- [ ] `tc2 actualizar` deja en `legado/` de la rama `taskcodetwo/tareas`, en el mismo commit de formato 2, `.taskcode/config.yml` byte a byte (comentarios incluidos), `docs/BOARD.md`, `docs/INDEX.md`, `docs/METRICAS.md`, `docs/registro-puertas.md`, `docs/doctor-deploy/**`, `.taskcode/doctor-deploy.yml` y `.git/taskcode/**` del clon, con test de git real; quitar una ruta de la lista lo pone en rojo
- [ ] El plan lista una accion de legado por fichero con su hash, y `CHANGELOG.md` del proyecto queda con el mismo hash, con test
### Parte c: informe (120 min)
Duracion estimada: 120 min
Las capas `campos` y `ficheros`, y `Modo::Informe { desde }` en solo lectura, con parada con motivo. Tests: los de C2 y el tercero de C1 completo.
- [ ] `tc2 actualizar --informe` solo lee y compara, por tarea, campo y fichero, el origen con lo escrito en la rama de estado (leido con git, no recalculado), y termina en `perdidos=0` mostrando los recuentos del origen, o sale distinto de 0 con cada `TASK-NNN#campo` perdido
- [ ] Con el interruptor de prueba que suelta un campo, o uno que altera un valor, `--informe` da `perdidos=1` dentro de la suite; con una base sin tareas ni config plana se para con motivo, con test
### Parte d: recuperación (120 min)
Duracion estimada: 120 min
`RecuperarLegado` por `transaccion`, con fusión, relectura, cerrojo y aborto si la ref cambió, más el ensayo en la copia de Topoplanet. Tests: los de C3.
- [ ] En un proyecto ya migrado, `tc2 actualizar --desde <sha> --plan <hash>` anade bajo `legado:` solo las claves que faltan (fusion sobre el bloque leido, relectura antes del commit, un commit en `taskcodetwo/tareas` sin `--force`, aborto si la ref cambio) sin tocar el cuerpo posterior; repetirlo da 0 claves nuevas, con test de git real
- [ ] Con una base equivocada (sin tareas 0.16) se para con motivo y no escribe, con test; en una copia de Topoplanet en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-212d` desde `80a9f67^1` da 1200 tareas y 2400 claves anadidas, anotado en el Resultado

## Decidido por la persona

Carlos, 2026-12-17:
- Trocear en las partes a-d de `## Troceo`.
- `tc2 actualizar --informe` solo lee. La recuperacion es `tc2 actualizar --desde <sha> --plan <hash>` (simular y aplicar con el hash del plan); el criterio 3 se reescribe asi.
- Se acepta un interruptor minimo solo para tests (variable de entorno sin efecto en uso normal) para inyectar la mutacion del criterio 2 dentro de la suite.
- `docs/METRICAS.md`, `docs/registro-puertas.md` y `docs/doctor-deploy/` entran como filas 83-85 de la adenda TASK-211 de F1-12, a `legado/docs/...`, sin tocar develop.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-17: TASK-212a, TASK-212b, TASK-212c, TASK-212d, todas en la misma rama. Este plan es el de TASK-212a; las demas partes se planifican al empezarlas.

Motivo para no trocear mas: Carlos eligio el 2026-12-17 trocear la TASK-212 en estas cuatro partes de unos 120 min (a-d), cada una entregable sola; partirlas mas separaria el catalogo de su primer uso y duplicaria revisiones sobre los mismos ficheros de `migrar/`.
