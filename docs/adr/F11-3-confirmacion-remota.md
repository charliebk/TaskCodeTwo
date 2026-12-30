# ADR F11-3 — Confirmar `approve` y `finish` desde el móvil en remote control: review «Approve» de un PR de confirmación en GitHub Mobile, condicionada a que en el PC no queden credenciales de la persona con escritura en PR (D7), y página WebAuthn con la passkey del móvil como plan B

- Estado: **aceptada con condición** (2026-12-30). La alternativa elegida (B1) solo se implementa si Carlos acepta D7; si no, se implementa el plan B (A′, D13). PoC: P0 hecha; P1-P7 pendientes (ver «Pruebas de concepto»).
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
| El agente usa una credencial o sesión de `charliebk` del PC (`gh`, GCM, cookie de un navegador que maneja) | D7 | **No contenido sin D7 (R1)** |
| Commit de estado con trailers `Confirmacion*` falsos | La puerta `carril` relee el PR, la review y S y sale en rojo | Contenido en la CI |
| Aprobación vieja para otra versión | S contiene la versión; regla de `submitted_at` tras `pedir-cambios`; S de un solo uso | Contenido |
| Force-push de S antes de que Carlos pulse | La review ata al `commit_id` que vio | Contenido |
| Phishing con el enlace de otro PR | Título, cuerpo y S muestran verbo, ID y versión; `approve` reversible; `finish` de uno en uno | Aceptado (R2); mejor que hoy: el diálogo de Hello no dice qué tarea es |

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
| P1 | agente | Rama base `tc2/poc-confirmaciones` (raíz vacía) y `tc2/poc/<nonce>` con un commit S cuyo mensaje es un desafío de prueba (`verbo=approve`, `tarea=TASK-295`, `version=5662edfd5623b188e12f9c9877dfd666e3388b12`, el blob de su `plan-final.md` en la rama de estado, y `nonce`); PR abierto **por la App** con review pedida a `charliebk`; medir si GitHub admite un PR sin cambios de ficheros (si no, `desafio.txt`) | **Pendiente** (motivo abajo) |
| P2 | Carlos | Fuera de casa o con el wifi del móvil apagado: abrir la notificación o el enlace, comprobar que ve título y desafío, «Review changes → Approve», decir la hora. Se miden latencia, si se ve el desafío y número de toques | Pendiente (depende de P1) |
| P3 | agente | `GET pulls/<n>/reviews` con la App: `user.id 11063961`, `User`, `APPROVED`, `commit_id == S`, `submitted_at`; D4 a mano | Pendiente (depende de P2) |
| P4 | agente | Intentar aprobar el PR con la App; se espera 422 (PR propio). Anotar la respuesta real | Pendiente (depende de P1) |
| P5 | Carlos | En el PC: `gh auth status`, `cmdkey /list` y sesiones del navegador; decidir D7. **El agente no intenta aprobar con el token de Carlos** | Pendiente |
| P6 | Carlos (opcional) | «Request changes» en un segundo PR de prueba; `aprobadores` no lo devuelve | Pendiente |
| P7 | agente | Cerrar los PR de la PoC. Las ramas de la PoC **no se borran** sin confirmación expresa de Carlos | Pendiente |

### Por qué P1 (y con ella P2-P4) queda pendiente

P1 exige empujar dos ramas y abrir un PR **como la App** (`tc2-agente-charliebk[bot]`):
si lo abriera `charliebk`, Carlos no podría aprobarlo (es su propio PR) y se
habrían usado sus credenciales. Revisado el código el 2026-12-30:

- El único camino soportado que empuja y abre PR como la App está dentro de
  `tc2`: `Plataforma::entorno_push` (`plataforma/entorno_git.rs:117`, la
  cabecera `Authorization` del token de instalación por `GIT_CONFIG_*`) y
  `Plataforma::abrir_pr(rama, base, …)` (`plataforma/operaciones.rs:86`).
