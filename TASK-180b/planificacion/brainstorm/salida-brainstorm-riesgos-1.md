## Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno
- **La puerta de hotfix se puede falsificar.** El paso que lee `revision-ia` acepta cualquier check-run con ese nombre en `success`. Una rama del propio repo anade un workflow `on: pull_request` que hace `POST check-runs name=revision-ia conclusion=success` con su GITHUB_TOKEN, y `carril` sale en verde sin revision. Mitigacion: contar solo el check-run cuyo `app.id` sea `plataforma.revisor_id`; con `revisor_id` ausente o 0, rojo. Precedente: `puertas.rs:245-247` (`CHECKS_DEL_REVISOR`) y `ModeloPuertas.checks` (`plataforma/mod.rs:99`).
- **La aprobacion del plan se puede falsificar.** Si `carril` se fia de `plan_aprobado: true` en `taskcodetwo/tareas`, quien tenga push a esa rama lo pone a `true`. Mitigacion: exigir el commit de `approve` firmado, con `Firma::cuenta_como_aprobacion` (`plataforma/mod.rs:124`) contra las personas de `origin/develop` (`identidad.rs:352`), y `Plan-Blob` igual al `plan-final.md` actual.
- **Un run viejo publica el ultimo y gana.** `publicar` hace `POST` cada vez (`carril.yml:215`); un run A lento en verde puede publicar despues de un run B en rojo del mismo SHA. Mitigacion: `concurrency` por `head-sha` que cancele el run en curso, y releer el ultimo `revision-ia` (por `completed_at`) justo antes de publicar.
- **El verde se queda viejo.** Quitar la aprobacion, replanificar o cambiar el carril en la rama de estado sin commit nuevo en el PR deja `carril` en verde. Declararlo como limite o relanzar `carril` (decide arquitectura).
- **Hotfix bloqueado para siempre.** Sin la App del revisor `revision-ia` sale sin publicar (`revision-ia.yml:728-730`); con la cuota agotada sale `failure`; un PR desde fork no relanza. Mitigacion: motivo literal («sin check revision-ia de la App <id>») y una via de escape documentada que no toque ajustes de GitHub.
- **Riesgo alto con una sola persona.** El objetivo pide minimo 2 personas (D6a), que exige `pull-requests: read`, que el lint no admite. Mitigacion: implementar D6a o rojo explicito «D6a sin imponer»; nunca verde silencioso.
- **Choque con TASK-205.** Las dos tocan `carril.yml`, `docs/ci/carril.md` y el llamador; la 205 cambia `pull_request_target` por `pull_request` + `workflow_run`.

## Estados intermedios y fallos parciales
- `publicar` con `if: always()` da `failure` si `calcular` muere (`carril.yml:209-213`): falla cerrado; ningun paso nuevo puede usar `|| true` (como la l. 136) para leer firma o check.
- Fallo de API al leer firma o check: rojo «no se pudo comprobar», distinto de «falta la aprobacion».
- Cadena `verificacion` → `revision-ia` → `carril` por `workflow_run`: posible limite de 3 niveles [supuesto].
- Ramas con sufijo de letra: `carril.yml:151` acepta `task-NNN[a-z]`, `revision-ia.yml:328,365` no (verificado).

## Compatibilidad hacia atras
- Consumen el workflow el repo E2E y la guia `docs/ci/carril.md`; los llamadores fijan un SHA.
- Al subir el SHA, PR abiertos de funcionalidad, riesgo alto o hotfix en verde pasan a rojo; tareas aprobadas con la 0.16, sin `approve` firmado ni `Plan-Blob`, quedan en rojo para siempre (decide dominio).
- Una aprobacion de hito firma varios `Plan-Blob` en un commit (`plan/aprobar.rs:375`).
- `tc2 init --aplicar-puertas` exige `carril` con origen 15368 (`puertas.rs:243`).

## Vuelta atras
- Reversible fijando de nuevo el SHA anterior del reutilizable.
- Ampliar el lint de lista blanca (`xtask/src/workflows.rs`, perfil `carril`) para `pull-requests: read` o `workflow_run`: solo para ese perfil.
- Punto sin retorno que no se cruza ahora: borrar la politica 33943 o cambiar rulesets en GitHub (via de TASK-205); la persona esta de viaje.

## El riesgo que mas preocupa
- Que las puertas lean el que y no el quien: un `revision-ia` verde sin comprobar su `app.id`, o un `plan_aprobado: true` sin `approve` firmado y `Plan-Blob` vigente, convierten `carril` en un sello que cualquiera con push pone en verde. Los tres criterios no lo detectan; hacen falta casos con check de origen equivocado y aprobacion sin firma.
- Suposiciones no verificadas: limite de 3 niveles de `workflow_run`; que `Firma` se obtenga desde CI con `contents: read` (`plataforma/github.rs`); que el unico consumidor externo sea el repo E2E.
