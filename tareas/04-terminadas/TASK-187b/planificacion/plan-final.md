# Plan — TASK-187b: `--plan` y rechazos sin escribir (55 min; criterios 1, 6 y 12) (parte b de TASK-187)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 60 min

(de la rama abierta al cierre con merge; senales: 4 ficheros de codigo (migrar.rs, migrar/aplicar.rs nuevo, git/estado.rs, catalogo/actualizar.rs), el ADR, 1 fichero de tests; 2 capas (orden y planificar); 3 criterios, uno de ellos solo de documento. El plan madre ya la subio de 55 a 60.)

Forma: `--plan <hash>` es un segundo modo de `orden` que reutiliza `planificar` tal cual y anade una funcion pura de validacion. En esta parte no se escribe nada: si todo valida, sale sin aplicar (ver decisiones).

1. **`leer_opciones` (migrar.rs:522)** — pasa de `simular: bool` a un modo: `Simular` o `Plan(String)`. `--plan <hash>` y `--simular` se excluyen entre si (las dos juntas: `uso motivo=argumentos`). `--inventario` y `--config` valen en los dos modos, porque sin ellos el hash recalculado no coincide con el simulado. `USO_ACTUALIZAR` (i18n/catalogo/actualizar.rs:41) anade `actualizar --plan <hash> [...]`.
2. **Las precondiciones nuevas entran en `planificar` (migrar.rs:447)** como acciones `clase=precondicion decision=bloquea`, igual que `tarea-a-medias` y `arbol-sucio`, para que `--simular` las ensene y el hash las cubra:
   - `id-repetido`: en `movimientos` (migrar.rs:283), ademas del `aviso=id-repetido` que ya hay (los tests de actualizar_proyecto.rs:140/144 lo fijan), una accion `precondicion motivo=id-repetido a=<ID>` y `plan.precondiciones += 1`.
   - `head-desacoplado`: `git::rama_actual(g, &principal, NOMBRE)` (git/mod.rs:173) da `None` y sale una accion `ruta=HEAD motivo=head-desacoplado`.
   - Ignorados y no versionados en `tareas/`: una funcion nueva `sueltos_en_tareas(g, &principal)` en migrar.rs, junto a `arbol_sucio`, con una sola llamada `status --porcelain -z --ignored=matching --untracked-files=all -- tareas`. Saca una accion por fichero (`ruta=<fichero> motivo=ignorado|no-versionado`), asi quedan nombrados. Lleva pathspec para que el coste crezca con `tareas/` y no con `target/` u otros ignorados del repo. `arbol_sucio` no cambia.
3. **`migrar/aplicar.rs` (nuevo)** con `pub(super) fn validar(plan: &Plan, esperado: &str) -> Result<(), Informe>`, una funcion pura sin git. Orden: `plan-distinto` (`plan.hash() != esperado`), luego `precondicion` (`plan.precondiciones > 0`), luego `hueco-bloqueante` (`hecho_a_mano.huecos_bloqueantes > 0`). Todos salen `Rechazada` (3) con `motivo`, `plan=<recalculado>`, y en las precondiciones y los huecos, cuantas hay. El hash va primero porque las precondiciones y los huecos ya estan dentro del plan que la persona simulo: si los arreglo, el hash cambio y tiene que volver a simular. Este fichero es la semilla del `aplicar.rs` del plan madre. Las partes c y e meten antes de `validar` la lectura del marcador, sin que esta firma cambie.
4. **Worktree enlazado**: una funcion nueva `git::estado::es_worktree_enlazado(g, dir, op) -> Paso<bool>`, junto a `dir_comun` (git/estado.rs:78). Hace una llamada `rev-parse --path-format=absolute --git-dir --git-common-dir` y compara las dos lineas con `misma_ruta` (git/mod.rs:246). `orden` la llama en modo `Plan` **antes** de `planificar`, porque `planificar` redirige al principal con `localizar_principal` y taparia la condicion. En modo `Simular` no se llama: el MEN-4 de TASK-063a se acepto para `--simular`.
5. **Salida de `orden` en modo Plan**: si el rechazo es por precondicion o por hueco, primero las lineas de esas acciones (con `Accion::escribir`, en texto o JSON) y despues la linea final. Si es `plan-distinto`, solo la linea final con `plan=` y `esperado=`.
6. **ADR F1-12** (docs/adr/F1-12-actualizacion-entre-versiones.md): nota en el punto 4 (marcador rico: version, rama y SHA previos, si anadio `/tareas/` a exclude, segunda escritura con los SHA de las ramas creadas, escritura atomica; precondicion ampliada con ignorados y no versionados en `tareas/` y HEAD desacoplado; worktree enlazado rechazado). Nota en el punto 8: el codigo 5 pasa a `Rechazada` (3) con `motivo=hueco-bloqueante`. Motivo de la nota: en el contrato de F2-3 el 5 es `Agotada` (contrato.rs:66).

