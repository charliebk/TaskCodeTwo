# Plan — TASK-063: F9-1 taskctl actualizar --simular

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta. La orden del CLI 2.0 es `tc2`: el
`taskctl actualizar --simular` del enunciado es herencia de la 0.16 y aqui se
lee `tc2 actualizar --simular`, como fija la nota de nombres del ADR F1-12.)

## Enfoque propuesto

Duracion estimada: 55 min (parte a del troceo; la tarea entera estimaba sin cifra legible)
- un modulo nuevo con 4-5 ficheros;
- 2 capas (lectura git e informe);
- 6 bloques de informe;
- tests contra copias reales;
- una orden existente que se bifurca.

Pasa de 60 min, asi que se propone trocear (ver `## Troceo`).

Forma (ADR F1-12, punto 1; PL1, «plan como dato», ya aceptado):
- `planificar(proyecto)` es una funcion pura de lectura que devuelve el plan y su hash canonico.
- `--simular` lo imprime y para; en esta tarea no hay camino de escritura.
- F9-2 reutilizara el mismo `planificar`: el hash es lo que `actualizar` comparara.

Piezas:
- **Modulo nuevo `crates/tc2/src/migrar/`.** El nombre evita chocar con `actualizar_cli`, que es `actualizar --cli` (F2-12). Ficheros:
  - `mod.rs`: orden, opciones y salida;
  - `plan.rs`: tipos del plan y hash;
  - `inventario.rs`: lectura git de la base;
  - `informe.rs`: bloques y linea de contrato.
- **Despacho de `actualizar` en `crates/tc2/src/lib.rs`.** Hoy manda toda la orden a `actualizar_cli::orden`. Con `--cli` sigue yendo ahi; sin `--cli`, a `migrar::orden`. Un unico nombre de orden con dos modos disjuntos, y uso claro si no se da ninguno.
- **Bloques del informe (ADR, punto 1):**
  - movimientos: cada tarea de su carpeta `NN-estado` a `TASK-NNN/`, cambios de frontmatter, las archivadas a `descartada` con `motivo`, y la config antes y despues;
  - precondiciones: tareas en diseno, en curso o en revision, y arbol sucio;
  - estado real: rama de estado y marcador;
  - uso de campos (tabla F1-9);
  - hecho a mano (F1-11);
  - lo que nombra TaskCode sin clasificar.
- **Salida:**
  - una linea por accion y una linea final de contrato, como `init` y `desinstalar`: misma `Salida`, `--json` e i18n por `catalogo/`;
  - con `formato: 2`, el plan sale vacio (idempotente por construccion).
- **Lectura de la base sin escribir:** `git ls-tree` y `cat-file` por el puerto `crate::git`, no por el arbol de trabajo, para que `--simular` no cambie ni un byte (criterio «sin tocar nada»).

## Troceo

### Parte a: planificar y --simular con movimientos, config, precondiciones y estado real

Duracion estimada: 55 min

`planificar` como funcion pura de lectura con su hash y `tc2 actualizar --simular`, que imprime los movimientos de tareas, la config antes y despues, las precondiciones y el estado real, sin cambiar un byte. Cubre los dos criterios de la tarea para estos bloques. Unos 55 min.

- [ ] `tc2 actualizar --simular` sobre copias de ToolsaWeb y de OpenDockTrading no cambia ningun fichero (el hash del arbol y de `.git` es igual antes y despues) y lista:
  - cada tarea (`de -> a`);
  - las archivadas a `descartada`, con su motivo;
  - la config antes y despues;
  - las precondiciones.
- [ ] Dos llamadas seguidas dan el mismo hash de plan; con `formato: 2` el plan sale vacio y con codigo 0
- [ ] `--json` y salida en espanol e ingles por el catalogo i18n, como las demas ordenes
- [ ] `actualizar --cli` sigue funcionando igual (los tests de `actualizar_cli` en verde)

### Parte b: bloques de adopcion (uso, hecho a mano, sin clasificar)

Duracion estimada: 35 min

Los bloques de uso de campos (F1-9), hecho a mano (F1-11) y lo que nombra TaskCode sin clasificar, medidos en la copia de OpenDockTrading. Completa el informe de F9-1. Unos 35 min.

