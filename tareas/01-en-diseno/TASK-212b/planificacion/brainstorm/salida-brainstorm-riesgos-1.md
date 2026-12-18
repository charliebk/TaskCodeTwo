# Brainstorm — TASK-212b, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: ad25e7e68c39d79a5

## Riesgos, de mayor a menor dano


## Puntos sin retorno


## Descartado a proposito


## Desacuerdos previstos


## Suposiciones no verificadas


## Riesgos, de mayor a menor daño
- Secretos o datos personales de `.git/taskcode/` acaban publicados en el remoto. Lo dispara que `gitflow-*.log`, `puertas.log` o `progreso.json` lleven URLs con token, rutas o correos y que la rama `taskcodetwo/tareas` se suba con `push` (`migrar/aplicar.rs:218-302`). Consecuencia: la filtración no se puede retirar sin `--force`, que está prohibido. Mitigación: antes del commit, el plan muestra las rutas y el tamaño de cada fichero local que se va a copiar, y la copia se para si encuentra el patrón de un token (`https://...@`, `ghp_`, `glpat-`).
- La rama de estado se queda sin tareas. Lo dispara pasar el commit de formato 2 de `construir_commit`, que parte del árbol del aplanado (`historia.rs:220`), a `construir_commit_de_entradas`, como dice el enunciado: esta función solo guarda lo que recibe en `entradas` (`git/estado.rs:418-423`). Consecuencia: si solo se le pasan las entradas de `legado/`, desaparece `TASK-*/`. Mitigación: añadir `legado/**` como entradas o cambios sobre el árbol del aplanado, y comprobar que el número de entradas del aplanado más las de `legado/` es el número del árbol final.
- La copia «byte a byte» deja de serlo sin avisar. Lo dispara leer con `leer_blobs`, que devuelve `String::from_utf8_lossy` (`git/estado.rs:235`), y escribir con `Cambio`, cuyo contenido es `String` y siempre `100644` (`git/estado.rs:25`, `:359`). Un comentario en cp1252 de `config.yml`, un log con bytes que no son UTF-8, un script ejecutable o un enlace simbólico de `docs/doctor-deploy/**` cambian. Consecuencia: el legado parece completo pero está alterado. Mitigación: los ficheros versionados entran como `Entrada` con el `sha` y el `modo` del árbol de `base`, sin pasar por texto. Los de `.git/taskcode/` se escriben con `hash-object` sobre los bytes crudos.
- La reanudación y `--plan` dan `plan-distinto` sin fin. Lo dispara meter en `Plan::hash` (`migrar.rs:153`) el hash de `.git/taskcode/**`, que se lee del disco y no de `base`. El hook `Stop` del plugin 0.2x (fila 80) y `taskctl` reescriben `progreso.json` y los logs entre `--simular` y `--plan`, y también entre el corte y la reanudación (`planificar_sobre`, `migrar.rs:805`). Consecuencia: la migración no se puede aplicar, o se queda a medias sin poder reanudarse. Mitigación: el plan lista esos hashes pero no los mete en el hash del plan, como ya hace `ESTADO_REAL`. La lectura que se copia es la única que vale, y su hash se da en el resultado.
- `.git/taskcode/` se lee mal y el error se ve como «0 ficheros». Lo disparan tres casos: lanzar la orden desde un worktree enlazado (incluido el de `tareas/`), donde `.git` es un fichero; un `GIT_DIR` o un `--separate-git-dir`; o un permiso denegado o un fichero bloqueado por el antivirus en Windows. Consecuencia: se pierde el contenido sin aviso. Mitigación: leer desde `dir_comun` (`git/estado.rs:78`). Que la carpeta no exista da una línea explícita con 0 ficheros. Cualquier error de E/S para la orden.
- La copia sale de un fichero escrito a medias. Lo dispara una `taskctl cadena` en marcha mientras se migra. La precondición de la fila 77 (`cadena.lock`) solo está en el catálogo (`legado.rs:161`), no en `precondiciones_del_arbol`. Consecuencia: el legado se guarda inconsistente. Mitigación: la parte b añade esa precondición, que bloquea si existe `cadena.lock`.
- La migración entera se aborta por un solo nombre de fichero. Lo dispara que `ruta_valida` (`git/estado.rs:40`) rechace `,`, `:`, un espacio o un punto al final y los nombres reservados de Windows, y que algo de `docs/doctor-deploy/**` o de `.git/taskcode/**` tenga un nombre así. Con `Cambio`, el resultado es `Error ruta-invalida`. Consecuencia: el proyecto no se puede migrar. Mitigación: decidir qué pasa antes de implementar (parar con el motivo y la ruta, o codificar el nombre en el plan) y escribirlo.
- `legado/` pisa algo que ya existía. Lo dispara que la 0.16 tenga `tareas/legado/...`: `aplanar` lo deja en `legado/...` (`historia.rs:127`) y un `Cambio` de la misma ruta lo sustituye sin avisar (`git/estado.rs:449`). Consecuencia: se pierde un fichero de la persona. Mitigación: la orden se rechaza con `destino-repetido` si el aplanado ya trae algo bajo `legado/`.

