# Plan — TASK-212c: informe (120 min) (parte c de TASK-212)

(Lo consolida el unificador a partir de 3 roles lanzados en paralelo: arquitectura, riesgos y testing; 3 es el mayor entre la complejidad declarada, alta, y la heurística, simple. Los desacuerdos se señalan, no se promedian. El plan no vale hasta que una persona lo apruebe con `taskctl approve`.)

## Enfoque propuesto
Duracion estimada: 150 min (de la rama abierta al cierre con merge; senales: 1 fichero nuevo `migrar/informe.rs`, 2 extendidos `migrar.rs` e `i18n::catalogo::actualizar`, 3 capas —comparación pura, lectura git, CLI—, 2 criterios, 6 tests nuevos de git real y 1 ampliado)
- Se crea `migrar/informe.rs` con `campos` y `ficheros`, puras y sin E/S, y `informe(...)`, que solo lee (arquitectura).
- Se extiende `migrar.rs`: `Modo::Informe` y `--desde`, despachado antes de `planificar_orden` y sin `preparar_aplicacion`, así que ni cerrojo ni escritura (arquitectura).
- Origen leído de los bytes (`tareas_016` + `yaml::partir`), nunca de `legado::FILAS`; destino leído con git del commit de formato 2, no de la punta (riesgos; ver desacuerdos).
- Orden (arquitectura): 1) capas puras; 2) lectura con git; 3) modo, `perdidos=N` con recuentos del origen y código de salida; 4) parada con motivo y textos es/en con `USO_ACTUALIZAR`.

## Reutilizacion (Regla 4D)
- `tareas_016` (`migrar.rs:290`), `yaml::partir`/`desanidar` (`yaml.rs:179`), `legado::destino`/`de_v1`/`al_legado` (`legado.rs:345/361/249`), `leer_git_taskcode` (`migrar.rs:462`) — lectura del origen y nombre destino de cada clave (arquitectura); el mapa compartido solo da el nombre, nunca el valor (riesgos).
- `con_lista` (`contrato.rs:123`) — lista entera de perdidos; no `Criterio::exigir` (recorta a `NOMBRADOS = 5`, `criterio.rs:35`) ni `.con("perdido", …)` repetido (se pierde en JSON, MEN-6, `migrar.rs:364`) (riesgos).
- `Fixture`, `repo_aplicable`, `publicada`, `instantanea`, el patrón de `plan_sin_escribir` (`:803`) y el amend de `criterio_rojo_vuelve_atras` (`:1748`) en `tests/actualizar_proyecto.rs`; `deshacer_excluyente` (`migrar.rs:1197`) se amplía (testing).
- Nuevo: `migrar/informe.rs` — `criterio.rs` no vale: `Foto` compara 5 campos tipados y `evaluar` lanza N `git log --follow` (arquitectura). Hueco 4D: ningún rol buscó todos los lectores `ruta → blob` que ya hay (`Vista::rutas`, `blobs_de_bytes` en `historia.rs`); se buscan antes de escribir el de `ficheros`.

## Desacuerdos entre roles, y como se resuelven
- Interruptor de prueba — testing: variable de entorno en la conversión de `--plan`, sobre un campo fuera de `Foto` / riesgos: solo en compilación de prueba (`cfg(debug_assertions)` o feature), dentro del hash del plan y visible en `--simular` y `--plan` / arquitectura: ninguno en el binario, la mutación se hace sobre la rama escrita en el fixture (si se exige literal, `#[cfg(test)]`, nunca variable) — gana arquitectura, a confirmar por Carlos (decisión 1) — es la única que no deja código de prueba en producción (disfraz 4D, el riesgo nº 1 de riesgos) y testing reconoce que solo la mutación de la rama escrita demuestra «leído con git, no recalculado».
- Commit que se lee — arquitectura: la punta de `taskcodetwo/tareas` / riesgos: el commit de formato 2 (`m.estado` o el del trailer), con su SHA en la salida — gana riesgos — la punta da rojo falso masivo tras trabajo legítimo (el fixture de 212d ya trae un commit posterior); cómo localizarlo sin marcador queda como suposición.
- `.git/taskcode/` — arquitectura: dentro de `ficheros`, contra el hash de `leer_git_taskcode` / riesgos: clase aparte «cambiado-desde-migración», fuera de `perdidos` — gana riesgos — el hook `Stop` y `taskctl` lo siguen escribiendo tras migrar (decisión 2 de 212b) y el informe no daría nunca 0 en un clon vivo.
- Salida de la lista — arquitectura: `con_acciones` y `Accion` con líneas `clase=perdido` / riesgos: `con_lista` con la lista entera — gana riesgos — el criterio exige «cada `TASK-NNN#campo`» y que `con_acciones` conserve la lista entera en JSON no lo verificó nadie.
- Forma de `desde` y sitio de las capas — arquitectura: `desde` en `Opciones` y capas en fichero nuevo / enunciado y plan de TASK-212: `Modo::Informe { desde }` y «se extiende `criterio.rs`» — gana arquitectura — 212d reutiliza `desde` con `--plan` y ningún rol defendió la forma original; es un desvío del enunciado y va a la decisión 3.
- Presupuesto de C2 — testing: interruptor y amend a mano a la vez aunque pase de 3 / arquitectura: el interruptor es la mutación de la rama escrita — gana arquitectura — al ganar el desacuerdo 1 las dos pruebas de testing se funden; C2 queda en 4 por la capa `ficheros` y la parada.
- Normalización de valores — arquitectura y riesgos: en un solo sitio con lista explícita / testing: cada normalización con su caso de test — no chocan; se adoptan las dos.

