# Informe de revision — TASK-063a (ronda 1)

- Commit revisado: 1c0510c94efa19efbdfe7008c6512b8cd1269d7b
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar.rs:300 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/tests/actualizar_proyecto.rs:26 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/migrar.rs:232 | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/migrar.rs:180 | implementacion |
| MEN-4 | MENOR | aceptado | crates/tc2/src/migrar.rs:290 | plan |
| MEN-5 | MENOR | aceptado | crates/tc2/src/migrar.rs:70 | plan |

**IMP-1: un proyecto con una config de la 2.0 invalida, de un formato mayor o con YAML roto se planifica como si fuera de la 0.16** (codigo 0 y «anadir formato=2»). `planificar` trataba todo `Err` de `config::leer` como «no es 2.0».

**MEN-1: mutantes vivos.** Faltaba cubrir:
- `en-diseno` y `en-revision` en `A_MEDIAS`;
- el renombrado de `timeout_verificacion`;
- el marcador presente;
- el aviso `ilegible`.

**MEN-2: si la config de la 0.16 trae `formato`, salen dos acciones sobre `#formato`** (`conservar` y `anadir`).

**MEN-3: dos problemas con los IDs.** El mismo ID en dos carpetas no se avisa (chocaria en el destino), y `a=` sale con la carpeta cruda en lugar del ID canonico.

**MEN-4: desde un worktree enlazado, el plan sale del HEAD de la carpeta principal**, y no se documenta.

**MEN-5: `Accion` es propia y no `plan_dato::Accion`,** aunque el plan decia «se usa».

Reproduccion del revisor:
- Clones `--no-hardlinks` de OpenDockTrading (8141a08a7) y de ToolsaWeb, sin tocar los originales.
- Ni un byte cambiado, `.git` y mtimes incluidos, y el mismo hash en dos ejecuciones.
- OpenDockTrading: 96 tareas, 2 descartadas y 192 claves retiradas, como el ADR. ToolsaWeb: 441, 28 y 882, con 3 precondiciones.
- Casos raros probados: ficheros vacios, binarios, YAML roto, UTF-8 invalido, CRLF, BOM, motivos con `%` y config ausente.
- Mutantes: 25. Mueren 17 y sobreviven 8: los de MEN-1 mas varios equivalentes.

## Regla 4D

- Duplicacion: cumple. `Accion::con` frente a `Hallazgo::con` de doctor es un builder de 3 lineas sobre tipos distintos; unificarlo seria Diluvio. `LineaAccion` si se reutiliza.
- Desviacion: MEN-5.
- Diluvio: cumple
- Disfraz: cumple, salvo los mutantes vivos de MEN-1.

## Lecturas fuera del contexto permitido

- `config/mod.rs` (`leer`), `plan_dato.rs`, `doctor/mod.rs:60-125`, `contrato.rs` (`LineaAccion`) y `tarea/modelo.rs` (`id_de_carpeta`).

## Estado de los hallazgos

Corregidos en 739ef4ca:
- IMP-1: solo `Motivo::Formato` (falta `---` o `formato: 2`) es de la 0.16. Lo demas da `rechazada motivo=config-<motivo>` con el diagnostico de `config::leer`. Hay test con formato 3, una clave desconocida y YAML roto; el mutante muere.
- MEN-1: el fixture anade una tarea en diseno, otra en revision, una ilegible, el mismo ID en dos carpetas, `timeout_verificacion` en la config y el marcador presente.
- MEN-2: la clave `formato` de la 0.16 no se lista; solo queda la accion `anadir`.
- MEN-3: `a=` usa el ID canonico de `id_de_carpeta`, y el segundo con el mismo ID lleva `aviso=id-repetido`.

Aceptados:
- MEN-4: es coherente con el diseno: la migracion es del repo y la lee la carpeta principal, como `metricas`. F9-2 lo fijara al aplicar.
- MEN-5: aqui no hay bucle de aplicacion. Se reutiliza la parte comun, `LineaAccion`; adoptar `plan_dato::Accion` es decision de F9-2, cuando aplique el plan.
