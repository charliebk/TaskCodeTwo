# Guía de una página: tu primera tarea con tc2

`tc2` lleva cada cambio como una tarea: se diseña, se aprueba, se implementa en
su rama, la revisa un agente independiente y se integra por PR/MR. Tú decides en
dos puertas; el resto lo hacen `tc2` y Claude Code.

Esta guía es para quien entra en un repo **ya preparado**: `tc2 init` hecho, la
identidad del agente configurada y el workflow de revisión IA instalado (`init`
no lo instala: [revisión IA](ci/revision-ia.md#lo-que-hay-que-crear-la-persona)).
Todas las órdenes: [referencia](referencia.md) o `tc2 ayuda`.

## 1. Comprueba que estás listo

```text
tc2 doctor
tc2 identidad
```

`doctor` dice qué falta y cómo arreglarlo; si falla, para y arréglalo antes de seguir. `identidad`
la lanzas **tú en tu terminal** (no el agente ni una línea `!` de Claude Code), con tu token en
`TC2_TOKEN_PERSONA`: verifica tu cuenta (tu nombre en las tareas) y la guarda en caché 7 días, en la carpeta de cada clon: la caché es por clon. Sin ella, `plan` se rechaza con `identidad cache=falta`.

## 2. Da de alta la tarea

```text
tc2 new "Corregir el enlace roto del README" --objetivo "Que el enlace de la licencia lleve a LICENSE" --criterio "El enlace abre LICENSE"
```

Su salida trae el id (`id=TASK-001`): en los pasos siguientes, cambia `TASK-001` por el tuyo.

## 3. Diseña y aprueba el plan (puerta 1)

```text
tc2 plan TASK-001
```

`plan` deja las peticiones para los agentes en `tareas/TASK-001/planificacion/`. Pide a Claude Code
que las atienda: redacta el plan (con su sección `## Reutilizacion (Regla 4D)`, título exacto) y lo publica con
`tc2 plan guardar TASK-001 plan-final.md <fichero>`. Léelo. Si te vale,
apruébalo tú en tu terminal, con `TC2_TOKEN_PERSONA` y tu clave de firma en
Git (`gpg.format` y `user.signingkey`): la aprobación es un commit firmado.

```text
tc2 approve TASK-001
```

Si no, pide cambios: `tc2 approve TASK-001 --pedir-cambios <fichero>`. Si cambian los criterios de aceptación, reescríbelos tú antes de aprobar con `tc2 criterios TASK-001 --criterio "<texto>"...`, en tu terminal o con `--confirmar so` (con una ronda de diseño abierta, ciérrala antes con `--pedir-cambios`).

## 4. Implementa en su rama

```text
tc2 start TASK-001
```

`start` toma la tarea y abre su rama en una carpeta propia, `.taskcodetwo/worktrees/TASK-001` (la
salida la dice). Entra en ella: ahí implementa Claude Code el plan y, desde ahí, cada cambio se guarda
con su mensaje (fuera de esa carpeta irías a `develop`):

```text
tc2 guardar "Corrige el enlace de la licencia" README.md
```

Admite varias rutas. `tc2` hace los commits, las ramas y los push.

## 5. Revisión y cierre (puerta 2)

```text
tc2 review TASK-001
```

`review` (con `tc2` en el PATH, también desde la carpeta del paso 4) sube la rama y abre el PR/MR (`pr=N`),
que lanza en la CI la revisión IA (check `revision-ia`). Con los checks en verde, una persona que no
sea el agente aprueba el PR/MR, sin mergearlo. Escribe qué se hizo y qué no en un `resultado.md` fuera del
repo (aquí, junto a él) y publícalo desde la raíz del proyecto. Entonces cierra: `finish` lo lanzas tú en tu terminal con `TC2_TOKEN_PERSONA`:

```text
tc2 resultado TASK-001 ../resultado.md
tc2 finish TASK-001
```

`finish` mergea el PR/MR en `develop` y deja la tarea terminada. Exige el informe de
`revision-ia`: sin el workflow para con `regla-4d-sin-informe`, y relanzar
`review` no lo arregla: instala el workflow ([revisión IA](ci/revision-ia.md)). Con el workflow, el check tarda unos minutos: relanza `review` hasta que diga `revision-ia=ok`.
Si mergeas tú el PR/MR, hazlo con merge commit y lanza después `finish`: lo comprueba y cierra la tarea (squash o rebase no cierran).
En GitLab con `modo_revision: ci` lee el status `revision-ia` del MR mergeado: solo cierra con el título verde sin hallazgos (`criticos=0 importantes=0 menores=0`) en su `description`.

Sin puertas (`modo_revision: local` en `.taskcode/config.yml`) no hay check ni workflow: Claude Code
revisa en local y guarda el informe con `tc2 review TASK-001 --informe <dir>`; el PR/MR lo mergeas
siempre tú, con merge commit, y después lanzas `finish`. En la ronda 2 o siguientes, `review --informe` pide antes `tc2 revisoras --detalle`, `tc2 hallazgos abiertos`, `tc2 hallazgos validar --abiertos` y `tc2 hallazgos veredicto --ronda`; si falta alguno, su rechazo `ronda-repetida` da las órdenes completas. Una ronda más allá del tope la autorizas tú, en tu terminal o con `--confirmar so`: `tc2 ronda-extra TASK-001 "<motivo>"` la anota en `## Rondas extra` con tu login.

## Atajo: el modo automático

Con el plugin de TaskCode 2, `/auto TASK-001` encadena los pasos 3 a 5 y para solo en las dos puertas (con `modo_revision: local`, para también en el merge, que haces tú); sin el plugin, las órdenes de arriba hacen lo mismo.

## Si algo falla

`tc2 status` resume el proyecto, `tc2 ayuda <orden>` da su uso y cada error, qué hacer. No cambies el principal a un commit anterior a usar `tc2` con `tareas/` montado: git pisaría sus ficheros; `tc2 doctor`, `status` y `board` lo avisan y dicen cómo recuperar lo borrado (hasta 20 ficheros) y revisar el resto.

> Convivencia: `taskctl` es TaskCode 0.16, la versión anterior. En un repo con
> `tc2` no lo uses para las tareas: las órdenes de esta guía son las de `tc2`.
