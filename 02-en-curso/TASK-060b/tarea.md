---
id: TASK-060b
titulo: "ningún cambio del método sin dato (parte b de TASK-060)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-060-f8-3-ciclo-de-iteracion
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1761821
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-08
actualizado: 2026-12-08
dependencias: [TASK-060a]
---
## Objetivo

Parte b del troceo de TASK-060 (F8-3 Ciclo de iteracion), partes TASK-060a, TASK-060b en la rama feature/task-060-f8-3-ciclo-de-iteracion.

Clave `rutas_metodo` (claves, validación, config), subir `ficheros_de_rama` de `seleccion_de` a `paso`, la comprobación pura junto a `exige_autorrevision_4d`, el motivo `metodo-sin-dato` y los tests 1 y 2 del criterio 1. Depende de la parte a solo para que el dato citado tenga de dónde salir.

**Alternativas descartadas:**
- Informe dentro de `tc2 release`: confunde versión del proyecto con versión del método y acopla red y plataforma a `metricas`.
- Orden nueva `tc2 informe`: duplicaría `opciones`, `fuente` y `ci_de_filas`; un flag respeta P8.
- Exigir la cifra en `approve`: en diseño aún no se saben las rutas; en `review` el diff existe.

## Criterios de aceptacion
- [ ] Con `rutas_metodo` declarada y un diff que casa, `tc2 review` sin sección `## Dato que lo motiva` (versión `vX.Y.Z` y una cifra) sale `rechazada motivo=metodo-sin-dato` (test de `metodo_con_dato`)
- [ ] Con `rutas_metodo` vacía, ruta que no casa o tarea aprobada antes de `METODO_CON_DATO_DESDE`, no se exige nada (test)
- [ ] `ficheros_de_rama` se calcula una sola vez en `paso` y se usa `confianza::cierre::compilar_glob`, sin un tercer compilador de globs; `cargo test` y `cargo clippy -- -D warnings` en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T09:41:07Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T09:52:12Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T09:52:21Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-08T09:47:27Z | diseno | agente:a2f2c96e5facb3f60 | 66 | 72882 | 1669610 | 19263 | 44 | 1761821 | - | - |
