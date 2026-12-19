---
id: TASK-194
titulo: "primera-tarea.sh: MENORES de la revision de TASK-071a"
tipo: fix
sprint: 0
etiquetas: [distribucion, ci]
complejidad: simple
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: fix/task-194-primera-tarea-sh-menores-de-la-revision
asignado_a: null
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-13
actualizado: 2026-12-13
dependencias: []
---
## Objetivo

Cerrar MEN-1, MEN-2, MEN-4 y MEN-5 de la revision de TASK-071a sobre .github/scripts/primera-tarea.sh y el job primera-tarea de release.yml

## Criterios de aceptacion
- [ ] Con tope=plan, primera-tarea.sh exige motivo=origin; un plan que falla por otra causa sale en rojo (MEN-1)
- [ ] El binario se elige por el sufijo del sistema en SHA256SUMS, con trap de limpieza y aviso del LOCALAPPDATA real en la cabecera (MEN-4)
- [ ] La prueba negativa del canal ejecutable falla si la descarga falla, e instalar.md dice que comprueba el script (MEN-2)
- [ ] instalar.md anota los sistemas fuera de la matriz: win-arm64, darwin-x64, linux-arm64 (MEN-5)
