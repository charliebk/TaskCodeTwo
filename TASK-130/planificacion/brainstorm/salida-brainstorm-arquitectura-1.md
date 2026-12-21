# Salida del rol de arquitectura — TASK-130 (ronda 1)

## Enfoque propuesto

Modulo nuevo `crates/tc2/src/panel/` con `datos.rs` (puro) y `mod.rs` (envoltorio de E/S para `tc2 panel --json`), sobre el precedente de `tablero::tablero(&Situacion, &Personas, commit)` (`tablero.rs:132`): funcion pura que recibe lo ya calculado y devuelve una vista serializable.

- Lectura por `metricas::fuente::abrir` (`metricas/fuente.rs:104`), que ya elige entre rama de estado 2.0 y carpetas 0.16 (`Fuente016`, `:48`): criterio 3 sin codigo nuevo de lectura. Se descarta `leer_fresco`: el ADR F11-1 (`docs/adr/F11-1-panel-web.md:169-177`) exige que el panel no escriba.
- Sobre ese unico `Abierto`: `situacion::calcular` (`situacion.rs:147`, mismo nucleo que next/roadmap) y `metricas::fuente::filas` (`fuente.rs:151`), mas una pasada de `git log` para quien cerro cada tarea.
- Firma: `pub fn componer(s: &Situacion, filas: &[Fila], cierres: &BTreeMap<String, Autor>, personas: &Personas, proyecto: Proyecto, generado: Generado) -> Panel`.

## Que se extiende y que se crea

- `panel::datos` y `panel::mod` (nuevos): unico productor de datos (ADR F11-1, decision 2, `:64-68`); `GET /api/v1/panel` (F11-4) llamara a la misma funcion.
- `metricas::fila::Fila` (se extiende) con `creado`, `inicio` (primer `start`) y `cierre` (ultimo `finish`). `duraciones()` ya calcula start y finish (`fila.rs:296-297`) y `dia_cierre` (`:278`); reanalizar `## Transiciones` en el panel seria Duplicacion. El frontmatter ya trae `creado` (`tarea/modelo.rs:433`, `:1042`).
- `metricas::fuente::Abierto` (se extiende) con `origen: Origen::{Rama20, Carpetas016}` y el commit leido: lo pide `proyecto.formato` (ADR `:89`) y el calculo de cierres. Hoy `Abierto` mete el estado en un `Box` y pierde esa informacion (`fuente.rs:95-100`).
- `metricas::fuente::cierres(g, &Abierto) -> BTreeMap<id, Autor>` (nuevo), un solo `git log`, nunca uno por tarea: en 2.0, commits de la rama de estado cuya anotacion (`AnotacionConDueno`, `estado/dueno.rs:67`) tenga `orden == finish`; en 0.16, `--name-only` sobre `tareas/04-terminadas` (precedente de pasada unica: `migrar/criterio.rs:348-366`). Va en `fuente` porque es el unico modulo que conoce los dos origenes (`mapear`, `ruta_016`).
- Del autor a la persona: `Personas::por_correo` (`plataforma/personas.rs:251`) y `roadmap::personas_y_aviso` (`roadmap/mod.rs:57`).
- `situacion` (se extiende) solo con `falta` de las bloqueadas (el ADR se lo asigna a F11-2, `:95`). Hito, dependencias y estado ya estan en `Ficha.nodo` (`grafo.rs:46-55`); quien la lleva, `situacion::quien` (`situacion.rs:106`).
- `lib.rs`: despacho de `panel` con la forma de `orden_metricas` (`lib.rs:955`), y `i18n/catalogo/panel.rs`.

## Reutilizacion (Regla 4D)

