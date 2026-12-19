# TaskCodeTwo — contexto para Claude Code

TaskCode 2 (`tc2`), que se desarrolla con el propio `tc2` desde la TASK-040b.
Antes de tocar nada, lee [`docs/plan/PLAN-TASKCODE-2.md`](docs/plan/PLAN-TASKCODE-2.md)
y [`docs/plan/REQUISITOS-FUNCIONALES.md`](docs/plan/REQUISITOS-FUNCIONALES.md):
los requisitos rectores (§0 y §2) están por encima de cualquier otra decisión.

## Idioma

Código, documentación, mensajes de commit y respuestas en **español**. Los
mensajes de commit, sin tildes.

## Cómo se trabaja aquí (con tc2)

1. **Cada cambio es una tarea** de la rama de estado `taskcodetwo/tareas`
   (worktree en `tareas/`; no se edita a mano) y sigue su ciclo con `tc2`:
   `plan` → `approve` → `start` → `review` → `finish`. Cada tarea trabaja en su
   rama y su worktree (`.taskcodetwo/worktrees/TASK-NNN`); las ramas no se
   borran. Guía: [`docs/guia.md`](docs/guia.md); órdenes: [`docs/referencia.md`](docs/referencia.md).
2. **`approve` y `finish` los lanza la persona** en su terminal, con
   `TC2_TOKEN_PERSONA` y su clave de firma (RR-04): el agente no aprueba ni cierra.
3. **Revisión por pares obligatoria** (`modo_revision: local`) por un agente
   independiente que reproduce empíricamente. Hallazgos CRÍTICO / IMPORTANTE /
   MENOR documentados en el `## Resultado` de la tarea, también los que no se
   corrigen.
4. **Evidencia, no suposición.** Si no se ha ejecutado, no se afirma.
5. **Las tareas de decisión (ADR)** dejan un documento en `docs/adr/` con
   alternativas, decisión y motivo.
6. Los ficheros que se pasan a `tc2 import` viven **fuera del repo**.
7. TaskCode 0.23 sigue instalado en la máquina para otros proyectos;
   `.claude/settings.json` lo apaga en este repo. No se toca
   `~/.claude/settings.json`.

## Comandos

```bash
tc2 doctor
tc2 board
tc2 roadmap
tc2 next
```