- Ninguna orden los expone para una rama y una base cualesquiera: `tc2 review`
  empuja la rama **de la tarea** y abre el PR contra `develop`, y `tc2 lote`
  abre `lote/<nombre>` contra `develop` (`lote/mod.rs:1151`). Ninguna orden
  pide revisores (`requested_reviewers` no está en el puerto).
- Hacerlo fuera de `tc2` exige acuñar el token de instalación firmando un JWT
  con la clave `.pem` de la App, es decir, leer la clave, o escribir código
  nuevo. Las dos cosas están fuera de lo permitido en esta tarea.

**Lo que hace falta**: una operación de plataforma que cree la rama S sobre la
base fija, abra el PR con base arbitraria (el puerto ya admite `base`) y pida
la review a las personas de la lista (`POST /repos/{o}/{r}/pulls/{n}/requested_reviewers`,
cubierto por `pull_requests: write`). Es exactamente el «pedir» de T-C. Por
eso P1, P3 y P4 pasan a ser criterios de aceptación de T-C (con la
confirmación remota aún sin activar en la base, D11) y P2 se hace con Carlos
en cuanto exista ese PR. P5 (D7) no depende de nada y puede hacerse ya.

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

- PR abierto por `tc2-agente-charliebk[bot]`, título `tc2 approve TASK-NNN v<8 primeros del blob>`
  (o `tc2 finish TASK-NNN v<8 de la punta>`), base `tc2/confirmaciones`,
  rama `tc2/confirmacion/<nonce>`, un solo commit S cuyo mensaje es el desafío
  byte a byte; el cuerpo repite el desafío y dice qué es.
- Review pedida a `charliebk`: GitHub Mobile notifica «review requested» (si
  Carlos lo tiene activado; decisión 2 de «Lo que necesita decisión»).
- Carlos pulsa «Review changes → Approve». Al recoger, el agente cierra el PR
  (sin mergear); la rama queda.

## Decisión

- **D1.** El acto es una review `APPROVED` de un PR de confirmación, uno por
  desafío (un lote de hasta `MAX_LOTE` es un desafío). Rama
  `tc2/confirmacion/<nonce>`, base fija `tc2/confirmaciones` (raíz vacía que
  nunca se mergea). La cabeza es un único commit S cuyo mensaje es
  `Desafio::texto()` byte a byte; si GitHub no admite un PR sin cambios, S
  añade `desafio.txt` con el mismo texto (lo mide P1). La review ata al
  `commit_id`, no al título. Con la corrección de arriba: ni `pull_request`
  ni `push` de esas ramas lanzan `ci`.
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
  decide de una persona de la lista es `APPROVED` con `commit_id == S`; S se
  lee como `Desafio` con el mismo verbo e `(id, version)` que el commit de
  estado; la base es `tc2/confirmaciones`; S no lo cita otro commit de estado
  (un solo uso); `submitted_at` es posterior a la última decisión firmada de
  la persona sobre esa tarea.
- **D5.** La garantía la da la puerta `carril`: `puerta_del_plan` acepta la
  firma como hoy **o** D4, leyendo con `GITHUB_TOKEN` (`pull-requests: read`,
  `contents: read`) el PR, sus reviews y S.
- **D6.** `finish` usa lo mismo (`verbo=finish`, `version=<punta>`), de una
  tarea; tc2 comprueba D4 y la punta en el punto de uso. Límite honesto como
  hoy: con `modo_revision: local`, `finish` no tiene CI detrás.
- **D7. Condición previa, la decide Carlos.** En el PC no queda token de
  `charliebk` con `repo`/`public_repo` ni con `Pull requests: write` (`gh`
  pasa a un PAT fine-grained de lectura, más `Contents: write` si hace falta;
  GCM igual), y ningún navegador que el agente pueda manejar tiene la sesión de
  github.com. tc2 lo comprueba en lo que puede: `--confirmar github` falla
  cerrado con `rechazada motivo=credencial-de-persona-en-maquina` si `gh auth
  status` da un scope clásico de escritura, y `tc2 doctor` avisa (`entorno
  credenciales-persona`). Límite honesto: GCM y las cookies no se detectan del
  todo.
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

