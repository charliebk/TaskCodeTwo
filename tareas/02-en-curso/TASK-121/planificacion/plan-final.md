# Plan — TASK-121: Seguimiento de F3-3: menores aceptados de tc2 next

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 70 min (de la rama abierta al merge; senales: 4 cambios de 1 a 5 lineas en 3 ficheros, 6-7 tests unitarios, sin E2E ni ficheros nuevos). Trocear: no.

Desde TASK-030, `next` delega en `situacion::calcular` (`situacion.rs:147`), compartido por `next`, `roadmap` y `board`, y `Hitos::del_roadmap` delega en `roadmap::zona::interior_tolerante` (`zona.rs:98`): los arreglos van ahi.

1. **C5, solo test** (`grafo.rs`): formato 1 con `estado: terminada` y `etiquetas: [descartada]` da `Fase::Descartada`; la dependiente no sale en `listas` y si en `depende_de_descartada`. Fija lo que ya hay.
2. **C1** (`zona::interior_tolerante`): el `break` al ver la marca de fin pasa a `dentro = false`: un fin suelto no corta y las zonas siguientes se suman; hito repetido: vale su primera posicion (como `Hitos::de_titulos`). El aviso ya existe: `roadmap-roto=fin-suelto|repetida` via `zona::extraer`.
3. **C4** (`grafo::en_marcha`): recorrer `o.orden` y luego `o.atascadas` (`chain`). Una en curso dentro de un ciclo sale en `en-marcha=` y en `ciclos=`. Llega igual a `next`, `board` (`tablero.rs:150`) y la linea «En marcha» del ROADMAP (`roadmap/generar.rs:205`).
4. **C2** (`estado/tareas.rs`): funcion pura `leidas(rutas, textos) -> Vec<Leida>` que convierte un `None` en `Err(ErrorTarea::general(..))`; la usan `estado::tareas` (hoy `filter_map`) y `situacion::calcular` (hoy `continue`).
5. **C3** (`situacion.rs:163`): el ID del nodo ilegible sale de `crate::tarea::id_de_carpeta(carpeta)` (pasa `task-` a `TASK-`).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `crate::tarea::id_de_carpeta` (`tarea/modelo.rs:131`), mismo patron que `alta::numero` (`alta.rs:620`).
- `zona::extraer` y `Rota`; aviso `roadmap-roto=` existente (`siguiente.rs:107`).
- `ErrorTarea::general` (`tarea/mod.rs:50`).
- Una sola proyeccion `grafo::en_marcha` para las tres vistas; el `en_marcha` de `roadmap/generar.rs:239` es otra cosa y no se toca.
- Duplicacion que se unifica: el bucle «leer, saltar `None`, `tarea::leer`» de `estado/tareas.rs:29-33` y `situacion.rs:159-165` pasa a `leidas` (se comparte la parte pura; `situacion` mete `ROADMAP.md` en el mismo `leer_varios`).
- Doble de test minimo en `mod tests` de `estado/tareas.rs` (EnMemoria nunca da `None` para una ruta listada).
- No se crea ningun modulo, tipo publico, clave de contrato ni texto i18n.

## Lo que el rol no cubrio

- Riesgos: efecto de C2 en los demas llamadores de `estado::tareas` (`doctor/estado.rs:77`, `doctor/recursos.rs:135`, `estimacion/mod.rs:147,250`, `importar/mod.rs:123`, `progreso/mod.rs:252`, `toma/mod.rs:241`, `toma/operacion.rs:216`): ahora reciben un `Err` donde la tarea desaparecia. El `zip` que trunca si `leer_varios` devuelve menos elementos queda fuera.
- Dominio: si sumar zonas es lo deseado (C1) y si una atascada en ciclo cuenta como «en marcha» tambien en ROADMAP y `board` (C4).
- Testing: plan de pruebas no contrastado.
- Fuera de alcance: MEN-4 de calidad de TASK-030 (claves con `_`).

## Riesgos aceptados y que los contiene

- C4 cambia tambien `board` y el ROADMAP: el test de ToolsaWeb (`toolsaweb_listas_y_en_marcha_como_su_roadmap`) no tiene ciclos; `tests/roadmap.rs:592` compara `roadmap` con `situacion`.
- C1: el ROADMAP regenerado no conserva la segunda zona (`extraer` la rechaza por `Repetida`) mientras `next` si lee sus hitos: se avisa siempre con `roadmap-roto=repetida`.
- C2 cambia lo que ven los llamadores de `estado::tareas`: suite completa y revisor repasan esos sitios; si alguno no tolera el `Err`, D2 B.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 (`grafo.rs`) `del_roadmap_tolera_fin_suelto_y_suma_zonas`: fin suelto, zona con `### H1 — Uno`, segunda con `### H2 — Dos` -> `rango(1)==0`, `rango(2)==1`. Mutante: volver al `break`. `zona::interior_tolerante_como_antes` sigue verde.
- C2: (a) `estado/tareas.rs` `blob_ilegible_es_error`; (b) `calcular` sobre el mismo doble da `ilegibles=TASK-002` y su dependiente fuera de `listas`. Mutante: volver a `filter_map`/`continue`.
- C3 (con `EnMemoria`): `task-013/tarea.md` roto y `TASK-014` dependiente -> `ilegibles=TASK-013`, TASK-014 fuera de `listas`, sin `dependencias-inexistentes=`. Mutante: volver a `split('/')`.
- C4: (a) `grafo.rs` `en_curso_en_ciclo_sale_en_marcha`; (b) linea de `siguiente.rs` con `en-marcha=TASK-001` y `ciclos=TASK-001,TASK-002`. Mutante: `en_marcha` solo sobre `o.orden`.
- C5 (`grafo.rs`) `descartada_por_etiqueta_y_terminada_bloquea`. Mutante: en `Nodo::de` formato 1 mirar `terminada` antes que la etiqueta.

## Lo que necesita decision de una persona

- D1 (C1) segunda zona manual: A sumarla con `dentro = false` [recomendada]; B leer solo la primera y que avise `repetida`.
- D2 (C2) alcance: A funcion pura `leidas` compartida por `estado::tareas` y `situacion` [recomendada]; B solo `situacion`.
- D3 (C4) orden en `en-marcha=`: A primero las del orden y luego las atascadas [recomendada]; B mezcladas por clave.
- D4 (C3) extraer `id_de_carpeta(ruta.split('/').next()?)`: A no [recomendada]; B `estado::id_de_tarea_md`.

## Respuestas de la persona (consigna 2026-11-28: «terminamos todas las de H0», opcion recomendada; 2026-11-29: ciclo corto)

- D1: A. D2: A. D3: A. D4: A.
- Trocear: no.
- Ciclo corto: los MENOR de revision se aceptan o pasan a tarea nueva salvo correccion trivial; solo la CI `ci`.
