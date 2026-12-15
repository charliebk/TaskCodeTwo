# Salida — brainstorm arquitectura (ronda 1), TASK-196b

## Enfoque

No se toca produccion. Falta poner a punto el repo E2E y ejecutar el lote: reponer en `main` de charliebk/taskcodetwo-e2e-github los dos llamadores (`verificacion` y `revision-ia`) fijados al SHA de develop con 196a, y una prueba E2E `#[ignore]` que lanza `tc2 lote` real con 2 tareas triviales y obedece sus lineas hasta `lote/<n>`. Es la misma pieza que TASK-091 (091-2) dejo pedida: se construye una vez y sirve a las dos.

## Piezas y limites

- Llamador `revision-ia` en `main` del E2E: el de la guia (docs/ci/revision-ia.md:132-156), `@<sha>` de develop con 196a, `checks: read`, `secrets: inherit`. Hay que reponerlo porque TASK-049 retiro los workflows de `main` y `develop`.
- Llamador `verificacion` en `main` del E2E (F5-1/F5-2) con el mismo SHA; su `pull_request` incluye la base `lote/**` (TASK-086 lo dejo sin verificar; sin check el lote espera).
- `.taskcode/config.yml` y `tareas/` en `develop` del E2E: `plataforma.revisor_id: 5846307` y 2 tareas de un carril sin plan (como `fix` en `lote_de_cinco_termina_con_un_pr`), para que `tc2 lote` no necesite el `approve` de la persona.
- Prueba `lote_real_contra_github` en crates/tc2/tests/plataforma_e2e.rs; reutiliza `Arnes`, `Limpieza`, `agente_app`, `arnes_e2e::{Cliente,sufijo,ver}`, `agente_git::clonar`, `comun::hasta_no_agotada`. No reutiliza el `Bucle` de tests/lote.rs (atado a los dobles); copia su forma (obedecer `etapa`/`accion`/`delegar`).
- Implementacion «del agente» dentro de la prueba: un commit determinista por tarea, sin modelo (decision de TASK-091, «script en vez de agente»). La unica cuota es `claude -p` en el runner: 2 tareas × revisoras.
- Evidencia en `## Resultado` con el formato de TASK-049 C2 (ids de runs, `app.id` del check, resumen con `revisoras=`, `estado ok`) y `git log --first-parent origin/lote/<n>` con 2 trailers `Tarea:`.

## Orden de construccion

1. Fijar el SHA de develop en GitHub con `claude -p` en revision-ia.yml; subir los dos llamadores a `main` del E2E con el token de la persona (`TC2_E2E_TOKEN=$(gh auth token)`, como en TASK-049), porque la App 5832411 casi seguro no tiene permiso `workflows`.
2. Preparar `develop` del E2E: config con `revisor_id` y 2 tareas en un carril admitido en lote; comprobar los secretos del entorno (solo lectura).
3. Humo con 1 PR suelto contra `develop` para ver `revision-ia` `success` de la App 5846307 antes del lote.
4. Escribir y ejecutar `lote_real_contra_github` sin `TC2_TOKEN_PERSONA`: agente = App 5832411, `lote/<n>` creada por `tc2 lote`, 2 integraciones.
5. Evidencia en el Resultado; limpiar lote, PR y ramas. Los llamadores se quedan en `main` del E2E para TASK-091 (decide Carlos).

## Alternativa descartada

- `/auto lote` con subagentes reales: gasta cuota en implementar tareas que el criterio no mide y no es repetible.
- Reutilizar `revision_ia_publica_el_veredicto_y_review_lo_lee` (plataforma_e2e.rs:773): publica el check directamente y se salta el workflow con `claude -p`.

## Desacuerdos previstos

- Con testing: prueba `#[ignore]` frente a guion manual; prueba, porque 091 la necesita.
- Con riesgos: dejar los llamadores en `main` del E2E (base de 091); si se pide retirarlos, decide Carlos.
- Con riesgos: el token de la persona solo para preparar, nunca en la sesion del lote; integrar en `lote/<n>` lo hace la App del agente, sin merge a `develop`.

## Suposiciones no verificadas

- `revision-ia.yml` funciona con `base=lote/<n>` (jobs `preparar` y `publicar`).
- `tc2 lote` y `tc2 review` leen el origen del check en `plataforma.revisor_id` de la base del lote (lineas 277 y 342 citadas en 196a).
- La App 5832411 no tiene permiso `workflows`.
- El llamador `verificacion` del E2E admite `lote/**`.
- Hay un carril sin plan admitido en lote con la config por defecto (`carril::politica`).
