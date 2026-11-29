#!/bin/sh
# Release de ensayo en 127.0.0.1 (TASK-167, 4D-88): el unico montaje, para el
# job `instaladores-ensayo` de release.yml y para probar-actualizar.sh.
# Biblioteca POSIX sh: se carga con `. .github/scripts/release-ensayo.sh` y
# cada funcion falla con `ensayo: ROJO: ...` y `exit 1`.
#
# - ensayo_montar <origen> <destino>: la release de un build (`tc2-*` con sus
#   `.sha256`) como se publica: los binarios, sin `.sha256`, y SHA256SUMS.
# - ensayo_malo <release> <destino>: la misma release con el primer caracter
#   de cada hash de SHA256SUMS cambiado; falla si sale igual que la buena.
# - ensayo_servir <dir> <puerto> <ruta-de-espera>: sirve <dir> en
#   http://127.0.0.1:<puerto> en segundo plano, y ademas /a-http/<resto>
#   responde 302 a http://127.0.0.1:<puerto>/<resto> (una redireccion que no
#   es a https). Espera hasta 30 s a que <ruta-de-espera> responda y falla si
#   no. Deja el pid del servidor en ENSAYO_SERVIDOR.

ensayo_rojo() {
  echo "ensayo: ROJO: $1" >&2
  exit 1
}

ensayo_montar() {
  mkdir -p "$2" || ensayo_rojo "no se pudo crear $2"
  cp "$1"/tc2-* "$2/" || ensayo_rojo "no hay tc2-* en $1"
  rm -f "$2"/*.sha256
  cat "$1"/*.sha256 >"$2/SHA256SUMS" || ensayo_rojo "no hay .sha256 en $1"
}

ensayo_malo() {
  mkdir -p "$2" || ensayo_rojo "no se pudo crear $2"
  cp "$1"/tc2-* "$2/" || ensayo_rojo "no hay tc2-* en $1"
  awk '{ c = substr($1, 1, 1); print (c == "0" ? "1" : "0") substr($1, 2) "  " $2 }' \
    "$1/SHA256SUMS" >"$2/SHA256SUMS" || ensayo_rojo "no se pudo leer $1/SHA256SUMS"
  ! cmp -s "$1/SHA256SUMS" "$2/SHA256SUMS" || ensayo_rojo "el SHA256SUMS alterado es igual al bueno"
}

ensayo_servir() {
  ensayo_py=python
  command -v python >/dev/null 2>&1 || ensayo_py=python3
  "$ensayo_py" - "$1" "$2" >/dev/null 2>&1 <<'PY' &
import functools
import http.server
import sys

directorio, puerto = sys.argv[1], int(sys.argv[2])
PREFIJO = "/a-http/"


class Manejador(http.server.SimpleHTTPRequestHandler):
    def redirige(self):
        if not self.path.startswith(PREFIJO):
            return False
        self.send_response(302)
        destino = "http://127.0.0.1:%d/%s" % (puerto, self.path[len(PREFIJO):])
        self.send_header("Location", destino)
        self.send_header("Content-Length", "0")
        self.end_headers()
        return True

    def do_GET(self):
        if not self.redirige():
            super().do_GET()

    def do_HEAD(self):
        if not self.redirige():
            super().do_HEAD()


manejador = functools.partial(Manejador, directory=directorio)
http.server.ThreadingHTTPServer(("127.0.0.1", puerto), manejador).serve_forever()
PY
  ENSAYO_SERVIDOR=$!
  for _ in $(seq 1 30); do
    if curl -fsS -o /dev/null "http://127.0.0.1:$2/$3"; then
      return 0
    fi
    sleep 1
  done
  kill "$ENSAYO_SERVIDOR" 2>/dev/null || true
  ensayo_rojo "el servidor de 127.0.0.1:$2 no sirve /$3 tras 30 s"
}