Orden de construccion: 1 (opciones y uso), 4 (worktree), 2 (precondiciones en planificar, que cambia la salida de `--simular` y obliga a ajustar los tests que ya hay), 3 y 5 (validar y salida), 6 (ADR).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `planificar`, `Plan::hash` (migrar.rs:144, ya sin estado real desde TASK-187a), `Accion::nueva/con/escribir` y el patron `precondicion/bloquea` de `movimientos` (migrar.rs:307-319) y de `arbol-sucio` (migrar.rs:499-506): las precondiciones nuevas siguen exactamente esa forma.
- `adopcion::Totales::huecos_bloqueantes` (adopcion.rs:247), que ya se cuenta en `sumar`: no se vuelve a recorrer el inventario.
- `git::rama_actual` (git/mod.rs:173) para el HEAD desacoplado. No se crea otra lectura de `symbolic-ref`.
- `git::misma_ruta` (git/mod.rs:246) y el patron de `dir_comun` (git/estado.rs:78) para el worktree.
- `Resultado::Rechazada` (codigo 3, contrato.rs:64), `Informe::nuevo(..).con("motivo", ..)` y `salida_en`.
- Tests: la `Fixture`, `repo`, `repo_adopcion` (con inventario y huecos) e `instantanea` de crates/tc2/tests/actualizar_proyecto.rs:26/323/87.
- Nuevo, `es_worktree_enlazado`: no existe ninguna deteccion (buscados `--git-dir`, `--absolute-git-dir` y "enlazado" en src). `localizar_principal` + `--show-toplevel` + `misma_ruta` tambien serviria, pero cuesta dos procesos frente a uno.
- Nuevo, `sueltos_en_tareas`: `arbol_sucio` solo cuenta, no nombra ni ve ignorados. Ampliarlo con `--ignored -uall` en todo el repo listaria cada fichero de `target/`.
- Nuevo, `migrar/aplicar.rs::validar`: no hay nada que compare un plan con un hash. Va en un fichero aparte porque es el orquestador previsto en el plan madre.
- Alternativa descartada: hacer las precondiciones nuevas solo en `aplicar`, fuera de `planificar`. Contradice la letra del criterio ("comprobado en planificar"), y `--simular` no las ensenaria.

## Lo que el rol no cubrio

- Criterio 1: los casos limite de cada precondicion (riesgos): un submodulo dentro de `tareas/`, un `.gitkeep` ignorado, nombres con espacios o no UTF-8 en `status -z`, un fichero `??` en `tareas/` que cuenta tambien para `arbol-sucio` (sale en las dos lineas, a proposito), o un HEAD desacoplado en un repo sin ramas.
- Criterio 2: no probado con un repo real. Sin verificar: que `--git-dir` y `--git-common-dir` con `--path-format=absolute` den la misma ruta en el principal en Windows (mayusculas y 8.3; `misma_ruta` canoniza), y dentro de un submodulo (alli git-dir = common-dir, no deberia rechazar).
- La estrategia de pruebas la redacta este rol porque es el unico; no la ha revisado un rol de testing.

## Riesgos aceptados y que los contiene

