## Modos de fallo, ordenados por gravedad
Evidencia leída: `crates/tc2/src/revision/mod.rs` (doc de la línea, l.44-50), `plataforma/operaciones.rs` l.86-120 (`abrir_pr` devuelve solo `pr=<n>`), `auto/mod.rs` l.429 (lee `pr` de la línea), `grep` de `TC2_TOKEN_PERSONA` en catálogo i18n y tests. No se ha ejecutado nada.
1. **Filtrar una credencial en la URL del PR.** Si se construye la URL partiendo de `origin` (`git::estado::url_origin`, revision/mod.rs l.458) y esa URL lleva `https://usuario:token@host/...` o es SSH `git@host:org/repo.git`, la URL impresa acaba en logs, en la salida de `review` y en el informe. Hipótesis no comprobada. Mitigación: construir la URL desde host y ruta saneados (sin userinfo), nunca copiarla tal cual.
2. **URL mal formada en una de las dos plataformas.** El adaptador solo devuelve el número; componerla a mano falla con `/pull/N` frente a `/-/merge_requests/N`, sufijo `.git`, GitHub Enterprise o GitLab con subruta o subgrupos, puerto SSH. Mitigación: pedir la URL a la API (`html_url` o `web_url`) o validar con test en ambos adaptadores.
3. **Romper el parseo de la línea `review ok ...`.** `auto` lee claves concretas (`pr`, `revision-ia`, `hallazgos`, `ronda`, `sha`) y el formato es contrato. Mitigación: clave nueva `url=` al final, sin tocar las existentes, y comprobar `--json`.
4. **La ayuda promete algo falso.** `tc2 ayuda identidad` o `tc2 ayuda plan` deben decir que `TC2_TOKEN_PERSONA` se exporta en el terminal de la persona, no en el del agente (CLAUDE.md §2, RR-04); un texto erróneo empuja a pegar el token en la sesión del agente. Mitigación: una sola fuente y la frase «en tu terminal, fuera del agente».
5. **Ayuda en un solo idioma.** Comprobar `es` y `en` en `catalogo/identidad.rs` y `catalogo/plan.rs`.
6. **Tests de texto literal.** `tests/referencia.rs` compara contra `docs/referencia.md`: actualizar ayuda, doc y snapshots juntos.

## Estados intermedios y fallos parciales
- `review` hace push, abre el PR y pasa a `en-revision` (l.17-19). Si la consulta de la URL falla tras abrir el PR, no debe volver `error` ni deshacer nada: la línea sale con `pr=N` y sin `url=`, o con aviso.
- Repetir `review` (`sin-cambios`) debe dar la misma URL.
- La URL debe salir también por la rama `YaExiste`/`sin_cambios` (l.99-102 y 111-112), que hoy emite solo `pr`.

## Compatibilidad hacia atrás
- Revisar los consumidores de la línea de `review`: `auto/mod.rs`, el tablero, los tests de `lote`; buscar el parseo, no solo `pr=`.
- Con `--json` el campo nuevo es aditivo; los informes ya guardados no se reescriben.
- Si se toca el trait `Plataforma`, se tocan GitHub, GitLab y los dobles de test (un `impl` olvidado rompe la compilación; los fakes de `tests/plataforma*.rs` pueden quedar sin migrar).

## Vuelta atrás
Reversible con `git revert`; sin estado persistente nuevo. Solo sobreviven las URLs ya impresas si ocurriera el riesgo 1.

## El riesgo que más me preocupa
El 1: una URL impresa con credenciales de `origin` es el único daño irreversible.

Suposiciones no verificadas: que `origin` puede llevar credenciales o ser SSH, que el adaptador no expone hoy `html_url` o `web_url`, y que nadie fuera de `auto` parsea la línea de `review`.