- **R1, el que decide todo**: mientras `gh` o GCM guarden un token de
  `charliebk` con escritura en PR, o un navegador que el agente maneja
  (`claude-in-chrome`, `playwright`, `computer-use`) tenga la sesión de
  github.com, el agente puede publicar la review `APPROVED` él mismo y B1 no
  vale más que nada. D7 lo cierra; el detector de T-A solo ve `gh` con scopes
  clásicos; GCM y las cookies quedan a la disciplina de Carlos.
- R2: phishing con el enlace de otra tarea o versión. Lo contienen el título,
  el cuerpo y S, un PR por desafío y que `approve` es reversible. Aceptado.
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
| RR-04 | B1 con D7, o A′ | Modelo de amenaza; P4 (pendiente) mide que la App no puede aprobar; P3 (pendiente) que la review sale `User` 11063961 sobre `commit_id == S` |
| RR-01 | B1: todo lo hace `tc2` con la App y la CI relee | D2-D5 |
| Coste cero | B1 y A′ | Repo público, PR sin CI (corrección de D1), GitHub Mobile y GitHub Pages gratuitos |
| Fuera de casa | B1 y A′ | P2 (pendiente) |

## Consecuencias

Tareas de implementación, en orden y con la etiqueta `seguridad` (las da de
alta quien cierra la TASK-295; aquí quedan listadas):

1. **T-A.** Detector de credenciales de persona en `doctor` (`entorno
   credenciales-persona`) y fallo cerrado de `--confirmar github` (D7).
   Bloquea a T-C.
2. **T-B.** `confirmacion_remota::verificar` (D4 pura y compartida PC+CI),
   `submitted_at` en `ReviewApi`, y `Confirmacion*` reservadas en
   `fijo_valido`.
3. **T-C.** `approve … --confirmar github`: pedir (operación que crea S, abre
   el PR como la App con base `tc2/confirmaciones` y pide la review) y
   recoger, también en lote. Depende de T-A y T-B. **Incluye P1, P3 y P4 como
   criterios de aceptación y P2 con Carlos.**
4. **T-D.** Puerta del plan en `carril` y lectura en `carril.yml` (D5), y
   `branches-ignore` de las ramas de confirmación en el `push` de `ci.yml` y de
   los workflows que genera `tc2 init`. Depende de T-B. Sin T-D, T-C no se
   activa.
5. **T-E.** `finish … --confirmar github` (D6). Depende de T-C.
6. **T-F.** El panel muestra el enlace pendiente en la bandeja (opcional).
7. **T-G.** Análisis de GitLab (D9).

Tests fijados para ellas: T-B `verificar` (positivo y un negativo por cada
condición de D4, con mutantes); T-D `carril` (válido en verde, trailers sin
review `falta:confirmacion-no-vale`, sin datos `pide confirmacion`); T-A (`gh`
con `repo` da `credencial-de-persona-en-maquina` sin crear PR); T-C y T-E con
dobles (pedir crea S igual al desafío; recoger sin review `pendiente`; con
review un solo commit y PR cerrado; `finish` con la punta cambiada
`version-cambiada`).

Si Carlos rechaza D7, T-C y T-E se sustituyen por «A′: página WebAuthn y
verificación P-256», con su PoC propia antes.

### Lo que necesita decisión de una persona

1. **[Solo Carlos] D7** (P5): retirar de `gh` y de GCM los tokens de
   `charliebk` con escritura en PR y no dejar la sesión de github.com en
   navegadores que el agente pueda manejar. Sí: B1. No: A′.
2. **[Solo Carlos]** activar las notificaciones push de «review requested» en
   GitHub Mobile.

## Fuera de alcance

- La implementación (T-A a T-G).
- La protección de `develop` y los rulesets (F1-5).
- Cambiar la confirmación local `--confirmar so` (adenda TASK-245 de F11-1),
  que sigue igual.