## Puntos sin retorno
- El `push` de `taskcodetwo/tareas` con `legado/git-taskcode/**`: lo que se publica no se puede retirar sin reescribir la historia remota, y eso está prohibido.
- Ninguno más en la parte b. La copia no mueve ni borra `.git/taskcode/` y `--deshacer` (TASK-200) deja el clon como estaba. Tiene que seguir así: la parte b no puede borrar el origen, porque eso es de TASK-093.

## Descartado a propósito
- Que cambie el hash de los planes ya simulados con un tc2 anterior. TASK-212 ya lo aceptó (falla cerrado y no hay migraciones a medias vivas).
- Que `CHANGELOG.md` del proyecto cambie. `rama_formato2` copia el árbol de `base` menos `tareas/` (`historia.rs:230-249`). Solo se rompería si la parte b tocara ese commit, y no lo necesita.
- `MAX_PATH` en Windows al montar `tareas/legado/git-taskcode/...`. Las rutas de la muestra son cortas. Se vigila en el ensayo de la parte d.

## Desacuerdos previstos
- Con arquitectura: si `.git/taskcode/**` entra en `Plan::hash`. Mi posición es que no, por el riesgo 4. El criterio pide listar el hash por fichero, no que esos hashes formen parte del hash del plan.
- Con arquitectura: si se usa `Cambio` (texto) para los ficheros versionados. Mi posición es que no, por el riesgo 3: se usan las `Entrada` de `base` y nada se reconvierte.
- Con testing: el criterio dice «`.git/taskcode/**` del clon», pero la ruta de destino es `legado/git-taskcode/` (filas 72-76 del ADR). `ruta_valida` prohíbe `.git`, así que un test que espere `legado/.git/taskcode` falla por la forma y no por el fondo.

## Suposiciones no verificadas
- Que los logs de `.git/taskcode/` pueden llevar credenciales o datos personales: no los he leído. Hay que mirar el clon de Carlos antes de la parte d.
- Que `docs/doctor-deploy/**` y `.taskcode/doctor-deploy.yml` están versionados. Si los ignora `.gitignore`, no están en `base` y leer solo de git no los copiaría. Hay que mirar el `.gitignore` de un proyecto con la 0.2x.
- Que el hook `Stop` de la 0.2x escribe en `.git/taskcode/` en cada turno. Lo dice la fila 80 del ADR, pero no lo he ejecutado.
- Que el marcador guarda el hash del plan y que la reanudación lo compara. He leído el recálculo (`migrar.rs:795-815`), pero no `marcador.rs`.
- Que ningún lector de la 2.0 (doctor, board, `sueltos_en_tareas`) se queja de `tareas/legado/` una vez montada. `es_tarea_md` lo ignora (`estado/tareas.rs:290-305`); el resto no lo he mirado.
