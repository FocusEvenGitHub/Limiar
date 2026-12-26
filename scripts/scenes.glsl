// Cenas originais do Limiar, por ray marching. SCENE: 0 portal, 1 arena, 2 relicário, 3 vale.
precision highp float;
uniform vec2 size;
out vec4 tint;

const vec3 EMBER = vec3(1., .24, .09), AMBER = vec3(1., .50, .13), VIOLET = vec3(.40, .30, 1.), PLUM = vec3(.34, .17, .40);

float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + 1.), f.x), f.y);
}
float fbm(vec2 p, int n) {
  float s = 0., a = .5;
  for (int i = 0; i < n; i++) { s += a * noise(p); p = mat2(1.6, 1.2, -1.2, 1.6) * p + 7.1; a *= .5; }
  return s;
}
mat2 turn(float a) { float c = cos(a), s = sin(a); return mat2(c, -s, s, c); }
float box(vec3 p, vec3 b) { vec3 q = abs(p) - b; return length(max(q, 0.)) + min(max(q.x, max(q.y, q.z)), 0.); }
float octa(vec3 p, float s) { p = abs(p); return (p.x + p.y + p.z - s) * .577; }
float cone(vec3 p, float r, float h) { vec2 q = vec2(length(p.xz), p.y); return max(dot(q, normalize(vec2(h, r))) - r * h / length(vec2(h, r)), -p.y); }

// Quem atravessa o limiar: capa, ombros e capuz.
float traveler(vec3 p) {
  float cape = cone(p, .42 + .05 * sin(atan(p.z, p.x) * 7.), 1.9);
  float hood = length((p - vec3(0, 1.52, 0)) * vec3(1., .85, 1.)) - .2;
  return min(cape, hood) * .8;
}

struct Hit { float d; float m; }; // m: 0 rocha, 1 pedra lavrada, 2 brasa, 3 violeta, 4 figura, 5 metal
Hit add(Hit a, float d, float m) { if (d < a.d) a = Hit(d, m); return a; }

