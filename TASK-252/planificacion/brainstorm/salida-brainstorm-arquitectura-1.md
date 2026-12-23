> Nota (TASK-252, parte b de TASK-250): salida reutilizada del brainstorm de la TASK-250, ya troceada. Solo aplica lo de la operacion CambiarDependencias (criterios 1 y 2); el detector de ciclos ya esta en grafo.rs (TASK-251) y la orden CLI es la TASK-253.

# Salida del rol de arquitectura — TASK-250 (ronda 1)

## Enfoque
Una operacion nueva `CambiarDependencias` en `crates/tc2/src/ciclo/dependencias.rs`, calcada de `Replanificar` y `PonerResultado`. Pasa por el punto unico de escritura (`roadmap::transaccion_con_roadmap`), asi que el commit y el ROADMAP salen juntos. Dentro de `aplicar` valida sobre el estado fresco tres cosas: el estado de la tarea, que la dependencia exista y que no se cree un ciclo. Despues reescribe solo `dependencias` y `actualizado` del `tarea.md`.

La decision que mas preocupa: el detector de ciclos ya existe, privado, en `importar/fichero.rs::ciclo`. Hay que subirlo a `grafo.rs` y compartirlo, no escribir otro. Y el ciclo tiene que contar solo si pasa por TASK-NNN: un ciclo antiguo en otra parte del grafo no debe bloquear esta orden.

## Piezas y limites
- **`ciclo/dependencias.rs` (nuevo).** Se parece a `liberar.rs::Replanificar` y a `resultado.rs::PonerResultado`, pero ninguna toca `dependencias`.
  - Contiene `NOMBRE="dependencias"`, `CambiarDependencias::nueva(id,&Quien,quitar,poner,ahora)`, `desde_anotacion` y la anotacion `dependencias|TASK-NNN|<id>|<login>|<quitar,..|->|<poner,..|->|<ahora>`.
  - `exige_red()=true`, como `Descartar`, porque cambia `next` para todos (ADR F1-2, D2b/D4).
  - Idempotente: si lo que se quita ya no esta y lo que se pone ya esta, devuelve `Ok(vec![])` y la orden sale `sin-cambios`.
- **`grafo.rs` (se extiende).** Recibe `ciclo(aristas)`, movido desde `importar/fichero.rs:483` como `pub(crate)`, con una forma con raiz (o un filtro que se quede con el ciclo que contiene el id). Es la hoja pura del orden; `importar` pasa a depender de `grafo`.
- **Lectura del grafo dentro de `aplicar` (se reutiliza).** Se usa `situacion::calcular(estado)?.nodos`, con `Nodo::de` y `Nodo::ilegible`, la misma proyeccion que usa `next`.
  - Existencia de la dependencia: la regla de `alta.rs:415` (la ruta `TASK-X/tarea.md` existe).
  - Se reutilizan `REFERENCIA_INEXISTENTE` y `referencia_a_uso`.
- **Estado y permiso (se reutilizan).** `Lanzada::tarea` (la tarea es del que lanza o de nadie) y `estado::por_estado(id, e, NOMBRE, &[PLANIFICADA, EN_DISENO])`. Dan los motivos `terminada`, `descartada` y `estado-no-valido` sin codigos nuevos.
- **Orden CLI (se extiende `ciclo/mod.rs`).**
  - `orden_dependencias`/`dependencias_en`, siguiendo `paso_replanificar`: `git::traer`, `quien`, la operacion en seco (los rechazos salen sin push), la transaccion y `como_orden(..,"id",id)` mas `dependencias=<lista nueva>`.
  - `--quitar` y `--poner` repetibles.
  - Registro: rama en `lib.rs` junto a `ciclo::REPLANIFICAR` y entrada en `ciclo::desde_anotacion`.
  - Textos: `USO_DEPENDENCIAS` y `CICLO` en `i18n/catalogo/ciclo.rs`; el `CICLO` de `catalogo/importar.rs` se reutiliza si su texto vale.
  - Documentacion: `docs/referencia.md` y `.en.md`.
- **Sin fila en `## Transiciones`.** No es una fase; sigue el precedente de `PonerResultado` y evita el efecto en cadena que la TASK-234 tuvo que tapar en `estimacion/real.rs` y `metricas/fila.rs` con la fila `replanificar`. La trazabilidad queda en el commit y en la anotacion.

## Orden de construccion
1. Mover `ciclo()` a `grafo.rs` y hacer que `importar/fichero.rs::referencias` lo llame. Es un commit sin cambio de comportamiento.
2. Crear `ciclo/dependencias.rs`: la operacion pura y `desde_anotacion`, registrada en `ciclo::desde_anotacion`.
3. Anadir la orden: `orden_dependencias`, la rama en `lib.rs`, los textos i18n y `docs/referencia*.md`.
4. Con la version ya publicada, repuntar TASK-133 y TASK-134 a TASK-241 y TASK-243 y comprobar que `tc2 next` deja de avisar. `next` no se toca: lee `dependencias` del frontmatter (`grafo.rs:258`).

## Alternativas descartadas
- **Orden generica `tc2 editar TASK-NNN --campo valor`, o `--dependencia` dentro de `tc2 plan`:** es diluvio. Abre la edicion de cualquier campo con sus validaciones y mezcla el plan, con su aprobacion firmada, con un ajuste del grafo.
- **Detectar el ciclo comparando `atascadas` antes y despues (`grafo::orden_de_trabajo`):** ata el rechazo a la semantica de Kahn, no da el camino del ciclo para el diagnostico y deja `importar::fichero::ciclo` como segundo detector (duplicacion 4D).

## Desacuerdos previstos
- **Con riesgos:** se leen todos los `tarea.md` en cada reintento de `aplicar` (O(n), como `Alta`, `alta.rs:433`). Se acepta: la validacion tiene que hacerse sobre el estado fresco del intento.
- **Con dominio:** sin fila de transicion y sin permiso de persona. Si se pide, es una linea en `aplicar`.
- **Codigo de una dependencia inexistente:** `uso` (2) con `referencia_a_uso`, por coherencia con `new` e `import`.

## Suposiciones no verificadas
- Que cambiar `dependencias` con `plan_aprobado: true` no invalide la aprobacion firmada.
- Que poner una dependencia descartada se avise y no se rechace (`alta::descartadas`).
- Que `situacion::calcular` se pueda llamar dentro de `aplicar` sin efectos (lee `ROADMAP.md`).
- Que TASK-241 y TASK-243 existan y no esten descartadas.
- Que ningun test de catalogo (`i18n/mod.rs:336`, `:373`) obligue a registrar la orden en otra lista.

Ficheros leidos: crates/tc2/src/grafo.rs, importar/fichero.rs:439-520, alta.rs:118-130 y :401-450, ciclo/liberar.rs, ciclo/resultado.rs, ciclo/operacion.rs:1-245, ciclo/mod.rs:1-380, estado/transaccion.rs:1-300, estado/tareas.rs:50-146, situacion.rs:120-200, lib.rs:300-360 y :1023.
