## Enfoque propuesto
Duracion estimada: 150 min (de la rama abierta al cierre con merge; senales: 4 ficheros de codigo previstos + tests/roadmap.rs, 1 capa (roadmap), 2 criterios; arquitectura da 75 min de implementacion sin pruebas; ciclo corto, sin partir)
Se extiende la orden `roadmap` con un cuarto `Modo::Grafo` (`--grafo`) que lee con el mismo `situacion_en` que `Imprimir`, sin `estado::transaccion` ni commit (arquitectura).
Orden (arquitectura): 1) partir `mermaid::bloque` en `dibujo` (sin limite) + `bloque` = `dibujo` + corte, sin cambiar un byte; 2) extraer `Datos::clase` de `grafo_del_hito`; 3) `generar::grafo(s)` con nodos en orden `paso`, luego atascadas, luego terminadas/descartadas; 4) `Modo::Grafo` en `mod.rs` y `USO_ROADMAP` (es/en).
Complejidad: declarada media, heuristica simple (1 punto); se lanzaron 2 roles (arquitectura y riesgos) por ser el mayor de los dos niveles. Ninguno de los dos roles estimo pruebas ni revision; la cifra es del unificador.

## Reutilizacion (Regla 4D)
- `mermaid::bloque`, `mermaid::id_de`, `mermaid::Nodo` — `crates/tc2/src/roadmap/mermaid.rs` — unica hoja Mermaid (`flowchart TD`, `classDef`, escapado); `bloque` se parte, no se duplica (arquitectura y riesgos).
- `grafo_del_hito`, `Datos`, `situacion_en` — `roadmap/generar.rs:314` y `roadmap/mod.rs:324` — mismo nucleo situacion/grafo; criterio de aristas inexistentes y duplicados de `generar.rs:346` (riesgos).
- Helpers de tests/roadmap.rs: `refs`, `cambiadas`, `lista`, `con_estado_montado`, `toolsaweb()` y el test `roadmap_y_next_coinciden_y_escribir_es_idempotente` como patron; fixture `tests/fixtures/roadmap/referencia.md` (mod.rs:718) como guarda byte a byte (unificador, buscado en el repo).
- Nuevo: `generar::grafo(s)`, `mermaid::dibujo` y `Datos::clase` — `grafo_del_hito` filtra por hito y `bloque` corta con nota; `clase` se extrae para que los dos grafos la compartan, no se copia (arquitectura).

## Desacuerdos entre roles, y como se resuelven
- `--grafo --json` — arquitectura: `ok` con `texto=` (D5) / riesgos: «cualquier combinacion con `--grafo` da `Uso`», suponiendo que `lib.rs` quita `--json` antes (`mod.rs:256`, no verificado) — gana arquitectura para `--json` y riesgos para `--comparar`/`--escribir` — `--json` es formato de salida, no una segunda accion; si la suposicion de riesgos es falsa, la prueba de uso lo destapa.
- Tope de `bloque` — arquitectura: `dibujo` sin limite + aviso por stderr (D2a) / riesgos: «no se aplica el tope, o al pasarlo se avisa», nunca nota silenciosa con codigo 0 — gana arquitectura D2a, que cumple las dos condiciones de riesgos.
- Tocar `bloque` y `grafo_del_hito` — arquitectura: partirlo y extraer `clase` / riesgos: «los cambios en `bloque` solo anaden», sin regenerar `referencia.md` (`TC2_REESCRIBIR` prohibido) — se hace la particion de arquitectura bajo la condicion de riesgos: la referencia no se regenera en esta tarea.
- Fuera de esto los dos roles coinciden casi en todo (semantica de «sin escribir», zona manual, un solo emisor Mermaid), y es una alarma parcial: los dos citan las mismas lineas del codigo y ninguno trajo el punto de vista de pruebas ni de dominio (RF-04).

