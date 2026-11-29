---
id: TASK-168
titulo: "Regla 4D: Menores de codigo"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-168-regla-4d-menores-de-codigo
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 3016017
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-29
dependencias: []
---
## Objetivo

cabeceras y esquema de hallazgos, envoltorios que reenvían, ayudantes ya existentes en inventario y lib, --json en cualquier posición y ExitCode desde Resultado. (docs/auditoria-4d-2026-11-25.md, ola 18)

## Criterios de aceptacion
- [ ] 4D-95 (Desviacion MENOR, crates/tc2/src/hallazgos/mod.rs:11) corregido y comprobado contra el informe: Caso A2-07, abierto. La cabecera sigue diciendo versión 2 (el esquema crates/tc2/esquemas/hallazgos.schema.json:3 es la 3), eso es de F6-6 y la línea de veredicto sin tope
- [ ] 4D-96 (Desviacion MENOR, crates/tc2/src/hallazgos/mod.rs:949) corregido y comprobado contra el informe: Caso A2-08, abierto. El esquema exige hallazgos y validar_con acepta una respuesta solo con cierres
- [ ] 4D-97 (Diluvio MENOR, crates/tc2/src/hallazgos/orden.rs:255) corregido y comprobado contra el informe: Caso A2-09, abierto. Siete brazos idénticos
- [ ] 4D-98 (Diluvio MENOR, crates/tc2/src/alta.rs:545) corregido y comprobado contra el informe: Caso A3-09, abierto. Envoltorio que solo reenvía a estado::tareas
- [ ] 4D-99 (Desviacion MENOR, crates/tc2/src/recursos.rs:13) corregido y comprobado contra el informe: Caso A5-05, abierto. La cabecera dice que init, start y seleccionar usan evaluar_recursos; solo lo llama doctor y Momento::Init no se construye
- [ ] 4D-100 (Diluvio MENOR, crates/tc2/src/inventario.rs:1196) corregido y comprobado contra el informe: Caso A5-14, abierto. Cuatro bloques en línea iguales al ayudante incidencias (:1403-1405)
- [ ] 4D-101 (Diluvio MENOR, crates/tc2/src/solape.rs:405) corregido y comprobado contra el informe: Caso A6-08, abierto. Función que solo reenvía a tablero::sanear
- [ ] 4D-102 (Diluvio MENOR, crates/tc2/src/lib.rs:360) corregido y comprobado contra el informe: Caso A8-14, abierto. Siete bloques current_dir aunque existe tablero::carpeta_actual (tablero.rs:811-816)
- [ ] 4D-103 (Diluvio MENOR, crates/tc2/src/lib.rs:140) corregido y comprobado contra el informe: Caso A8-21, abierto. 25 veces con_json(resto); además --json solo se acepta primero en lib.rs:124-134 y con_json lo acepta en cualquier posición
- [ ] 4D-104 (Desviacion MENOR, crates/tc2/src/main.rs:34) corregido y comprobado contra el informe: Caso A11-05, abierto. ExitCode escritos a mano en :34 y :75 en vez de Resultado::codigo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T04:21:05Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T04:29:40Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T04:29:42Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T04:29:40Z | diseno | agente:a23f25bf8bfa5c998 | 86 | 106143 | 2880488 | 29300 | 67 | 3016017 | - | - |