#if SCENE == 0
float ground(vec2 p) {
  float path = smoothstep(1.8, 9., abs(p.x + sin(p.y * .13) * .8));
  return fbm(p * .16, 6) * 5.5 * path + path * path * abs(p.x) * .16 - 1.2 * path;
}
Hit map(vec3 p) {
  Hit h = Hit((p.y - ground(p.xz)) * .55, 0.);
  // As duas folhas do limiar, inclinadas como na abertura do aplicativo.
  for (float s = -1.; s < 2.; s += 2.) {
    vec3 q = p - vec3(s * 6.3, 11., 34.); q.xy = turn(s * -.14) * q.xy;
    float slab = box(q, vec3(3.6 - q.y * .08, 13., 1.8)) - .08;
    slab = max(slab, -box(vec3(q.x, q.y, q.z + 1.9), vec3(.12, 11.5, .35)));
    slab = max(slab, -(abs(abs(q.y - 1.) - 5.) - .07 + step(-1.6, q.z) * .4));
    h = add(h, slab * .9 + (slab < 1.5 ? fbm(q.xy * 1.3, 4) * .07 : 0.), 1.);
    h = add(h, box(vec3(q.x, q.y, q.z + 1.62), vec3(.07, 11., .12)), 2.);
  }
  // Escadaria.
  float st = clamp(floor((p.z - 22.) / .8), 0., 11.);
  h = add(h, box(p - vec3(0, st * .13 - 1.9, 22.4 + st * .8), vec3(5.2, 2.05, .42)), 1.);
  h = add(h, box(p - vec3(0, -.4, 38.), vec3(6., 2.05, 7.)), 1.);
  // Marcos no caminho.
  vec3 c = p; float id = clamp(round(c.z / 5.), 1., 4.); c.z -= id * 5.; c.x = abs(c.x) - 4.1; c.xy = turn(.09) * c.xy;
  h = add(h, box(c - vec3(0, 1., 0), vec3(.22, 1.6 + hash(vec2(id, 2.)) * .7, .22)) - .03, 1.);
  h = add(h, box(c - vec3(-.26, 1.5, 0), vec3(.025, .6, .06)), 2.);
  return add(h, traveler(p - vec3(-.5, .05, 14.)), 4.);
}
const vec3 L0 = vec3(0, 9., 36.), L1 = vec3(-16., 20., 4.);
#define C0 (EMBER * 200. + AMBER * 90.)
#define C1 (VIOLET * 120.)
#elif SCENE == 1
float ground(vec2 p) { float r = length(p - vec2(0, 20)); return smoothstep(15., 30., r) * smoothstep(8., 22., p.y) * (3. + fbm(p * .2, 5) * 8.) - .05; }
float blade(vec3 p) {
  float w = .62 * smoothstep(9.4, 5., p.y) + .05;
  float d = box(p - vec3(0, 4.8, 0), vec3(w, 4.6, .16 * w + .02));
  d = min(d, box(p - vec3(0, 9.6, 0), vec3(1.7, .16, .22)) - .05);
  d = min(d, box(p - vec3(0, 10.7, 0), vec3(.13, 1.1, .13)) - .04);
  return min(d, octa(p - vec3(0, 12.1, 0), .5));
}
Hit map(vec3 p) {
  Hit h = Hit((p.y - ground(p.xz)) * .55, 0.);
  vec3 c = p - vec3(0, 0, 20); float r = length(c.xz);
  float a = atan(c.x, c.z), n = 14., ai = round(a / 6.2832 * n);
  // Piso em anéis e degraus da arena.
  h = add(h, max(r - 11.5, abs(p.y) - .12 + .05 * step(.93, fract(r * .5)) + .04 * step(.985, fract(a / 6.2832 * 28. + .5))), 1.);
  // Colunas com estandartes; a da frente não existe, para abrir a vista.
  vec3 q = c; q.xz = turn(-ai / n * 6.2832) * q.xz; q.z -= 14.;
  float cut = hash(vec2(ai, 5.));
  if (abs(ai) < 6.) {
    float tall = 9. - cut * cut * 5.;
    h = add(h, max(length(q.xz) - .72 + .05 * cos(atan(q.z, q.x) * 12.), abs(q.y - tall * .5) - tall * .5 + fbm(q.xz * 3., 3)), 1.);
    h = add(h, box(q - vec3(0, .3, 0), vec3(1.15, .4, 1.15)) - .05, 1.);
    float sway = sin(q.y * 1.3 + ai) * .12;
    h = add(h, max(box(q - vec3(0, 4.6, -1. + sway), vec3(.62, 2.3, .03)), -(q.y - 2.7 + abs(q.x) * 1.)) * .7, c.x < 0. ? 6. : 7.);
  }
  // Duas lâminas monumentais cruzadas no centro, uma de cada lado.
  vec3 b = c; b.xy = turn(.42) * (b.xy - vec2(-2.7, -.6)); b.y = 12.6 - b.y - 1.; h = add(h, blade(b) * .85, 5.);
  b = c - vec3(0, 0, .7); b.xy = turn(-.42) * (b.xy - vec2(2.7, -.6)); b.y = 12.6 - b.y - 1.; h = add(h, blade(b) * .85, 5.);
  h = add(h, octa((c - vec3(0, 6.1, .35)) * vec3(1., .7, 1.), 1.05), 2.);
  return add(h, min(traveler(c - vec3(-6., .1, -4.)), traveler(c - vec3(6., .1, -4.))), 4.);
}
const vec3 L0 = vec3(-13., 9., 17.), L1 = vec3(13., 9., 17.);
#define C0 (EMBER * 190. + AMBER * 40.)
#define C1 (VIOLET * 200.)
#elif SCENE == 2
float ground(vec2 p) { return 0.; }
Hit map(vec3 p) {
  Hit h = Hit(p.y + .02 * step(.97, max(fract(p.x * .5), fract(p.z * .5))), 1.);
  // Galeria de arcos.
  vec3 q = p; q.x = abs(q.x); float id = clamp(round(q.z / 6.), 0., 6.); q.z -= id * 6.;
  float hall = max(-(length(vec2(q.x, max(p.y - 6., 0.))) - 6.4), q.x - 9.);
  float rib = max(max(-(length(vec2(q.x, max(p.y - 6., 0.))) - 5.7), abs(q.z) - .55), q.x - 9.);
  h = add(h, min(hall, rib) - fbm(p.zy * 1.5, 3) * .05, 1.);
  h = add(h, box(q - vec3(5.6, .5, 0), vec3(.55, .6, .85)) - .04, 1.);
  // Nichos entre as colunas, cada um com uma relíquia.
  vec3 w = p; w.x = abs(w.x); float wi = clamp(floor(w.z / 6.), 0., 5.); w.z -= wi * 6. + 3.;
  h.d = max(h.d, -(box(w - vec3(6.6, 2.7, 0), vec3(.95, 1.5, 1.)) - .3));
  h = add(h, octa((w - vec3(6.3, 2.5, 0)) * vec3(1., .6, 1.), .42), mod(wi, 2.) < .5 ? 3. : 2.);
  // Altar com a mochila aberta e as peças em suspensão.
  vec3 c = p - vec3(0, 0, 15.);
  for (float i = 0.; i < 4.; i++) h = add(h, max(length(c.xz) - (4.2 - i * .75), abs(p.y - .15 - i * .24) - .13), 1.);
  vec3 b = c - vec3(0, 1.75, 0);
  float bag = box(b, vec3(.72 - b.y * .06, .72, .42)) - .16;
  bag = max(bag, -(box(b - vec3(0, .75, 0), vec3(.62, .55, .34)) - .1));
  h = add(h, bag, 5.);
  h = add(h, box(b - vec3(0, -.18, -.62), vec3(.44, .32, .08)) - .06, 5.);
  h = add(h, box(vec3(abs(b.x) - .4, b.y - .1, b.z + .6), vec3(.05, .7, .05)), 5.);
  h = add(h, octa((c - vec3(0, 4.5, 0)) * vec3(1., .62, 1.), .95), 2.);
  for (float i = 0.; i < 9.; i++) {
    float a = i * 2.4, r = 1.1 + .2 * i;
    vec3 s = c - vec3(cos(a) * r, 2.9 + i * .43 - .02 * i * i, sin(a) * r * .7); s.xy = turn(a) * s.xy; s.yz = turn(a * 1.7) * s.yz;
    h = add(h, octa(s * vec3(1., .7, 1.2), .2 + .11 * hash(vec2(i, 1.))), mod(i, 3.) < 1. ? 3. : 5.);
  }
  return add(h, traveler(p - vec3(-1.9, .0, 8.6)), 4.);
}
const vec3 L0 = vec3(0, 4.4, 14.4), L1 = vec3(0, 7., 32.);
#define C0 (AMBER * 34. + EMBER * 26.)
#define C1 (VIOLET * 120.)
#else
float ground(vec2 p) {
  float side = abs(p.x + sin(p.y * .05) * 5.);
  return smoothstep(7., 40., side) * (9. + 24. * fbm(p * .045, 6)) + fbm(p * .3, 4) * 1.2 - 6.;
}
float isle(vec3 p, float r) {
  float near = length(p) - r * 1.9; if (near > 1.) return near;
  float top = p.y - fbm(p.xz * .7, 4) * .8;
  return max(top, length(p.xz) - r + max(-p.y, 0.) * .55 + fbm(p.xz * .5 + p.y * .7, 5) * r * .7) * .6;
}
Hit map(vec3 p) {
  Hit h = Hit(p.y > 38. ? p.y - 30. : (p.y - ground(p.xz)) * .5, 0.);
  // Ponte partida que leva ao limiar.
  float z = p.z, k = round(z / 7.); vec3 q = p; q.z -= k * 7.;
  float broken = step(2.5, k) * step(k, 4.5);
  if (z < 74.) {
    vec3 s = q - vec3(0, -.25 - broken * (.8 + 1.2 * hash(vec2(k, 3.))), 0); s.xy = turn(broken * (hash(vec2(k, 8.)) - .5) * .5) * s.xy;
    h = add(h, box(s, vec3(1.9 - broken * .5, .28, 3.4 - broken * 1.5)) - .05, 1.);
    if (broken < .5) {
      h = add(h, max(box(q + vec3(0, 9., 0), vec3(1.5, 9., 1.1)), -(length(vec2(q.z, q.y + 4.)) - 0.)) , 1.);
      vec3 l = q; l.x = abs(l.x) - 1.8;
      h = add(h, box(l - vec3(0, .7, 0), vec3(.13, .9, .13)), 1.);
      h = add(h, octa(l - vec3(0, 1.95, 0), .24), 2.);
    }
  }
  for (float s = -1.; s < 2.; s += 2.) {
    vec3 g = p - vec3(s * 6.6, 11., 86.); g.xy = turn(s * -.14) * g.xy;
    float slab = box(g, vec3(3.4 - g.y * .08, 17., 2.)) - .1; if (slab < 1.5) slab += fbm(g.xy, 4) * .1;
    h = add(h, slab, 1.);
    h = add(h, box(vec3(g.x, g.y, g.z + 2.), vec3(.1, 14., .2)), s < 0. ? 2. : 3.);
  }
  h = add(h, isle(p - vec3(-15., 8., 44.), 5.), 0.); h = add(h, isle(p - vec3(17., 11., 52.), 6.), 0.);
  h = add(h, isle(p - vec3(-24., 17., 70.), 7.), 0.); h = add(h, isle(p - vec3(11., 4., 34.), 2.4), 0.);
  h = add(h, box(p - vec3(-15., 10.5, 44.), vec3(.6, 3.2, .6)), 1.); h = add(h, box(p - vec3(17.5, 14., 52.), vec3(.7, 4., .7)), 1.);
  return add(h, traveler(p - vec3(0, .08, 13.)), 4.);
}
const vec3 L0 = vec3(-34., 26., 60.), L1 = vec3(34., 26., 60.);
#define C0 (EMBER * 1100. + AMBER * 300.)
#define C1 (VIOLET * 1100.)
#endif

