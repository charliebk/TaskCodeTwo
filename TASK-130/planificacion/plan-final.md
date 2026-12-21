# Plan — TASK-130: F11-2 Datos del panel

(Lo consolida el unificador a partir de 2 roles: arquitectura y riesgos. Los desacuerdos se senalan, no se promedian.)

## Enfoque propuesto

Duracion estimada: 150 min (de la rama abierta al cierre con merge; senales: unos 9 ficheros de codigo (fila.rs, fuente.rs, situacion.rs, panel/datos.rs, panel/mod.rs, lib.rs, i18n, adenda al ADR, fixture Topoplanet), 4 capas (lectura, metricas, situacion, CLI), 3 criterios, uno de paridad externa)

1. `metricas::fila::Fila` gana `creado`, `inicio` y `cierre`, unicos duenos de las fechas, con el huso UTC declarado. `metricas::fuente::Abierto` gana `origen` (Rama20/Carpetas016) y el sha fijado al abrir (arquitectura; foto unica, de riesgos y del orquestador).
2. `fuente::cierres(g, &Abierto)`: un solo `git log` sobre ese sha de la rama de estado; lee todas las lineas de anotacion `finish|ID|cuenta|login|instante` de cada commit (un commit puede llevar varias, `estado/transaccion.rs:406`) y devuelve login → persona. En 0.16, `null`. Si la rama de estado convive con restos `tareas/0N-*`, aviso en `avisos[]` sin mezclar fuentes.
3. `panel::datos::componer` puro, con los tipos `Serialize` del contrato v1, y adenda al ADR F11-1 para `cerrada_por` y `fechas{alta,inicio,cierre}`. `situacion` gana `falta`, solo aditivo.
4. `tc2 panel --json` en `lib.rs` con la forma de `orden_metricas`, e `i18n/catalogo/panel.rs`. Ningun paso escribe (ADR F11-1:169-177).

## Reutilizacion (Regla 4D)

- `metricas::fuente::abrir` (fuente.rs:104) y `Fuente016` (:48) leen los dos formatos; su otro uso es `metricas::orden` (metricas/mod.rs:185). El panel llama a las mismas dos funciones (`abrir`, `filas`), sin copiar la secuencia.
- `situacion::calcular` (situacion.rs:147) y `situacion::quien` (:106): orden, hitos, dependencias y quien la lleva, mismo nucleo que next y roadmap. `Fila` con `FASES_TOKENS` (fila.rs:40) da los tokens por fase.
- `AnotacionConDueno::leer` (estado/dueno.rs:100), unico lector de anotaciones, y `roadmap::personas_y_aviso` (roadmap/mod.rs:57), ya usados por roadmap:347, tablero:477 y doctor/plataforma:247. No se crea otro parser.
- Nuevo: `fuente::cierres` y `panel::datos`: nada existente lee las anotaciones `finish` de la historia de la rama de estado, y el ADR exige un unico productor de datos para `--json` y la F11-4.

## Desacuerdos entre roles, y como se resuelven

- Persona que la cerro: arquitectura, autor del commit pasado con `por_correo`; riesgos, login de la anotacion `finish` y `null` en 0.16. Gana riesgos. Verificado: los commits de la rama de estado salen de `commit-tree` con la identidad git local (`git/estado.rs` no fija `GIT_AUTHOR_*`); la anotacion guarda `finish|TASK-NNN|<cuenta>|<login>|<instante>` (ciclo/operacion.rs:602, :834), con login = quien lanza la orden, y `Terminar` rechaza a otra persona.
- Pasada `git log -m --first-parent` sobre `04-terminadas` en 0.16 (arquitectura): decae, en 0.16 sale `null`.
- Proyecto mixto: arquitectura, `abrir` tal cual; riesgos, se pierden tareas en silencio (fuente.rs:106-115). Gana riesgos: aviso, sin mezclar fuentes.
- ROADMAP en 0.16: verificado que `Fuente016` no ve `tareas/ROADMAP.md` (fuente.rs:31-44, test :216-230) y cae en `zona::POR_DEFECTO` (situacion.rs:178-181). Se mapea en `Fuente016`; si `zona` no lo entiende, aviso `roadmap_roto` (situacion.rs:141).
- Fecha de cierre: compatibles (dueno unico `Fila`). Verificado: `duraciones()` calcula `dia_cierre` antes del `return` de solo dia (fila.rs:278-287) y los instantes despues; `inicio` y `cierre` se calculan antes de ese `return`.

