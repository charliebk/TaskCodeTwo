# Plan final: TASK-295. ADR: confirmar `approve` y `finish` desde el movil cuando se trabaja en remote control

Ronda 1, en una sola pasada (arquitectura, riesgos y unificacion por un mismo agente; pocas discrepancias no prueban nada). Incorpora la indicacion de Carlos durante el diseno: «tiene que ser remoto; un enlace que abra GitHub (o GitLab) y pulsar el boton de aprobar». Prioridad marcada por Carlos el 2026-12-30.

## Enfoque propuesto

### Base comprobada (solo lectura, 2026-12-30)

- Repo `charliebk/TaskCodeTwo`: publico, dueno `User`; `environments` 0; `develop` sin proteccion ni rulesets. Los PR #58-#60 los abrio `tc2-agente-charliebk[bot]` (id 358716741, `Bot`). Carlos es `charliebk`, id 11063961, `User`, unica entrada de `.taskcode/personas.yml`.
- Environments con required reviewers: gratis aqui por ser publico (no en privado Free). No se eligen (D8).
- Credenciales de Carlos en este PC (solo nombres y scopes, ningun token leido): `gh` con `charliebk` y scopes `repo, workflow, delete_repo, gist, read:org`; GCM con entradas `git:https://github.com...`. **Cualquier proceso del usuario, tambien el agente, podria publicar con ellas una review `APPROVED` como `charliebk`** (A5 de F11-1). Es R1 y decide el diseno.
- Hoy un `approve` cuenta en la CI por `Firma::cuenta_como_aprobacion` (`plataforma/mod.rs:124`) en `puerta_del_plan` (`seleccion/carril.rs:431`), workflow `carril` en dos pasadas (`pide` + lectura con `GITHUB_TOKEN`).
- Precedente casi identico: D6a de la TASK-237 (`puerta_d6a`, `carril.rs:409`): review `APPROVED` de persona de la lista sobre `commit_id == head`, con `aprobadores` (`plataforma/github.rs:369`) y `aprobadores_de_json` (`:391`).
- El desafio ya existe: `presencia::Desafio::texto()` (`presencia.rs:239`) con verbo, tarea, version y nonce; `Verbo`, `MAX_LOTE = 5`, `tomar_confirmacion`.
- Los workflows de PR solo se disparan con base `develop` o `main` (`ci.yml:14-15`): un PR contra otra rama no gasta Actions.

### Decision

El «boton» es la **review «Approve» de un PR de confirmacion** que Carlos pulsa con su cuenta en GitHub Mobile: tc2 (agente con la App) crea un PR por desafio; GitHub notifica a Carlos y el agente le pasa el enlace por el chat de remote control; Carlos lee el titulo (`tc2 approve TASK-NNN v<8>`) y pulsa Approve; tc2 verifica por la API que la review es de una persona de la lista sobre el commit exacto cuyo mensaje es el desafio; escribe el commit de estado con trailers que apuntan a esa prueba; la puerta `carril` de la CI lo vuelve a verificar (la garantia es la CI, no el PC).

Solo no rebaja RR-04 si se cumple D7 (sin credenciales de Carlos con escritura en PR en el PC ni sesion web que el agente pueda manejar). **Eso lo decide Carlos.** Si no lo acepta, se pasa a A′ (D13) con la misma experiencia de enlace y boton.

### Que se entrega aqui, en orden

1. **ADR nuevo `docs/adr/F11-3-confirmacion-remota.md`**: contexto, tabla de alternativas, modelo de amenaza frente a RR-04, D1-D13, limites honestos, PoC con su medida y tareas. Notas de enlace en la adenda TASK-245 de F11-1 y en F1-6.
2. **PoC** (seccion `## PoC`), medida con el movil de Carlos; resultado al ADR y al Resultado.
3. **Alta de las tareas T-A a T-G** con dependencias.

### Decisiones

