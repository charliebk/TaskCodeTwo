---
id: TASK-161
titulo: "Regla 4D: Fecha, lectura y proceso"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-161-regla-4d-fecha-lectura-y-proceso
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2270527
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-27
dependencias: []
---
## Objetivo

ahora y la fecha civil solo en crate::fecha (con instante en distribucion para xtask), lectura::opcional y acotado en inventario, progreso y verificacion, un fallo de current_exe y un shell. (docs/auditoria-4d-2026-11-25.md, ola 11)

## Criterios de aceptacion
- [ ] 4D-51 (Duplicacion IMPORTANTE, crates/tc2/src/alta.rs:714) corregido y comprobado contra el informe: hoy() calcula a mano los segundos desde 1970, que es identidad::ahora (crates/tc2/src/identidad.rs:272-276); hay otra copia en plataforma/app_github.rs:306-311 y otra en línea en plataforma/errores.rs:67-70. Su sitio es crate::fecha
- [ ] 4D-52 (Desviacion MENOR, crates/tc2/src/inventario.rs:660) corregido y comprobado contra el informe: dias_desde_epoca, dias_del_mes y ms_de_iso siguen en inventario aunque fecha.rs:1-3 promete la fecha civil una sola vez. Pendiente anotado en TASK-150
- [ ] 4D-53 (Duplicacion IMPORTANTE, xtask/src/main.rs:431) corregido y comprobado contra el informe: fecha_utc copia el algoritmo de crates/tc2/src/fecha.rs:10-35. El motivo anotado (otro crate) no se sostiene: distribucion es la caja hoja que comparten xtask y tc2
- [ ] 4D-54 (Duplicacion IMPORTANTE, crates/tc2/src/inventario.rs:282) corregido y comprobado contra el informe: leer_fichero (lee, NotFound da None) es la lógica de lectura::opcional (crates/tc2/src/lectura.rs:44-50)
- [ ] 4D-55 (Duplicacion IMPORTANTE, crates/tc2/src/progreso/mod.rs:363) corregido y comprobado contra el informe: Lectura de stdin con tope en línea que trunca en silencio sin usar crate::lectura; copiada en crates/tc2/src/verificacion/ejecutar.rs:137-138. Un stdin no UTF-8 deja la entrada vacía sin aviso
- [ ] 4D-56 (Duplicacion IMPORTANTE, crates/tc2/src/lib.rs:338) corregido y comprobado contra el informe: El fallo de current_exe (NO_SE_LEE_EL_EJECUTABLE, ruta=current_exe, error) está igual en crates/tc2/src/actualizar_cli.rs:151-159
- [ ] 4D-57 (Duplicacion IMPORTANTE, crates/tc2/src/proceso.rs:93) corregido y comprobado contra el informe: TASK-150 metió otra copia de la orden de shell según el sistema (cmd /c o sh -c), ya unificada en shell de crates/tc2/src/actualizar_cli.rs:770-782; otra en verificacion/ejecutar.rs:326
- [ ] 4D-58 (Desviacion MENOR, crates/tc2/src/seleccion/orden.rs:420) corregido y comprobado contra el informe: El doc (orden.rs:9-11) promete tratar las rutas igual por fichero y por stdin, pero --rutas - se decodifica estricto (:423) y --rutas fichero lossy (:425). Anterior a TASK-150

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T08:21:01Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T08:30:33Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T08:30:35Z | start | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T08:30:33Z | diseno | agente:a7aa329dd6e5b4b25 | 68 | 106478 | 2128347 | 35634 | 76 | 2270527 | - | - |