## Riesgos aceptados y que los contiene
- El interruptor activo en una migración real publica un campo perdido sin vuelta atrás — riesgos — no hay interruptor en el binario (desacuerdo 1); si Carlos lo exige, solo en compilación de prueba y en el hash del plan (riesgos).
- «perdidos=0» falso porque el informe se mide a sí mismo — riesgos — origen desde bytes, destino leído con git, mutación solo del lado escrito; lo pone rojo el test C2 de campo soltado.
- `desde` equivocado pero no vacío (una 0.16 anterior con menos tareas) — riesgos — recuentos también del destino y lo que sobra en él, y aviso si `desde` ≠ `m.sha` cuando hay marcador; ningún rol pidió test.
- Tareas no comparables saltadas (`texto: None`, YAML ilegible, ID duplicado en el `BTreeMap` de `migrar.rs:323`) — riesgos — se cuentan como perdidas o paran con motivo, nunca `continue`; ningún rol pidió test.
- Coste con muchas tareas — arquitectura y riesgos — el informe no llama a `seguidos` ni a `criterio::evaluar`; Topoplanet (1200 tareas) queda para 212d (testing).
- Sin cubrir: cómo se nombran en la salida las pérdidas de la config y de ficheros (`TASK-NNN#campo` solo nombra campos) y el motivo de la parada — no se lanzó el rol de dominio (arquitectura, testing) — se fija en la decisión 4 antes de escribir asertos.
- Suposicion no verificada: que `Vista` da el blob de cada ruta y que `Vista::nueva(.., Some(sha))` no hace `fetch` ni escribe — arquitectura y riesgos — mirar `estado/vista` y `estado/lectura.rs`.
- Suposicion no verificada: que `leer_git_taskcode` da un hash comparable con el blob de `legado/git-taskcode/X` (sha256 frente a oid) — arquitectura — mirar `migrar.rs:462` y `blobs_de_bytes`; si no, `hash-object` por fichero.
- Suposicion no verificada: que las descartadas están en la rama de estado — riesgos — mirar `historia::aplanar`; si no, saldrían como perdidas o una regla taparía pérdidas.
- Suposicion no verificada: el código de salida de `perdidos>0` y de la parada, y que `f.entorno()` admite variables extra — testing — mirar `contrato::Resultado` y `tests/comun/mod.rs`.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; C2 se pasa a 4 porque la capa `ficheros` y la parada son cláusulas propias del criterio sin otra prueba; `CLAVES_VERDE` y `uso motivo=sin-simular` no deben cambiar, testing):
- C1, tercero completo: tras `legado_en_el_mismo_commit_byte_a_byte`, `--informe` sale 0 con `perdidos=0` y recuentos del origen contados a mano (2 tareas, N campos, 14 ficheros) — git real con `Fixture` y `publicada` — rojo si los recuentos salen del destino o de `legado::FILAS`, o si se quita una ruta de la copia — testing.
- C1, solo lee: `instantanea` y `for-each-ref` iguales antes y después, sin `.git/taskcodetwo/actualizar/` — clon real — rojo si toma el cerrojo, monta el worktree o escribe el marcador — testing (riesgos: sin punto sin retorno solo si de verdad solo lee).
- C1, `deshacer_excluyente` ampliado: `--informe` con `--plan`, `--simular` o `--deshacer` da `uso` — unitario en `migrar.rs` — rojo si se aceptan dos modos a la vez — testing.
- C2, campo soltado: amend en la rama escrita que quita una clave de `legado:` → código ≠ 0, `perdidos=1`, `TASK-002#<campo>` exacto — git real — rojo si el informe recalcula el destino con el convertidor, imprime siempre 0 o sale 0 con pérdidas — testing (forma: arquitectura).
- C2, valor alterado sin quitar la clave → `perdidos=1`, más un caso por cada normalización aceptada (CRLF, `null`/`~`, comillas) — git real — rojo si solo mira la presencia de la clave o normaliza de más — testing y riesgos.
- C2, fichero quitado de `legado/` → `perdidos=1` con el nombre que fije la decisión 4 — git real — rojo si `ficheros` compara rutas y no oid de blob, o no se ejecuta — testing (por oid y no por texto: riesgos).
- C2, parada: base sin `tareas/` 0.16 ni `.taskcode/config.yml` → ≠ 0 con motivo fijo y sin `perdidos=0` — git real — rojo si una base vacía sale verde — testing y arquitectura.

