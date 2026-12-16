# Plan — TASK-069: F9-7 Piloto: Topoplanet actualizado y 10 tareas con la 2.0

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 160 min (parte a del troceo; la tarea entera estimaba 500 min)

Senales: 0 ficheros de codigo en TaskCodeTwo; en Topoplanet, 3 Rust y 1 workflow (`herramientas/panel/src/lectura.rs`, `herramientas/comprobar/src/fichas.rs` y su regla en `puerta.rs`, `.github/workflows/ci.yml`); 4 criterios; `--plan` real de ~35 min (TASK-201b: 2095,6 s, criterio 1455,5 s); 10 tareas reales (las 10 ultimas 0.16 de Topoplanet: 5-49 min, ~18 de media); 6 paradas de Carlos o mas, y una por tarea. Pasa de 60 min: troceo.

**Hallazgo que fija el orden: la migracion no se puede lanzar todavia en el Topoplanet real.**
- Dos lectores de Topoplanet recorren `tareas/0N-estado/`: `herramientas/panel/src/lectura.rs:15-21` (`CARPETAS`, `read_dir` en `:32-33`) y `herramientas/comprobar/src/fichas.rs:363-367`.
- `comprobar fichas` es paso de `puerta completa` (`puerta.rs:298-307`) y lo lanza el CI (`ci.yml:47`); sin `tareas/` sale con error (`fichas.rs:511-512`).
- Tras migrar, `develop` no tiene `tareas/`: el PR `actualizar/formato-2` saldria rojo en CI y el panel se quedaria ciego.
- TASK-201b no lo vio por no pasar `--inventario` (solo `sin-clasificar=25`, accion «informar», `migrar/adopcion.rs:400`). Declarados con `cubierto_por: tareas-json`, `--plan` se niega (`hueco-bloqueante`: `adopcion.rs:137`, `:349`; `aplicar.rs:53-61`). Es lo que decidio el ADR F1-12 (punto 8): los lectores leen la carpeta fija **antes** de migrar.
- `tc2 tareas --json` no existe (`lib.rs:152-279`), aunque `CAPACIDADES_2_0` anuncia `tareas-json`: los lectores de Topoplanet deben leer la carpeta fija.

**Forma:** sin codigo en TaskCodeTwo; solo ordenes existentes de `tc2` (`actualizar`, `doctor`, `init --aplicar-puertas`, `plan`, `approve`, `start`, `review`, `finish`, `auto`, `metricas`). Tres tramos con paradas de Carlos (P1..P6):

1. **Preparacion de Topoplanet (0.16).** Foto del Topoplanet real (como TASK-201b) y `tc2` release en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-069\target`. **P1 (Carlos):** publica o autoriza publicar los 11 commits de `develop` por delante de `origin`, con CI verde; el stash no se toca. El agente da de alta en Topoplanet una tarea 0.16 «lectores en doble forma»: `lectura.rs` y `fichas.rs` leen `tareas/0N-x/TASK-NNN/tarea.md` y `tareas/TASK-NNN/tarea.md` (estado del frontmatter); `afecta_a_fichas` reconoce la carpeta fija; `ci.yml` monta `taskcodetwo/tareas` en `tareas/` si existe en el remoto. La regla R0-26 por estado la decide esa tarea. **P2 (Carlos):** aprueba su plan y mergea su PR (ciclo 0.16).
2. **Migracion real (`tc2`).** `--simular --inventario <fuera del repo> --config <config-2.yml fuera del repo>` como guardian (`huecos-bloqueantes=0`) y `--simular --config` para el `plan=<hash>`. **P3 (Carlos):** autoriza `--plan <hash>` (dos push reales a GitHub) y no trabaja en Topoplanet esos ~35 min; la linea debe dar `tareas=N/N formato2=N/N diferencias=0 roadmap=iguales merge-base=ninguna historia=N/N follow=N/N`. **P4 (Carlos):** abre el PR de `actualizar/formato-2` y lo mergea con merge commit con CI verde (RR-04; el guardian de la 0.16 bloquea al agente). El agente: `git fetch`, `tc2 doctor` (`formato: 2`), panel antes y despues, foto final (stash igual) y nota del ADR F1-12 (RR-13 sobre Topoplanet real en GitHub). Si falla: `--deshacer` y Carlos mergea `actualizar/deshacer`. **P5 (Carlos):** `tc2 init --aplicar-puertas` con su token, App del agente instalada y secreto de la revision IA (TASK-196b; token de suscripcion, sin gasto nuevo).
3. **Diez tareas y metricas (2.0).** **P6 (Carlos):** elige 10 tareas de «Listas para empezar». El agente las lleva una a una con la skill `auto` (`tc2 auto --json TASK-NNN`), un PR por tarea; Carlos hace `approve` (por tarea o por hito, F4-3) y el merge. Al final `tc2 metricas --json --repo <Topoplanet>` (rama de estado o carpetas 0.16; `metricas/mod.rs:1-26`, `metricas/fuente.rs:1-8`): tabla de tokens por fase, minutos, rondas y hallazgos, las 10 de la 2.0 frente a las 10 ultimas 0.16 por fecha de `finish`, en `## Resultado`.

