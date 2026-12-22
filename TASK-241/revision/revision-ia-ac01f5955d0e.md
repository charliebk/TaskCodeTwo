# Revision IA de TASK-241 (PR 23, commit ac01f5955d0e4458297bc2407845e7969fecff5f)

Veredicto: **rojo** (conclusion failure). Ronda 1: 4 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 2 IMPORTANTE, 2 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| code-quality-reviewer | 1 | abierto | I1 | IMPORTANTE | fidelidad-evidencia | crates/tc2/src/panel/web.rs | 95 | reproduccion | El test de C1 busca 'Dashboard' y 'Planificación' en app.js, pero esas cadenas vienen de i18n.js: si se quita la pestaña de App.vue y se regenera el dist, los tests siguen en verde, contra lo que exige el plan. |
| code-quality-reviewer | 1 | abierto | I2 | IMPORTANTE | fidelidad-evidencia | crates/tc2/src/panel/web.rs | 84 | reproduccion | Ningun test compara los ficheros de web/dist con RECURSOS: un fichero del dist fuera de la tabla \(p. ej. un chunk app-\[name\].js de vite\) deja todo en verde y el panel le daria 404, aunque el plan pide que C2 se ponga rojo en ese caso. |
| code-quality-reviewer | 1 | abierto | M1 | MENOR | puerta-seguridad | crates/tc2/src/panel/web.rs | 42 | borde | carga\_externa no recorta '\(' tras 'import', asi que un import dinamico a un CDN no se detecta. La CSP lo bloquea igualmente, pero el control previo al embebido queda incompleto. |
| code-quality-reviewer | 1 | abierto | M2 | MENOR | correccion | crates/tc2/web/src/App.vue | 52 | borde | Las pestanas role=tab no tienen aria-controls ni tabindex gestionado y los tabpanel no tienen aria-labelledby, asi que un lector de pantalla no asocia pestana y panel. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: I1
