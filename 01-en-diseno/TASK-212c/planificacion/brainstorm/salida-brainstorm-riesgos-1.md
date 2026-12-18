# Brainstorm — TASK-212c, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a3222810a1c431e48

## Riesgos, de mayor a menor dano


## Puntos sin retorno


## Descartado a proposito


## Desacuerdos previstos


## Suposiciones no verificadas


## Riesgos, de mayor a menor daño
- El interruptor de prueba llega a una migración real — `TC2_*` puesto en el entorno de una persona o de la CI con un `--plan` de verdad — suelta un campo y el push de `taskcodetwo/tareas` lo publica sin vuelta atrás — que solo tenga efecto en compilaciones de prueba (`cfg(debug_assertions)` o feature) y que, si está activo, entre en el hash del plan y salga en cada línea de `--simular` y `--plan`.
- «perdidos=0» falso porque el informe se mide a sí mismo — el origen se enumera desde `legado::FILAS` o desde `de_v1` y el destino se busca con el mismo mapa, o el interruptor actúa también sobre lo que lee el informe — la mutación no se ve y el criterio queda disfrazado — las claves del origen salen de los bytes (`yaml::partir`), el destino se lee con git desde el commit, y el interruptor va solo en el camino de escritura.
- «perdidos=0» falso con un `desde` equivocado pero no vacío — un commit de la 0.16 anterior, con menos tareas (no `80a9f67^2`, que ya se para) — el informe compara origen→destino y no ve las tareas que el origen no tiene — sacar también los recuentos del destino y lo que sobra en él; si hay marcador, avisar cuando `desde` no sea `m.sha`.
- Rojo falso masivo al leer la punta de `taskcodetwo/tareas` y no el commit de la migración — tras usar la 2.0, `estado`, `titulo` o `dependencias` cambian por trabajo legítimo (el fixture de 212d ya trae «un commit posterior») — cientos de `TASK-NNN#campo` que no son pérdidas, y el informe deja de servir en Topoplanet — fijar el commit de formato 2 (`m.estado`, o el commit con trailer) y decir en la salida qué SHA se leyó.
- La lista de perdidos sale recortada o se pierde en JSON — reutilizar `Criterio::exigir`, que corta en `NOMBRADOS = 5` (`criterio.rs:35`, `:237`), o repetir `.con("perdido", …)`, cuyas claves duplicadas se pierden en JSON (MEN-6, `migrar.rs:364`) — no se cumple «cada `TASK-NNN#campo`» — `con_lista` (`contrato.rs:123`) con la lista entera; el diagnóstico de texto puede recortar, pero la lista no.
- La capa `ficheros` compara contra un origen que cambia — `.git/taskcode/**` lo sigue escribiendo el hook `Stop` o `taskctl` después de migrar (decisión 2 de 212b) — rojo falso perpetuo, o la tentación de excluirlo, que da verde falso — comparar `.git/taskcode` contra lo que hay en `legado/` como clase aparte («cambiado-desde-migración», no «perdido»), y lo versionado por oid de blob, nunca por texto (`from_utf8_lossy`).
- Tareas del origen que no se pueden comparar se saltan — `texto: None`, YAML ilegible o el mismo ID en dos carpetas (el `BTreeMap` deja una sola, `migrar.rs:323`) — una pérdida queda fuera del recuento — contarlas como perdido o parar con motivo, nunca `continue`.

## Puntos sin retorno
- Ninguno en `--informe`: si de verdad solo lee (refs resueltas a SHA al empezar, sin `fetch`, sin cerrojo escrito, sin montar `tareas/`), repetirlo o ejecutarlo dos veces a la vez es seguro.
- La única vía sin retorno es indirecta: el interruptor activo durante un `--plan` real (primer riesgo) acaba en un push sin `--force` posible.

## Descartado a propósito
- Coste con 1200 tareas (procesos de git en Windows) — es del rol de arquitectura; aquí basta con no llamar a `seguidos` desde el informe (ya decidido en 212a).
- Leer durante una migración a medias de otro proceso — si las refs se resuelven una vez a SHA, la lectura es coherente aunque vieja; no merece cerrojo.
- Un `.lock` de git o `gc` automático que provoca un `git log`/`cat-file` — ruido del entorno, no lo pone en riesgo este cambio.

## Desacuerdos previstos
- Con testing — que el informe use «el mismo mapa que la conversión» (lo pidió en 212a) — en contra para enumerar el origen: el mapa compartido solo sirve para el nombre destino de una clave; los valores se comparan crudos y normalizados con una lista explícita.
- Con arquitectura — reutilizar `criterio::evaluar` y `Criterio::exigir` para las capas nuevas — sí para las lecturas por lotes, no para el recorte a 5 ni para leer la punta de la rama de estado.
- Con arquitectura y testing — `.git/taskcode` como «perdido» — en contra: su origen cambia solo, y meterlo en `perdidos` hace que el informe nunca dé 0 en un clon vivo.

## Suposiciones no verificadas
- Que `desde` es obligatorio o sale del marcador — en otro clon no hay marcador (`.git/taskcodetwo/` es por clon); mirar qué propone arquitectura para `Modo::Informe { desde }`.
- Que «sin tareas ni config plana» significa las dos cosas a la vez — si basta con que falte una, un proyecto 0.16 sin `config.yml` se para con un rojo legítimo o falso; lo confirma dominio o Carlos.
- Que las descartadas están en la rama de estado (decisión `descartar`, `migrar.rs:339`) — si no lo están, saldrían como perdidas o una regla las excluiría y taparía pérdidas; mirar `historia::aplanar`.
- Que `Vista::nueva(.., Some(sha))` no hace `fetch` ni escribe nada — mirar `estado/lectura.rs` frente a `leer_fresco`.
- Que no hay precedente de un interruptor solo para tests en `src/`: he buscado `VARIABLE_* = "TC2_*"` y solo salen `TC2_GH`, `TC2_BASE_URL` y `TC2_API_HOSTS`, ninguna de inyección de fallos.

Leído de verdad: `crates/tc2/src/migrar/criterio.rs`, `migrar.rs` (`:290`, `:316-369`, `:816-966`), `migrar/marcador.rs`, `migrar/deshacer.rs`, `contrato.rs:115-150` y los `plan-final.md` de 212a y 212b. Lo demás es suposición y está en su sección.
