# One-page guide: your first task with tc2

`tc2` handles every change as a task: it is designed, approved, implemented on
its branch, reviewed by an independent agent and merged through a PR/MR. You
decide at two gates; `tc2` and Claude Code do the rest.

This guide is for someone joining a repo that is **already set up**: `tc2 init`
done, the agent identity configured and the AI review workflow installed (`init`
does not install it: [AI review](ci/revision-ia.md#lo-que-hay-que-crear-la-persona), in Spanish).
All commands: [reference](referencia.en.md) or `tc2 ayuda`.

## 1. Check that you are ready

```text
tc2 doctor
tc2 identidad
```

`doctor` says what is missing and how to fix it; if it fails, stop and fix it first. **You run**
`identidad` **in your terminal** (not the agent, not a `!` line in Claude Code), with your token in
`TC2_TOKEN_PERSONA`: it verifies your account (your name in the tasks) and caches it for 7 days, in the folder of each clone: the cache is per clone. Without it, `plan` is refused with `identidad cache=falta`.

## 2. Create the task

```text
tc2 new "Fix the broken README link" --objetivo "The license link points to LICENSE" --criterio "The link opens LICENSE"
```

Its output carries the id (`id=TASK-001`): in the next steps, replace `TASK-001` with yours.

## 3. Design and approve the plan (gate 1)

```text
tc2 plan TASK-001
```

`plan` leaves the requests for the agents in `tareas/TASK-001/planificacion/`. Ask Claude Code to
handle them: it writes the plan (with its `## Reutilizacion (Regla 4D)` section, exact title) and publishes it with
`tc2 plan guardar TASK-001 plan-final.md <file>`. Read it. If it works for you,
approve it yourself in your terminal, with `TC2_TOKEN_PERSONA` and your Git
signing key (`gpg.format` and `user.signingkey`): the approval is a signed commit.

```text
tc2 approve TASK-001
```

If not, ask for changes: `tc2 approve TASK-001 --pedir-cambios <file>`. If the acceptance criteria change, rewrite them yourself before approving with `tc2 criterios TASK-001 --criterio "<text>"...`, at your terminal or with `--confirmar so` (with a design round open, close it first with `--pedir-cambios`).

## 4. Implement on its branch

```text
tc2 start TASK-001
```

`start` takes the task and opens its branch in its own folder, `.taskcodetwo/worktrees/TASK-001` (the
output says so). Go into it: Claude Code implements the plan there and, from there, each change is
saved with its message (outside that folder you would be on `develop`):

```text
tc2 guardar "Fix the license link" README.md
```

It takes several paths. `tc2` makes the commits, branches and pushes.

## 5. Review and close (gate 2)

```text
tc2 review TASK-001
```

`review` (with `tc2` on the PATH, also from the step 4 folder) pushes the branch and opens the PR/MR (`pr=N`),
which starts the AI review in CI (check `revision-ia`). With the checks green, a person who is not
the agent approves the PR/MR, without merging it. Write what was done and what was not in a `resultado.md`
outside the repo (here, next to it) and publish it from the project root. Then close: you run `finish` in your terminal with `TC2_TOKEN_PERSONA`:

```text
tc2 resultado TASK-001 ../resultado.md
tc2 finish TASK-001
```

`finish` merges the PR/MR into `develop` and finishes the task. It needs the
`revision-ia` report: without the workflow it stops with `regla-4d-sin-informe`,
and rerunning `review` does not fix it: install it ([AI review](ci/revision-ia.md)). With the workflow, the check takes a few minutes: rerun `review` until it says `revision-ia=ok`.
If you merge the PR/MR yourself, do it with a merge commit and then run `finish`: it checks it and closes the task (squash or rebase do not close).
On GitLab with `modo_revision: ci` it reads the `revision-ia` status of the merged MR: it only closes with the green title without findings (`criticos=0 importantes=0 menores=0`) in its `description`.

Without gates (`modo_revision: local` in `.taskcode/config.yml`) there is no check or workflow: Claude
Code reviews locally and saves the report with `tc2 review TASK-001 --informe <dir>`; you always merge
the PR/MR yourself, with a merge commit, and then run `finish`. In round 2 or later, `review --informe` first needs `tc2 revisoras --detalle`, `tc2 hallazgos abiertos`, `tc2 hallazgos validar --abiertos` and `tc2 hallazgos veredicto --ronda`; if one is missing, its `ronda-repetida` refusal gives the full commands. One round beyond the limit is authorized by you, at your terminal or with `--confirmar so`: `tc2 ronda-extra TASK-001 "<reason>"` adds it to `## Rondas extra` with your login.

## Shortcut: automatic mode

With the TaskCode 2 plugin, `/auto TASK-001` chains steps 3 to 5 and stops only at the two gates (with `modo_revision: local`, it also stops at the merge, which you do); without the plugin, the commands above do the same.

## If something fails

`tc2 status` sums up the project, `tc2 ayuda <command>` its usage; errors say what to do. Do not switch the main checkout to a commit older than using `tc2` while `tareas/` is mounted: git would overwrite its files; `tc2 doctor`, `status` and `board` warn about it and say how to recover what was deleted (up to 20 files) and review the rest.

> Coexistence: `taskctl` is TaskCode 0.16, the previous version. In a repo with
> `tc2`, do not use it for the tasks: the commands in this guide are the `tc2` ones.