- **D1.** El acto es una review `APPROVED` de un PR de confirmacion, uno por desafio (un lote de hasta `MAX_LOTE` es un desafio). Rama `tc2/confirmacion/<nonce>`, base fija `tc2/confirmaciones` (raiz vacia que nunca se mergea; no dispara `ci`). La cabeza es un unico commit S cuyo mensaje es `Desafio::texto()` byte a byte (si GitHub no admite un PR sin cambios, S anade `desafio.txt` con el mismo texto; lo mide P1). La review ata al `commit_id`, no al titulo.
- **D2.** Lo pide `tc2 <approve|finish> ... --confirmar github` (agente con la App; pedir no autoriza). Devuelve `pendiente url=<PR>`. El enlace llega por la notificacion de GitHub Mobile y por el chat. Sin vigilante ni servicio nuevo.
- **D3.** Recoger: relanzar la orden encuentra el PR del mismo desafio y verifica (D4) en lectura con la App; con review valida escribe el commit de estado con los fijos `Confirmacion: github`, `Confirmacion-Pr`, `Confirmacion-Commit` (claves reservadas en `fijo_valido`, como en la TASK-290) y cierra el PR. **El token de Carlos no se lee nunca** en este camino.
- **D4.** Regla unica PC+CI: ultima review que decide de una persona de la lista es `APPROVED` con `commit_id == S`; S se lee como `Desafio` con mismo verbo e `(id, version)` que el commit de estado; base `tc2/confirmaciones`; S no citado por otro commit de estado (un solo uso); `submitted_at` posterior a la ultima decision firmada de la persona sobre esa tarea.
- **D5.** La garantia la da la puerta `carril`: `puerta_del_plan` acepta la firma como hoy **o** D4, leyendo con `GITHUB_TOKEN` (`pull-requests: read`, `contents: read`) el PR, sus reviews y S.
- **D6.** `finish` usa lo mismo (`verbo=finish`, `version=<punta>`), de una tarea; tc2 comprueba D4 y la punta en el punto de uso. Limite honesto como hoy: con `modo_revision: local`, `finish` no tiene CI detras.
- **D7. Condicion previa (la decide Carlos):** en el PC no queda token de `charliebk` con `repo`/`public_repo` ni con `Pull requests: write` (`gh` pasa a un PAT fine-grained de lectura mas `Contents: write` si hace falta; GCM igual), y ningun navegador que el agente pueda manejar tiene la sesion de github.com. tc2 lo comprueba en lo que puede: `--confirmar github` falla cerrado con `rechazada motivo=credencial-de-persona-en-maquina` si `gh auth status` da un scope clasico de escritura, y `tc2 doctor` avisa (`entorno credenciales-persona`). Limite honesto: GCM y cookies no se detectan del todo.
- **D8.** Environments con required reviewers: descartado (workflow y configuracion, el movil no muestra el desafio, consume Actions, deja de ser gratis en privado, mismo R1).
- **D9.** GitLab: la aprobacion de un MR no ata a un sha (sin `commit_id`; el reinicio al empujar es Premium). Sale `confirmacion-no-disponible` hasta T-G.
- **D10.** Mismos topes y cerrojo: `MAX_LOTE = 5`, un PR abierto por tarea y verbo; el cerrojo solo al recoger y escribir.
- **D11.** Opt-in con `confirmacion.remota: github` en la base; `--confirmar so` no cambia.
- **D12.** No se usa el trait `Confirmador` (sincrono, un paso, 180 s); si `Desafio`, `Verbo` y `MAX_LOTE`.
- **D13. Plan B si Carlos no acepta D7: A′.** El enlace abre una pagina estatica en GitHub Pages con un boton «Aprobar» que pide una passkey del movil (WebAuthn, `challenge = SHA-256(desafio)`); la aserción se pega en el chat y tc2 y la CI la verifican contra la clave publica de la lista de personas. No depende de las credenciales del PC. Su PoC propia mide si `ssh-keygen -Y verify` acepta `webauthn-sk-ecdsa` o si hace falta P-256 con `openssl` en la CI y .NET en el PC (sin crates nuevos).

### Alternativas

| Alternativa | Que pulsa Carlos | Quien podria producir el acto sin Carlos (RR-04) | Coste | Fuera de casa | Veredicto |
|---|---|---|---|---|---|
| **B1. Review «Approve» de un PR de confirmacion** | Enlace -> PR -> Approve en GitHub Mobile | La App no (sale `Bot`; no aprueba su PR). **Una credencial o sesion de `charliebk` en el PC si (R1)** | 0 | Si | **Elegida**, condicionada a D7 |
| B2. Environment con required reviewers | Review deployments -> Approve | Igual que B1 | 0 en publico | Si | Descartada (D8) |
| B3. Approve de un MR de GitLab | Enlace -> MR -> Approve | Igual que B1 y ademas empuje tras aprobar sin deteccion | 0 | Si | Descartada por ahora (D9) |
| B4. Comentario o reaccion | Comentar | Igual que B1, texto facil de imitar | 0 | Si | Descartada |
| C. Commit firmado desde la web | Editar en github.com | **La App puede** (`web-flow`, autor libre) | 0 | Si | Descartada |
| A/A′. Passkey del movil y pagina WebAuthn | Enlace -> github.io -> Aprobar con huella/cara | Nadie sin el movil (phishing de otro desafio, como hoy) | 0 | Si | **Plan B (D13)** |
| D. Movil como autenticador hybrid de Hello | QR en el PC + Bluetooth | Nadie sin el movil | 0 | **No** | Descartada como solucion |
| E1. Segunda cuenta solo en el movil | Approve con esa cuenta | Nadie desde el PC | 0 | Si | Descartada (una cuenta gratuita por persona) |
| E2. Tunel o servidor en el PC | Pagina del PC | Depende | 0 o pago | Si | Descartada (no exponer el PC) |

