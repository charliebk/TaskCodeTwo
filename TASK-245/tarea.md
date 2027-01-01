---
formato: 2
id: "TASK-245"
titulo: "F11-9b Confirmacion personal y accion de una tarea desde el panel"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "seguridad"]
complejidad: "alta"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-245-f11-9b-confirmacion-personal-y-accion-de"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-unificador"], reglas: ["M06", "S02", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M06"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M06", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-25T12:54:19Z"
  nivel: "carril"
  n: 15
  por_fase: {implementacion: [70, 135], rondas: [0, 0], cierre: [49, 90]}
  total: [130, 184]
  agente: null
tokens_diseno: 11825972
tokens_implementacion: 65378786
tokens_revision: 9556806
creado: "2026-12-21"
actualizado: "2026-12-25"
dependencias: ["TASK-244"]
---
## Objetivo

Parte b de la TASK-223 (plan en tareas/TASK-223/planificacion/plan-final.md, Troceo, Parte b): confirmacion fuera de banda que el agente no puede imitar y approve/finish de una tarea como subproceso con identidad resuelta por accion. ESPERA DECISION DE CARLOS: dependencia para Windows Hello o sustituto, fuente del token y la clave del subproceso, macOS/Linux.

## Criterios de aceptacion

- [ ] Sin confirmacion personal concedida, ninguna accion escribe commit (test)
- [ ] Con identidad de agente, approve y finish se rechazan aunque la confirmacion se conceda (test)
- [ ] La confirmacion la emite el SO y el agente no puede producirla; decision documentada en adenda al ADR de la TASK-129

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado `tc2 approve|finish TASK-NNN --confirmar so` (`crates/tc2/src/presencia.rs`, `panel/accion.rs`): antes de leer ningun token, una firma `ssh-keygen -Y sign` con la clave FIDO de `user.signingkey` (ecdsa-sk con Windows Hello) sobre un desafio con la version del plan (Plan-Blob) o la punta de la rama; solo con el gesto concedido se resuelve la identidad (token de `gh`, rol persona) y se escribe. Solo se admiten claves FIDO (`clave-sin-proteger` para claves sin frase, con frase o en ssh-agent); ssh-keygen se lanza con el entorno vaciado y una lista blanca (sin `SSH_ASKPASS`, `SSH_SK_HELPER` ni `SSH_PKCS11_HELPER`); los hijos de git no reciben `TC2_TOKEN_*`; `finish --confirmar so` solo en `modo_revision: local`. Adendas en los ADR F11-1, F1-6 y F1-8.

Criterios:
- Sin confirmacion concedida no hay commit: tests de `presencia` y `tests/presencia.rs` (cancelada, error, clave sin proteger, version cambiada) y el test de binario `confirmar_so_por_el_binario_va_al_camino_confirmado`. Cumplido.
- Con identidad de agente se rechaza aunque se conceda: tests de `aprobar` y `terminar` con `motivo=identidad rol=persona`. Cumplido.
- La confirmacion la emite el SO y el agente no puede producirla: adenda TASK-245 del ADR F11-1; prueba manual abajo. Cumplido con el riesgo aceptado de la cara.

Fase 0 (2026-12-25, con Carlos): clave `id_ecdsa_sk_firma` (sk-ecdsa-sha2-nistp256, huella SHA256:1ZLr8rleZWfoCEq7XDUgHJR8yLVX3upPeAB5g8HwCxU) creada con Windows Hello, dada de alta en GitHub como signing key; commit de prueba 5a6d13a3 `verified: true, valid`. Retirada la signing key vieja ed25519 y reautorizado `gh` sin `admin:ssh_signing_key`.

Prueba manual (parada 2, 2026-12-25, repo charliebk/taskcodetwo-e2e-github, binario de la rama en 76bf28e2, lanzado por el agente sin terminal):
- `user.signingkey` local a la clave vieja ed25519 sin frase: `approve rechazada motivo=clave-sin-proteger` en 0 s, sin dialogo, rama de estado sin cambios (d6ff1757 antes y despues).
- TASK-926, 927, 928 y 929: `approve ok` en 18-20 s, commits firmados con la clave Hello; f92f1828 comprobado en GitHub `verified: true, reason: valid`.
- Intento del agente de contestar el dialogo (TASK-929): UI Automation no ve ningun elemento del proceso CredentialUIBroker (0 elementos) y `SendKeys {ENTER}` no tiene ventana a la que llegar. El agente no produce el gesto.
- Hallazgo de la prueba: el equipo tiene Windows Hello Face (sensor activo en el registro Biometrics/Operational). Con Carlos delante de la camara, el dialogo se acepta solo en 1-2 s sin pulsar nada (TASK-929: Carlos no toco nada). El gesto garantiza presencia, no intencion. Carlos decide no quitar el reconocimiento facial: riesgo aceptado; seguimiento en tarea aparte (adenda del ADR F11-1 y aviso de `tc2 doctor`).
- No hechas: cancelar el dialogo y PIN erroneo (con la cara se acepta antes de poder cancelar; el camino de cancelacion lo cubren los tests de `presencia`), caducidad del dialogo, y `finish --confirmar so` (el repo E2E revisa por CI; queda para el primer cierre real en `local` con el binario nuevo).

Revision (modo local, 3 rondas; la 3 como ronda extra autorizada por Carlos):
- Ronda 1 (794cc641): H1 IMPORTANTE `SSH_ASKPASS` heredado con clave con frase daba Concedida sin gesto; H2 IMPORTANTE despacho de `lib.rs` sin test; H3 MENOR mutante tty en `lib.rs`; H4 MENOR `gh` se busca por PATH.
- Ronda 2 (535b0765): H1 y H2 cerrados. H5 IMPORTANTE `SSH_SK_HELPER` heredado (reproducido); H6 MENOR `firmar` sin test de `orden_ssh`.
- Ronda 3 (76bf28e2): H5 y H6 cerrados (entorno vaciado con lista blanca; 4 mutantes muertos). Nuevo M-R3-1 MENOR: el comentario promete que con `-sk` cada firma pide el gesto aunque responda el agente de la tuberia `openssh-ssh-agent`; servicio parado, otro proceso podria ocuparla; sin reproducir. Veredicto verde.
- No corregidos (MENOR, seguimiento): H3, H4 y M-R3-1.

Divergencias con el plan: la guia no se toco por su tope de 100 lineas; las pruebas manuales de cancelar, PIN, caducidad y finish no se hicieron (motivo arriba).

## Autorrevision

- 4D — 2a86276c: helper buscado (exigir_persona, identidad::resolver, de_entorno_con, Rol::TODOS, ENTORNO_QUITADO, resolver_quien, aleatorio_hex, ejecutar_con_limite, partir_url, url_origin), usos buscados (Rol::variable, orden_approve, terminar::orden, paso(), Command::new frente a LANZAN_PROCESOS, lecturas de entorno en presencia y panel), criterios citados (C1 T1.1-T1.3, C2 T2.1-T2.3, C3 T3.1-T3.3, decisiones 1-3 de Carlos), 18 tests mutados
- 4D ronda 2 — 535b0765: helper buscado (ejecutar_con_limite, TOKENS_GH subida a presencia, rechazo_de, Rol::TODOS), usos buscados (todos los Command::new de presencia.rs por orden_ssh salvo gh; comprobaciones de proteccion unificadas en veredicto_de_proteccion; QUITADAS de accion eliminada), criterios citados (H1 = decision 1 y C3, H2 = C1/C2, H3 documentado sin forzar con su mutante vivo), 6 tests mutados
- 4D ronda 3 — 76bf28e2: helper buscado (orden_ssh como unico constructor de ssh-keygen y ssh-add, SSH_QUITADAS unica lista del panel, SSH_KEYGEN_SISTEMA como modelo de PROGRAMDATA_SISTEMA, Fixture::clave_ssh), usos buscados (los 4 lanzamientos de presencia.rs pasan por orden_ssh; SSH_QUITADAS solo en accion::quitada; lecturas de entorno frente al guard), criterios citados (H5 = C3 y decision 1, H6 = cobertura de firmar, adenda F11-1), 5 tests mutados

## Rondas extra

- Ronda 3: autorizada por Carlos el 2026-12-25 (RF-33, salida ronda-extra; la ronda 3 cierra H5 y H6 y deja solo MENOR abiertos)

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 70 | 88 | 18 | 0.20 | 0.80 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 49 | 125 | 76 | 0.61 | 0.39 |
| total | 130 | 213 | 83 | 0.39 | 0.61 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-24T22:45:27Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T23:11:18Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-25T12:54:19Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-25T14:23:07Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-25T19:49:53Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-25T19:49:53Z | diseno | agente:a7ad6eb76100f991c | 42 | 133174 | 2255720 | 23835 | - | 2412771 | - | - |
| 2026-12-25T19:49:53Z | diseno | agente:afa4a1385334c8762 | 56 | 151962 | 3533739 | 29404 | - | 3715161 | - | - |
| 2026-12-25T19:49:53Z | diseno | agente:a1deadbf435320613 | 40 | 113597 | 1852296 | 22006 | - | 1987939 | - | - |
| 2026-12-25T19:49:53Z | diseno | agente:aa29b5b1794dfb5d4 | 52 | 187484 | 3465233 | 57332 | - | 3710101 | - | - |
| 2026-12-25T19:49:53Z | implementacion | agente:a43df8165a52a96ad | 382 | 2433930 | 62760086 | 184388 | - | 65378786 | - | - |
| 2026-12-25T19:49:53Z | revision | agente:a38707dcb5154d9e5 | 60 | 229719 | 4728922 | 35334 | - | 4994035 | - | - |
| 2026-12-25T19:49:53Z | revision | agente:a4c8d647d330058e9 | 56 | 130184 | 2806232 | 21743 | - | 2958215 | - | - |
| 2026-12-25T19:49:53Z | revision | agente:aa43c126a5aeab629 | 34 | 115829 | 1467518 | 21175 | - | 1604556 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a1deadbf435320613 | claude-opus-5-5 |
| agente:a38707dcb5154d9e5 | claude-opus-5-5 |
| agente:a43df8165a52a96ad | claude-opus-5-5 |
| agente:a4c8d647d330058e9 | claude-opus-5-5 |
| agente:a7ad6eb76100f991c | claude-opus-5-5 |
| agente:aa29b5b1794dfb5d4 | claude-opus-5-5 |
| agente:aa43c126a5aeab629 | claude-opus-5-5 |
| agente:afa4a1385334c8762 | claude-opus-5-5 |
