# Plan final de TASK-302: T-G confirmacion remota, analisis de GitLab

Duracion estimada: 55 min (señales: criterio único y documental; cambia un solo fichero, `docs/adr/F11-3-confirmacion-remota.md`, con unas 150 líneas de adenda; sin código ni tests de Rust; PoC PG-0 de solo lectura anónima de unos 15 min; estimación de tc2 para implementación: [45, 75]).

## Decisiones tomadas (por lo recomendado, consigna de Carlos)

- **PoC:** solo PG-0, con GET anónimos y sin credenciales. PG-1 a PG-5 necesitan escribir en GitLab con la cuenta de servicio, así que en esta tarea no se ejecutan: quedan «no verificadas» y pasan a ser criterios de T-G2.
- **D7-GitLab** y **el límite «sin puerta `carril` en GitLab»** los decide Carlos. La adenda los deja como condiciones para abrir T-G2; no los da por aceptados.
- **Regla de versiones:** estricta, con exactamente una versión.

## Respuesta que fija la adenda

La premisa de D9 es verdad a medias. En GitLab Free la aprobación de un MR no guarda el sha: `approved_by[]` solo trae `user` y `approved_at`. Además, el reinicio de aprobaciones al empujar es Premium, así que en Free una aprobación sobrevive a un push.

Aun así, el MR tiene un historial de versiones de diff que el agente no puede borrar y que está disponible en Free: `GET /projects/:id/merge_requests/:iid/versions`, con `head_commit_sha` y `created_at`. Con él se puede atar la aprobación a S sin Premium:
- el MR tiene exactamente una versión, con `head_commit_sha == S`;
- el `sha` del MR y la cabeza de la rama también son S;
- el MR tiene un solo commit, S;
- el `approved_at` de la persona es posterior al `created_at` de esa versión.

**Recomendación: G1, la «alternativa para GitLab».** Queda condicionada y sin implementar. `--confirmar github` en GitLab sigue saliendo `confirmacion-no-disponible` hasta una tarea nueva, T-G2, que solo se abre si se cumplen tres condiciones:
- (a) la PoC PG confirma cómo se comportan las versiones y las aprobaciones;
- (b) Carlos acepta un D7-GitLab, que choca con `merge-pr`: el token de persona necesita el scope `api`, y ese scope también aprueba;
- (c) se acepta el límite de que en GitLab no hay puerta `carril` en la CI (sin D5).

Con el plan B (A′, passkey), GitLab lo hereda sin G1.

## Hechos que cita la adenda (documentales, consultados el 2027-01-01)

1. `POST /projects/:id/merge_requests/:iid/approve` admite `sha` opcional: devuelve 409 si no coincide con el HEAD, o si el diff cambió. Es una precondición de quien aprueba, no un dato guardado. https://docs.gitlab.com/api/merge_request_approvals/
2. En Free están aprobar, desaprobar, `reset_approvals` y `GET .../approvals`; el resto es Premium.
3. `approved_by[]` trae `user` y `approved_at` (con milisegundos); no trae commit.
4. En Free aprueba cualquiera con rol Developer o superior, y las aprobaciones son opcionales. https://docs.gitlab.com/user/project/merge_requests/approvals/
5. Son Premium y Ultimate: «Remove all approvals when commits are added», «Require user re-authentication to approve», «Prevent approval by author» y «Prevent approvals by users who add commits». https://docs.gitlab.com/user/project/merge_requests/approvals/settings/ y https://docs.gitlab.com/api/merge_request_approval_settings/
6. `PUT .../reset_approvals` solo lo pueden usar bots de token de proyecto o de grupo; solo rebaja, así que falla cerrado.
7. `GET .../versions` da `head_commit_sha`, `base_commit_sha`, `start_commit_sha`, `created_at` y `patch_id_sha`. https://docs.gitlab.com/api/merge_requests/
8. Las notas de sistema (`system: true`) se leen con `GET .../notes`, y la acción sale en GraphQL `systemNoteMetadata.action`. https://docs.gitlab.com/api/notes/
9. `CI_JOB_TOKEN` no llega a `approvals` ni a `versions`. https://docs.gitlab.com/ci/jobs/ci_job_token/
10. Hechos del código:
    - tc2 no genera CI de GitLab: la puerta `carril` solo existe en GitHub Actions.
    - `gitlab.rs:1013-1023` ignora la aprobación del autor.
    - Las reglas de aprobación vienen vacías en Free (`gitlab.rs:928-931`).
    - `glab` está instalado en el PC (F1-13).

## Estructura de la adenda

`## Adenda (TASK-302, 2027-01-01) — GitLab: atar la aprobación de un MR a S sin Premium (T-G, D9)`, al final de F11-3, con el formato de las adendas de F1-6. D9 no se reescribe: solo se le añade «(Matizada por la adenda TASK-302.)».

1. **Pregunta y respuesta.**
2. **Hechos comprobados**, con su URL y fecha, o con la etiqueta PG-n y su estado.
3. **D4 en GitLab, paso por paso:** una fila por cada paso de `verificar` (`confirmacion_remota.rs:297-364`).
   - Forma: `repo_valido` no admite subgrupos.
   - `source_branch` y `target_branch`.
   - Enlaces por plataforma en `enlace` (`:224`).
   - `renamed` se lee de las notas de sistema.
   - El paso 10 cambia: una versión, los sha, un solo commit y la persona en `approved_by`.
   - El paso 11 usa `approved_at`, con los milisegundos truncados, y exige que sea posterior al `created_at` de la versión.