## Troceo
- 212c1 (~80 min): `informe.rs` con `campos`, lectura con git, `Modo::Informe` y `--desde`, parada; tests: solo lee, `deshacer_excluyente`, C2 campo, C2 valor y C2 parada.
- 212c2 (~70 min): capa `ficheros` y clase aparte de `.git/taskcode`; tests: C2 fichero y el tercero de C1 completo, que necesita los 14 ficheros.
- El corte sale del orden de construcción de arquitectura (capas separables); misma rama de TASK-212. Solo se trocea si Carlos lo decide (decisión 2).

## Lo que necesita decision de una persona
- 1. Interruptor: recomiendo la mutación sobre la rama escrita en el fixture (arquitectura) y dar con ella por cumplido el «interruptor de prueba» del criterio; si se quiere literal, la de riesgos (solo compilación de prueba y en el hash del plan) — es una lectura del criterio, y ningún rol puede reinterpretarlo.
- 2. Troceo: recomiendo partir en 212c1 y 212c2 (150 min frente al umbral de 60) — la duración la estima el unificador, no un rol, y partir cambia el ciclo de la rama compartida.
- 3. Base y destino: recomiendo `--desde` obligatorio en `Opciones` (arquitectura) y leer el commit de formato 2 con su SHA en la salida (riesgos), aceptando el desvío de `Modo::Informe { desde }` y de «se extiende `criterio.rs`» — fija la forma de la CLI que hereda 212d y es caro de deshacer.
- 4. Formato y parada: recomiendo `config#clave` para la config (arquitectura, «o similar»), un nombre fijo para ficheros que no propuso ningún rol, y que la parada exija las dos ausencias a la vez, como dice el criterio literal (duda de riesgos) — es del rol de dominio, que no se lanzó.

## Decidido por la persona

Carlos, 2026-12-18:

1. Duracion: aprobar entera (150 min), sin trocear en 212c1 y 212c2.
2. Interruptor de prueba: no hay codigo de prueba en el binario; la perdida se provoca en el test retocando la rama `taskcodetwo/tareas` ya escrita (quitar un campo, cambiar un valor, quitar un fichero de `legado/`), y eso da por cumplido el «interruptor de prueba» del criterio 2.
3. Base y destino: `--desde <sha>` obligatorio, en `Opciones`; se lee el commit de la migracion (no la punta de la rama) y su SHA sale en la salida. Se acepta el cambio frente a `Modo::Informe { desde }` y frente a «se extiende `criterio.rs`» (las capas van en `migrar/informe.rs`).
4. Parada: solo si la base no tiene tareas de la 0.16 y tampoco `.taskcode/config.yml` (las dos a la vez, como el criterio literal). Las perdidas de config se nombran `config#clave`.

Motivo para no trocear mas: la tarea ya es la parte c de un troceo elegido por Carlos; las capas `campos` y `ficheros` comparten la misma lectura con git, el modo `--informe` y la linea final `perdidos=N`, y Carlos eligio aprobarla entera.