## Reutilizacion (Regla 4D)

- `tc2 actualizar` con `--inventario` y `--config` (`migrar.rs:680-730`), con el procedimiento de TASK-201b.
- `migrar/adopcion.rs::hecho_a_mano` y `decision` (`:221-233`, `:254-336`) como guardian de huecos.
- `tc2 metricas` (F8-1); `tc2 doctor`, `init --aplicar-puertas`, `auto` y los revisores del plugin.
- Los lectores de Topoplanet se extienden a doble forma; no se crea un tercer lector.
- Nuevo: la tarea 0.16 de lectores en Topoplanet (no hay `tc2 tareas --json` que reutilizar) y dos ficheros de entrada fuera del repo. Ningun helper en TaskCodeTwo.
- Descartados: `--ultimas N` en `tc2 metricas` (hasta que F9-8b lo necesite por segunda vez) y `tc2 tareas --json` aqui (desviacion).

## Lo que el rol no cubrio

- C1: si R0-26 de `comprobar fichas` sigue valiendo con el estado del frontmatter (dominio).
- C2: que 10 tareas, y si son representativas frente a las 10 de la 0.16 (dominio y Carlos).
- C3: si los tokens de la 0.16 (`## Coste`, 62 tareas) y de la 2.0 se miden igual (sesion frente a agente, cache).
- C4: contrastados RR-13, RR-04 y la adenda de TASK-171. TASK-065, 093, 040 y 092 no son requisito (040 y 092 dependen de esta; 093 va despues, ADR F1-12 punto 6).
- Sin roles de riesgos, pruebas ni dominio.

## Riesgos aceptados y que los contiene

- `--plan` de ~35 min en el repo real: P3 (Carlos no escribe en Topoplanet mientras corre).
- Push real que no se borra ni se fuerza: `--simular` con hash antes y `--deshacer` por PR (probado en TASK-201b).
- El panel de Topoplanet asocia cierres con `cierres_en_git`; si el mensaje de merge de la 2.0 cambia, puede perder fechas de cierre: contar fechas tras la primera tarea.
- Topoplanet fuera de `develop` o con cambios sin commit: la foto de P1 lo detecta; se para y se pregunta.
- CI de Topoplanet con la rama de estado montada: la tarea de doble forma lo deja en verde antes de P3.

## Plan de pruebas

- C1-a: linea del criterio de `--plan` (mutacion en un clon desechable: borrar una `TASK-NNN` de la rama de estado da `N-1/N`).
- C1-b: recuento independiente `git ls-tree origin/taskcodetwo/tareas` frente a `tareas/0?-*/TASK-*` del primer padre del merge, y `tc2 roadmap` con los mismos hitos (mutacion: contar con el segundo padre no casa).
- C1-c: test de la tarea de doble forma en Topoplanet: fixture vieja y fija leen el mismo numero (mutacion: sin la rama de la carpeta fija, 0 tareas).
- C2-a: las 10 tareas con `plan`, `approve`, `start`, `review`, `finish` y la version de `tc2` en `## Transiciones`, `decidido_por=persona` en `approve` (mutacion: una cerrada con la 0.16 cae en el grupo 0.x de `tc2 metricas --por-version`).
- C3-a: la tabla se reproduce con `tc2 metricas --json --repo <Topoplanet>` y el filtro escrito (mutacion: cambiar una fila de `## Coste` en una copia cambia el total).
- C4-a: lista de comprobacion F9-7, RR-13 y RR-04 con evidencia (linea o SHA).
Ninguno pesado.

## Lo que necesita decision de una persona

1. P1: publicar los 11 commits de `develop` (o autorizar al agente); el stash no se toca.
2. Alta en Topoplanet de la tarea 0.16 de lectores en doble forma (doble lectura y montaje de la rama de estado en el CI). Descartado: meterlo encima de `actualizar/formato-2` (`--plan` se niega con el inventario y sin el el agujero no se ve).
3. P3: autorizar los push reales de `--plan`. P4: abrir el PR y mergear con merge commit.
4. P5: `init --aplicar-puertas` con su token, App del agente y secreto de la revision IA.
5. P6: que 10 tareas, y `approve` por tarea o por hito. Descartado `tc2 lote` de 10 (estropea la comparacion tarea a tarea; es de F9-4b).
6. Metricas: elegir las 10 ultimas sin codigo nuevo (recomendado) o anadir `--ultimas N`.
7. Troceo en tres partes.