## Riesgos aceptados y que los contiene

- Identidad falsa o fuga de email: sale de la anotacion; un test exige que el JSON no tenga ningun correo.
- Foto incoherente con un `finish` entre lecturas: sha fijado en `Abierto`; `generado` lo publica (ADR:90).
- Cierre en UTC frente al dia local de Topoplanet: huso declarado en la adenda; el criterio 2 compara conjuntos de tareas, no fechas.
- Campos ausentes como 0 o `T00:00:00Z`: `Option` de punta a punta; `null`, y si solo hay fecha, sale la fecha.
- `git log` que falla o clon superficial: esa tarea sale con `null` y aviso, sin fallar la orden.
- Nombres del contrato v1 casi irreversibles: los fija la adenda al ADR.
- Tareas cerradas en 0.16 y migradas a 2.0 salen sin persona: `null`.
- Paridad «en la misma fecha»: copia congelada de Topoplanet en un sha con el arbol limpio (solo lectura de Topoplanet).
- Sin verificar: etiqueta `descartada` con `estado: terminada` en tc2 (grafo.rs:62-69) frente a Topoplanet (lectura.rs:342); estado del frontmatter frente a carpeta en 0.16; worktree `tareas/` de Topoplanet al dia. Se miran en la copia antes de la paridad.

## Plan de pruebas

- C1 (3 tests): `componer` sobre `EnMemoria` emite los campos por tarea con `null` donde falta (rojo si `null` pasa a `0` o se quita `fechas.inicio`); repo git temporal con rama de estado y un `finish` de «ana»: `cerrada_por` es `@ana` y el JSON no contiene el correo del autor git (rojo si se lee el autor del commit); fila de solo dia en `## Transiciones`: `inicio` y `cierre` siguen saliendo (rojo si se calculan tras el `return` de fila.rs:285).
- C2 (1 test): copia congelada de Topoplanet en un sha: los conjuntos de IDs total, terminadas y pendientes coinciden con su panel (`#[ignore]` si falta la copia; rojo si se dejan de contar las descartadas).
- C3 (2 tests): repo 0.16 y repo 2.0 dan las mismas tareas con `proyecto.formato` distinto, y el 0.16 toma los hitos de `tareas/ROADMAP.md` (rojo sin el mapeo); repo con rama de estado y restos `tareas/0N-*` lee solo la rama y avisa (rojo sin el aviso).
- Transversal: los tests actuales de `tc2 next` y `tc2 roadmap` siguen en verde con `falta`.
- Repos temporales en `%LOCALAPPDATA%\pruebas-claude`; ninguno pesado.

## Troceo

### Parte a: fuente y fila
`Fila` con fechas, `Abierto` con origen y sha, `fuente::cierres`, ROADMAP en `Fuente016` y aviso de proyecto mixto; tests del criterio 3 a nivel de `filas`/`situacion`.

### Parte b: panel --json y contrato
`situacion.falta`, `panel::datos::componer`, `tc2 panel --json`, adenda al ADR y tests del criterio 1.

### Parte c: paridad con Topoplanet
Copia congelada en un sha y test del criterio 2.

Motivo para no trocear: los tres criterios se demuestran sobre la salida de `tc2 panel --json`; las partes a y b no cierran ningun criterio por si solas, y los nombres del contrato (parte b) condicionan lo que expone la parte a.

## Lo que necesita decision de una persona

- El criterio 1 dice «autor del commit de cierre»; el plan usa el login de la anotacion `finish` de ese commit.
- Nombres del contrato v1 que fija la adenda (`cerrada_por`, `fechas{alta,inicio,cierre}`, aviso de proyecto mixto).
- Trocear en a/b/c o aprobar entera (150 min).
- En 0.16, «persona que la cerro»: `null`.

## Decisiones (tomadas con lo recomendado, modo automatico; se anotan para Carlos)

- Se aprueba entera, sin trocear, por el motivo de arriba (los criterios solo se demuestran sobre la salida final).
- «Autor del commit de cierre» se lee como la persona que firma la orden de cierre en ese commit: el login de su anotacion `finish`. El autor git en crudo daria la identidad local (falsa cuando cierra un agente) y sacaria el email, contra el ADR F11-1. No se cambia el texto del criterio; la lectura queda en el `## Resultado`.
- Contrato v1: `cerrada_por` y `fechas{alta,inicio,cierre}` en UTC, mas el aviso de proyecto mixto, por adenda al ADR F11-1.
- En 0.16, `cerrada_por: null`.