vec3 normal(vec3 p, float t) {
  vec2 e = vec2(.0012 * max(t, 1.), 0);
  return normalize(vec3(map(p + e.xyy).d - map(p - e.xyy).d, map(p + e.yxy).d - map(p - e.yxy).d, map(p + e.yyx).d - map(p - e.yyx).d));
}
float shadow(vec3 p, vec3 l, float far, int steps) {
  float s = 1., t = .08;
  for (int i = 0; i < steps && t < far; i++) { float d = map(p + l * t).d; s = min(s, 10. * d / t); t += clamp(d, .06, 6.); if (s < .01) break; }
  return clamp(s, 0., 1.);
}
vec3 light(vec3 p, vec3 n, vec3 v, vec3 at, vec3 c, float gloss) {
  vec3 l = at - p; float far = length(l); l /= far;
  float d = max(dot(n, l), 0.); if (d <= 0.) return vec3(0);
  float s = pow(max(dot(n, normalize(l - v)), 0.), mix(12., 60., gloss)) * mix(.25, 2.2, gloss);
  return c * (d + s) * shadow(p + n * .04, l, far * .92, 40) / (18. + far * far);
}

vec3 sky(vec3 d) {
  float y = max(d.y, 0.);
#if SCENE == 3
  float side = smoothstep(-.7, .7, d.x);
  vec3 base = mix(mix(vec3(.62, .2, .15), vec3(.26, .2, .60), side), vec3(.055, .035, .10), smoothstep(0., .62, y));
  base += mix(EMBER, VIOLET, side) * .22 * pow(max(1. - abs(d.y - .1) * 3., 0.), 2.);
#else
  vec3 base = mix(PLUM * .85, vec3(.028, .02, .06), smoothstep(0., .55, y));
#endif
  vec2 u = d.xz / (y + .18);
  float c = fbm(u * 1.3 + 4., 6), c2 = fbm(u * 1.3 + 4.25, 6);
  float cloud = smoothstep(.42, .85, c) * smoothstep(0., .12, y);
  base = mix(base, base * 2. + vec3(.16, .06, .08) + max(c - c2, 0.) * 2.4 * EMBER, cloud * .75);
  vec2 g = d.xy / max(d.z, .2) * 130.; float st = hash(floor(g));
  base += step(.9965, st) * smoothstep(.45, .1, length(fract(g) - .5)) * (1. - cloud) * smoothstep(.1, .4, y) * 1.1;
#if SCENE == 0
  // Lua atrás do portal.
  float m = length(d.xy / d.z - vec2(0., .36));
  base += vec3(1., .72, .55) * (smoothstep(.165, .16, m) * (.55 + .4 * fbm(d.xy / d.z * 16., 5)) + .16 / (1. + m * m * 40.));
#endif
  return base;
}