- Anadir acciones de precondicion en `planificar` cambia la salida y el hash de `--simular` en los repos con IDs repetidos, ficheros sueltos en `tareas/` o HEAD desacoplado. Lo contiene que el hash no tiene consumidores persistidos (solo los compara `--plan`, que nace aqui) y que los tests de actualizar_proyecto.rs se ajustan en el mismo commit.
- Un `tareas/` con muchos ignorados saca una linea por fichero. Lo contiene el pathspec, que limita el coste a `tareas/`. No hay tope, porque el criterio pide nombrarlos.
- El orden de las partes c/e cambia el flujo de `orden`: el marcador se leera antes de `validar`. Lo contiene que `validar` es pura.
- Sin inventario no hay huecos y `--plan` no puede rechazar por `hueco-bloqueante`. Ver decisiones.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo). Todos en crates/tc2/tests/actualizar_proyecto.rs, con un repo real de la `Fixture`; ninguno pesado. Cada rechazo comprueba ademas que `git for-each-ref` y la `instantanea` son iguales antes y despues y que no existe `.git/taskcodetwo/actualizar/previo.json`.

- Criterio 1, `plan_distinto_y_plan_valido_sin_escribir`: `--simular` da el hash H; un commit cambia una tarea; `--plan H` da `rechazada motivo=plan-distinto` (3). Control: en un repo sin precondiciones, `--plan <hash correcto>` sale `rechazada motivo=sin-aplicar` y tampoco escribe. Mutacion: que `validar` no compare el hash, o que lo compare despues de las precondiciones.
- Criterio 1, `precondiciones_bloquean_y_se_nombran` (tabla de 6 casos: tarea a medias, arbol sucio, ID repetido, fichero ignorado en `tareas/`, fichero no versionado en `tareas/`, HEAD desacoplado): con el hash recien simulado, `--plan` da `rechazada motivo=precondicion` y la linea de la accion nombra la ruta o el motivo. Mutaciones: quitar `--ignored=matching`, dejar solo el aviso de `id-repetido`, quitar la comprobacion de `rama_actual`.
- Criterio 1, `hueco_bloqueante_rechaza`: `repo_adopcion` con un inventario que da un hueco bloqueante; `--plan <hash simulado con el mismo --inventario>` da `rechazada motivo=hueco-bloqueante`. Mutacion: saltarse `huecos_bloqueantes`.
- Criterio 2, `worktree_enlazado_rechaza_antes_de_planificar`: `git worktree add`; desde el, `--plan <hash del principal>` da `rechazada motivo=worktree-enlazado`, y `--simular` desde el mismo worktree sigue saliendo bien. Mutacion: comprobar despues de `planificar` o comparar `--git-dir` consigo mismo.
- Criterio 3: sin test automatico (un test que busque una cadena en un .md seria un disfraz). Lo comprueba el revisor: `rg -n "hueco-bloqueante|marcador" docs/adr/F1-12-actualizacion-entre-versiones.md` muestra las notas en los puntos 4 y 8.

## Lo que necesita decision de una persona

- Que devuelve `--plan <hash>` cuando todo valida en esta parte (aplicar llega en c/d). Propuesta: `rechazada motivo=sin-aplicar plan=<hash>` (3), sin escribir nada.
- Si `--plan` exige `--inventario`. Propuesta: no exigirlo en esta parte (F1-11 lo deja opcional) y anotarlo.
- Alcance de la nota del ADR: anotar tambien el punto 1 (codigos 3, 4 y 5 pasan a `Rechazada` con su motivo), para no dejar el ADR contradiciendose. Amplia el criterio 3.
- Nombres de los motivos nuevos (`id-repetido`, `head-desacoplado`, `ignorado`, `no-versionado`), con el ID repetido como precondicion.
- El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Decisiones de Carlos (2026-12-11)

- Con todo valido, `--plan <hash>` sale `rechazada motivo=sin-aplicar plan=<hash>` (3) sin escribir nada; la parte c sustituye esa rama por la escritura.
- `--plan` no exige `--inventario` (F1-11 lo deja opcional); se anota en el ADR.
- El ADR F1-12 se anota tambien en el punto 1 (codigos 3, 4 y 5 pasan a `Rechazada` con su motivo), ademas de los puntos 4 y 8.
- Motivos nuevos: `id-repetido` (como precondicion), `head-desacoplado`, `ignorado` y `no-versionado`.