- Lectura de los dos formatos: `fuente::abrir` y `Fuente016`.
- Orden, listas, en marcha e hitos: `Situacion` (Topoplanet usa una lista manual; aqui no se reproduce).
- Tokens por fase y duraciones: `Fila` con `FASES_TOKENS` (`fila.rs:40`); la 0.16 deja dos fases vacias (`:148-160`).
- Autor a login: `Personas::por_correo`; texto heredado a login: `situacion::quien`.
- Duplicacion existente: `metricas::orden` (`metricas/mod.rs:174-219`) repite «abrir y luego filas»; el panel llama a `abrir` y `filas` directamente, como `metricas`.
- Diluvio evitado: F11-2 entrega solo `version`, `proyecto`, `generado`, `tareas[]`, `metricas[]`, `avisos[]` y `bloqueadas`; `por_dia`, `ritmo`, `horas`, `progreso` y `coste` quedan ausentes (no a 0, ADR `:99`, `:108`) para sus tareas F11.

## Limites que cruza

- Contrato JSON v1: `cerrada_por` y `fechas{alta,inicio,cierre}` no estan en `tareas[]` del ADR (`:92`) y todo campo nuevo necesita modulo dueno en una adenda (`:112`): F11-2 escribe esa adenda (dueno `metricas::fuente::cierres` para `cerrada_por`, `metricas::fila` para las fechas).
- Dependencias: `panel` depende de `situacion`, `metricas` y `plataforma::Personas`; nunca al reves.
- Solo lectura: no toca `huella` ni `panel.json` (F11-4).

## Orden de construccion

1. `Fila` con `creado`, `inicio`, `cierre`; `Abierto` con `origen`.
2. `fuente::cierres` en sus dos variantes.
3. `panel::datos::componer` (puro) con los tipos `Serialize` del contrato, y la adenda al ADR.
4. `tc2 panel --json` en `lib.rs` y su catalogo.

## Alternativas descartadas

- Un `Estado` que guarde en memoria los `tarea.md` para que `situacion` y `filas` compartan lectura: hoy hay dos pasadas de `cat-file --batch` (`situacion.rs:154`, `fuente.rs:153`), coste lineal y fijo; la cache por sha de F11-4 (ADR `:74-76`) ya evita releer. Ahora seria Diluvio.
- Sacar el cierre de la tabla `## Transiciones` en vez de `git log`: el criterio pide el autor del commit de cierre y la tabla se edita como texto (motivo por el que TASK-235 la dejo de usar, `git/estado.rs:296-297`).

## La decision que mas preocupa

Que commit cuenta como «el de cierre»: en 2.0 la anotacion `finish` lleva `asignado` (quien lanzo la orden), que no tiene por que coincidir con el autor del commit; en 0.16 el cierre es el movimiento a `04-terminadas`, normalmente dentro de un merge en `develop`, y `git log --name-only` no lista ficheros de un merge sin `-m` (`criterio.rs:346`).

## Desacuerdos previstos

- Con riesgos: en 0.16, una pasada con `-m --first-parent` limitada a `tareas/04-terminadas`, nunca `log --follow` por tarea (O(n) llamadas).
- Con dominio: «autor del commit» frente a «`asignado` de la anotacion»; posicion: la letra del criterio (autor), con la otra como suposicion abierta.

## Suposiciones no verificadas

- Que el estado 0.16 de `Fila.estado`/`Nodo` (frontmatter, `fila.rs:55`) coincida con la carpeta; mirar `src/lectura.rs` de Topoplanet.
- Que `Fuente016` no vea `tareas/ROADMAP.md` (`fuente.rs:35`, test `:216-229`), con hitos de `zona::POR_DEFECTO` (`situacion.rs:180`); mirar `migrar::ruta_016`.
- Que el commit `finish` de la rama de estado tenga como autor a la persona y no al agente; mirar `terminar/mod.rs` y el ADR F1-6.
- Que `duraciones()` de `inicio` y `cierre` aunque haya filas de solo dia (hoy sale antes, `fila.rs:285-287`).

## Lo que no cubre

Como se prueba (paridad con Topoplanet, «no escribe nada»); modos de fallo de cada `git log`; reglas de negocio de terminada/pendiente frente a Topoplanet; servidor, puerto y cache (F11-4); tarifas y coste (F11-3).
