# Plan — TASK-212d: recuperación (120 min) (parte d de TASK-212)
(Consolidado por el unificador a partir de 3 roles lanzados en paralelo: arquitectura, riesgos y testing. Son 3 porque la complejidad declarada (alta) no coincide con la heurística (simple, 2 puntos) y se lanza el mayor de los dos números. Los desacuerdos se señalan, no se promedian. Este plan no vale hasta que una persona lo apruebe con `taskctl approve`.)

## Enfoque propuesto
Duracion estimada: 180 min (de la rama abierta al cierre con merge; senales: 1 fichero nuevo (`migrar/recuperar.rs`) y 4 extendidos (`tarea/modelo.rs`, `migrar/informe.rs`, `migrar.rs`, uso es/en + `docs/referencia*.md`), 3 capas (modelo, operación transaccional, CLI), 2 criterios con 5 cláusulas en el primero, ensayo sobre 1200 tareas; estimación del unificador, por encima de los 120 min declarados)
- Se crea `migrar/recuperar.rs`: la función pura `por_anadir`, `Recuperacion::hash()` sobre (base, punta leída, adiciones) fuera de `Plan`, y `RecuperarLegado: Operacion` por `estado::transaccion` con `exige_red()=true` y `roadmap: None` (arquitectura; riesgos coincide en red y roadmap).
- Se extiende `Tarea` con `anadir_legado` (solo las claves ausentes), seguido de `escribir` y `Tarea::leer` como relectura (arquitectura, decisión de 212a). El prefijo de `informe::evaluar` se extrae a `origen(...)`, y `leer_opciones`/`orden` aceptan `--desde` con `--simular` y `--plan`.
- Orden (arquitectura): 1) `origen()` + `anadir_legado`; 2) `por_anadir` + hash; 3) `--simular --desde` de solo lectura; 4) `--plan --desde` por `transaccion`, despachado antes de `planificar_orden`/`preparar_aplicacion` como `--informe` (arquitectura y riesgos) y sin tocar el marcador (riesgos); 5) ensayo de Topoplanet, sin código.
- Ensayo (condición fija de la petición): copia en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-212d` con `origin` apuntando a un bare local copiado, comprobado con `git remote -v` y anotado (riesgos, testing). El Topoplanet real es solo lectura. La carpeta se borra al cerrar.

## Reutilizacion (Regla 4D)
- `Operacion` y `estado::transaccion` (`estado/transaccion.rs:94`), con `toma/operacion.rs` como precedente — es la única escritura que ya trae fetch, cerrojo y push fast-forward (arquitectura).
- `legado::de_v1` (`migrar/legado.rs:390`) y `tareas_016` (`migrar.rs:293`) para el origen, y el prefijo de `informe::evaluar` (`informe.rs:268-285`) extraído a `origen()` y compartido (arquitectura). Fixtures `repo_aplicable` y `con_versionados_016`, el patrón `estado_remoto_por_delante` (`:2728`) y `informe_sin_escribir` (`:1419`) parametrizado, no copiado (testing).
- Nuevo: `migrar/recuperar.rs` — `aplicar::ejecutar` escribe la historia de migración y el ADR F1-12 prohíbe repetirla; `informe::campos` solo verifica contra el commit de formato 2 (arquitectura).
- Nuevo: `Tarea::anadir_legado` — `legado` es privado (`tarea/modelo.rs:787`) y la fusión vive en su dueño (arquitectura). Hueco 4D: ningún rol enumeró todos los sitios que hoy resuelven `--desde`/`DESDE_NO_ES_COMMIT` o fusionan `legado:`. Se buscan todos en el repo antes de extraer `origen()`.

## Desacuerdos entre roles, y como se resuelven
- Aborto si la ref cambió — arquitectura: la punta entra en el hash (`plan-distinto` si se mueve entre simular y plan); dentro de la transacción, `aplicar` recalcula y rechaza `ref-cambiada` si cambian las adiciones o el texto de las tareas tocadas; un commit ajeno que no las toca no aborta, y el trait no se toca / riesgos: la ref esperada viaja en el plan y se compara con la base de cada intento, rechazo sin reintento («o CAS estricto o la recuperación no puede decir que aborta») / testing: `Operacion` tiene que ver la ref, o se rechaza en el primer reintento — no se decide aquí: el criterio literal favorece a riesgos y la frontera del trait favorece a arquitectura. La prueba externa (ref movida entre simular y plan) pasa con las dos → decisión 1.
- Pendientes ajenas en el mismo commit (`transaccion.rs:364-388`) — arquitectura: lo deja como suposición para Carlos / riesgos: modo sin pendientes, porque mezclarlas deja el criterio verde sin cumplirse — no se decide aquí → decisión 1 (va unida al modo de la transacción).
- Base equivocada pero no vacía — arquitectura: solo la parada `sin-origen`, como dice el criterio / riesgos: exigir que `--desde` sea la base de la migración (padre del merge o trailer del commit de formato 2) y, si no, parar / testing: tres paradas (`sin-origen`, `sin-migracion`, no es commit) — no se decide aquí: riesgos protege un punto sin retorno pero va más allá del criterio y puede tumbar el ensayo si `80a9f67^1` no es el padre del merge → decisión 2.
- Bytes fuera de `legado:` — arquitectura: `Tarea::escribir` + relectura, y que lo demuestren riesgos o testing / riesgos: `escribir` puede cambiar comillas, orden, CRLF o `~`/`null`; pide una guarda que compare cada tarea con su original antes del commit y que pare ante un blob que no es UTF-8 (`git/estado.rs:193`, `from_utf8_lossy`) — gana riesgos, como añadido: arquitectura no se opone y delegó la demostración. La reserialización se mantiene y la guarda se añade.
- Oráculo de «no perdió datos» — testing: `--informe` lee el commit de migración (`informe.rs:182-187`) y seguiría dando `perdidos=2400` después de recuperar; sin otro oráculo, solo queda la propia orden / arquitectura y riesgos no lo tratan — para esta tarea gana el diff por tarea de git (testing y riesgos); que el informe vea la punta → decisión 3.
- Cerrojo — riesgos (leído en `cerrojo.rs:47`, `migrar.rs:1109`, `transaccion.rs:257`): `abrir_clon` y `transaccion` lo toman dos veces en el mismo proceso, `WouldBlock` y `agotada motivo=cerrojo` / arquitectura: lo mismo, como suposición / testing: no lo prueba porque «ya lo cubren los tests de `estado`» (sin verificar) — gana «un solo dueño: la transacción». Lo confirma una lectura de riesgos, no una ejecución, y está sin cubrir si la recuperación usa `abrir_clon`.

## Riesgos aceptados y que los contiene
- Publicar en el Topoplanet real (1200 `tarea.md` sin `--force`) — riesgos y testing — `origin` apunta al bare local copiado, se comprueba con `git remote -v` y se anota en el Resultado antes de `--plan`.
- `--plan --desde` pasa por `preparar_aplicacion` y lanza `deshacer_no_reanudable` o `aplicar::reintentar` (`migrar.rs:1076-1085`) — riesgos — despacho antes de `planificar_orden`; el marcador no se toca.
- Sin red se convierte en una pendiente invisible o se rechaza en silencio (`transaccion.rs:555-597`, `:366-369`) — riesgos — `exige_red()=true` y `roadmap: None`; la lista exacta de `diff-tree` detecta si entra `ROADMAP.md` (testing).
- El push del commit de recuperación es un punto sin retorno — riesgos — se ensaya antes en la copia; si sale mal, solo se corrige con otro commit.
- Escala con 1200 `Cambio` en `construir_commit_sellado` y `choque` cuadrático — arquitectura (suposición) / riesgos (lo descarta: lentitud, no corrupción) — se mide en el ensayo y se anota.
- `agotada` por choques con el H9 y `tareas=con-cambios` — riesgos, aceptados a propósito — fallan cerrados y sin escribir.
- Sin cubrir: la «relectura antes del commit» no deja huella observable (testing) — se acepta la postcondición «todas se leen sin avisos», sin código de prueba en el binario.
- Suposicion no verificada: `--simular` y `transaccion` leen la misma punta (local o `refs/remotes/origin` sin fetch) — arquitectura y testing — mirar `transaccion.rs:342` e `informe::migracion:190`; si difieren, el hash sale siempre distinto.
- Suposicion no verificada: en `80a9f67^1` no hay `legado:` previo, 2400 = 2×1200 sale de `de_v1`, los blobs son UTF-8 con LF, el marcador falta o está `completa` y `80a9f67^1` es el padre del merge — arquitectura, riesgos y testing — se comprueba en la copia antes de ensayar.
- Suposicion no verificada: `Tarea::escribir` conserva byte a byte lo que no es `legado:` — riesgos — ciclo leer/escribir sobre una tarea real de la copia antes del paso 4.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; C1 lleva 4 porque tiene cinco cláusulas independientes: fusión, cuerpo intacto, un commit sin force, aborto y repetición en 0):
- C1 fusión y cuerpo: fixture «Topoplanet en pequeño» (migrado, `legado:` quitado, título y cuerpo de TASK-001 cambiados después). Da `claves-anadidas=2×N`, el padre del commit es la ref anterior, `diff-tree --name-only` coincide con una lista de `TASK-*/tarea.md` escrita a mano, y título, cuerpo y diff por tarea solo cambian en `legado:` — git real — se pone rojo si se parte del texto 0.16, si se añade sin fusionar (dos `legado:`) o si entra `ROADMAP.md` — testing y riesgos (diff).
- C1 clave existente: una tarea con `legado: {revision_codex: X}` distinto del origen solo recibe `ultimo_commit_revisado`, y X queda intacto — git real — se pone rojo al sobrescribir claves existentes — testing.
- C1 repetición: el segundo `--simular`/`--plan` da `claves-anadidas=0` y `sin-cambios`, el bare no cambia y todas las tareas se leen sin avisos — git real — se pone rojo al quitar el filtro «solo las que faltan» — testing.
- C1 ref movida: otro clon empuja a `taskcodetwo/tareas` entre simular y plan; sale con motivo (`plan-distinto` o uno propio, según la decisión 1), sin escribir, y el bare queda en el SHA del otro clon — git real con dos clones — se pone rojo al quitar la comparación con la ref guardada — testing.
- C2 base equivocada: `informe_sin_escribir` parametrizado: sin tareas 0.16 (más `sin-migracion` y no es commit si la decisión 2 lo pide). Código 3, sin `claves-anadidas=`, e `instantanea` y `for-each-ref` iguales en el clon y en el bare — git real — se pone rojo al aceptar una base vacía (por la instantánea) — testing.
- CLI: `deshacer_excluyente` (`migrar.rs:1240`) acepta `--simular --desde` y `--plan h --desde`, y sigue dando `uso` con `--deshacer`/`--informe`; `ya_migrado_uso_y_cli` (`:215`) no cambia — unitario — se pone rojo al aceptar `--desde` con `--deshacer` — testing.
- C2 ensayo de Topoplanet (no entra en CI, evidencia de una vez): 1200 tareas y 2400 claves, la segunda pasada da 0; `git remote -v`, comandos y tiempo anotados en el Resultado — riesgos y testing.

## Troceo
- 212d1 (~70 min): pasos 1-3 de arquitectura (`origen()`, `anadir_legado`, `por_anadir`, hash, `--simular --desde` con paradas) y los tests de base equivocada y CLI. No escribe en ramas compartidas.
- 212d2 (~80 min): paso 4 (`RecuperarLegado` por `transaccion` en el modo que salga de la decisión 1, guarda de bytes de riesgos) y los 4 tests de C1.
- 212d3 (~30 min): paso 5, el ensayo en la copia con bare local; cifras en el Resultado.

## Lo que necesita decision de una persona
- Modo de la transacción: (a) arquitectura, comparación de contenido y pendientes ajenas admitidas, o (b) riesgos, aborto sin reintento y sin pendientes ajenas. Recomiendo (b) con el mecanismo de testing, «rechazar en el primer reintento», que no ensancha el trait `Estado`: el criterio dice «aborto» y «un commit» literalmente. Coste: excluir pendientes toca `transaccion`. No lo decide el unificador porque arquitectura y riesgos lo fundamentan los dos.
- Validar que `--desde` es la base de la migración (riesgos) o quedarse en `sin-origen` (arquitectura). Recomiendo la validación de riesgos, porque el push no tiene vuelta atrás, siempre que antes se confirme en la copia que `80a9f67^1` es el padre del merge. Va más allá del criterio literal.
- Que `--informe` vea la recuperación (testing): recomiendo dejarlo fuera de 212d, aceptar el diff por tarea como oráculo y abrir una tarea de seguimiento. Sin eso, el informe de Topoplanet seguirá diciendo `perdidos=2400`.
- Trocear en 212d1/d2/d3 (180 min > 60) o hacerla entera. Recomiendo trocear: d1 no escribe nada compartido y la d2 arranca con las decisiones tomadas. Por la memoria de cadenas «sin trocear», lo decide Carlos.

## Decidido por la persona

Carlos, 2026-12-18:

1. Duracion: trocear en d1 (solo lectura y `--simular`), d2 (escritura por `transaccion` y tests de C1) y d3 (ensayo de Topoplanet), segun `## Troceo`.
2. Aborto estricto: si `taskcodetwo/tareas` no es exactamente la ref simulada (entre `--simular` y `--plan` o durante la escritura), la recuperacion se para sin reintentar y sin meter en su commit pendientes de otras ordenes; se acepta tocar `transaccion` para ello (rechazar en el primer reintento, sin ensanchar el trait `Estado`).
3. Validar la base: `--desde` tiene que ser la base de esa migracion (padre del merge de formato 2 o el trailer `Migrado-desde`); si no, la orden se para con motivo antes de escribir. En el ensayo se confirma antes que `80a9f67^1` es ese padre.
4. Informe: queda fuera de 212d. En 212d la prueba de que no se pierde nada es el diff de git por tarea; se abre una tarea de seguimiento para que `--informe` tenga en cuenta las recuperaciones.

Condicion fija del ensayo: copia en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-212d` con `origin` apuntando a un bare local copiado (comprobado con `git remote -v` y anotado); Topoplanet real solo se lee.

Despues de preguntar (Carlos, 2026-12-18): `taskctl trocear` no admite trocear una parte («una parte no se vuelve a trocear»). Carlos eligio sacar el ensayo de Topoplanet (d3) a TASK-215 y el informe que ve la recuperacion a TASK-216; TASK-212d se queda con d1 y d2 (unos 150 min).

Motivo para no trocear mas: la tarea ya es la parte d de un troceo y taskctl no permite volver a trocearla; el ensayo ya salio a TASK-215, y lectura, `--simular` y escritura comparten el mismo hash de recuperacion y la misma operacion.