4. **Alternativas:**
   - G1 (propuesta).
   - G2, nota con el sha (descartada, es B4).
   - G3, emoji award (descartada: no lleva sha).
   - G4, Premium (fuera de alcance por coste; se anota la re-autenticación, `approval_password`).
   - G5, Web IDE (descartada).
   - G6, no soportar y usar A′ (la salida si no se cumplen las condiciones).
5. **Decisión D9′:**
   - G1 como alternativa, y `confirmacion-no-disponible` hasta T-G2.
   - Condiciones para abrir T-G2: PG-1 a PG-5, D7-GitLab y aceptar el límite sin D5.
   - Endurecimiento en Free: proteger `tc2/confirmacion/*` contra el force-push.
   - `pedir` solo publica el enlace cuando `versions` ya da una versión.
6. **Modelo de amenaza, solo lo que cambia respecto a B1:**
   - autor que se aprueba a sí mismo;
   - `reset_approvals`;
   - force-push;
   - R1-GitLab: `glab`, GCM, `TC2_TOKEN_PERSONA`, el navegador y el scope `api` de `merge-pr`;
   - sin puerta `carril`;
   - `CI_JOB_TOKEN`.
7. **Tabla de PoC PG**, como la de TASK-295.
8. **Consecuencias:** T-G2 con sus 7 tests fijados:
   - (a) caso positivo;
   - (b) dos versiones;
   - (c) `approved_at` anterior a la versión;
   - (d) nota de título cambiado;
   - (e) dos commits;
   - (f) milisegundos;
   - (g) aprobación del autor bot.
9. **Límites honestos:**
   - no está verificado que haya app móvil oficial;
   - no está verificado si la interfaz manda `sha` al aprobar;
   - CE autogestionado sin verificar: el alcance es GitLab.com Free;
   - las versiones se crean de forma asíncrona.

## Reutilizacion (Regla 4D)

Esta tarea no crea código: solo escribe una adenda.

- **Formato:** el de las adendas de F1-6 (`docs/adr/F1-6-identidades-agente-revisor-persona.md:873`, `:987`) y la tabla de PoC de F11-3 (`docs/adr/F11-3-confirmacion-remota.md:96-105`). No se crea un ADR nuevo, porque D9 vive en F11-3 (`:319-321`).
- **D4 y D1:** `verificar` y `derivar` (`crates/tc2/src/confirmacion_remota.rs:297`, `:242`) siguen siendo la única definición. G1 se describe como cambios a esas funciones, no como una función paralela.
- **Lo que reutilizará T-G2:**
  - `Aprobador` (`crates/tc2/src/plataforma/mod.rs:101`), con `commit: None` en GitLab;
  - `Endpoint::Aprobaciones` (`gitlab.rs:189`) y `AprobacionesApi` (`gitlab.rs:348-355`);
  - `fecha::segundos_de` (`crates/tc2/src/fecha.rs:20`);
  - `Veredicto::NoDisponible` y `confirmacion-no-disponible` (`crates/tc2/src/presencia.rs:308`, `:393`).
- **PoC:** sigue el precedente de los GET anónimos sobre el proyecto 278964 (`docs/adr/F1-13-adaptador-de-plataforma.md:55-63`, `:125`).
- **No se reutiliza** `GARANTIAS_PREMIUM` (`gitlab.rs:52`): solo se cita para explicar G4.

## Riesgos

- **R-G1, versiones asíncronas.** Se contiene con `pedir` solo con una versión; si no, se abre un desafío nuevo.
- **R-G2, D7-GitLab puede ser imposible con tokens clásicos.** Queda como condición; si no se cumple, se va por G6/A′.
- **R-G3, sin puerta `carril` en GitLab.** Es un límite honesto, equivalente a `finish` en modo `local`.
- **R-G4, la documentación cambia.** Se contiene citando URL con fecha y repitiendo la PoC en T-G2.
- **R-G5, credenciales.** Esta tarea no usa ningún token: solo GET anónimos.
- **R-G6, CE autogestionado.** Se contiene declarando el alcance: GitLab.com Free.

## Plan de pruebas

**Criterio 1 (adenda): 0 tests de Rust.** El criterio es documental y no se toca código. Los 7 tests de G1 quedan fijados en la adenda para T-G2. La verificación de esta tarea es:

1. **PG-0, sin credenciales.** GET anónimos con `curl`, sin cabecera de autenticación, a `https://gitlab.com/api/v4/projects/278964/merge_requests/<iid>/{approvals,versions,notes}`, sobre un MR público con varios pushes. Temporales en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-302\`, que se borran al terminar. Se mide:
   - la forma de `approved_at`;
   - las varias versiones, con `head_commit_sha` y `created_at`;
   - las notas de sistema del push y del título;
   - si la lectura anónima funciona.
2. **PG-1 a PG-5:** no verificadas; pasan a T-G2.
3. **Lista de comprobación de la adenda:**
   - cada paso de D4 tiene su fila GitLab;
   - cada afirmación lleva URL y fecha, o PG-n con su estado;
   - cada `fichero:línea` citado existe (grep);
   - D9 remite a la adenda;
   - no queda ningún «GitLab soportado» sin condición.
4. No se ejecuta `cargo`.

## Troceo

No se trocea: son 55 min, por debajo de 60, con un solo entregable.
