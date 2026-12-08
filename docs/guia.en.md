# One-page guide: your first task with tc2

`tc2` handles every change as a task: it is designed, approved, implemented on
its branch, reviewed by an independent agent and merged through a PR/MR. You
decide at two gates; `tc2` and Claude Code do the rest.

This guide is for someone joining a repo that is **already set up** (`tc2 init`
done and the agent identity configured). If the repo is new, that comes first
and does not fit here. All commands: [reference](referencia.en.md) or `tc2 ayuda`.

## 1. Check that you are ready

```text
tc2 doctor
tc2 identidad
```

`doctor` says what is missing on the machine or in the repo and how to fix it.
`identidad` says which GitHub or GitLab account you work with: it is your name
in the tasks.

## 2. Create the task

```text
tc2 new "Fix the broken README link" --objetivo "The license link points to LICENSE" --criterio "The link opens LICENSE"
```

The output carries its id (`id=TASK-001`). In the next steps, replace
`TASK-001` with the one `tc2 new` gave you.

## 3. Design and approve the plan (gate 1)

```text
tc2 plan TASK-001
```

`plan` opens the design phase and leaves the requests for the agents in the
task folder, `tareas/TASK-001/planificacion/`. Ask Claude Code to handle
them: it writes the plan and publishes it with
`tc2 plan guardar TASK-001 plan-final.md <file>`. Read it. If it works for you:

```text
tc2 approve TASK-001
```

If not, ask for changes: `tc2 approve TASK-001 --pedir-cambios <file>`.

## 4. Implement on its branch

```text
tc2 start TASK-001
```

`start` takes the task and opens its branch in its own folder,
`.taskcodetwo/worktrees/TASK-001` (the output says so). Go into it: Claude
Code implements the plan there and, from there, each change is saved with its
message (outside that folder you would be on `develop`):

```text
tc2 guardar "Fix the license link" README.md
```

Except the `## Resultado` of step 5, `tc2` makes the commits, branches and pushes.

## 5. Review and close (gate 2)

```text
tc2 review TASK-001
```

`review` pushes the branch and opens the PR/MR, which starts in CI the peer
review of an independent agent. With the checks green, a person who is not the
agent approves the PR/MR. Before closing, from the project root (not the task
folder), write in `## Resultado` of `tareas/TASK-001/tarea.md` what was done and
what was not; push it to the state branch: `git -C tareas commit -am Resultado;
git -C tareas push origin HEAD`.

```text
tc2 finish TASK-001
```

`finish` merges it into `develop` and marks the task as finished. Done.

## Shortcut: automatic mode

With the TaskCode 2 plugin in Claude Code, `/auto TASK-001` chains steps 3
to 5 and stops only at the two gates. Without the plugin, the commands above
do the same.

## If something fails

```text
tc2 status
tc2 ayuda review
```

`status` sums up the project, `tc2 ayuda <command>` its usage; errors say what to do.

> Coexistence: `taskctl` is TaskCode 0.16, the previous version. In a repo with
> `tc2`, do not use it for the tasks: the commands in this guide are the `tc2` ones.
