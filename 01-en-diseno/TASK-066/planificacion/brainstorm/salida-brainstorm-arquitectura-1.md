# Brainstorm — TASK-066, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a056ae1ca49c5d1e5

## Enfoque
Un binario de test nuevo, `crates/tc2/tests/equipo.rs` (F9-4), con un único recorrido acumulado: tres clones (ana 1001, beto 1002, carla 1003) del mismo bare, servido por el ssh falso de `comun/remoto.rs`. Recorre altas a la vez, toma a la vez, solape, abandono y reasignación, tablero igual en los tres y `finish` solo con puertas. Se monta sobre `comun` y no duplica lo que ya prueban por separado `toma.rs`, `solape.rs`, `liberar.rs` y `frescura.rs`. La parte contra la plataforma real que dejaron pendiente las ADR va como test `#[ignore]` en `plataforma_e2e.rs` y en `plataforma_gitlab_e2e.rs`.

## Piezas y limites
- `crates/tc2/tests/equipo.rs`: nuevo. Ningún test existente combina los cinco escenarios ni usa tres identidades a la vez (`toma.rs` C1 y `solape.rs` usan dos). Solo orquesta: no define helpers de preparación propios; todo sale de `comun`.
- `comun/remoto.rs`: se extiende con `PERSONAS_TRES` y un `Fixture::equipo(&Preparar) -> (bare, [(Cuenta, PathBuf); 3])`, encima de `preparar` (remoto.rs:85), más `clon_github` e `identificar` para beto y carla. Es la secuencia que repiten a mano `toma.rs:61-66` y `solape.rs:95-108`, y se usa en esos dos sitios.
- `comun::a_la_vez(n, Fn(usize) -> T) -> Vec<T>` (Barrier + `thread::spawn`): nuevo, porque ese patrón ya está copiado cuatro veces (`alta.rs:63`, `alta.rs:527`, `importar.rs:354`, `toma.rs:67`). Una quinta copia sería Duplicación (4D). Se migran los cuatro sitios. `estado_concurrencia.rs` (barrera de fichero entre procesos) no entra.
- «Merge solo con puertas»: se extiende el patrón de `terminar.rs` (`comun::plataforma::{Doble, Apuntes}` + `tc2::terminar` por biblioteca). Sin mock HTTP nuevo. El comportamiento real de las puertas ya lo cubre `plataforma_e2e.rs::puertas_reales_contra_github` (línea 332).
- `plataforma_e2e.rs` / `plataforma_gitlab_e2e.rs`: test `#[ignore]` «tres pushes simultáneos a la rama de estado», con `arnes_e2e::Cliente` para limpiar. Cierra lo que dejó abierto `docs/adr/F1-2-escrituras-atomicas-ids-y-toma.md:243-251` y `:347`.
- Frontera: `equipo.rs` solo usa la API pública `tc2::{toma, terminar, estado, identidad}` y el binario mediante `comun::lanzar`. Nada nuevo en `src/`.

## Orden de construccion
1. `comun::a_la_vez`, migrando `alta.rs`, `importar.rs` y `toma.rs` (commit aparte, sin cambio de comportamiento).
2. `PERSONAS_TRES` y `Fixture::equipo`, migrando el arranque de `toma.rs` C1 y `solape.rs::escena`.
3. `equipo.rs`: recorrido local por fases.
4. Test `#[ignore]` de pushes simultáneos en los dos E2E de plataforma.

## Alternativa descartada
- Batería de tests aislados con su `Fixture` cada uno: «todos ven lo mismo» y «ninguna tarea pisada» son propiedades del estado acumulado, y los casos aislados ya existen con dos personas (rehacerlos con tres es Diluvio).
- Recorrido entero contra GitHub/GitLab reales con tres cuentas: solo hay una persona real más la App; metería red y minutos en CI.

## Desacuerdos previstos
- Con testing: recorrido acumulado frente a casos aislados — el recorrido es el entregable.
- Con riesgos: en real solo los pushes simultáneos; las puertas reales ya están en `puertas_reales_contra_github`.
- Migración de los 4 sitios de barrera: no hacerla deja una quinta copia.

## Suposiciones no verificadas
- Que `tc2::terminar` por biblioteca acepta un worktree creado por `tc2 start` del binario en un clon de `Fixture::equipo` (mirar `terminar.rs::en_revision`, línea 93).
- Que `tc2 liberar`/`reasignar` sin terminal (caché de identidad) bastan para el abandono.
- Que el E2E real puede empujar a la rama de estado por HTTPS con el token del arnés.
- Coste: ~2,6 s por invocación de `tc2` (F1-2:249); 25-30 invocaciones ≈ 1-1,5 min; medir antes de decidir si va en la CI por defecto.
- Que «tareas que tocan los mismos ficheros» queda cubierto por el aviso de `start` (F3-11) sin exigir conflicto real de merge en `finish`.
