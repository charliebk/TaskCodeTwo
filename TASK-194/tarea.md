---
formato: 2
id: "TASK-194"
titulo: "primera-tarea.sh: MENORES de la revision de TASK-071a"
tipo: "fix"
sprint: 0
etiquetas: ["distribucion", "ci"]
complejidad: "simple"
carril: "riesgo-alto"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-194-primera-tarea-sh-menores-de-la-revision"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-dominio", "taskcodetwo:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-dominio", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:ruta:.github/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-23T20:19:02Z"
  nivel: "repo"
  n: 266
  por_fase: {implementacion: [45, 70], rondas: [0, 41], cierre: [37, 64]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-13"
actualizado: "2026-12-23"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cerrar MEN-1, MEN-2, MEN-4 y MEN-5 de la revision de TASK-071a sobre .github/scripts/primera-tarea.sh y el job primera-tarea de release.yml

## Criterios de aceptacion
- [ ] Con tope=plan, primera-tarea.sh exige motivo=origin; un plan que falla por otra causa sale en rojo (MEN-1)
- [ ] El binario se elige por el sufijo del sistema en SHA256SUMS, con trap de limpieza y aviso del LOCALAPPDATA real en la cabecera (MEN-4)
- [ ] La prueba negativa del canal ejecutable falla si la descarga falla, e instalar.md dice que comprueba el script (MEN-2)
- [ ] instalar.md anota los sistemas fuera de la matriz: win-arm64, darwin-x64, linux-arm64 (MEN-5)

## Autorrevision

- 4D — cea949b1: helper buscado (rojo, paso, bajar, hash_de, ejecutable reutilizados; patrones trap y una-sola-linea de install.sh; tabla de alias copiada de install.sh/install.ps1 con comentario de origen), usos buscados (2 usos de ejecutable), criterios citados (MEN-1, MEN-2, MEN-4, MEN-5 y Decision 10), 26 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-22T07:12:05Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T19:53:56Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T20:09:39Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T20:09:52Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T20:17:54Z | replanificar | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T20:18:47Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T20:19:02Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T21:19:06Z | review | automatico | agente | 0.1.0-rc.1 |
