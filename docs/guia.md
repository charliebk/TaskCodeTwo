# Guía de una página: tu primera tarea con tc2

`tc2` lleva cada cambio como una tarea: se diseña, se aprueba, se implementa en
su rama, la revisa un agente independiente y se integra por PR/MR. Tú decides en
dos puertas; el resto lo hacen `tc2` y Claude Code.

Esta guía es para quien entra en un repo **ya preparado** (con `tc2 init` hecho
y la identidad del agente configurada). Si el repo es nuevo, eso va antes y no
cabe aquí. Todas las órdenes: [referencia](referencia.md) o `tc2 ayuda`.

## 1. Comprueba que estás listo

```text
tc2 doctor
tc2 identidad
```

`doctor` dice qué falta en la máquina o en el repo y cómo arreglarlo.
`identidad` dice con qué cuenta de GitHub o GitLab trabajas: es tu nombre en
las tareas.

## 2. Da de alta la tarea

```text
tc2 new "Corregir el enlace roto del README" --objetivo "Que el enlace de la licencia lleve a LICENSE" --criterio "El enlace abre LICENSE"
```

La salida trae su id (`id=TASK-001`). En los pasos siguientes, cambia
`TASK-001` por el que te dio `tc2 new`.

## 3. Diseña y aprueba el plan (puerta 1)

```text
tc2 plan TASK-001
```

`plan` abre la fase de diseño y deja las peticiones para los agentes en la
carpeta de la tarea, `tareas/TASK-001/planificacion/`. Pide a Claude Code que
las atienda: redacta el plan y lo publica con
`tc2 plan guardar TASK-001 plan-final.md <fichero>`. Léelo. Si te vale:

```text
tc2 approve TASK-001
```

Si no, pide cambios: `tc2 approve TASK-001 --pedir-cambios <fichero>`.

## 4. Implementa en su rama

```text
tc2 start TASK-001
```

`start` toma la tarea y abre su rama en una carpeta propia,
`.taskcodetwo/worktrees/TASK-001` (la salida la dice). Entra en ella: ahí
implementa Claude Code el plan y, desde ahí, cada cambio se guarda con su
mensaje (fuera de esa carpeta irías a `develop`):

```text
tc2 guardar "Corrige el enlace de la licencia" README.md
```

Salvo el `## Resultado` del paso 5, `tc2` hace los commits, las ramas y los push.

## 5. Revisión y cierre (puerta 2)

```text
tc2 review TASK-001
```

`review` sube la rama y abre el PR/MR, que lanza en la CI la revisión por pares
de un agente independiente. Con los checks en verde, una persona que no sea el
agente aprueba el PR/MR. Antes de cerrar, vuelve a la raíz del proyecto (no a
la carpeta de la tarea), escribe en `## Resultado` de `tareas/TASK-001/tarea.md`
qué se hizo y qué no, y súbelo a la rama de estado: `git -C tareas commit -am
Resultado; git -C tareas push origin HEAD`. Entonces:

```text
tc2 finish TASK-001
```

`finish` lo integra en `develop` y deja la tarea terminada. Listo.

## Atajo: el modo automático

Con el plugin de TaskCode 2 en Claude Code, `/auto TASK-001` encadena los
pasos 3 a 5 y para solo en las dos puertas. Sin el plugin, las órdenes de
arriba hacen lo mismo.

## Si algo falla

```text
tc2 status
tc2 ayuda review
```

`status` resume el proyecto, `tc2 ayuda <orden>` da su uso y cada error, qué hacer.

> Convivencia: `taskctl` es TaskCode 0.16, la versión anterior. En un repo con
> `tc2` no lo uses para las tareas: las órdenes de esta guía son las de `tc2`.
