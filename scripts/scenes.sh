#!/usr/bin/env bash
# Renderiza as ilustrações originais do Limiar: cenas 3D descritas em scenes.glsl, sem imagem de terceiros.
# Roda fora do Docker, num Chrome sem janela, porque precisa da placa de vídeo. Uso: scripts/scenes.sh [cena] [escala]
set -euo pipefail
cd "$(dirname "$0")/.."
out=${OUT:-src/assets/scenes} scale=${2:-1}
mkdir -p "$out"; tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

render() { # nome cena largura altura
  local w h; w=$(awk "BEGIN{print int($3*$scale)}"); h=$(awk "BEGIN{print int($4*$scale)}")
  cat >"$tmp/$1.html" <<HTML
<canvas id=c width=$w height=$h></canvas><pre id=out></pre><script type=x id=glsl>#version 300 es
#define SCENE $2
#define AA ${AA:-2}
$(cat scripts/scenes.glsl)</script><script>
const c = document.getElementById('c'), gl = c.getContext('webgl2', { preserveDrawingBuffer: true }), program = gl.createProgram(), out = document.getElementById('out')
const shader = (type, source) => { const s = gl.createShader(type); gl.shaderSource(s, source); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) out.textContent = 'ERRO ' + gl.getShaderInfoLog(s); gl.attachShader(program, s) }
shader(gl.VERTEX_SHADER, '#version 300 es\nin vec2 p; void main() { gl_Position = vec4(p, 0, 1); }')
shader(gl.FRAGMENT_SHADER, document.getElementById('glsl').textContent)
gl.linkProgram(program); gl.useProgram(program)
gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0)
gl.uniform2f(gl.getUniformLocation(program, 'size'), $w, $h); gl.enable(gl.SCISSOR_TEST)
// Em pedaços, para a placa não derrubar um desenho demorado.
const pixel = new Uint8Array(4)
for (let y = 0; y < $h; y += 90) for (let x = 0; x < $w; x += 160) { gl.scissor(x, y, 160, 90); gl.drawArrays(gl.TRIANGLES, 0, 3); gl.readPixels(x, y, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel) }
if (!out.textContent) out.textContent = gl.isContextLost() ? 'ERRO contexto perdido' : c.toDataURL('image/webp', .84)
</script>
HTML
  "${CHROME:-google-chrome}" --headless=new --user-data-dir="$tmp/profile" --no-first-run --use-angle=gl --ignore-gpu-blocklist --dump-dom "file://$tmp/$1.html" 2>/dev/null >"$tmp/$1.out"
  if grep '<pre id="out">ERRO' "$tmp/$1.out" >&2; then return 1; fi
  grep -oP '(?<=data:image/webp;base64,)[^<]+' "$tmp/$1.out" | base64 -d >"$out/$1.webp"
  echo "$1 ${w}x$h $(($(stat -c %s "$out/$1.webp") / 1024)) KB"
}
i=0
for name in portal arena relicario vale; do
  if [ -z "${1:-}" ] || [ "$1" = "$name" ]; then
    render $name $i 1600 900
    [ $name = vale ] || render $name-card $i 420 560
  fi
  i=$((i + 1))
done
