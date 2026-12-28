# Revision IA de TASK-274 (PR 48, commit 7bc5d3942b8279266cb0a9fd3f86fbefa5fe8196)

Veredicto: **verde** (conclusion success). Ronda 2: 0 nuevos, 0 persisten, 6 cerrados. Abiertos: 0 CRITICO, 0 IMPORTANTE, 0 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 1 | cerrado | I1 | IMPORTANTE | puerta-seguridad | crates/tc2/src/doctor/personas.rs | 148 | borde | Un patron de exclusion de GitLab \(\`\!ruta\`\) se compila como glob literal que nunca casa y se ignora; la ruta excluida conserva los duenos de la regla anterior y doctor da \`ok\` cuando en GitLab queda sin dueno, contra la promesa documentada de 'nunca un ok falso'. Deberia tratarse como patron-no-valido. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | I2 | IMPORTANTE | correccion | crates/tc2/src/doctor/personas.rs | 204 | reproduccion | La busqueda de login sin distinguir mayusculas copia la de \`Personas::por\_login\` \(plataforma/personas.rs:307\) en vez de reutilizarla: \`lista.por\_login\(l\).is\_some\_and\(Persona::es\_responsable\)\`. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | M1 | MENOR | correccion | crates/tc2/src/doctor/personas.rs | 137 | borde | Las cabeceras de seccion de GitLab tambien se aplican en .github/CODEOWNERS, donde GitHub no tiene secciones: una regla sin duenos hereda los de la cabecera y sale ok aunque en GitHub la ruta quede sin dueno. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | M2 | MENOR | fidelidad-evidencia | crates/tc2/src/doctor/personas.rs | 136 | mutante | Ningun test fija que se quite el BOM inicial; sin el, la primera regla deja de anclarse y de casar. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | M3 | MENOR | fidelidad-evidencia | crates/tc2/src/doctor/personas.rs | 246 | mutante | El desempate documentado \('el primero entre iguales'\) no lo fija ningun test: con \`\<=\` gana el ultimo fichero y todo sigue en verde. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | M4 | MENOR | correccion | crates/tc2/src/doctor/personas.rs | 194 | borde | Los roles de GitLab \(\`\@\@maintainer\`\) se toman como el login \`\@maintainer\` y se informan como no responsables en vez de no verificables. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
