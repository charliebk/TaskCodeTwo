# ADR F11-3 — Confirmar `approve` y `finish` desde el móvil en remote control: review «Approve» de un PR de confirmación en GitHub Mobile, condicionada a que en el PC no queden credenciales de la persona con escritura en PR (D7), y página WebAuthn con la passkey del móvil como plan B

- Estado: **aceptada con condición** (2026-12-30). La alternativa elegida (B1) solo se implementa si Carlos acepta D7; si no, se implementa el plan B (A′, D13). PoC: P0 hecha; P2, P3 (sobre el PR #61) y P5 pendientes de Carlos y ejecutables ya; P1 y P4 pendientes de T-C (ver «Pruebas de concepto»).
- Tarea: TASK-295
- Plan: `tareas/TASK-295/planificacion/plan-final.md` (rama de estado), aprobado por Carlos el 2026-12-30
- Requisitos: RR-04 (la persona aprueba y cierra; el agente no), RR-01 (lo hace el CLI), la memoria «sin gasto extra» (2026-11-21: coste cero)
- Depende de: [ADR F1-6](F1-6-identidades-agente-revisor-persona.md) (identidades, App del agente, persona sin terminal por `--confirmar so`), [ADR F11-1](F11-1-panel-web.md) (adendas TASK-245, TASK-246, TASK-258 y TASK-259: el desafío, el lote y los trailers), [ADR F1-5](F1-5-puertas-en-github.md) (la puerta `carril`), [ADR F1-13](F1-13-adaptador-de-plataforma.md) (operaciones de plataforma y GitLab)
- Decide: Carlos. Indicación durante el diseño: «tiene que ser remoto; un enlace que abra GitHub (o GitLab) y pulsar el botón de aprobar». D7 queda **pendiente de Carlos** (P5).
- Nota de nombre: `F11-3` es el número de este ADR en el índice de `docs/adr/`; la adenda «TASK-243 (F11-3b)» de F11-1 usa el F-id del plan, que es otra cosa.

## Contexto

Desde la TASK-245 la persona sin terminal confirma `approve` y `finish` con
`--confirmar so`: el proceso firma un desafío (`presencia::Desafio::texto()`)
con una clave `ecdsa-sk` cuyo autenticador es Windows Hello. Eso exige estar
**delante del PC**. Cuando Carlos trabaja con Claude Code en remote control
desde el móvil, el diálogo de Hello sale en un PC que no tiene delante y no
puede contestarlo. Hoy, en ese caso, `approve` y `finish` esperan a que vuelva.

Hay que decidir cómo confirmar desde el móvil **sin rebajar RR-04**: que el
agente, que corre en ese mismo PC con la sesión del usuario, no pueda producir
el acto de la persona. Coste cero (ni servicios de pago ni recargas) y nada
expuesto del PC a internet.

### Hechos comprobados (P0, solo lectura, 2026-12-30)

- Repo `charliebk/TaskCodeTwo`: **público**, dueño `User`; `environments` 0;
  `develop` sin protección ni rulesets. Los PR #58-#60 los abrió
  `tc2-agente-charliebk[bot]` (id 358716741, `Bot`); comprobado de nuevo el
  2026-12-30 sin autenticar sobre el #60 (`tc2-agente-charliebk[bot] 358716741
  Bot base=develop`, `private=False owner=User`). Carlos es `charliebk`, id
  11063961, `User`, única entrada de `.taskcode/personas.yml`.
- **Credenciales de Carlos en el PC** (solo nombres y scopes; ningún token
  leído): `gh` autenticado como `charliebk` con scopes `repo, workflow,
  delete_repo, gist, read:org`; el Git Credential Manager con entradas
  `git:https://github.com...`. Cualquier proceso del usuario, también el
  agente, podría publicar con ellas una review `APPROVED` como `charliebk`
  (es A5 de F11-1). Es **R1** y decide el diseño.
- Hoy un `approve` cuenta en la CI por `Firma::cuenta_como_aprobacion`
  (`plataforma/mod.rs:124`) dentro de `puerta_del_plan`
  (`seleccion/carril.rs:431`), en el workflow `carril` de dos pasadas.
- Precedente casi idéntico: la puerta D6a de la TASK-237 (`puerta_d6a`,
  `seleccion/carril.rs:409`) acepta una review `APPROVED` de una persona de la
  lista sobre `commit_id == head`, con `aprobadores`
  (`plataforma/github.rs:369`) y `aprobadores_de_json` (`:391`). `ReviewApi`
  ya lee `commit_id` (`github.rs:290`); **no lee `submitted_at`** (lo añade T-B).
- El desafío ya existe: `presencia::Desafio` (`presencia.rs:186`) y
  `Desafio::texto()` (`:239`): `tc2-confirmacion`, `verbo=<v>`, una línea
  `tarea=<id> version=<v>` por tarea y `nonce=<hex>`. `Verbo` (`:113`),
  `MAX_LOTE = 5` (`:97`), `tomar_confirmacion` (`:271`), trait `Confirmador`
  (`:316`).
- La App del agente tiene `contents: write` y `pull_requests: write`
  (`plataforma/app_github.rs:45`, tabla 2 de F1-6): basta para crear la rama,
  abrir el PR y pedir la review (`POST .../requested_reviewers`).
- Workflows de este repo: `ci.yml` se dispara con `pull_request` solo hacia
  `develop` o `main` (`ci.yml:14-15`), **pero también con `push` a cualquier
  rama** (`ci.yml:13`). Ver la corrección de D1 abajo.

## Alternativas

| Alternativa | Qué pulsa Carlos | Quién podría producir el acto sin Carlos (RR-04) | Coste | Fuera de casa | Veredicto |
|---|---|---|---|---|---|
| **B1. Review «Approve» de un PR de confirmación** | Enlace → PR → Approve en GitHub Mobile | La App no (sale `Bot`; GitHub no deja aprobar el PR propio). **Una credencial o sesión de `charliebk` en el PC, sí (R1)** | 0 | Sí | **Elegida**, condicionada a D7 |
| B2. Environment con required reviewers | Review deployments → Approve | Igual que B1 | 0 en público | Sí | Descartada (D8) |
| B3. Approve de un MR de GitLab | Enlace → MR → Approve | Igual que B1, y además empujar tras aprobar sin detección | 0 | Sí | Descartada por ahora (D9) |
| B4. Comentario o reacción | Comentar | Igual que B1, y el texto es fácil de imitar | 0 | Sí | Descartada |
| C. Commit firmado desde la web de GitHub | Editar en github.com | **La App puede** (commits `web-flow` con autor libre) | 0 | Sí | Descartada |
| A/A′. Passkey del móvil en una página WebAuthn | Enlace → github.io → Aprobar con huella o cara | Nadie sin el móvil (queda el phishing de otro desafío, como hoy) | 0 | Sí | **Plan B (D13)** |
| D. Móvil como autenticador *hybrid* de Windows Hello | QR en el PC + Bluetooth | Nadie sin el móvil | 0 | **No** (exige estar cerca del PC) | Descartada como solución |
| E1. Segunda cuenta de GitHub solo en el móvil | Approve con esa cuenta | Nadie desde el PC | 0 | Sí | Descartada (las condiciones de GitHub: una cuenta gratuita por persona) |
| E2. Túnel o servidor en el PC | Página servida por el PC | Depende | 0 o pago | Sí | Descartada (no se expone el PC) |

## Modelo de amenaza frente a RR-04 (B1)

| Ataque | Contención | Estado |
|---|---|---|
| El agente aprueba con la App | Sale `Bot`: lo rechazan `Usuario::es_persona` y D4; GitHub no deja aprobar el PR propio (P4 lo mide) | Contenido |
| El agente usa una credencial o sesión de `charliebk` del PC (`gh`, `TC2_TOKEN_PERSONA` persistente, GCM u otro token OAuth del administrador de credenciales, cookie de un navegador que maneja) | D7 | **No contenido sin D7 (R1)** |
| Commit de estado con trailers `Confirmacion*` falsos | La puerta `carril` relee el PR, la review y S y sale en rojo | Contenido en la CI |
| Aprobación vieja para otra versión | S contiene la versión; regla de `submitted_at` tras cualquier decisión posterior (firmada o por B1); S de un solo uso | Contenido |
| Force-push de S antes de que Carlos pulse | La review ata al `commit_id` que vio | Contenido |
| La App escribe en el título o el cuerpo del PR un texto engañoso (otra tarea, otro plan) | Título, cuerpo y mensaje de S se **derivan** del desafío (D1) y D4 los compara byte a byte con lo reconstruido; la primera línea de S es legible (`tc2 approve TASK-NNN v<8> (<título>)`) y el cuerpo lleva el enlace al plan en esa versión, así que lo que Carlos ve en el móvil es lo que se aprueba | Contenido para título y S; el cuerpo, con el límite de R2 |
| Phishing con el enlace de otro PR (uno legítimo, pero de otra tarea o versión) | El título y la primera línea de S dicen verbo, ID, versión corta y título de la tarea; el enlace abre el plan exacto; `approve` reversible; `finish` de uno en uno | Aceptado (R2); mejor que hoy: el diálogo de Hello no dice qué tarea es |

La comparación con hoy: con `--confirmar so` la prueba es una firma con una
clave cuyo autenticador el agente no controla. Con B1 la prueba es una review
de la cuenta `charliebk`, y **esa cuenta sí la controla el agente mientras
haya en el PC un token o una sesión suyos con escritura en PR**. Por eso B1 sin
D7 rebaja RR-04 y no se implementa.

## Pruebas de concepto

Se ejecutan en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-295\` y se
borran al terminar. Lo no ejecutado va marcado «pendiente» o «no verificado».

| Paso | Quién | Qué | Estado |
|---|---|---|---|
| P0 | agente | La base comprobada (arriba) | **Hecha** (2026-12-30) |
| P1 | agente | Rama base `tc2/poc-confirmaciones` (raíz vacía) y `tc2/poc/<nonce>` con un commit S cuyo mensaje es un desafío de prueba (`verbo=approve`, `tarea=TASK-295`, `version=5662edfd5623b188e12f9c9877dfd666e3388b12`, el blob de su `plan-final.md` en la rama de estado, y `nonce`); PR abierto **por la App** con review pedida a `charliebk`; medir si GitHub admite un PR sin cambios de ficheros (si no, `desafio.txt`) y cómo muestra GitHub Mobile título, cuerpo y mensaje de S | **Pendiente de T-C** (motivo abajo) |
| P2 | Carlos | Sobre el **PR #61** (el de esta tarea, abierto por `tc2-agente-charliebk[bot]` con `tc2 review`, base `develop`; comprobado sin autenticar el 2026-12-30: `Bot`, `open`, 0 reviews): fuera de casa o con el wifi del móvil apagado, abrir el enlace en GitHub Mobile, «Review changes → Approve» y decir la hora. Se miden latencia (de abrir el enlace a ver la review en la API), número de toques y qué muestra el móvil de título, cuerpo y commits | **Pendiente de Carlos, ejecutable ya** |
| P3 | agente | Tras P2, `GET https://api.github.com/repos/charliebk/TaskCodeTwo/pulls/61/reviews` **sin autenticar** (el repo es público): `user.id 11063961`, `user.type User`, `state APPROVED`, `commit_id` igual al head del PR en ese momento, `submitted_at`; aplicar a mano lo que de D4 no depende de S (persona de la lista, última review que decide, `commit_id`) | **Pendiente de P2, ejecutable ya** |
| P4 | agente | Intentar aprobar con la App un PR que ella misma abrió; se espera 422 (PR propio). Anotar la respuesta real | **Pendiente de T-C** (necesita el token de la App fuera de las órdenes que hoy lo usan; motivo abajo) |
| P5 | Carlos | En el PC: `gh auth status`, `cmdkey /list` y sesiones del navegador; decidir D7. **El agente no intenta aprobar con el token de Carlos** | Pendiente |
| P6 | Carlos (opcional) | «Request changes» en un segundo PR de prueba; `aprobadores` no lo devuelve | Pendiente |
| P7 | agente | Cerrar los PR de la PoC. Las ramas de la PoC **no se borran** sin confirmación expresa de Carlos | Pendiente |

**Aprobar el PR #61 en P2 no lo mergea.** En este repo (`modo_revision:
local`, `develop` sin protección) el merge lo hace el vigilante al cerrar la
tarea con `finish`, no la review. La review de Carlos tampoco vale como «otra
persona» de D6a, porque él mismo firmó el plan. P2 y P3 miden el gesto en el
móvil y lo que lee la API; lo propio de S (mensaje, base fija, un solo uso)
solo se mide con P1.

### Por qué P1 y P4 quedan pendientes de T-C

P1 exige empujar dos ramas y abrir un PR **como la App** (`tc2-agente-charliebk[bot]`):
si lo abriera `charliebk`, Carlos no podría aprobarlo (es su propio PR) y se
habrían usado sus credenciales. Revisado el código el 2026-12-30:

- El único camino soportado que empuja y abre PR como la App está dentro de
  `tc2`: `Plataforma::entorno_push` (`plataforma/entorno_git.rs:117`, la
  cabecera `Authorization` del token de instalación por `GIT_CONFIG_*`) y
  `Plataforma::abrir_pr(rama, base, …)` (`plataforma/operaciones.rs:86`).
- Ninguna orden los expone para una rama y una base cualesquiera: `tc2 review`
  empuja la rama **de la tarea** y abre el PR contra la base de la tarea
  (`tarea::base_de`: `develop`, `main` para `hotfix/` o el `base:` de la
  tarea), y `tc2 lote` abre `lote/<nombre>` contra `develop`
  (`lote/mod.rs:1151`). Ninguna orden pide revisores (`requested_reviewers`
  no está en el puerto) ni publica una review con la App.
- Hacerlo fuera de `tc2` exige acuñar el token de instalación firmando un JWT
  con la clave `.pem` de la App, es decir, leer la clave, o escribir código
  nuevo. Las dos cosas están fuera de lo permitido en esta tarea.

**Lo que hace falta**: una operación de plataforma que cree la rama S sobre la
base fija, abra el PR con base arbitraria (el puerto ya admite `base`) y pida
la review a las personas de la lista (`POST /repos/{o}/{r}/pulls/{n}/requested_reviewers`,
cubierto por `pull_requests: write`). Es exactamente el «pedir» de T-C. Por
eso P1 y P4 pasan a ser criterios de aceptación de T-C (con la confirmación
remota aún sin activar en la base, D11), y con ese PR se repiten P2 y P3 sobre
un S de verdad. P2 y P3 sobre el PR #61 y P5 (D7) no dependen de nada y pueden
hacerse ya.

### Corrección a D1 del plan: el PR de confirmación sí dispara `ci` por `push`

El plan decía que un PR contra `tc2/confirmaciones` no gasta Actions porque
`pull_request` solo mira `develop` y `main`. Es cierto para el evento
`pull_request`, pero `ci.yml` también tiene `push:` **sin filtro de ramas**
(`ci.yml:13`, «cualquier rama»): empujar `tc2/confirmacion/<nonce>` lanza la
matriz entera sobre un árbol vacío. En un repo público no cuesta dinero, pero
deja checks en rojo y ruido. Se corrige en T-D: `branches-ignore:
['tc2/confirmacion/**', 'tc2/confirmaciones']` en el `push` de `ci.yml`, y lo
mismo en los workflows que `tc2 init` genera para los proyectos, con un test
que lo fije.

## Cómo se ve en GitHub

- PR abierto por `tc2-agente-charliebk[bot]`, base `tc2/confirmaciones`, rama
  `tc2/confirmacion/<nonce>`, un solo commit S. Título, cuerpo y mensaje de S
  se derivan del desafío (D1) y D4 los comprueba; por ejemplo, para un
  `approve`:

  ```text
  tc2 approve TASK-295 v5662edfd (ADR: confirmar approve y finish desde el movil …)

  tc2-confirmacion
  verbo=approve
  tarea=TASK-295 version=5662edfd5623b188e12f9c9877dfd666e3388b12
  nonce=<hex>

  plan TASK-295: https://github.com/<o>/<r>/blob/<commit de taskcodetwo/tareas>/TASK-295/planificacion/plan-final.md
  ```

  La primera línea es el título del PR y la cabecera del commit, lo primero
  que enseña GitHub Mobile; el enlace abre el plan exacto que se aprueba.
- Review pedida a `charliebk`: GitHub Mobile notifica «review requested» (si
  Carlos lo tiene activado; decisión 2 de «Lo que necesita decisión»).
- Carlos pulsa «Review changes → Approve». Al recoger, el agente cierra el PR
  (sin mergear); la rama queda.

## Decisión

- **D1.** El acto es una review `APPROVED` de un PR de confirmación, uno por
  desafío (un lote de hasta `MAX_LOTE` es un desafío). Rama
  `tc2/confirmacion/<nonce>`, base fija `tc2/confirmaciones` (raíz vacía que
  nunca se mergea). La cabeza es un único commit S. Su mensaje lo produce una
  sola función pura de `(verbo, tareas con su título en esa versión, nonce,
  repo)` y tiene tres partes: (1) una primera línea legible, `tc2 <verbo>
  <IDs> v<8 primeros de la versión> (<título de la tarea>)` (en lote, `tc2
  approve TASK-A,TASK-B (lote de 2)`; el título sale de la rama de estado en
  esa versión, sin caracteres de control y recortado, porque es texto no
  confiable de F1-9); (2) tras una línea en blanco, `Desafio::texto()` byte a
  byte; (3) tras otra línea en blanco, una línea por tarea con el enlace a lo
  que se aprueba en esa versión: en `approve`, el `plan-final.md` en el commit
  de `taskcodetwo/tareas` cuyo blob es la versión; en `finish`, el commit de la
  punta. **El título del PR es la primera línea y el cuerpo es la misma
  función** (las partes 2 y 3, con una frase fija que dice qué es); nada de lo
  que se muestra lo escribe la App a mano. Si GitHub no admite un PR sin
  cambios, S añade `desafio.txt` con el mismo texto (lo mide P1). La review ata
  al `commit_id`; el mensaje de S es inmutable bajo ese `commit_id`, así que lo
  que Carlos ve en el commit es lo que se aprueba. Con la corrección de arriba:
  ni `pull_request` ni `push` de esas ramas lanzan `ci`.
- **D2.** Lo pide `tc2 <approve|finish> … --confirmar github` (el agente, con
  la App; pedir no autoriza nada). Devuelve `pendiente url=<PR>`. El enlace
  llega por la notificación de GitHub Mobile y por el chat de remote control.
  Sin vigilante ni servicio nuevo.
- **D3.** Recoger: relanzar la orden encuentra el PR del mismo desafío y
  verifica D4 en lectura con la App; con review válida escribe el commit de
  estado con los trailers fijos `Confirmacion: github`, `Confirmacion-Pr` y
  `Confirmacion-Commit` (claves reservadas en `fijo_valido`,
  `git/estado.rs:810`, como en la TASK-290) y cierra el PR. **El token de
  Carlos no se lee nunca** en este camino.
- **D4.** Regla única, la misma en el PC y en la CI: la última review que
  decide de una persona de la lista es `APPROVED` con `commit_id == S`; el
  mensaje de S es **igual byte a byte** al que da la función de D1
  reconstruida con el verbo e `(id, version)` del commit de estado, el título
  de cada tarea leído de la rama de estado en esa versión y el `nonce` (el
  único dato que se toma de fuera: la línea `nonce=` de S, que tiene que
  coincidir con el nombre de la rama `tc2/confirmacion/<nonce>`); no se parsea
  S para aceptarlo, se compara. El título del PR es igual a la primera línea y
  el cuerpo igual al derivado, también byte a byte, y el PR no tiene eventos
  `renamed` (título cambiado) en su línea de tiempo; el enlace de cada tarea
  apunta a un commit de `taskcodetwo/tareas` cuyo `plan-final.md` tiene como
  blob la versión. La base es `tc2/confirmaciones`; S no lo cita otro commit de
  estado (un solo uso); `submitted_at` es posterior a la última decisión de la
  persona sobre esa tarea, **tomada por cualquier camino**: firmada
  (`--confirmar so` o terminal) o por B1 (un commit de estado con
  `Confirmacion: github` anterior).

  **Nota TASK-297 (T-B).** Lo implementa `crates/tc2/src/confirmacion_remota.rs`
  (`derivar` y `verificar`, puros, compartidos por el PC y la CI):
  - *Commit canónico del enlace (R295-N2).* El enlace de `approve` apunta al
    **primer** commit de `taskcodetwo/tareas` que introduce el blob de la
    versión en `TASK-NNN/planificacion/plan-final.md`
    (`git::estado::plan_canonico`: `git log --reverse --find-object=<v> --
    <ruta>`, primera línea, comprobada con `rev-parse <c>:<ruta>`). Otro commit
    con el mismo blob (una vuelta A-B-A, o el mismo plan en otra tarea) da otro
    S y no vale. El título de la tarea sale del `tarea.md` de **ese** commit;
    en `finish`, de `plan_canonico` sobre el `Plan-Blob` de la aprobación
    vigente.
  - *Formato exacto de D1.* Título de una tarea: `tc2 <verbo> <ID>
    v<8 de la versión> (<título saneado, 60 caracteres como mucho>)`; lote:
    `tc2 approve <ID1>,<ID2>,... (lote de <n>)`. Enlace: `plan <ID>:
    https://github.com/<repo>/blob/<commit canónico>/<ruta del plan>` en
    `approve` y `punta <ID>: https://github.com/<repo>/commit/<punta>` en
    `finish`. Mensaje de S: `<título>\n\n<Desafio::texto()>\n<enlaces>`, sin
    salto final; cuerpo del PR: la frase fija, `\n\n` y lo mismo desde
    `Desafio::texto()`.
  - *Tolerancia.* Solo se admite un `\n` final en el mensaje de S (git lo
    añade); el título y el cuerpo se comparan exactos, sin `trim` ni
    mayúsculas. Si P1 (T-C) muestra que GitHub normaliza el cuerpo, se ajusta
    la derivación, no la comparación.
  - *Fechas.* `submitted_at` en la forma exacta `AAAA-MM-DDTHH:MM:SSZ` y
    estrictamente posterior (`>`) a la última decisión de cualquiera de las
    tareas del desafío; otra forma o sin fecha, `fecha-ilegible`. El reloj
    del PC frente al de GitHub queda contenido por el `nonce` propio y el
    solo uso de S.
  - *Aprobadores.* `verificar` devuelve **todos** los ids de persona que
    valen (R295-N3), para `firmantes` de D6a. Las claves `Confirmacion`,
    `Confirmacion-Pr` y `Confirmacion-Commit` quedan reservadas en
    `fijo_valido`.
  - Tests: `t297_derivar_titulo_cuerpo_y_s_del_desafio`,
    `t297_verificar_acepta_el_caso_valido`,
    `t297_verificar_rechaza_cada_condicion_de_d4`,
    `t297_enlace_de_otro_commit_con_el_mismo_blob_no_vale`,
    `t297_plan_canonico_es_el_primer_commit_con_el_blob` y
    `t297_claves_de_confirmacion_reservadas_y_marca_ida_y_vuelta`.
- **D5.** La garantía la da la puerta `carril`: `puerta_del_plan` acepta la
  firma como hoy **o** D4, leyendo con `GITHUB_TOKEN` (`pull-requests: read`,
  `contents: read`) el PR, sus reviews, su línea de tiempo y S. **Firmantes de
  D6a**: hoy `puerta_del_plan` llena `p.firmantes` con el `committer` de cada
  firma que cuenta como aprobación (`seleccion/carril.rs:474-484`) y
  `puerta_d6a` (`:409`) exige una review de una persona que **no** esté en
  `firmantes`. Cuando la aprobación del plan llega por D4, el `user.id` del
  aprobador de esa review entra en `firmantes` igual que un firmante; así la
  misma persona no cubre a la vez el plan y la «otra persona» de D6a. Si la
  review de D4 no se puede leer, `firmantes` queda en `None` y D6a no decide
  (la puerta del plan ya está en rojo), como hoy con una firma ilegible.
- **D6.** `finish` usa lo mismo (`verbo=finish`, `version=<punta>`), de una
  tarea; tc2 comprueba D4 y la punta en el punto de uso. Límite honesto como
  hoy: con `modo_revision: local`, `finish` no tiene CI detrás.
- **D7. Condición previa, la decide Carlos.** En el PC que maneja el agente
  no queda ninguna credencial de `charliebk` con `repo`/`public_repo` ni con
  `Pull requests: write`:
  1. **`gh`**: pasa a un PAT fine-grained sin `Pull requests: write` (lectura,
     más `Contents: write` si hace falta para empujar la rama de estado).
  2. **`TC2_TOKEN_PERSONA`**: es la variable con la que Carlos lanza hoy
     `approve` y `finish` desde su terminal. No puede quedar persistente en el
     entorno del usuario (`HKCU\Environment`) ni en un perfil de shell que
     herede el agente; si se usa, se pone solo en la sesión de terminal de
     Carlos y con un token sin `Pull requests: write`.
  3. **Administrador de credenciales de Windows**: ni GCM
     (`git:https://github.com…`) ni otros tokens OAuth de `charliebk` con
     `repo` que guardan otras aplicaciones (la extensión de GitHub de VS Code,
     GitHub Desktop y similares).
  4. **Navegadores**: ninguno que el agente pueda manejar (`claude-in-chrome`,
     `playwright`, `computer-use`) tiene la sesión de github.com.

  **Lo que no se puede romper**: `--confirmar so` lee el token de la persona
  con `gh auth token` tras el gesto (`presencia::GhAuthToken`,
  `presencia.rs:1058`) y con él resuelve la identidad, y el `approve` y el
  `finish` de terminal empujan la rama de estado (y `finish` en `local`, el
  merge a `develop`). Con el PAT fine-grained eso tiene que seguir
  funcionando; **es condición a comprobar en T-A** (identidad con `GET /user`
  y empuje con `Contents: write`) antes de pedir a Carlos que cambie `gh`.

  tc2 lo comprueba en lo que puede (T-A), solo leyendo nombres, nunca
  secretos: `--confirmar github` falla cerrado con `rechazada
  motivo=credencial-de-persona-en-maquina` si `gh auth status` da un scope
  clásico de escritura (`repo`, `public_repo`) o si `TC2_TOKEN_PERSONA` está en
  el entorno del proceso o en `HKCU\Environment`; `tc2 doctor` avisa (`entorno
  credenciales-persona`) de eso y de las entradas de `cmdkey /list` cuyo
  destino es de GitHub (GCM, VS Code, GitHub Desktop). Límite honesto: de las
  entradas del administrador de credenciales solo se ve el nombre, no el scope
  (puede avisar de más o de menos), y las cookies de los navegadores no se
  detectan.

  **Nota TASK-296 (T-A).** Lo implementa `crates/tc2/src/credenciales_persona.rs`
  (detector puro sobre el trait `Sondas`, que no tiene ningún método que
  devuelva el valor de un secreto) con las órdenes de solo lectura de
  `crates/tc2/src/sistema.rs`:
  - *Qué ve y cómo.* `gh auth status --hostname <host de origin> --json
    hosts --jq '.hosts[][] | [.state, .tokenSource, (.scopes // "")] |
    join("\t")'` (el JSON no tiene campo de token; medido el 2026-12-31 con gh
    2.95.0): bloquea cualquier cuenta del host, **también la inactiva**, con
    `repo` o `public_repo` (`gh-escritura`), y la que no está en `success`
    (`gh-ilegible`: sin red gh no da scopes). `TC2_TOKEN_PERSONA` en el
    entorno del proceso (solo `var_os(...).is_some()`), en `HKCU\Environment`
    o en el entorno de la máquina (`HKLM\SYSTEM\CurrentControlSet\Control\Session
    Manager\Environment`), y `GH_TOKEN`, `GITHUB_TOKEN`, `GH_ENTERPRISE_TOKEN` y
    `GITHUB_ENTERPRISE_TOKEN` (`presencia::TOKENS_GH`) persistentes: el
    registro se lee con `reg.exe query <clave> /v <nombre>` con stdout y
    stderr a `Stdio::null()`, solo por el código de salida (0 presente, 1
    ausente, otro o plazo agotado: `registro-ilegible`, bloquea). En el
    proceso, de las variables de `presencia::TOKENS_GH` solo pasa la que `gh`
    ha juzgado por sus scopes, la de su `tokenSource` para el host; `gh`
    solo juzga la de más precedencia (`GH_TOKEN` antes que `GITHUB_TOKEN`) y
    en `github.com` no usa las `*_ENTERPRISE_TOKEN`, así que la tapada, las
    de Enterprise en `github.com` y cualquiera sin `gh` instalado bloquean
    como `<NOMBRE>@proceso` (R1-SOMBRA de la revisión). Perfiles de shell,
    **por nombre** y uno a uno con `findstr /M /L /I /C:<nombre>... <perfil>`
    con stdout a `Stdio::null()`: solo el código de salida (0 lo nombra, 1
    no, otro o plazo agotado: `perfil-ilegible:<perfil>`, bloquea); la
    etiqueta la pone tc2, no se lee la ruta de la salida de `findstr`, que va
    en la página OEM (R1-NOASCII). `findstr` no abre una ruta con caracteres
    fuera de la página ANSI (p. ej. `ł`) y sale con 1, como sin
    coincidencias: se lanza con la carpeta del perfil como carpeta de trabajo
    y el nombre relativo del fichero, que tiene que ser ASCII (los de la
    lista lo son; si no, `perfil-ilegible:<perfil>`) (R2-FINDSTR-ANSI).
    `findstr` no lee UTF-16 (lo que escribe
    `>>`/`Out-File` de Windows PowerShell 5.1): antes se leen los dos
    primeros bytes del perfil (solo la marca de orden) y uno en UTF-16 (`FF
    FE`, `FE FF` o un nulo) es `perfil-ilegible:<perfil>` (R1-UTF16); para
    pasar, guardarlo en UTF-8. Lista fija: `~/.bashrc`, `~/.bash_profile`,
    `~/.profile`, `~/.zshrc` y `Microsoft.PowerShell_profile.ps1` y
    `profile.ps1` de `WindowsPowerShell\` y `PowerShell\` bajo la carpeta
    Documentos real (`Shell Folders\Personal`, cubre OneDrive) y, si es
    otra, también bajo `%USERPROFILE%\Documents` (`~/Documents/...`); otros
    perfiles no se miran. `reg` escribe la ruta de Documentos en la página
    OEM y tc2 no la decodifica (sin dependencias nuevas y con `unsafe`
    prohibido no hay `SHGetKnownFolderPath`): si la salida no es UTF-8 o la
    ruta no existe, `perfiles-ilegible` y bloquea. Con la carpeta Documentos
    en una ruta con tildes o eñes, `--confirmar github` no pasa hasta que se
    mueva o se resuelva en otra tarea. Administrador de
    credenciales: toda entrada de `cmdkey /list` cuyo destino (lo que va tras
    `target=`, igual en español e inglés) contiene `github` sin distinguir
    mayúsculas, salvo las del llavero de `gh` (`gh:`, que juzga `gh auth
    status`): `cmdkey:gcm` (destinos `git:`) o `cmdkey:otra`; `cmdkey`
    ilegible es `administrador-ilegible` y bloquea. `reg.exe`, `findstr.exe`
    y `cmdkey.exe` van por ruta absoluta de `System32`; `gh` sale del `PATH`,
    como en `GhAuthToken`. Todo con plazo de 10 s.
  - *Divergencia con el texto de D7 (desacuerdo 1 del plan).* Aquí arriba,
    las entradas de GitHub del administrador de credenciales solo avisan en
    `doctor`; T-A **también las rechaza** en `--confirmar github`, porque
    D7.3 las nombra y su alcance no se ve: falla cerrado. El detalle está en
    `cmdkey /list`; la línea da el tipo y el número (`cmdkey=<n>`).
  - *Salida.* `--confirmar github` de `approve` y `finish`: fuera de Windows,
    `rechazada motivo=confirmacion-no-disponible` sin lanzar nada; si no, el
    host de `origin`, el detector (antes de validar los argumentos de la
    tarea y de cualquier llamada a la plataforma) y `rechazada
    motivo=credencial-de-persona-en-maquina credenciales=<lista>` (código 3)
    con lo que encuentre; sin nada, `rechazada
    motivo=confirmacion-no-disponible` hasta que T-C ponga el pedir. `tc2
    doctor`: `entorno credenciales-persona aviso
    motivo=credencial-de-persona-en-maquina credenciales=<lista>
    cmdkey=<n> arreglo=ver-adr-F11-3-D7`; si solo falló la lectura,
    `no-comprobado motivo=credenciales-ilegibles`; sin nada, `ok`, con
    `alcance=no-visible` si `gh` está en `success` sin scopes. Fuera de
    Windows no hay hallazgo, como `entorno hello`. Las demás órdenes con
    `--confirmar github` siguen dando `uso motivo=confirmar-invalido`.
  - *Alcance honesto.* T-A comprueba la configuración de la máquina para D7;
    no es una barrera contra un agente malicioso, que no necesita `tc2` para
    usar una credencial. La garantía es D7 cumplida por Carlos.
  - *R295-N1, límite del PAT fine-grained.* Un PAT fine-grained o un token de
    App no tienen scopes en `gh auth status`: el detector **no ve** si tienen
    `Pull requests: write`. Un PAT fine-grained con `Pull requests: write`
    pasa sin aviso (`ok alcance=no-visible`); lo contiene la disciplina al
    crear el PAT (M1). Se descarta sondear la escritura con el token de
    Carlos (P5: el agente no lo usa).
  - *Cómo cumplir D7 sin perder `--confirmar so`.* Crear el PAT de M1;
    `gh auth login --with-token` (pegándolo en la terminal de Carlos) y `gh
    auth setup-git`; borrar con `cmdkey /delete:<destino>` las entradas de
    GitHub que no empiezan por `gh:` (las que lista `cmdkey /list`); quitar
    `TC2_TOKEN_PERSONA`, `GH_TOKEN` y `GITHUB_TOKEN` persistentes del entorno
    del usuario y de los perfiles (y del proceso, las que `gh` no juzga);
    y comprobar con `tc2 doctor` que sale `ok
    alcance=no-visible`.
  - *Medida de Carlos (criterio 2).* El agente no toca el token de Carlos;
    solo lee sin autenticar lo que devuelve la API.

    | Medida | Qué | Se espera | Resultado |
    |---|---|---|---|
    | M1 | Carlos crea un PAT fine-grained: dueño charliebk, solo TaskCodeTwo, `Contents: Read and write`, `Metadata: Read`, `Pull requests: Read`, caducidad corta | — | pendiente de medir por Carlos |
    | M2 | `gh auth login --with-token` y `gh auth setup-git`; `gh auth status --json` y `tc2 doctor` | `success` sin scopes; `ok alcance=no-visible` (o el aviso con `cmdkey:gcm` si quedan entradas) | pendiente de medir por Carlos |
    | M3 | `tc2 approve <tarea> --confirmar so` con ese PAT | `ok` | pendiente de medir por Carlos |
    | M4 | Dos commits por la API con ese PAT en `tc2/medida-296` (`PUT /contents` y `POST /git/commits` sin firma); lectura sin autenticar de `committer.login` y `commit.verification` | `web-flow` (excluido por `Usuario::es_persona`) y `verified=false` (excluido por `Firma::cuenta_como_aprobacion`); si da charliebk verificado, bloquea D7.1 y decide Carlos | pendiente de medir por Carlos |

    Medido por el agente el 2026-12-31 en el PC de Carlos, antes de D7: `tc2
    doctor` da `entorno credenciales-persona aviso
    motivo=credencial-de-persona-en-maquina
    credenciales=gh-escritura,cmdkey:gcm,cmdkey:otra cmdkey=15`.
  - Tests: `t296_cada_credencial_de_d7_bloquea_y_la_configuracion_de_d7_no`,
    `t296_confirmar_github_rechaza_antes_de_pedir`,
    `t296_doctor_avisa_de_credenciales_de_persona`,
    `t296_perfiles_documentos_y_etiquetas` y
    `t296_registro_por_codigo_de_salida`.
- **D8.** Environments con required reviewers: descartado (workflow y
  configuración propios, el móvil no muestra el desafío, consume Actions, deja
  de ser gratis en privado y tiene el mismo R1).
- **D9.** GitLab: la aprobación de un MR no ata a un sha (no hay `commit_id`;
  el reinicio de aprobaciones al empujar es Premium). Sale
  `confirmacion-no-disponible` hasta T-G.
- **D10.** Mismos topes y cerrojo que hoy: `MAX_LOTE = 5`, un PR abierto por
  tarea y verbo; el cerrojo (`tomar_confirmacion`) solo al recoger y escribir.
- **D11.** Opt-in con `confirmacion.remota: github` en la base; `--confirmar
  so` no cambia.
- **D12.** No se usa el trait `Confirmador` (síncrono, de un paso, 180 s); sí
  `Desafio`, `Verbo` y `MAX_LOTE`.
- **D13. Plan B si Carlos no acepta D7: A′.** El enlace abre una página
  estática en GitHub Pages con un botón «Aprobar» que pide una passkey del
  móvil (WebAuthn, `challenge = SHA-256(desafío)`); la aserción se pega en el
  chat, y tc2 y la CI la verifican contra la clave pública de la lista de
  personas. No depende de las credenciales del PC. Su PoC propia mide si
  `ssh-keygen -Y verify` acepta `webauthn-sk-ecdsa` o si hace falta P-256 con
  `openssl` en la CI y .NET en el PC (sin crates nuevos).

### Desacuerdos de diseño y cómo se resolvieron

1. B1 (arquitectura: es lo que pidió Carlos, reutiliza D6a, coste 0) frente a
   A′ (riesgos: B1 rebaja RR-04 mientras haya credenciales de `charliebk` con
   escritura en el PC). **Gana B1 con la condición D7**; sin D7 gana A′. B1
   sin D7 no se implementa.
2. Review de PR frente a Environment: gana la review (D8).

## Límites honestos

- **R1, el que decide todo**: mientras `gh`, `TC2_TOKEN_PERSONA`
  persistente, GCM u otra aplicación del administrador de credenciales (VS
  Code, GitHub Desktop) guarden un token de `charliebk` con escritura en PR, o
  un navegador que el agente maneja (`claude-in-chrome`, `playwright`,
  `computer-use`) tenga la sesión de github.com, el agente puede publicar la
  review `APPROVED` él mismo y B1 no vale más que nada. D7 lo cierra. El
  detector de T-A ve los scopes de `gh` y la presencia de
  `TC2_TOKEN_PERSONA`; del administrador de credenciales solo ve nombres, sin
  scope, y las cookies no las ve: eso queda a la disciplina de Carlos.
- R2: phishing. La App no puede poner en título, cuerpo o S un texto que no
  salga del desafío (D1 y D4 lo comparan byte a byte), y el enlace abre el
  plan exacto de esa versión, así que lo aprobado es lo visto. Queda: (a) el
  enlace legítimo de **otra** tarea o versión pasado por el chat, que el
  título legible delata si Carlos lo lee; (b) el cuerpo editado y devuelto a
  su texto antes de recoger: la API REST no da el historial de ediciones del
  cuerpo (los cambios de título sí, como eventos `renamed`), así que la
  información que vale es la de la primera línea del commit S, inmutable bajo
  el `commit_id` aprobado; (c) Carlos aprueba sin leer. Contención adicional:
  un PR por desafío y `approve` reversible. Aceptado.
- R3: force-push de S antes de pulsar: la review ata al `commit_id` visto.
- R4: una aprobación vieja que revive tras `pedir-cambios`: `submitted_at` y
  S de un solo uso.
- R5: API caída o límite de uso: falla cerrado (`pendiente` o `agotada`).
- R6: la notificación no llega: el enlace va también por el chat.
- R7: los PR de confirmación son públicos en un repo público: el desafío no
  lleva secretos; se cierran al recoger; sin CI (corrección de D1).
- R8: el bot descarta la review: solo puede rebajar, y entonces falla cerrado.
- R9: el commit de estado no lleva la firma de Carlos: la garantía es la
  puerta `carril`; `finish` en `local` tiene el mismo límite que hoy.
- R10: el proceso muere entre recoger y escribir: relanzar es idempotente.

Vuelta atrás: quitar `confirmacion.remota` desactiva el camino; los `approve`
firmados siguen valiendo.

## Requisitos y evidencia

| Requisito | Alternativa | Evidencia |
|---|---|---|
| RR-04 | B1 con D7, o A′ | Modelo de amenaza; P4 (pendiente de T-C) mide que la App no puede aprobar; P3 sobre el PR #61 (pendiente de P2) que la review sale `User` 11063961 sobre el `commit_id` del head |
| RR-01 | B1: todo lo hace `tc2` con la App y la CI relee | D2-D5 |
| Coste cero | B1 y A′ | Repo público, PR sin CI (corrección de D1), GitHub Mobile y GitHub Pages gratuitos |
| Fuera de casa | B1 y A′ | P2 sobre el PR #61 (pendiente de Carlos) |

## Consecuencias

Tareas de implementación, en orden y con la etiqueta `seguridad` (las da de
alta quien cierra la TASK-295; aquí quedan listadas):

1. **T-A.** Detector de credenciales de persona (D7): fallo cerrado de
   `--confirmar github` con un scope clásico de escritura en `gh` o con
   `TC2_TOKEN_PERSONA` en el entorno del proceso o en `HKCU\Environment`, y
   aviso `entorno credenciales-persona` en `doctor` que además lista las
   entradas de GitHub de `cmdkey /list` (solo nombres). Comprueba antes, como
   criterio de aceptación, que `--confirmar so` (`gh auth token` e identidad)
   y el `approve` y `finish` de terminal funcionan con un PAT fine-grained sin
   `Pull requests: write`. Sin dependencias. Bloquea a T-C.
2. **T-B.** `confirmacion_remota`: la función pura que deriva título, cuerpo
   y mensaje de S (D1) y `verificar` (D4, compartida PC+CI, comparación byte a
   byte con lo reconstruido), `submitted_at` en `ReviewApi`, y `Confirmacion*`
   reservadas en `fijo_valido`. Sin dependencias.
3. **T-C.** `approve … --confirmar github`: pedir (operación que crea S, abre
   el PR como la App con base `tc2/confirmaciones` y pide la review) y
   recoger, también en lote. Depende de T-A y T-B. **Incluye P1 y P4 como
   criterios de aceptación, y repetir P2 y P3 con Carlos sobre un S real.**
4. **T-D.** Puerta del plan en `carril` y lectura en `carril.yml` (D5, con los
   eventos `renamed`), el aprobador de D4 dentro de `firmantes` de D6a, y
   `branches-ignore` de las ramas de confirmación en el `push` de `ci.yml` y de
   los workflows que genera `tc2 init`. Depende de T-B. Sin T-D, T-C no se
   activa.
5. **T-E.** `finish … --confirmar github` (D6). Depende de T-C y T-D.
6. **T-F.** El panel muestra el enlace pendiente en la bandeja (opcional).
   Depende de T-C (o de A′-1 en el plan B).
7. **T-G.** Análisis de GitLab (D9): ADR o adenda, sin código. Sin
   dependencias; su implementación, si la hay, dependerá de T-B y T-D.

Tests fijados para ellas: T-B `verificar` (positivo y un negativo por cada
condición de D4, con mutantes; entre ellos un S con un byte cambiado, un
título o cuerpo distinto del derivado, un enlace a otro blob y una review
anterior a una decisión tomada por B1); T-D `carril` (válido en verde,
trailers sin review `falta:confirmacion-no-vale`, sin datos `pide
confirmacion`, título renombrado en rojo, y **la misma persona aprueba el plan
por D4 y deja la review de D6a: `falta:d6a`**; con otra persona, verde); T-A
(`gh` con `repo` o `TC2_TOKEN_PERSONA` presente dan
`credencial-de-persona-en-maquina` sin crear PR; `cmdkey` con una entrada de
GitHub da el aviso de `doctor`); T-C y T-E con dobles (pedir crea S igual al
derivado; recoger sin review `pendiente`; con review un solo commit y PR
cerrado; `finish` con la punta cambiada `version-cambiada`).

**Plan B, si Carlos rechaza D7**: T-C y T-E se sustituyen por estas, en este
orden (T-A deja de bloquear; T-B, T-D y T-F siguen, con D4 cambiada por la
verificación de la aserción):

1. **A′-0.** PoC de la página WebAuthn: passkey del móvil sobre
   `SHA-256(desafío)` y verificación con `ssh-keygen -Y verify`
   (`webauthn-sk-ecdsa`) o con P-256 por `openssl` en la CI y .NET en el PC.
   Sin dependencias. Bloquea a A′-1.
2. **A′-1.** Página estática en GitHub Pages, alta de la clave pública en la
   lista de personas y `approve … --confirmar passkey` con la verificación
   pura compartida PC+CI. Depende de A′-0, T-B (adaptada) y T-D (adaptada).
3. **A′-2.** `finish … --confirmar passkey`. Depende de A′-1.

### Lo que necesita decisión de una persona

1. **[Solo Carlos] D7** (P5): retirar de `gh`, de `TC2_TOKEN_PERSONA`
   persistente, de GCM y de otras aplicaciones del administrador de
   credenciales los tokens de `charliebk` con escritura en PR, y no dejar la
   sesión de github.com en navegadores que el agente pueda manejar. Sí: B1.
   No: A′.
2. **[Solo Carlos]** activar las notificaciones push de «review requested» en
   GitHub Mobile.

## Fuera de alcance

- La implementación (T-A a T-G).
- La protección de `develop` y los rulesets (F1-5).
- Cambiar la confirmación local `--confirmar so` (adenda TASK-245 de F11-1),
  que sigue igual.
