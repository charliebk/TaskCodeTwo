---
formato: 2
id: "TASK-197"
titulo: "Valor por defecto de confianza_incluye (IMP-2 de TASK-190)"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-197-valor-por-defecto-de-confianza-incluye-i"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-13"
actualizado: "2026-12-13"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cerrar el limite aceptado en TASK-190: una orden que nombra un fichero ejecutable que no es el que corre (python -m x tools/otro.bat) se confia sin el codigo de x. Decidir y aplicar un valor por defecto de confianza_incluye (p. ej. todo el arbol versionado o los directorios de la orden) que cubra lo que se ejecuta sin romper la verificacion de PR.

## Criterios de aceptacion
- [ ] Con el valor por defecto, python -m chequeo tools/otro.bat con chequeo.py cambiado da confianza=cambiado y no ejecuta nada (caso SEG en fixtures/inyeccion/casos.json)
- [ ] Un PR que solo cambia codigo bajo prueba (no lo que ejecuta la orden) sigue verificandose sin volver a confiar, o el ADR F1-8 documenta por que no (decision con alternativas)
- [ ] docs/ci/verificacion-reutilizable.md y la adenda TASK-190 de F1-8 describen el valor por defecto