- [ ] El informe incluye el bloque «uso»: los campos de F1-9 con tareas fuera del valor por defecto, calculado de las tareas leidas
- [ ] El bloque «hecho a mano» lista las practicas con `fichero:lineas` y su `cubierto_por` o su accion segun F1-11, y los ficheros que nombran taskctl o TaskCode sin clasificar
- [ ] Las cifras de la copia de OpenDockTrading son comparables a las del ADR: 96 tareas, 2 a `descartada`, 192 claves retiradas, 91/973 con la 2.0.0 prevista (sin la 2.0: 0/1064)

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa:
- **`crates/tc2/src/plan_dato.rs`:** el esqueleto `Accion<D,E,X>` y `Hecho<A>` del patron «plan como dato», comun a `init` y `desinstalar`. Se usa para las acciones; no se escribe otro.
- **`crates/tc2/src/init/mod.rs` y `desinstalar/mod.rs`:** el precedente mas cercano (inventario de solo lectura, `--simular`, linea `accion ...` mas linea de contrato, `leer_opciones`, `Contexto`, `salida_en(json, idioma)`). Se toma la forma, no el codigo.
- **`crates/tc2/src/tarea/mod.rs` y `modelo.rs`:** `Documento::{Formato1,Formato2}`, `TareaV1::leer` y `CLAVES_V1`. El formato 1 ya se lee «para migrar» (F1-9): es la entrada del plan y no se escribe otro parser.
- **`crates/tc2/src/estado/lectura.rs`** (`leer`, `leer_fresco`, `Vista`) y el puerto `crate::git`: lectura de la rama de estado y del arbol de la base.
- **`crate::huella`:** nombres de rama y la carpeta `.git/taskcodetwo/`; no se escriben literales.
- **`crates/tc2/src/i18n/catalogo/actualizar.rs`:** se amplia, sin abrir otro fichero.
- **Tests:** `tests/init.rs`, `tests/desinstalar.rs`, `tests/actualizar_cli.rs` y `tests/comun/lanzador.rs`, como patron de arnes.
- **Antes de implementar:** mirar `init/inventario.rs` por si el recorrido git que hace falta ya existe.

Lo que se crea nuevo, y por que:
- **La proyeccion «que cambia» de `TareaV1` a formato 2, y su hash.** Comprobado por quien orquesta: `TareaV1` solo se usa en `tarea/`; F2-5 no dejo una conversion reutilizable. Se crea aqui solo la proyeccion. El escritor es de F9-2 y saldra de la misma funcion, para no duplicar.
- **`migrar/` en lugar de ampliar `actualizar_cli.rs`:** ese modulo es la autoactualizacion del binario. Mezclarlo con la migracion de proyecto juntaria dos responsabilidades.

## Lo que el rol no cubrio

- Por donde se rompe:
  - tareas mal formadas;
  - rutas largas en Windows;
  - tareas sin `## Descartada`;
  - repos con submodulos;
  - tiempos de ejecucion con las 404 tareas de ToolsaWeb.
- Reglas de negocio: si basta `motivo: null` con «a pedir», y si «hito» equivale a `sprint` (preguntas abiertas del ADR).
- Fuera de alcance: el `actualizar` real, `--deshacer` y el criterio de salida (F9-2), y la desinstalacion de la 0.16 (F9-10).

## Riesgos aceptados y que los contiene

- Que el plan diverja entre `--simular` y `actualizar`: los dos llaman a `planificar` y comparan el hash (ADR PL1).
- Dependencias hacia atras: `migrar` depende de `tarea`, `estado` y `git`, y ninguno de ellos de `migrar`.
- Dos modos en una misma orden: el despacho es disjunto y un test cubre el uso sin argumentos.
- El bloque «hecho a mano» depende del inventario F1-11 de cada proyecto: en la parte b es declarativo y solo se mide en copias.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; cada uno con su mutacion):

Criterio 1, «sobre copias, sin tocar nada»:
- `simular_no_cambia_ningun_byte`:
  - clon `--no-hardlinks` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-063\`;
  - hash de todos los ficheros, `.git` incluido, antes y despues;
  - mutacion: que `planificar` escriba.
- `plan_igual_en_dos_llamadas`. Mutacion: un orden de HashMap o un instante dentro del plan.
- `plan_vacio_con_formato_2`. Mutacion: ignorar `formato`.
- Los tests sobre copias reales son de integracion `#[ignore]`, con la ruta por variable de entorno. En CI los cubre un fixture pequeno en `tests/fixtures/`.

Criterio 2, «cumple F9-1 y los requisitos que cita» (RR-13: simulacion previa e idempotente):
- `movimientos_y_descartadas`. Mutacion: no mapear `05-archivadas`.
- `precondiciones_marcan_fallo`. Mutacion: no mirar el estado.
- `cifras_de_la_copia_de_opendocktrading` (`#[ignore]`).
- Los tests de `actualizar_cli` siguen en verde. Mutacion: enviar `--cli` a `migrar`.

## Lo que necesita decision de una persona

Resuelto por quien orquesta, con evidencia:
- **Rutas:** los originales estan en `C:\Users\nullcad2025\Documents\sources\Personal\ToolsaWeb` y `...\OpenDockTrading`. Las pruebas se hacen sobre clones en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-063\`, nunca sobre los originales (TASK-171).
- **F2-5:** no dejo conversion de V1 a V2 (`TareaV1` solo se usa en `tarea/`). La proyeccion se crea aqui y F9-2 la reutiliza.
- **Nombre:** `tc2 actualizar --simular`.

Decidido por Carlos (2026-12-10):
1. Trocear en a y b.
2. El bloque «hecho a mano» entra en la parte b: se calcula con lo que hay y se mide en la copia de OpenDockTrading. En ToolsaWeb saldra vacio o parcial, y se dira asi.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-10: TASK-063a, TASK-063b, todas en la misma rama. Este plan es el de TASK-063a; las demas partes se planifican al empezarlas.
