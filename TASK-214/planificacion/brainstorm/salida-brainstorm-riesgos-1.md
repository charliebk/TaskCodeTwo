## Modos de fallo, por gravedad

- **1. Disfraz: se cierra con un «verde» que no es una revision.** Para que `revisado_en_ci` funcione en GitLab hace falta `leer_revision`, que hoy cae en el `no-soportada` por defecto (`plataforma/mod.rs:460`; no hay `fn leer_revision` en `gitlab.rs`). Un commit status de GitLab solo trae `name`, `status`, `description` y `author`: sin `title`, `summary` ni anotaciones. Si se rellena `RevisionPublicada` con titulo o aceptados sinteticos para que pase `informe_de` (`revision/mod.rs:712`, que exige `Dictamen::de_titulo` y `ronda_de_titulo`), una tarea queda «revisada» con solo un `success`. `finish` la termina: irreversible. Mitigacion: fallar cerrado si `description` no trae un titulo tc2 valido; nunca inventar titulo ni aceptados.
- **2. Arreglar solo `pr_mergeado` no basta.** El rechazo pasaria de `pr-mergeado no-soportada` a `leer-revision no-soportada` (`terminar/mod.rs:536-546`). Ademas, en `ci` la Regla 4D de `en_seco` exige un informe `Origen::Ci` (`revision/guardar.rs:117`, `ciclo/operacion.rs:403-413`), y en GitLab `review` nunca lo guarda (`guardar_informe` usa `leer_revision`): leido, no ejecutado. Si es asi, en GitLab con `ci` el `finish` normal nunca llega a su propio merge y el criterio 2 no se puede dar con el codigo real. Mitigacion: incluir `leer_revision` de GitLab y que `review` en GitLab guarde el informe.
- **3. Tarea atascada tras un merge hecho con `git push`.** `git merge --no-ff` local y push: GitLab da el MR por `merged`, supuestamente con `merge_commit_sha` a `null` (no comprobado); igual con `squash_commit_sha` o `merge_method` `ff`/`rebase_merge`. El filtro `merge_commit_sha == merge` deja la lista vacia: `sin-pr-mergeado` para siempre. Falla cerrado, pero es justo el «merge a mano». Mitigacion: documentarlo como no soportado; no relajar el filtro sin decision de dominio.
- **4. Confundir `iid` con `id` del MR, o colar un MR de un fork.** Devolver `iid` y filtrar `source_project_id == target_project_id` como en `prs_abiertos` (`gitlab.rs:755`).
- **5. Aceptar un status de quien no es el revisor.** En GitLab el origen solo se sabe por `author.id` (decision 6 de F1-13); en el E2E el status lo publica el mismo token de la persona (`plataforma_gitlab_e2e.rs:168-175`). Mitigacion: ultimo status por `id` de nombre `revision-ia` y `author.id == origen`, como `estado_puertas` (`gitlab.rs:867-876`).
- **6. Fallback del E2E que tapa el fallo.** `plataforma_gitlab_e2e.rs:540` hace `merge_commit_sha.unwrap_or(&sha)`. Mitigacion: asercion dura de que `merge_commit_sha` existe y es un sha de 40 hex.

## Estados intermedios y fallos parciales
- Corte entre el merge propio y `guardar`: el reintento entra por `tras_el_merge` y llama a `pr_mergeado` y `leer_revision`; si el status ya no esta, queda atascada por datos.
- Corte tras `guardar` y antes de `Terminar`: el reintento usa el informe guardado (`terminar/mod.rs:517-521`); ese atajo tiene un mutante vivo (M8, MEN-1 de TASK-209d).
- `guardar` con un informe verde cuyo `.md` no pasa `regla_4d_completa`: el reintento rechaza con `regla-4d-sin-seccion` y el informe queda en la rama de estado sin orden que lo retire (supuesto).
- Dos `finish` a la vez: uno `SinCambios`, otro conflicto; se arregla relanzando.
- API caida o 401 a mitad: no se escribe antes de leer; reintento seguro.

## Compatibilidad hacia atras
- El E2E `pr_mergeado_no_soportado_con_un_mr_mergeado` (`plataforma_gitlab_e2e.rs:507`) se sustituye.
- Doc comments que pasan a ser falsos: `plataforma/mod.rs:457-459` y `:476-477`, `terminar/mod.rs:508`; el test `finish_en_ci_tras_merge_a_mano_en_gitlab_no_soportada` cambia de sentido.
- Los dobles de `tests/comun/plataforma.rs:34/84/174` y `plataforma/prueba.rs:33` dependen del `no-soportada` por defecto.
- Repos GitLab con tareas atascadas por `no-soportada`: al actualizar, `finish` las cerraria (cambio sobre estado existente).

## Vuelta atras
El codigo se revierte limpio; no se deshacen las tareas cerradas por `finish` ni los informes `Origen::Ci` guardados en `taskcodetwo/tareas`. No hay forma automatica de reabrirlas.

## El riesgo que mas me preocupa
El 1 combinado con el 2: la tentacion de fabricar titulo, ronda o aceptados a un commit status que no los tiene convertiria la puerta de la Regla 4D de `ci` en un disfraz.

Desacuerdo previsto con arquitectura: el alcance real es `pr_mergeado` + `leer_revision` + que `review` guarde el informe en GitLab. Con dominio queda por decidir si un status de GitLab sin anotaciones es evidencia suficiente para la Regla 4D en `ci`, y si los merges con `git push` deben cerrar.