### Modelo de amenaza (B1)

- El agente pulsa con la App: sale `Bot`, lo rechazan `es_persona` y D4; GitHub no deja aprobar el PR propio. Contenido.
- El agente usa una credencial o sesion de `charliebk` del PC: hoy posible. **No contenido sin D7** (R1).
- Commit de estado con trailers falsos: la puerta `carril` sale en rojo. Contenido en la CI.
- Aprobacion vieja para otra version: S contiene la version; tras `pedir-cambios`, regla de `submitted_at`; S de un solo uso.
- Phishing con el enlace de otro PR: titulo, cuerpo y S muestran verbo, ID y version; `approve` reversible; `finish` de uno en uno. Aceptado (R2), mejor que hoy (el dialogo de Hello no dice que tarea es).

## Reutilizacion (Regla 4D)

| Pieza | Donde | Papel |
|---|---|---|
| `Desafio`, `Desafio::texto`, `Verbo` | `presencia.rs:186`, `:239`, `:113` | mensaje de S |
| `MAX_LOTE`, `tomar_confirmacion` | `presencia.rs:97`, `:271` | tope y cerrojo |
| `aprobadores`, `aprobadores_de_json`, `ReviewApi.commit_id` | `plataforma/github.rs` | regla de la ultima review |
| `Usuario::es_persona` | `plataforma/mod.rs:90` | persona de la lista |
| `puerta_d6a` | `seleccion/carril.rs:409` | precedente directo |
| `puerta_del_plan`, `Firma::cuenta_como_aprobacion` | `carril.rs:431`, `plataforma/mod.rs:124` | se amplia con D4 |
| Dos pasadas del workflow | `carril.rs:283`, `carril.yml` | lectura de reviews y S |
| `fijo_valido` con reservadas | `git/estado.rs:810` | reservar `Confirmacion*` |
| `identidad::personas_de_base` | | lista de personas |
| Credenciales de la App | `plataforma/app_github.rs` | crear el PR y leer reviews |

Nuevo (en las tareas de implementacion): modulo `confirmacion_remota` con la verificacion pura compartida y el pedir/recoger.

## Desacuerdos entre roles, y como se resuelven

1. B1 (arquitectura: preferencia de Carlos, reutiliza D6a, coste 0) frente a A′ (riesgos: B1 rebaja RR-04 mientras haya credenciales de `charliebk` con escritura en el PC). **Gana B1 con la condicion D7**; sin D7 gana A′. B1 sin D7 no se implementa.
2. Review de PR frente a Environment: gana la review (D8).

## Riesgos aceptados y que los contiene

| # | Riesgo | Contencion |
|---|---|---|
| R1 | El agente aprueba como `charliebk` con `gh`, GCM o sesion web del PC | D7 (Carlos); fallo cerrado con scope clasico de escritura; aviso en doctor; P5. Sin D7, A′ |
| R2 | Phishing con el enlace de otra tarea o version | Titulo, cuerpo y S con verbo, ID y version; un PR por desafio; approve reversible |
| R3 | Force-push de S antes de pulsar | La review ata al `commit_id` visto |
| R4 | Aprobacion vieja revive tras `pedir-cambios` | `submitted_at` y S de un solo uso |
| R5 | API caida o limite | Falla cerrado (`pendiente`/`agotada`) |
| R6 | La notificacion no llega | Enlace tambien por el chat |
| R7 | PR publicos de confirmacion | Sin secretos en el desafio; se cierran al recoger; sin CI |
| R8 | El bot descarta la review | Solo rebaja: falla cerrado |
| R9 | Commit de estado sin firma de Carlos | La garantia es la puerta `carril`; `finish` local, mismo limite que hoy |
| R10 | Proceso muerto entre recoger y escribir | Relanzar es idempotente |

Vuelta atras: quitar `confirmacion.remota` desactiva el camino; los approve firmados siguen valiendo.

## Plan de pruebas