vec3 shoot(vec2 uv) {
#if SCENE == 0
  vec3 o = vec3(2.1, 1.75, -1.), at = vec3(0, 6.8, 30.); float zoom = 1.28;
#elif SCENE == 1
  vec3 o = vec3(0, 2.6, 3.2), at = vec3(0, 6., 20.); float zoom = 1.12;
#elif SCENE == 2
  vec3 o = vec3(1.3, 2.1, 1.), at = vec3(0, 3.6, 15.); float zoom = 1.18;
#else
  vec3 o = vec3(0, 4.6, -2.), at = vec3(0, 8.2, 60.); float zoom = 1.2;
#endif
  if (size.x < size.y) zoom *= SCENE == 2 ? 1. : 1.25;
  vec3 f = normalize(at - o), r = normalize(cross(vec3(0, 1, 0), f)), d = normalize(uv.x * r + uv.y * cross(f, r) + zoom * f);
  float far = SCENE == 3 ? 170. : 90., t = .2 + hash(uv * 913.) * .1; Hit h;
  vec3 glow = vec3(0);
  for (int i = 0; i < 170; i++) {
    vec3 p = o + d * t; h = map(p);
    if (h.d < .0008 * t || t > far) break;
    t += h.d * .85;
  }
  vec3 c, back = sky(d);
  if (t < far) {
    vec3 p = o + d * t, n = normal(p, t);
    float grit = fbm(p.xz * 2.7 + p.y * 1.9, 5);
    vec3 a = mix(vec3(.19, .14, .20), vec3(.36, .29, .35), grit); float gloss = .1;
    if (h.m == 0.) a *= mix(1., .55, smoothstep(.75, .35, n.y));
    if (h.m == 1.) { a = mix(vec3(.24, .19, .25), vec3(.46, .38, .40), grit); gloss = .28; }
    if (h.m == 4.) { a = vec3(.10, .055, .075); gloss = .05; }
    if (h.m == 5.) { a = vec3(.62, .50, .46); gloss = .95; }
    if (h.m == 6.) { a = vec3(.85, .20, .10); gloss = .05; }
    if (h.m == 7.) { a = vec3(.24, .18, .62); gloss = .05; }
    float ao = 0.; for (float i = 1.; i < 6.; i++) ao += (i * .16 - map(p + n * i * .16).d) / exp2(i); ao = clamp(1. - ao * 1.7, 0., 1.);
    c = a * (light(p, n, d, L0, C0, gloss) + light(p, n, d, L1, C1, gloss));
    vec3 amb = mix(PLUM * .22, vec3(.30, .24, .40), .5 + .5 * n.y);
    c += a * amb * ao * .4;
    c += back * pow(1. - max(dot(n, -d), 0.), 4.) * .5 * ao;
    if (h.m == 2.) c = mix(EMBER, AMBER, .3) * 1.9 * (.65 + .35 * abs(n.x + n.y));
    if (h.m == 3.) c = VIOLET * 1.8 * (.6 + .4 * abs(n.x + n.y));
  } else { c = back; t = far; }
  // Névoa: baixa, densa ao longe e acesa pelas luzes; o passo curto deixa as sombras em feixes.
  float seg = t / 28., trans = 1.; vec3 fog = vec3(0);
  for (int i = 0; i < 28; i++) {
    float s = (float(i) + hash(uv * 517. + float(i))) * seg; vec3 p = o + d * s;
#if SCENE == 2
    float den = .010;
#elif SCENE == 3
    float den = .0045 + .05 * exp(-max(p.y + 3., 0.) * .34) * fbm(p.xz * .09, 3);
#else
    float den = .0045 + .055 * exp(-max(p.y, 0.) * .75) * fbm(p.xz * .22, 4);
#endif
    vec3 a = L0 - p, b = L1 - p; float da = length(a), db = length(b);
    vec3 in_ = C0 / (30. + da * da) * shadow(p, a / da, da * .9, 14) * .5 + C1 / (30. + db * db) * shadow(p, b / db, db * .9, 14) * .4;
#if SCENE == 0
    // A luz sai da fresta entre as folhas.
    in_ += C0 * .16 * exp(-abs(p.x) * .5) * exp(-abs(p.z - 34.) * .13) * step(p.y, 24.);
    in_ += PLUM * .16;
#elif SCENE == 3
    in_ += mix(vec3(.75, .24, .16), vec3(.30, .24, .80), smoothstep(-22., 22., p.x)) * .34;
    in_ += vec3(1., .7, .5) * 3.2 * exp(-length(p.xy - vec2(0, 11.)) * .13) * smoothstep(50., 90., p.z);
#else
    in_ += PLUM * (SCENE == 1 ? .16 : .1);
#endif
    float k = exp(-den * seg); fog += trans * in_ * (1. - k); trans *= k;
  }
  c = c * trans + fog;
  // Halo das fontes de luz visíveis.
#if SCENE == 1
  vec3 hp = vec3(0, 6.1, 20.35) - o; c += EMBER * .10 / (.02 + pow(length(cross(d, hp)), 2.) * .5) * .5;
#elif SCENE == 2
  vec3 hp = vec3(0, 4.5, 15.) - o; c += AMBER * .07 / (.05 + pow(length(cross(d, hp)), 2.) * .55);
#endif
  // Fagulhas em três planos.
  for (float i = 1.; i < 4.; i++) {
    vec2 g = uv * (5. + i * 6.) + i * 17.; g.x += sin(g.y * .7 + i) * .5; vec2 id = floor(g); float r1 = hash(id + i * 9.);
    if (r1 > .93) { vec2 q = fract(g) - .5 - (vec2(hash(id + 3.), hash(id + 5.)) - .5) * .6;
      c += mix(EMBER, AMBER, hash(id)) * .0016 / (dot(q, q) + .0009) * (r1 - .93) * 9. * smoothstep(.75, -.4, uv.y); }
  }
  return c;
}

void main() {
  vec3 c = vec3(0);
  for (int j = 0; j < AA; j++) for (int i = 0; i < AA; i++) {
    vec2 p = gl_FragCoord.xy + (AA > 1 ? vec2(i, j) * .5 - .25 : vec2(0));
    vec3 s = shoot((p * 2. - size) / size.y); c += s / (1. + max(s.r, max(s.g, s.b)) * .25);
  }
  c /= float(AA * AA); c /= 1. - min(c, 3.) * .2;
  c *= 1.15; c = (c * (2.51 * c + .03)) / (c * (2.43 * c + .59) + .14);
  c = pow(clamp(c, 0., 1.), vec3(1. / 2.2));
  c = mix(c, c * c * (3. - 2. * c), .45); c = mix(vec3(dot(c, vec3(.3, .59, .11))), c, 1.1);
  vec2 v = gl_FragCoord.xy / size - .5; c *= 1. - dot(v, v) * .55;
  tint = vec4(c + (hash(gl_FragCoord.xy) - .5) / 255., 1);
}
