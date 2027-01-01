# tc2 reference

<!-- Generated from the tc2 catalog (tc2::referencia): do not edit it by hand. Regenerate it with TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia. -->

All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To get started, the [one-page guide](guia.en.md).

| Command | What it does |
|---|---|
| [`actualizar`](#actualizar) | With --cli, updates tc2 itself to the latest or to the given version. With --simular and --plan <hash> it migrates the project: from 0.16 to 2.0, or the 2.x config to a new format in a commit on the local branch actualizar/cadena (unpublished: you open the PR), and --deshacer discards it before the merge. Chain rejections: migracion-pendiente (an unfinished 0.16 migration), rama-cadena-previa, tabla-mal-formada, salto-no-soportado and paso-fallido; for --deshacer: arbol-sucio, cadena-con-cambios, cadena-mergeada, rama-en-uso and rama-previa-ausente. If the branch switch fails it ends with vuelta-atras=hecha or vuelta-atras=parada with what to do by hand. With --plan <hash> --confirmar so the person confirms with their gesture (no fetch); before the gesture every foreseeable rejection (plan-distinto, precondicion, sin-remoto...) and sin-cambios come out, and without personas.yml in the base nothing is confirmed (rechazada motivo=identidad rol=persona); after the gesture the plan is computed again and, if it is no longer the confirmed one, plan-distinto without writing. |
| [`actualizar-rama`](#actualizar-rama) | Brings the new changes of its base into the task branch. |
| [`approve`](#approve) | Approves the plan of a task or asks for changes; also approves a milestone. With --confirmar so (Windows), without a terminal: the person confirms with Windows Hello when signing with their ecdsa-sk key; without confirmation, rechazada motivo=confirmacion, confirmacion-no-disponible or clave-sin-proteger. Before the gesture origin is fetched: if what is published changed from what the clone had (or from --vistas), rechazada motivo=version-cambiada without asking for it. With --pedir-cambios and --confirmar so, the person confirms the requested changes (verb pedir-cambios). With several IDs and --vistas (the seen version of each plan), a batch of up to 5 with a single challenge and one commit per task: it is rejected whole before the gesture if a plan changed (motivo=version-cambiada) and it stops at the first failure (one line per task and the closing line lote=N hechas=k). |
| [`auto`](#auto) | Takes a task through its whole cycle in automatic mode, stopping at the human gates. |
| [`autorrevision`](#autorrevision) | Adds a 4D self-review line to ## Autorrevision of a task in progress or under review. |
| [`ayuda`](#ayuda) | Lists the tc2 commands or explains one; it is the same as docs/referencia.en.md. |
| [`board`](#board) | Shows the task board by state. |
| [`carril`](#carril) | Gives the effective lane of a change (paths and task) with the base policy and, with --base, enforces the lane gates; it is what the carril check publishes, from a caller on workflow_run of verificacion (docs/ci/carril.md). |
| [`compatible`](#compatible) | Says whether this tc2 supports a range of protocol versions. |
| [`confiar`](#confiar) | Trusts a command from the repo configuration so tc2 can run it; it requires the person, by terminal (TC2_TOKEN_PERSONA) or with --confirmar so (signature of the full fingerprint of the closure with objeto=<key> and, after the gesture, the fingerprint again: if it changed, rechazada motivo=version-cambiada without saving); without personas.yml in the base nothing is confirmed. An agent gets rechazada motivo=identidad rol=persona, exit code 3. |
| [`criterios`](#criterios) | Rewrites the acceptance criteria of a task not yet started (planned, or in design without an approved plan or an open round) in a signed commit; it requires the person at their terminal or with --confirmar so (before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it): an agent gets rechazada motivo=identidad rol=persona, exit code 3. |
| [`dependencias`](#dependencias) | Changes the dependencies of an unapproved task (--quitar and --poner, repeatable); it requires the person, at their terminal (TC2_TOKEN_PERSONA) or with --confirmar so (before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it): an agent gets rechazada motivo=identidad rol=persona, exit code 3. |
| [`descartar`](#descartar) | Discards a task with its reason, without deleting it. |
| [`desinstalar`](#desinstalar) | Removes tc2 from the machine or the project; with --simular it only shows the plan. |
| [`doctor`](#doctor) | Checks that the machine and the project are ready to work. |
| [`espejo`](#espejo) | Copies the board into a platform issue for people who do not use tc2. |
| [`estimar`](#estimar) | Estimates the duration of a task or measures the error of its estimate. |
| [`finish`](#finish) | Merges the task PR if its gates are green and marks the task as finished. Only the person closes it, from their terminal or with --confirmar so; the agent is rejected with motivo=identidad rol=persona. With --confirmar so (Windows, only with modo_revision: local), without a terminal: before the gesture origin is fetched and, if the branch tip changed from what the clone had (also if the clone did not have it yet), rechazada motivo=version-cambiada without asking for it; without a branch tip after fetching, rechazada motivo=sin-punta, and a hotfix (or a branch finish does not merge), rechazada motivo=carril-no-soportado, both without asking for the gesture; if after the gesture the merged branch is not the confirmed tip, rechazada motivo=version-cambiada rama=<r> without writing; the person confirms with Windows Hello and the agent is rejected (motivo=identidad); with gates, rechazada motivo=modo-revision. On closing it reads the machine's Claude Code transcripts (CLAUDE_CONFIG_DIR or ~/.claude) and records the tokens of the task's subagents (those with its ID, and no other, in their description) in ## Coste, tokens_<fase> and ## Modelos, with the phase of the moment they started: agentes=<n>, or agentes=omitido:<motivo> (con-tokens when --tokens was given, which wins). |
| [`guardar`](#guardar) | Commits the given paths with their message. |
| [`hallazgos`](#hallazgos) | Peer review tools: validates, groups and summarizes findings. |
| [`identidad`](#identidad) | Says which GitHub or GitLab account you work with; you run it, in your terminal, outside the agent, with TC2_TOKEN_PERSONA. |
| [`import`](#import) | Creates several tasks from a file. |
| [`init`](#init) | Prepares the project to work with tc2; with --simular it only shows the plan and its hash (plan=, without --aplicar-puertas); with --aplicar-puertas it accepts the checks of the PR that a merge commit integrated (its second parent). With --plan <hash> --confirmar so the person confirms that plan with their gesture (objeto=repo version=<hash>): if the current plan is not the one from --simular, plan-distinto without a gesture; with nothing to create, sin-cambios without a gesture; without personas.yml in the base nothing is confirmed; after the gesture the plan is computed again and, if it changed, plan-distinto without writing. |
| [`liberar`](#liberar) | Releases an assigned task so someone else can take it. With --confirmar so (Windows), without a terminal: the person confirms with Windows Hello; before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it. |
| [`lote`](#lote) | Chains several tasks in automatic mode with a token or time budget. |
| [`metricas`](#metricas) | Measures time per phase, rounds, findings and tokens per task and per version. |
| [`modelos`](#modelos) | Records in ## Modelos the model each agent and session of ## Coste used, read from its transcript. |
| [`new`](#new) | Creates a task with its title, goal and criteria. |
| [`next`](#next) | Says which task is ready to start, by dependencies and priority; with --personas N (1 to 20) it proposes the split into N chains, with the waits between people and the overlaps by the plan zones. |
| [`panel`](#panel) | Without --json it starts the local panel on 127.0.0.1 (a page with three tab families: Information and Work, read-only, and Action, which only exists with --trabajo; --puerto sets the port and --sin-navegador does not open the browser; --trabajo also accepts the approve batch by POST with its own Origin, without writing panel.json); with --json it gives the panel data as JSON (tasks with state, milestone, person, dependencies, tokens per phase and dates). Without --trabajo, read-only. |
| [`pausa`](#pausa) | Pauses a task in progress and saves a note to resume it. |
| [`plan`](#plan) | Opens the design phase of a task and saves its plan; first, tc2 identidad with TC2_TOKEN_PERSONA, in your terminal, outside the agent. |
| [`reanudar`](#reanudar) | Resumes a paused task. |
| [`reasignar`](#reasignar) | Hands a task over to another person. Only a person runs it, at their terminal or with --confirmar so (before the gesture origin is fetched: a login off the list or a changed task are rejected without asking for it); the agent is rejected with requiere-persona. |
| [`release`](#release) | Publishes a version: opens and merges the develop to main PR with its notes. |
| [`rellenar-coste`](#rellenar-coste) | Fills in the cost of finished tasks with no design, implementation or review tokens from their Claude Code subagents (agente: rows up to their finish), in a single commit; those without readable subagents stay without a figure and are listed in sin-agentes=. With --simular, it only counts. |
| [`replanificar`](#replanificar) | Sends a task in progress back to its plan (unapproved) to redo it, keeping its branch and worktree. |
| [`resultado`](#resultado) | Writes the ## Resultado of a task under review with the text of a file. |
| [`review`](#review) | Pushes the task branch and opens its PR for review. |
| [`revisoras`](#revisoras) | Picks the reviewers that apply to the changed paths. |
| [`roadmap`](#roadmap) | Shows the order of the tasks by dependencies, for the whole team. |
| [`ronda-extra`](#ronda-extra) | Adds to ## Rondas extra one more review round for a task in progress or under review, with who authorizes it; it requires the person at their terminal or with --confirmar so (before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it): an agent gets rechazada motivo=identidad rol=persona, exit code 3. |
| [`seleccion`](#seleccion) | Shows the roles that apply to a task, without writing anything. |
| [`start`](#start) | Takes a task and opens its branch. |
| [`status`](#status) | Summarizes the state of the project in a few lines. |
| [`verificar`](#verificar) | Runs the project verification with the given profile. |
| [`version`](#version) | Shows the installed tc2 version and the data of its executable. |

## actualizar

With --cli, updates tc2 itself to the latest or to the given version. With --simular and --plan <hash> it migrates the project: from 0.16 to 2.0, or the 2.x config to a new format in a commit on the local branch actualizar/cadena (unpublished: you open the PR), and --deshacer discards it before the merge. Chain rejections: migracion-pendiente (an unfinished 0.16 migration), rama-cadena-previa, tabla-mal-formada, salto-no-soportado and paso-fallido; for --deshacer: arbol-sucio, cadena-con-cambios, cadena-mergeada, rama-en-uso and rama-previa-ausente. If the branch switch fails it ends with vuelta-atras=hecha or vuelta-atras=parada with what to do by hand. With --plan <hash> --confirmar so the person confirms with their gesture (no fetch); before the gesture every foreseeable rejection (plan-distinto, precondicion, sin-remoto...) and sin-cambios come out, and without personas.yml in the base nothing is confirmed (rechazada motivo=identidad rol=persona); after the gesture the plan is computed again and, if it is no longer the confirmed one, plan-distinto without writing.

```text
tc2 actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
```

## actualizar-rama

Brings the new changes of its base into the task branch.

```text
tc2 actualizar-rama [--json]
```

## approve

Approves the plan of a task or asks for changes; also approves a milestone. With --confirmar so (Windows), without a terminal: the person confirms with Windows Hello when signing with their ecdsa-sk key; without confirmation, rechazada motivo=confirmacion, confirmacion-no-disponible or clave-sin-proteger. Before the gesture origin is fetched: if what is published changed from what the clone had (or from --vistas), rechazada motivo=version-cambiada without asking for it. With --pedir-cambios and --confirmar so, the person confirms the requested changes (verb pedir-cambios). With several IDs and --vistas (the seen version of each plan), a batch of up to 5 with a single challenge and one commit per task: it is rejected whole before the gesture if a plan changed (motivo=version-cambiada) and it stops at the first failure (one line per task and the closing line lote=N hechas=k).

```text
tc2 approve [--json] TASK-NNN [--pedir-cambios <file>] [--confirmar so] | approve [--json] TASK-NNN... --confirmar so --vistas TASK-NNN=<version>,... | approve [--json] --hito <n>
```

## auto

Takes a task through its whole cycle in automatic mode, stopping at the human gates.

```text
tc2 auto [--json] TASK-NNN
```

## autorrevision

Adds a 4D self-review line to ## Autorrevision of a task in progress or under review.

```text
tc2 autorrevision [--json] TASK-NNN <4D line>
```

## ayuda

Lists the tc2 commands or explains one; it is the same as docs/referencia.en.md.

```text
tc2 ayuda [--json] [<command>]
```

## board

Shows the task board by state.

```text
tc2 board [--sin-plataforma] [--json]
```

## carril

Gives the effective lane of a change (paths and task) with the base policy and, with --base, enforces the lane gates; it is what the carril check publishes, from a caller on workflow_run of verificacion (docs/ci/carril.md).

```text
tc2 carril [--json] --rutas <file|-> [--nul] [--tarea TASK-NNN] [--base <branch> --rama <branch> [--firma <file>] [--revision <file>] [--reviews <file> --head <sha>]]
```

## compatible

Says whether this tc2 supports a range of protocol versions.

```text
tc2 compatible [--json] --protocolo <A-B> (A and B integers, A <= B)
```

## confiar

Trusts a command from the repo configuration so tc2 can run it; it requires the person, by terminal (TC2_TOKEN_PERSONA) or with --confirmar so (signature of the full fingerprint of the closure with objeto=<key> and, after the gesture, the fingerprint again: if it changed, rechazada motivo=version-cambiada without saving); without personas.yml in the base nothing is confirmed. An agent gets rechazada motivo=identidad rol=persona, exit code 3.

```text
tc2 confiar [--json] <key> [--confirmar so]
```

## criterios

Rewrites the acceptance criteria of a task not yet started (planned, or in design without an approved plan or an open round) in a signed commit; it requires the person at their terminal or with --confirmar so (before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it): an agent gets rechazada motivo=identidad rol=persona, exit code 3.

```text
tc2 criterios [--json] TASK-NNN --criterio "<text>"... [--confirmar so]
```

## dependencias

Changes the dependencies of an unapproved task (--quitar and --poner, repeatable); it requires the person, at their terminal (TC2_TOKEN_PERSONA) or with --confirmar so (before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it): an agent gets rechazada motivo=identidad rol=persona, exit code 3.

```text
tc2 dependencias [--json] TASK-NNN [--quitar TASK-AAA]... [--poner TASK-BBB]... [--confirmar so]
```

## descartar

Discards a task with its reason, without deleting it.

```text
tc2 descartar [--json] TASK-NNN "<reason>"
```

## desinstalar

Removes tc2 from the machine or the project; with --simular it only shows the plan.

```text
tc2 desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <branch>] [--json]; --config and --borrar-tareas only with --proyecto.
```

## doctor

Checks that the machine and the project are ready to work.

```text
tc2 doctor [--recursos] [--json]
```

## espejo

Copies the board into a platform issue for people who do not use tc2.

```text
tc2 espejo [--json]
```

## estimar

Estimates the duration of a task or measures the error of its estimate.

```text
tc2 estimar [--json] [TASK-NNN | --error TASK-NNN]
```

## finish

Merges the task PR if its gates are green and marks the task as finished. Only the person closes it, from their terminal or with --confirmar so; the agent is rejected with motivo=identidad rol=persona. With --confirmar so (Windows, only with modo_revision: local), without a terminal: before the gesture origin is fetched and, if the branch tip changed from what the clone had (also if the clone did not have it yet), rechazada motivo=version-cambiada without asking for it; without a branch tip after fetching, rechazada motivo=sin-punta, and a hotfix (or a branch finish does not merge), rechazada motivo=carril-no-soportado, both without asking for the gesture; if after the gesture the merged branch is not the confirmed tip, rechazada motivo=version-cambiada rama=<r> without writing; the person confirms with Windows Hello and the agent is rejected (motivo=identidad); with gates, rechazada motivo=modo-revision. On closing it reads the machine's Claude Code transcripts (CLAUDE_CONFIG_DIR or ~/.claude) and records the tokens of the task's subagents (those with its ID, and no other, in their description) in ## Coste, tokens_<fase> and ## Modelos, with the phase of the moment they started: agentes=<n>, or agentes=omitido:<motivo> (con-tokens when --tokens was given, which wins).

```text
tc2 finish [--json] TASK-NNN [--tokens diseno=N,implementacion=N,revision=N] [--confirmar so] (tokens of each phase's subagents)
```

## guardar

Commits the given paths with their message.

```text
tc2 guardar "<message>" <paths...> [--json]
```

## hallazgos

Peer review tools: validates, groups and summarizes findings.

```text
tc2 hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda (--check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] | --tarea TASK-NNN --local [--rutas <nul-file>]) --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] [--candidatos <candidates.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> [--head <ref>] | hallazgos [--json] auditorias --anterior <audit.md> --nueva <audit.md> | hallazgos [--json] instrucciones
```

## identidad

Says which GitHub or GitLab account you work with; you run it, in your terminal, outside the agent, with TC2_TOKEN_PERSONA.

```text
tc2 identidad [--json]
```

## import

Creates several tasks from a file.

```text
tc2 import [--json] [--simular] [--sprint <N>] <file>
```

## init

Prepares the project to work with tc2; with --simular it only shows the plan and its hash (plan=, without --aplicar-puertas); with --aplicar-puertas it accepts the checks of the PR that a merge commit integrated (its second parent). With --plan <hash> --confirmar so the person confirms that plan with their gesture (objeto=repo version=<hash>): if the current plan is not the one from --simular, plan-distinto without a gesture; with nothing to create, sin-cambios without a gesture; without personas.yml in the base nothing is confirmed; after the gesture the plan is computed again and, if it changed, plan-distinto without writing.

```text
tc2 init [--simular] [--aplicar-puertas] [--json] | init --plan <hash> --confirmar so [--json]
```

## liberar

Releases an assigned task so someone else can take it. With --confirmar so (Windows), without a terminal: the person confirms with Windows Hello; before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it.

```text
tc2 liberar [--json] TASK-NNN [--confirmar so]
```

## lote

Chains several tasks in automatic mode with a token or time budget.

```text
tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutes>] [--informe] (integers greater than 0)
```

## metricas

Measures time per phase, rounds, findings and tokens per task and per version.

```text
tc2 metricas [--json] [--por-version | --informe X.Y.Z | --acierto] [--hasta YYYY-MM-DD] [--repo DIR]...
```

## modelos

Records in ## Modelos the model each agent and session of ## Coste used, read from its transcript.

```text
tc2 modelos [--json] TASK-NNN
```

## new

Creates a task with its title, goal and criteria.

```text
tc2 new [--json] "<title>" [--tipo <type>] [--objetivo "<text>"] [--criterio "<text>"]... [--etiqueta <tag>]... [--complejidad <c>] [--sprint <N>] [--dependencia TASK-NNN]...
```

## next

Says which task is ready to start, by dependencies and priority; with --personas N (1 to 20) it proposes the split into N chains, with the waits between people and the overlaps by the plan zones.

```text
tc2 next [--json] [--personas N]
```

## panel

Without --json it starts the local panel on 127.0.0.1 (a page with three tab families: Information and Work, read-only, and Action, which only exists with --trabajo; --puerto sets the port and --sin-navegador does not open the browser; --trabajo also accepts the approve batch by POST with its own Origin, without writing panel.json); with --json it gives the panel data as JSON (tasks with state, milestone, person, dependencies, tokens per phase and dates). Without --trabajo, read-only.

```text
tc2 panel [--json] [--puerto N] [--sin-navegador] [--trabajo]
```

## pausa

Pauses a task in progress and saves a note to resume it.

```text
tc2 pausa [--json] TASK-NNN [--nota "<text>"] [--sesion <id>]
```

## plan

Opens the design phase of a task and saves its plan; first, tc2 identidad with TC2_TOKEN_PERSONA, in your terminal, outside the agent.

```text
tc2 plan [--json] TASK-NNN [--carril fix|funcionalidad|riesgo-alto] | plan guardar [--json] TASK-NNN <destination> <file>
```

## reanudar

Resumes a paused task.

```text
tc2 reanudar [--json] TASK-NNN
```

## reasignar

Hands a task over to another person. Only a person runs it, at their terminal or with --confirmar so (before the gesture origin is fetched: a login off the list or a changed task are rejected without asking for it); the agent is rejected with requiere-persona.

```text
tc2 reasignar [--json] TASK-NNN <login> [--confirmar so]
```

## release

Publishes a version: opens and merges the develop to main PR with its notes.

```text
tc2 release [--json] vX.Y.Z
```

## rellenar-coste

Fills in the cost of finished tasks with no design, implementation or review tokens from their Claude Code subagents (agente: rows up to their finish), in a single commit; those without readable subagents stay without a figure and are listed in sin-agentes=. With --simular, it only counts.

```text
tc2 rellenar-coste [--json] [--simular]
```

## replanificar

Sends a task in progress back to its plan (unapproved) to redo it, keeping its branch and worktree.

```text
tc2 replanificar [--json] TASK-NNN
```

## resultado

Writes the ## Resultado of a task under review with the text of a file.

```text
tc2 resultado [--json] TASK-NNN <file>
```

## review

Pushes the task branch and opens its PR for review.

```text
tc2 review [--json] TASK-NNN [--informe <dir>]; --informe, only with modo_revision: local, saves the output of tc2 hallazgos veredicto --salida <dir>
```

## revisoras

Picks the reviewers that apply to the changed paths.

```text
tc2 revisoras [--json] --rutas <file|-> [--nul] [--tarea TASK-NNN] [--carril <lane>] [--complejidad <level>] [--plugin <name>=<folder>]... [--informe <file> --seccion <output> [--artefacto <name>]] [--ronda <n>] [--detalle <output.json>]
```

## roadmap

Shows the order of the tasks by dependencies, for the whole team.

```text
tc2 roadmap [--comparar | --escribir | --grafo] [--json]
```

## ronda-extra

Adds to ## Rondas extra one more review round for a task in progress or under review, with who authorizes it; it requires the person at their terminal or with --confirmar so (before the gesture origin is fetched and, if the task changed, rechazada motivo=version-cambiada without asking for it): an agent gets rechazada motivo=identidad rol=persona, exit code 3.

```text
tc2 ronda-extra [--json] TASK-NNN "<reason>" [--confirmar so]
```

## seleccion

Shows the roles that apply to a task, without writing anything.

```text
tc2 seleccion [--json] TASK-NNN | --tarea-fichero <tarea.md> [--rutas <file>]; give the task by its ID (state branch) or by file
```

## start

Takes a task and opens its branch.

```text
tc2 start [--json] TASK-NNN
```

## status

Summarizes the state of the project in a few lines.

```text
tc2 status [--json] | status --seguir
```

## verificar

Runs the project verification with the given profile.

```text
tc2 verificar [--json] --perfil <rapida|impacto|completa|pesada> [--hook]
```

## version

Shows the installed tc2 version and the data of its executable.

```text
tc2 version [--json]
```