- **Criterio 1 (ADR):** F11-3 con la tabla, la amenaza frente a RR-04, D1-D13 y R1 explicito; notas en F11-1 y F1-6; checks de documentacion de `tc2 verificar --perfil rapida` en verde.
- **Criterio 2 (PoC):** ver `## PoC`; fecha, tiempos y salidas de la API al Resultado.
- **Criterio 3 (tareas):** T-A a T-G dadas de alta con dependencias y etiqueta `seguridad`.
- Tests fijados para las tareas de implementacion: T-B `verificar` (positivo y negativos por cada condicion de D4, con mutantes); T-D `carril` (valido verde, trailers sin review `falta:confirmacion-no-vale`, sin datos `pide confirmacion`); T-A (`gh` con `repo` da `credencial-de-persona-en-maquina` sin crear PR); T-C/T-E con dobles (pedir crea S igual al desafio; recoger sin review `pendiente`; con review un solo commit y PR cerrado; `finish` con punta cambiada `version-cambiada`).

## PoC

- **P0 (hecha, solo lectura):** la base comprobada.
- **P1 (agente):** crear la rama `tc2/poc-confirmaciones` (raiz vacia) y `tc2/poc/<nonce>` con un commit S cuyo mensaje sea un desafio de prueba (`verbo=approve`, `tarea=TASK-295`, `version=<blob>`, `nonce`); abrir el PR con la App y pedir la review a `charliebk`. Medir si GitHub admite un PR sin cambios; si no, con `desafio.txt`.
- **P2 (Carlos, fuera de casa o con el wifi del movil apagado):** abrir la notificacion o el enlace del chat, comprobar que ve titulo y desafio, pulsar «Review changes -> Approve» y decir la hora. Se miden latencia, si se ve el desafio y numero de toques.
- **P3 (agente, lectura con la App):** `GET pulls/<n>/reviews`: `user.id 11063961`, `User`, `APPROVED`, `commit_id == S`, `submitted_at`; aplicar D4 a mano.
- **P4 (agente):** intentar aprobar con la App; se espera 422 (PR propio). Anotar la respuesta real.
- **P5 (Carlos, en el PC):** revisar `gh auth status`, `cmdkey` y las sesiones del navegador y decidir D7. **El agente no intenta aprobar con el token de Carlos.**
- **P6 (Carlos, opcional):** «Request changes» en un segundo PR de prueba; `aprobadores` no lo devuelve.
- **P7 (agente):** cerrar los PR de la PoC. **Las ramas de la PoC no se borran** (no se borra nada en GitHub sin confirmacion expresa de Carlos); quedan anotadas en el Resultado por si Carlos decide borrarlas.

Cuando: P1 justo tras el approve; P2 en el siguiente rato en que Carlos este fuera con el movil; P5 y D7 en su proxima sesion en el PC.

Duracion estimada: 120 min

(ADR ~45 min, PoC del agente ~25 min mas el tiempo de Carlos, alta de tareas ~10 min, verificacion y cierre ~40 min.)

## Lo que necesita decision de una persona

1. **[Solo Carlos] D7:** retirar de `gh` y de GCM los tokens de `charliebk` con escritura en PR y no dejar la sesion de github.com en navegadores que el agente pueda manejar. Si: B1. No: A′ (D13), con su PoC como tarea propia antes de T-C.
2. **[Solo Carlos]** activar las notificaciones push de «review requested» en GitHub Mobile.
3. El checkpoint de `tc2 approve TASK-295`. El resto toma lo recomendado.

## Troceo

### Parte a (esta tarea): ADR, PoC y alta de tareas

### Tareas nuevas, en orden (etiqueta `seguridad`)

1. **T-A.** Detector de credenciales de persona en `doctor` y fallo cerrado de `--confirmar github` (D7). Bloquea a T-C.
2. **T-B.** `confirmacion_remota::verificar` (D4 pura y compartida) y `Confirmacion*` reservadas en `fijo_valido`.
3. **T-C.** `approve ... --confirmar github`, pedir y recoger, tambien en lote. Depende de T-A y T-B.
4. **T-D.** Puerta del plan en `carril` y lectura en `carril.yml` (D5). Depende de T-B. Sin T-D, T-C no se activa.
5. **T-E.** `finish ... --confirmar github` (D6). Depende de T-C.
6. **T-F.** El panel muestra el enlace pendiente en la bandeja (opcional).
7. **T-G.** Analisis de GitLab (D9).

Motivo para trocear asi: se pasa de 60 min por la espera de Carlos en la PoC y el cierre fijo; la implementacion (cinco o seis piezas sobre presencia, plataforma, carril, workflow y terminar) va en tareas aparte para que cada una tenga su revision de seguridad y T-D entre antes de que nadie use T-C. Si Carlos rechaza D7, T-C y T-E se sustituyen por «A′: pagina WebAuthn y verificacion P-256». La parte a no se trocea mas.
