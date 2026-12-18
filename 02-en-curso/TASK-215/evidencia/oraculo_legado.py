"""Oraculo independiente del criterio 2 de TASK-215.

Uso: python -I oraculo_legado.py <repo> <commit>

Compara <commit>^1 con <commit> con `git diff -U0 --no-textconv --no-ext-diff`
sobre '*/tarea.md' y comprueba, por fichero:
  - cero lineas '-' y cada hunk es insercion pura (@@ -a,0 +c,d @@);
  - cada '+' es 'legado:' o una linea sangrada (espacio o tab);
  - en el blob nuevo, las lineas insertadas caen dentro del bloque 'legado:'
    del frontmatter (cabecera 'legado:' + lineas sangradas que la siguen,
    antes del '---' de cierre).
Ademas lista los ficheros que cambian fuera de '*/tarea.md' (deben ser 0).
No reutiliza nada de tc2.
"""
import re
import subprocess
import sys

repo, commit = sys.argv[1], sys.argv[2]


def git(*args, inp=None):
    r = subprocess.run(["git", "-C", repo, *args], input=inp, capture_output=True, check=True)
    return r.stdout


padre = git("rev-parse", commit + "^1").decode().strip()
nuevo = git("rev-parse", commit).decode().strip()
todos = git("diff", "--name-only", "--no-renames", padre, nuevo).decode().splitlines()
fuera = [p for p in todos if not re.fullmatch(r"[^/]+/tarea\.md", p)]

diff = git("diff", "-U0", "--no-textconv", "--no-ext-diff", "--no-color", "--no-renames",
           padre, nuevo, "--", "*/tarea.md").decode("utf-8")

ficheros = {}  # ruta -> {"menos": n, "mas": [lineas], "hunks": [(a,b,c,d)]}
actual = None
for linea in diff.split("\n"):
    if linea.startswith("diff --git "):
        actual = None
    elif linea.startswith("+++ "):
        ruta = linea[4:]
        ruta = ruta[2:] if ruta.startswith("b/") else ruta
        actual = ficheros.setdefault(ruta, {"menos": 0, "mas": [], "hunks": []})
    elif linea.startswith("--- "):
        pass
    elif linea.startswith("@@") and actual is not None:
        m = re.match(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", linea)
        a, b, c, d = (int(m.group(1)), int(m.group(2) or 1), int(m.group(3)), int(m.group(4) or 1))
        actual["hunks"].append((a, b, c, d))
    elif linea.startswith("-") and actual is not None:
        actual["menos"] += 1
    elif linea.startswith("+") and actual is not None:
        actual["mas"].append(linea[1:].rstrip("\r"))

# Blobs nuevos en lote.
rutas = sorted(ficheros)
peticion = "".join(f"{nuevo}:{r}\n" for r in rutas).encode()
salida = git("cat-file", "--batch", inp=peticion)
blobs, i = {}, 0
for r in rutas:
    fin = salida.index(b"\n", i)
    tam = int(salida[i:fin].split()[2])
    blobs[r] = salida[fin + 1: fin + 1 + tam].decode("utf-8")
    i = fin + 1 + tam + 1


def bloque_legado(texto):
    """(primera, ultima) lineas 1-based del bloque legado: del frontmatter."""
    lineas = texto.split("\n")
    if not lineas or lineas[0].rstrip("\r") != "---":
        return None
    ini = None
    for n, l in enumerate(lineas[1:], start=2):
        l = l.rstrip("\r")
        if l == "---":
            return (ini, n - 1) if ini else None
        if ini is None:
            if l.startswith("legado:"):
                ini = n
        elif not (l.startswith(" ") or l.startswith("\t")):
            return (ini, n - 1)
    return None


malos, lineas_mas, lineas_menos = [], 0, 0
for r in rutas:
    f = ficheros[r]
    lineas_mas += len(f["mas"])
    lineas_menos += f["menos"]
    motivo = []
    if f["menos"]:
        motivo.append(f"{f['menos']} lineas -")
    for l in f["mas"]:
        if not (l == "legado:" or l.startswith(" ") or l.startswith("\t")):
            motivo.append(f"+ fuera de bloque: {l!r}")
    rango = bloque_legado(blobs[r])
    if rango is None:
        motivo.append("sin bloque legado: en el frontmatter nuevo")
    for (a, b, c, d) in f["hunks"]:
        if b != 0:
            motivo.append(f"hunk no es insercion pura: -{a},{b}")
        if rango and not (rango[0] <= c and c + d - 1 <= rango[1]):
            motivo.append(f"hunk +{c},{d} fuera del bloque {rango}")
    if motivo:
        malos.append((r, motivo))

print(f"padre={padre}")
print(f"commit={nuevo}")
print(f"ficheros-cambiados-total={len(todos)}")
print(f"ficheros-fuera-de-tarea.md={len(fuera)}")
for p in fuera[:20]:
    print(f"  fuera: {p}")
print(f"tarea.md-cambiados={len(rutas)}")
print(f"lineas-menos={lineas_menos}")
print(f"lineas-mas={lineas_mas}")
print(f"lineas-mas-legado:={sum(l == 'legado:' for f in ficheros.values() for l in f['mas'])}")
print(f"ficheros-que-no-cumplen={len(malos)}")
for r, m in malos[:20]:
    print(f"  NO: {r}: {'; '.join(m[:5])}")
ok = not malos and not fuera and lineas_menos == 0
print("VEREDICTO=" + ("OK solo legado" if ok else "FALLA"))
sys.exit(0 if ok else 1)
