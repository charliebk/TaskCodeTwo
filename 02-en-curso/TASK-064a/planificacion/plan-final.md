# Plan — TASK-064: F9-2 taskctl actualizar

(Rol unico: arquitectura, sin unificador. Lo que no cubrio esta en «Lo que el rol no cubrio».)

## Enfoque propuesto

Duracion estimada: 55 min (parte a del troceo; la tarea entera estimaba 170 min)

Va de la rama abierta al cierre con merge. Señales: unas 5 piezas nuevas en `crates/tc2/src/migrar/`, 3 capas (git, tarea y config, orden), 2 criterios con 4 comprobaciones de salida, y los codigos 3, 4, 5 y 6. Se trocea en tres partes (decision de Carlos).

Se aplica el plan que ya existe: `migrar::planificar` (F9-1) es la unica fuente de verdad.
- **Orden:** `tc2 actualizar --plan <hash> [--inventario <ruta>]` recalcula el plan, compara el hash (codigo 3 si cambio) y ejecuta esas acciones dentro de la transaccion local TR1 del ADR F1-12.
- **Pasos de la transaccion, en orden:**
  1. marcador `previo.json`;
  2. split de la historia;
  3. commit de aplanado (solo renombres);
  4. commit de formato 2;
  5. ref `taskcodetwo/tareas`;
  6. rama `actualizar/formato-2` con la config y el `.gitignore`;
  7. montaje de `tareas/`;
  8. criterio de salida.
- **Con el criterio en rojo:** vuelta atras automatica (codigo 6).
- **Con el criterio en verde:** push de las dos ramas y `pendiente motivo=pr` con la orden para abrir el PR. No lo crea (decision de Carlos).
- **Deshacer:** `tc2 actualizar --deshacer` revierte por PR y congela la rama de estado.

La conversion a formato 2 es una funcion pura (`migrar/formato2.rs`) que usan `planificar` y `aplicar`. El plan lleva el hash de cada `tarea.md` resultante, asi que lo simulado y lo aplicado no pueden divergir.

Criterio de aceptacion (decision de Carlos): no lleva una cifra fija. Las N tareas del plan (441 hoy en la copia de ToolsaWeb; el ADR medio 404 en otro commit) deben estar en la rama de estado con las mismas dependencias y el roadmap igual. ToolsaWeb solo se usa como copia de prueba de escala, fuera del repo; el original no se toca (TASK-171). La cifra real se anota al cerrar.

## Troceo

### Parte a: conversion a formato 2 y plan con hash de contenido

Duracion estimada: 55 min

Crear `migrar/formato2.rs` con la conversion pura de `tarea.md` (de formato 1 a formato 2) y de la config. `planificar` la usa y añade `hash=` a las acciones de tarea y a `config#formato`. No toca git: sale en `--simular`.

- [ ] `formato2::tarea(texto)` da texto que `tarea::leer` carga como formato 2. Conserva id, titulo, dependencias, sprint, etiquetas y las claves desconocidas, y el cuerpo byte a byte.
- [ ] Aplica el ADR F1-12 punto 2:
  - retira `revision_codex` y `ultimo_commit_revisado`;
  - pasa a `roles` `modelo_sugerido`, `skills_recomendados`, `regla_seleccion_skill` y `agente_revisor`;
  - deja `carril` y `estimacion` a null;
  - las archivadas salen con `estado: "descartada"` y su `motivo`, o null.
- [ ] `formato2::config(texto)` empieza por `---`, añade `formato: 2` y renombra las claves de `CONFIG_RENOMBRADAS`. El resultado lo acepta `config::leer`.
- [ ] `planificar` incluye `hash=` en cada accion de tarea y de config. Dos llamadas dan el mismo hash, y con `formato: 2` el plan sigue vacio.

### Parte b: historia, transaccion y vuelta atras

Duracion estimada: 60 min

`migrar/historia.rs` y `migrar/aplicar.rs`, con el puerto git ampliado en estrecho (decision de Carlos). Se añaden `Subtree` (solo `split -P tareas`), `Switch` y el borrado de `actualizar/formato-2` y de la rama de estado con su SHA, cada uno con su forma comprobada antes de lanzar git. Todavia sin push ni `--deshacer`.

- [ ] Sin escribir nada: un `--plan` distinto del recalculado sale con 3; un hueco bloqueante, con 5; una precondicion (tarea a medias, arbol sucio o ID repetido), con 4.
- [ ] Escribe, en orden:
  - el marcador;
  - el split (`taskcodetwo/tareas`, huerfana);
  - el aplanado (solo renombres, con `Migrado-desde: <sha>`);
  - el commit de formato 2;
  - la rama `actualizar/formato-2`.

  Despues monta `tareas/` con `estado::montaje::montar`.
- [ ] Un fallo en cualquier paso lanza la vuelta atras: quita el worktree, vuelve a la rama y el SHA previos, y borra las dos ramas y `.git/taskcodetwo/actualizar/`. Quedan 0 refs nuevas, `git status` limpio y el mismo plan recalculado.
- [ ] Una migracion a medias (marcador mas rama de estado cuyo arbol es el de `tareas/` en la base) se reanuda sin duplicarse.
- [ ] Desde un worktree enlazado sale `rechazada motivo=worktree-enlazado` (MEN-4 de F9-1).

### Parte c: criterio de salida, push, deshacer y medida en ToolsaWeb

Duracion estimada: 55 min

`migrar/criterio.rs`, el push, `--deshacer` y la ejecucion real sobre una copia de ToolsaWeb.