## Troceo

### Parte a: Topoplanet migrado de verdad

Duracion estimada: 160 min

Dejar Topoplanet en la 2.0 sin perder tareas, dependencias, hitos ni historial (C1): foto y binario; P1; tarea de Topoplanet de lectores en doble forma cerrada con la 0.16 (P2); `--simular` con inventario como guardian y con `--config`; `--plan` real autorizado (P3) y PR mergeado por Carlos con CI verde (P4); `tc2 doctor`, recuento independiente, panel y foto final con el stash igual; nota en el ADR F1-12; P5 deja puertas e identidades listas; `--deshacer` como salida.

- [ ] Topoplanet tiene una tarea 0.16 cerrada que hace que el panel y `comprobar fichas` lean las dos formas (`tareas/0N-x/TASK-NNN/` y `tareas/TASK-NNN/`) y que el CI monte `taskcodetwo/tareas`, con un test que cuenta lo mismo en las dos (mutacion: sin la rama de la carpeta fija, rojo)
- [ ] `tc2 actualizar --plan <hash>` sobre el Topoplanet real (tras `--simular` con inventario: `huecos-bloqueantes=0`) da `tareas=N/N formato2=N/N diferencias=0 roadmap=iguales merge-base=ninguna historia=N/N follow=N/N`, y el PR de `actualizar/formato-2` lo mergea Carlos con merge commit y CI verde
- [ ] Tras el merge: `tc2 doctor` da `formato: 2`, el recuento de `git ls-tree origin/taskcodetwo/tareas` casa con el de las carpetas 0.16 del primer padre, el panel cuenta las mismas tareas y el stash de Carlos sigue igual
- [ ] Nota en el ADR F1-12 (RR-13 ejecutado sobre Topoplanet real en GitHub) y puertas e identidades de la 2.0 listas en Topoplanet (P5)

### Parte b: cinco tareas de Topoplanet con la 2.0

Duracion estimada: 150 min

Trabajar de principio a fin con `tc2 auto`, un PR por tarea, las cinco primeras de las 10 que elija Carlos (P6); Carlos hace `approve` y el merge de cada una. Tras la primera, comprobar que el panel de Topoplanet ve la tarea y su cierre. Anotar coste, duracion, rondas y hallazgos de cada una.

- [ ] Cinco tareas de Topoplanet elegidas por Carlos, trabajadas de principio a fin con la 2.0 (`plan`, `approve` por Carlos, `start`, `review`, `finish` con merge de Carlos), con la version de `tc2` en sus `## Transiciones`
- [ ] El panel de Topoplanet ve esas tareas y sus fechas de cierre tras la primera

### Parte c: cinco tareas mas y las metricas

Duracion estimada: 190 min

Trabajar las cinco restantes igual; sacar con `tc2 metricas --json --repo <Topoplanet>` la tabla de tokens por fase, minutos, rondas y hallazgos (10 de la 2.0 frente a las 10 ultimas 0.16 por `finish`) en `## Resultado` con el filtro escrito, y la lista de comprobacion de F9-7, RR-13 y RR-04 (C2, C3, C4).

- [ ] Cinco tareas mas trabajadas igual que en la parte b
- [ ] Tabla de tokens por fase, minutos, rondas y hallazgos (10 de la 2.0 frente a las 10 ultimas de la 0.16 por fecha de `finish`), reproducible con `tc2 metricas --json --repo <Topoplanet>` y el filtro escrito
- [ ] Lista de comprobacion de F9-7, RR-13 y RR-04 con su evidencia (linea o SHA)

Suposiciones no verificadas: que `--plan` acepte o rechace un `develop` local por delante de `origin` (con P1 da igual); el estado real de Topoplanet (rama, cambios, +11, stash); que `cierres_en_git` reconozca el merge de `tc2 finish`; que el plugin `taskcodetwo` 0.1.0-rc.1 se instale en Topoplanet y conviva con el de la 0.16; que las 10 ultimas 0.16 sean TASK-042a..h, 1171 y 1172 (leido de `## Duracion`, no de las fechas de `finish`).

## Decidido por la persona

- Carlos (2026-12-16): trocear en 069a, 069b y 069c. P1: autoriza al agente a hacer `git push origin develop` en Topoplanet tras comprobar que el arbol esta limpio (el stash no se toca). El resto de paradas (P2-P6) se le preguntan al llegar.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-16: TASK-069a, TASK-069b, TASK-069c, todas en la misma rama. Este plan es el de TASK-069a; las demas partes se planifican al empezarlas.
