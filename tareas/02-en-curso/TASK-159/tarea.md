---
id: TASK-159
titulo: "Regla 4D: tests/comun, entornos y git"
tipo: fix
sprint: 0
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-159-regla-4d-tests-comun-entornos-y-git
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2319154
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-11-27
dependencias: []
---
## Objetivo

entorno ssh y sin red, puerto cerrado, clave ssh, hook que deniega, ficheros de la rama de estado, identificar y un git aislado que puede fallar, todo desde tests/comun. (docs/auditoria-4d-2026-11-25.md, ola 9)

## Criterios de aceptacion
- [ ] 4D-32 (Duplicacion IMPORTANTE, crates/tc2/tests/init.rs:45) corregido y comprobado contra el informe: git_ssh, git_sin_red y git_con_ssh son idénticos a crates/tc2/tests/identidad.rs:138-162 y rehacen Fixture::entorno_ssh y entorno_sin_red (tests/comun/remoto.rs:34-62); más variantes en siguiente.rs:138-148, frescura.rs:26-34 y tablero.rs:465-472. Residuo...
- [ ] 4D-33 (Duplicacion IMPORTANTE, crates/tc2/tests/identidades.rs:385) corregido y comprobado contra el informe: Puerto local cerrado (bind a 127.0.0.1:0 y soltar) cuatro veces: aquí y en línea en crates/tc2/tests/actualizar_cli.rs:218-221, identidad.rs:316-319 y plataforma.rs:493-496. Además Arnes::intentar_con solo reenvía (plataforma_e2e.rs:95-103)
- [ ] 4D-34 (Duplicacion IMPORTANTE, crates/tc2/tests/estado_casos.rs:477) corregido y comprobado contra el informe: La clave SSH desechable (ssh-keygen ed25519 sin frase) está en línea aquí, en crates/tc2/src/git/estado.rs:630-636, en el helper clave() de tests/aprobar.rs:122-132 y en identidades.rs:45 y :54
- [ ] 4D-35 (Duplicacion IMPORTANTE, crates/tc2/tests/git_casos_limite.rs:111) corregido y comprobado contra el informe: El hook pre-receive que deniega (guion y chmod 755) aparece en git_casos_limite.rs:111-117, :135-147 y crates/tc2/tests/estado_casos.rs:147-153
- [ ] 4D-36 (Duplicacion IMPORTANTE, crates/tc2/tests/estado_casos.rs:186) corregido y comprobado contra el informe: ls-tree de la rama de estado en línea en estado_casos.rs:186, :285, :517 y :537; crates/tc2/tests/estado_bordes.rs:18-23 ya lo tiene como ficheros()
- [ ] 4D-37 (Duplicacion IMPORTANTE, crates/tc2/tests/tablero.rs:643) corregido y comprobado contra el informe: Rehace en línea comun::remoto::identificar (crates/tc2/tests/comun/remoto.rs:242-246)
- [ ] 4D-38 (Desviacion MENOR, crates/tc2/tests/estado_casos.rs:36) corregido y comprobado contra el informe: git lanzado sin aislar la configuración del usuario, contra la regla de A8-20; igual en crates/tc2/tests/revision.rs:477-485. comun no ofrece un git aislado que pueda fallar
- [ ] 4D-39 (Desviacion MENOR, crates/tc2/tests/actualizar_cli.rs:130) corregido y comprobado contra el informe: Lanza la copia del binario sin la base de orden_tc2 (LC_ALL, GIT_TERMINAL_PROMPT y tokens quitados)
- [ ] 4D-40 (Desviacion MENOR, crates/tc2/tests/agente_git/mod.rs:56) corregido y comprobado contra el informe: Rehace la carpeta temporal, el gitconfig aislado y el Drop de Fixture::nueva (crates/tc2/tests/comun/mod.rs:42-63)
- [ ] 4D-41 (Desviacion MENOR, crates/tc2/tests/progreso.rs:266) corregido y comprobado contra el informe: Crea una carpeta temporal fuera de una Fixture que nadie borra

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-27T02:03:50Z | plan | automatico | persona | 0.19.0 |
| 2026-11-27T02:22:50Z | approve | automatico | persona | 0.19.0 |
| 2026-11-27T02:22:54Z | start | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27T02:22:48Z | diseno | agente:a40867eb17154b82e | 64 | 107926 | 2178788 | 32376 | 66 | 2319154 | - | - |