- [ ] La instantanea (id, titulo, estado, dependencias, sprint y etiquetas) es igual desde la base y desde la rama de estado, y el ROADMAP casa por estructura. Ademas:
  - `merge-base` vacio;
  - al menos tantos commits por ruta como en develop;
  - `--follow` igual o mayor.

  Si no, sale con 6 y vuelve atras.
- [ ] Con el criterio en verde: push de las dos ramas y `pendiente motivo=pr`, con la orden para abrir el PR.
- [ ] `tc2 actualizar --deshacer` revierte el commit de develop por PR y deja un commit de congelacion en la rama de estado, sin forzar ni borrar (F1-5).
- [ ] La copia de ToolsaWeb migrada conserva las N tareas de su plan, con las mismas dependencias y el roadmap igual. El tiempo del split y la cifra real se anotan en `## Resultado`.

## Reutilizacion (Regla 4D)

Se reutiliza:
- `migrar::planificar`, `Plan`, `Plan::hash` y `Accion`; `estado_real` y la ruta del marcador.
- `git::localizar_principal`.
- `estado::montaje::{previsto, montar}` y `estado::cerrojo::Cerrojo`.
- `git::estado::construir_commit` y `Cambio`, ampliados con borrados y renombres.
- `git::{commit_de, exigir, es_ancestro, worktrees, dir_comun, listar_arbol, leer_blobs}`.
- `estado::Vista` y `tarea::{leer, Documento, yaml::partir, id_de_carpeta}`, con `TareaV1::leer`.
- `config::{leer, RUTA}`.
- `huella::{RAMA_ESTADO, CARPETA_COMUN, LINEAS_GITIGNORE}`.
- `roadmap::generar` y `tabla_md`.
- `contrato` y el catalogo de `actualizar`.
- `git::remoto::push`.
- `Git::borrar_rama_de_estado`, como precedente del borrado con SHA fijo.

Se crea nuevo:
- `formato2.rs`: la conversion de formato 1 a formato 2 no existe en `crates/`.
- `Subtree`, `Switch` y el borrado en el puerto, en estrecho.
- `historia.rs`, `aplicar.rs` y `criterio.rs`: son HI1, TR1 y CR1 del ADR.

MEN-5 de F9-1: no se adopta `plan_dato::Accion`. Supone una sola decision aplicable y un bucle de pasos que se cortan a medias, y la migracion es una transaccion atomica con vuelta atras. Cambiar de tipo moveria los hashes de F9-1 sin ganar nada. Se documenta junto a `Accion`.

## Lo que el rol no cubrio

- La estrategia fina de pruebas con la copia de ToolsaWeb, que es un test `#[ignore]` con la ruta en una variable de entorno.
- Riesgos sin diseñar mas alla del cerrojo y del arbol limpio:
  - un corte entre los dos push;
  - rutas largas en Windows;
  - firmas de commits;
  - `.gitkeep`;
  - alguien que escriba en `tareas/` durante la migracion.
- Si «hito» es `sprint`, una pregunta abierta del ADR: se conservan `sprint`, `etiquetas` y el ROADMAP tal cual.
- La retirada de parches (ADR punto 8): queda fuera de esta tarea por defecto; solo se respeta el bloqueo del codigo 5.

## Riesgos aceptados y que los contiene

- **El split de ToolsaWeb puede tardar mucho** (647 s en OpenDockTrading). El divisor es una sola funcion, `historia::dividir`. Se mide en la parte c; si pasa de 15 min, se abre una tarea para un split propio.
- **Se amplia el puerto F1-4.** Cada orden nueva acepta una sola forma de argumentos y solo la usa `migrar`.
- **`hash=` cambia los hashes de los tests de F9-1.** Se actualizan en el mismo commit de la parte a.
- **El hash depende del inventario.** `--plan` y `--inventario` van juntos, y el mensaje del codigo 3 lo dice.
- **Un ID repetido en dos carpetas** es precondicion bloqueante (codigo 4).

## Plan de pruebas

- Parte a: conversion de una tarea con todos los campos, de una archivada con y sin `## Descartada`, y de la config (con `config::leer` aceptandola); `hash=` estable. 3 tests.
- Parte b:
  - salidas 3, 4 y 5 sin tocar nada;
  - aplanado de solo renombres, con la historia por ruta;
  - vuelta atras completa ante un fallo provocado;
  - reanudacion;
  - worktree enlazado.

  4 tests.
- Parte c:
  - criterio en rojo con una dependencia borrada, que da 6;
  - roadmap con una fila menos, que da rojo;
  - `--deshacer` sobre un remoto bare;
  - la copia de ToolsaWeb, con `#[ignore]` y una variable de entorno.

  3 tests.

Mutantes: perder `dependencias` en `formato2`, no comparar el hash antes del marcador, no borrar `actualizar/formato-2` en la vuelta atras, comparar el ROADMAP byte a byte y `--deshacer` que fuerza la rama.

## Lo que necesita decision de una persona

Decisiones de Carlos, 2026-12-10:
1. Trocear en a, b y c.
2. Ampliar el puerto git en estrecho (`Subtree` solo `split -P tareas`, `Switch` y el borrado con SHA), con `git subtree split`.
3. El PR de `actualizar/formato-2` no lo crea `actualizar`: sale `pendiente motivo=pr` con la orden.
4. El criterio son las N del plan, sin cifra fija. La copia de ToolsaWeb solo prueba la escala.

Por defecto, sin pregunta:
- `--plan <hash>` es obligatorio para aplicar;
- la retirada de parches queda fuera;
- MEN-5 no se adopta;
- un split de mas de 15 min en ToolsaWeb abre una tarea aparte.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-10: TASK-064a, TASK-064b, TASK-064c, todas en la misma rama. Este plan es el de TASK-064a; las demas partes se planifican al empezarlas.