## Riesgos aceptados y que los contiene
- Se rompe el `ROADMAP.md` publicado de todos los repos si cambian bytes de `bloque` — riesgos — test existente contra `referencia.md` sin `TC2_REESCRIBIR`; la revision lo comprueba.
- Grafo completo sustituido por la nota «demasiado grande» con codigo 0 (500 aristas / 50 000 caracteres, `mermaid.rs:102`) — riesgos — `dibujo` sin limite + aviso stderr (arquitectura D2a) y su test.
- «Sin escribir nada» falso: `leer_fresco` hace `fetch` y escribe `refs/remotes/origin/taskcodetwo/tareas` y la marca de sincronizacion — riesgos y arquitectura — se acepta y se documenta; no se quita el `fetch` porque romperia la coincidencia con `next` (riesgos). Decide D3.
- `--grafo` y `next` leen fotos distintas — riesgos — un solo `Situacion` por invocacion y la misma lectura que `siguiente.rs:67`.
- Aristas a dependencias inexistentes, IDs no `TASK-` (`id_de` funde `raro-1` y `raro_1`), duplicados — riesgos — mismo criterio que `grafo_del_hito`.
- Una combinacion con `--escribir` haria publicar a una orden de solo lectura — riesgos — `Uso` y test.
- Zona manual rota: `--grafo` no rechaza con `roadmap-roto`, a lo sumo avisa — arquitectura — riesgos no lo trata.
- Suposicion no verificada: que «coincide con el orden de `next`» es el orden de `listas=` (arquitectura) o solo listas y en marcha (riesgos) — ambos — mirar RF-04 en `docs/plan/REQUISITOS-FUNCIONALES.md`; decide D1.
- Suposicion no verificada: que el proyecto real se acerca a 500 aristas (~170 tareas) — riesgos — medir con `roadmap --grafo` sobre este repo en la revision.
- Suposicion no verificada: `lib.rs` pasa `args` sin filtrar salvo `--json`, y `Personas::default()` basta para `Datos` — arquitectura y riesgos — leer `lib.rs` y los usos de `Personas` antes del paso 3.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; criterio 1 usa 3, criterio 2 usa 1):
- C1: `roadmap --grafo` imprime ```mermaid con todas las fichas (abiertas, terminadas, descartadas) y `refs`/`cambiadas` solo muestran `origin/taskcodetwo/tareas`; arbol de trabajo limpio — fixture de `con_estado_montado` — mutacion: pasar `Modo::Grafo` por `transaccion` o filtrar terminadas → rojo — riesgos y arquitectura.
- C1: grafo por encima de `MAX_ARISTAS` sale entero (no la nota) y avisa por stderr — `generar::grafo` con datos sinteticos o `toolsaweb()` — mutacion: usar `bloque` en vez de `dibujo` → rojo — riesgos.
- C1: `--grafo --escribir` y `--grafo --comparar` dan `Uso` sin publicar; `--grafo --json` da `ok` con `texto=` — `con_codigo` — mutacion: aceptar el segundo argumento → rojo — riesgos y arquitectura.
- C2: los nodos `lista` salen en el orden de `listas=` de `tc2 next` sobre el mismo estado — helper `lista` y patron de `roadmap_y_next_coinciden_…` — mutacion: ordenar por numero en vez de `s.orden.orden` → rojo — arquitectura (contenido sujeto a D1).
- Sin test nuevo: la salida del ROADMAP no cambia; la cubre el test existente contra `referencia.md` (riesgos).

## Lo que necesita decision de una persona
- D1 Que significa «coincide con el orden de `tc2 next`»: (a) nodos `lista` en el orden de `listas=`, luego atascadas, luego terminadas/descartadas [recomendada, arquitectura]; (b) solo listas y en marcha (riesgos lo plantea) — es dominio (RF-04) y los dos roles lo dejan como suposicion.
- D2 Alcance y tamano: (a) todas las fichas, ilegibles como borde, `dibujo` sin limite con aviso stderr [recomendada, arquitectura D1+D2]; (b) solo abiertas; (c) `bloque` con nota — cambia lo que el criterio 1 llama «completo».
- D3 «Sin escribir nada»: (a) ni rama de estado, ni `tareas/`, ni indice, ni ficheros de trabajo; la ref remota y la marca de sincronizacion si se escriben [recomendada, ambos roles]; (b) literal, sin `fetch` — el enunciado dice «nada» y (b) rompe la coincidencia con `next` (riesgos).
- D4 Presentacion y combinaciones: (a) `flowchart TD` plano con clase por nodo, con valla ```mermaid, `--json` admitido y el resto `Uso` [recomendada, arquitectura D3-D5]; (b) `subgraph` por hito — y la aprobacion del plan entero con `taskctl approve`: este plan no vale hasta entonces.

## Respuestas de la persona (consigna 2026-11-28: «terminamos todas las de H0», opcion recomendada; 2026-11-29: ciclo corto)

- D1: a. D2: a. D3: a. D4: a.
- Trocear: no.
- Ciclo corto: los MENOR de revision se aceptan o pasan a tarea nueva salvo correccion trivial; solo la CI `ci`.
