// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

// La página de RUSTLEEN. Los fondos son los de la app: se lee su mismo archivo, `fondos.hlsl`, y se pasa a WebGL.

const uno = (cual, donde = document) => donde.querySelector(cual);
const todos = (cual, donde = document) => [...donde.querySelectorAll(cual)];
const quieta = matchMedia("(prefers-reduced-motion: reduce)");
const raiz = document.documentElement;

// ---- El idioma ----

// Cada idioma tiene su página (`index.html`, `en/index.html` y `pt/index.html`), y esta dice cuál es.
// Aquí va lo que el programa escribe o describe: los nombres, las fechas y qué muestra cada imagen.
const IDIOMA = raiz.lang.slice(0, 2);
const TEXTOS = {
  es: {
    fondos: ["Aurora", "Olas", "Nebulosa", "Viaje", "Burbujas", "Neón"],
    estilos: ["Original", "Cristal", "Píldora", "Minimal", "Recto", "Noche azul", "Neón", "Bosque", "Café", "Papel", "Pastel", "Terminal"],
    dias: ["domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado"],
    meses: ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"],
    semana: "LMMJVSD",
    fecha: (dia, n, mes) => `${dia.slice(0, 3)} ${n} ${mes.slice(0, 3)}`,
    fecha_larga: (dia, n, mes) => `${dia} ${n} de ${mes}`,
    barras: [
      "La barra en tres partes: el botón de inicio, la hora con la canción, y el clima, el volumen y la batería",
      "La misma barra en otro orden: la hora y el clima a la izquierda, y la canción al centro",
      "La barra completa, de lado a lado, con un saludo, el procesador, la memoria y la velocidad de internet",
      "La barra clara, con las puntas redondas",
      "La barra morada",
    ],
    estilo: (nombre) => `El escritorio con el estilo ${nombre} y la ventana de ajustes abierta`,
    mesa: {
      semana: "Clima de la semana", equipo: "Uso del procesador, la memoria y el disco", nota: "Una nota amarilla", agujas: "Reloj de agujas", bateria: "Batería al 82 %", cuenta: "Faltan 6 días para Año Nuevo",
      hoja: "La hoja del día", portada: "La portada de lo que suena", ondas: "La música, con ondas que la siguen", calendario: "Calendario del mes", accesos: "Accesos directos a cuatro apps",
    },
    oferta: ["Esta página también está en español.", "Verla en español", "Cerrar"],
  },
  en: {
    fondos: ["Aurora", "Waves", "Nebula", "Journey", "Bubbles", "Neon"],
    estilos: ["Original", "Glass", "Pill", "Minimal", "Square", "Blue night", "Neon", "Forest", "Coffee", "Paper", "Pastel", "Terminal"],
    dias: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
    meses: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
    semana: "SMTWTFS",
    fecha: (dia, n, mes) => `${dia.slice(0, 3)}, ${mes.slice(0, 3)} ${n}`,
    fecha_larga: (dia, n, mes) => `${dia}, ${mes} ${n}`,
    barras: [
      "The bar in three parts: the Start button, the time with the song, and the weather, volume, and battery",
      "The same bar in another order: the time and the weather on the left, and the song in the center",
      "The full-width bar, edge to edge, with a greeting, the CPU, the memory, and the internet speed",
      "The light bar, with rounded ends",
      "The purple bar",
    ],
    estilo: (nombre) => `The desktop with the ${nombre} style and the settings window open`,
    mesa: {
      semana: "Weekly weather", equipo: "CPU, memory, and disk usage", nota: "A yellow note", agujas: "Analog clock", bateria: "Battery at 82%", cuenta: "6 days until New Year",
      hoja: "Day card", portada: "Cover art of what's playing", ondas: "Music, with waves that follow it", calendario: "Month calendar", accesos: "Shortcuts to four apps",
    },
    oferta: ["This page is also available in English.", "Switch to English", "Close"],
  },
  pt: {
    fondos: ["Aurora", "Ondas do mar", "Nebulosa", "Viagem", "Bolhas", "Neon"],
    estilos: ["Original", "Vidro", "Pílula", "Minimal", "Reto", "Noite azul", "Neon", "Floresta", "Café", "Papel", "Pastel", "Terminal"],
    dias: ["domingo", "segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado"],
    meses: ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"],
    semana: "DSTQQSS",
    fecha: (dia, n, mes) => `${dia.slice(0, 3)}, ${n} ${mes.slice(0, 3)}`,
    fecha_larga: (dia, n, mes) => `${dia}, ${n} de ${mes}`,
    barras: [
      "A barra em três partes: o botão Iniciar, a hora com a música, e o clima, o volume e a bateria",
      "A mesma barra em outra ordem: a hora e o clima à esquerda, e a música no centro",
      "A barra inteira, de ponta a ponta, com uma saudação, o processador, a memória e a velocidade da internet",
      "A barra clara, com as pontas arredondadas",
      "A barra roxa",
    ],
    estilo: (nombre) => `A área de trabalho com o estilo ${nombre} e a janela de configurações aberta`,
    mesa: {
      semana: "Clima da semana", equipo: "Uso do processador, da memória e do disco", nota: "Uma nota amarela", agujas: "Relógio de ponteiros", bateria: "Bateria em 82%", cuenta: "Faltam 6 dias para o Ano Novo",
      hoja: "A folha do dia", portada: "A capa do que está tocando", ondas: "A música, com ondas que a acompanham", calendario: "Calendário do mês", accesos: "Atalhos para quatro apps",
    },
    oferta: ["Esta página também está em português.", "Ver em português", "Fechar"],
  },
};
const T = TEXTOS[IDIOMA] ?? TEXTOS.es;

// Los archivos están junto a este, sea cual sea la página que lo abrió. Las imágenes con textos tienen una por idioma.
const aqui = (ruta) => new URL(ruta, import.meta.url).href;
const propia = (nombre) => aqui(IDIOMA === "es" ? `imagenes/${nombre}` : `imagenes/${IDIOMA}/${nombre}`);

function idiomas() {
  const menu = uno(".idiomas"), enlaces = todos("a", menu);
  addEventListener("pointerdown", (e) => { if (menu.open && !menu.contains(e.target)) menu.open = false; });
  addEventListener("keydown", (e) => { if (e.key === "Escape" && menu.open) { menu.open = false; uno("summary", menu).focus(); } });
  const guardar = (cual) => { try { localStorage.setItem("idioma", cual); } catch { /* si el navegador no deja guardar, se vuelve a ofrecer */ } };
  enlaces.forEach((a) => a.addEventListener("click", () => guardar(a.hreflang.slice(0, 2))));

  // A quien tiene el navegador en otro de los idiomas se le ofrece su página. No se le cambia sola, y si ya eligió no se insiste.
  let elegido = null;
  try { elegido = localStorage.getItem("idioma"); } catch { /* sin permiso para leer */ }
  const suyo = (navigator.languages ?? [navigator.language]).map((l) => l.slice(0, 2).toLowerCase()).find((l) => l in TEXTOS);
  const destino = enlaces.find((a) => a.hreflang.slice(0, 2) === suyo);
  if (elegido || !destino || suyo === IDIOMA) return;
  const [texto, ir, cerrar] = TEXTOS[suyo].oferta, oferta = document.createElement("p");
  const enlace = Object.assign(document.createElement("a"), { href: destino.href, textContent: ir });
  const boton = Object.assign(document.createElement("button"), { type: "button", textContent: "×" });
  boton.setAttribute("aria-label", cerrar);
  oferta.className = "oferta";
  oferta.lang = destino.lang;
  oferta.append(`${texto} `, enlace, boton);
  enlace.addEventListener("click", () => guardar(suyo));
  boton.addEventListener("click", () => { guardar(IDIOMA); oferta.remove(); });
  uno(".barra").after(oferta);
}

// ---- Los fondos ----

// Su clave y sus tres colores: el del fondo, el principal y el de la luz. Están en el orden de la app, igual que sus nombres.
const FONDOS = [
  ["aurora", "050a1c", "1fb58f", "8c6bff"],
  ["olas", "071330", "2563d9", "7fe0ff"],
  ["nebulosa", "07051a", "7a2bd6", "ff6fb1"],
  ["viaje", "03040c", "3b6cff", "e8f1ff"],
  ["burbujas", "160a2b", "e0457b", "ffb057"],
  ["neon", "12052b", "ff2e93", "25d6ff"],
];
const partes = (hexa) => [0, 2, 4].map((i) => parseInt(hexa.slice(i, i + 2), 16) / 255);
const VERTICES = `#version 300 es
in vec2 p; uniform vec4 caja; out vec2 uv;
void main() { uv = p; gl_Position = vec4(mix(caja.xy, caja.zw, p), 0.0, 1.0); }`;

/// Pasa el código de los fondos del idioma de Direct3D al de WebGL: cambian los nombres, no las cuentas.
function aGlsl(hlsl) {
  let s = hlsl.slice(hlsl.indexOf("float azar("), hlsl.indexOf("float4 main("));
  for (const [a, b] of [["float3 c = 0.0;", "vec3 c = vec3(0.0);"], ["float2", "vec2"], ["float3", "vec3"], ["float4", "vec4"], ["lerp(", "mix("], ["frac(", "fract("]]) s = s.replaceAll(a, b);
  return s;
}

function programa(gl, codigo) {
  const p = gl.createProgram();
  for (const [tipo, texto] of [[gl.VERTEX_SHADER, VERTICES], [gl.FRAGMENT_SHADER, codigo]]) {
    const s = gl.createShader(tipo);
    gl.shaderSource(s, texto);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS) && !gl.isContextLost()) throw new Error(gl.getShaderInfoLog(s));
    gl.attachShader(p, s);
  }
  gl.bindAttribLocation(p, 0, "p");
  gl.linkProgram(p);
  const lugares = {};
  return { p, en: (n) => (n in lugares ? lugares[n] : (lugares[n] = gl.getUniformLocation(p, n))) };
}

function cuadrado(gl) {
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
}

/// Dónde va cada burbuja. Es la misma cuenta que hace la app en `gpu.rs`.
function burbujas(ancho, t, musica) {
  const parte = (v) => v - Math.floor(v), lugares = [], tonos = [];
  const suave = (a, b, v) => { v = Math.min(Math.max((v - a) / (b - a), 0), 1); return v * v * (3 - 2 * v); };
  for (let k = 0; k < 26; k++) {
    const azar = (y) => { const a = parte(k * 123.34), b = parte(y * 456.21), mas = a * (a + 45.32) + b * (b + 45.32); return parte((a + mas) * (b + mas)); };
    const n = azar(3.7), m = azar(9.1), radio = (0.03 + 0.15 * n * n) * (1 + 0.16 * musica * Math.sin(k + t * 5));
    const sube = parte(m + t * (0.008 + 0.014 * (1 - n)));
    lugares.push((azar(5.3) - 0.5) * (ancho + 0.2) + 0.03 * Math.sin(t * 0.35 + k * 2), -0.5 - radio + (1 + 2 * radio) * sube, 1 / radio, 1 - (0.06 + 0.44 * parte(n * 7.3)));
    tonos.push(m * 0.75 + 0.225, (0.75 + 0.7 * musica) * suave(0, 0.12, sube) * suave(1, 0.88, sube), 0, 0);
  }
  return [lugares, tonos];
}

/// Llama a `dibujar` unas treinta veces por segundo, y solo mientras `donde` esté a la vista.
function animar(donde, dibujar) {
  let visible = false, andando = false, ultimo = 0;
  const vuelta = (ahora) => {
    if (!visible) { andando = false; return; }
    requestAnimationFrame(vuelta);
    if (ahora - ultimo < (dibujar.apurado?.() ? 0 : 30)) return;
    ultimo = ahora;
    dibujar(ahora / 1000);
  };
  const partir = () => { if (visible && !andando && !quieta.matches) { andando = true; requestAnimationFrame(vuelta); } };
  new IntersectionObserver(([e]) => { visible = e.isIntersecting; partir(); if (visible && quieta.matches) dibujar(0); }).observe(donde);
  quieta.addEventListener("change", partir);
}

let elegir = (cual) => pintar(cual);

/// Los colores del fondo pasan a ser los de la página, como en la app.
function pintar(cual) {
  const [clave, fondo, principal, luz] = FONDOS[cual];
  const lineal = partes(principal).map((c) => (c <= 0.04 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  const claridad = 0.2126 * lineal[0] + 0.7152 * lineal[1] + 0.0722 * lineal[2];
  const poner = { "--fondo": `#${fondo}`, "--principal": `#${principal}`, "--luz": `#${luz}`, "--foto": `url("${aqui(`imagenes/fondo_${clave}.webp`)}")`, "--sobre-principal": claridad > 0.18 ? "#07090f" : "#fff" };
  for (const [n, v] of Object.entries(poner)) raiz.style.setProperty(n, v);
  uno('meta[name="theme-color"]').content = `#${fondo}`;
  todos(".fondos button").forEach((b, i) => b.setAttribute("aria-pressed", i === cual));
}

async function fondos() {
  const lista = uno(".fondos");
  FONDOS.forEach(([clave], i) => {
    const b = document.createElement("button"), foto = new Image(160, 100);
    b.type = "button";
    foto.src = aqui(`imagenes/fondo_${clave}.webp`);
    foto.alt = "";
    foto.draggable = false;
    b.append(foto, T.fondos[i]);
    b.addEventListener("click", (e) => elegir(i, e));
    lista.append(b);
  });
  pintar(0);

  const lienzo = uno(".fondo"), gl = lienzo.getContext("webgl2", { alpha: false, antialias: false, depth: false, powerPreference: "low-power" });
  if (!gl) { lienzo.remove(); return; }
  const codigo = aGlsl(await (await fetch(aqui("fondos.hlsl"))).text());
  const cabeza = `#version 300 es
precision highp float;
#define BURBUJAS 26
#define saturate(x) clamp(x, 0.0, 1.0)
uniform vec2 medida; uniform float tiempo, musica; uniform vec4 fondo, color, luz, lugar_de[BURBUJAS], tono_de[BURBUJAS]; uniform vec3 circulo;
in vec2 uv; out vec4 sale;
`;
  const pie = (cual) => `void main() {
  if (circulo.z >= 0.0 && distance(gl_FragCoord.xy, circulo.xy) > circulo.z) discard;
  vec2 p = vec2((uv.x - 0.5) * medida.x / medida.y, uv.y - 0.5);
  sale = vec4(saturate(${cual}(uv, p, tiempo) + (azar(gl_FragCoord.xy + fract(tiempo)) - 0.5) / 160.0), 1.0);
}`;
  const hechos = {};
  const el_de = (i) => (hechos[i] ??= programa(gl, cabeza + codigo + pie(FONDOS[i][0])));
  cuadrado(gl);
  let actual = 0, anterior = null, paso = null;
  el_de(0); // si algo no funciona, que falle antes de tapar la foto

  const medir = () => {
    const r = lienzo.getBoundingClientRect(), e = Math.min(devicePixelRatio || 1, 1.5) * 0.75, tope = Math.min(1, 1080 / (r.height * e || 1));
    lienzo.width = Math.max(2, Math.round(r.width * e * tope));
    lienzo.height = Math.max(2, Math.round(r.height * e * tope));
  };
  const uno_solo = (i, t, circulo) => {
    const { p, en } = el_de(i), [clave, ...colores] = FONDOS[i], w = lienzo.width, h = lienzo.height, musica = 0.18 + 0.1 * Math.sin(t * 0.9);
    gl.useProgram(p);
    gl.uniform4f(en("caja"), -1, -1, 1, 1);
    gl.uniform2f(en("medida"), w, h);
    gl.uniform1f(en("tiempo"), 40 + t * 1.6);
    gl.uniform1f(en("musica"), musica);
    ["fondo", "color", "luz"].forEach((n, k) => gl.uniform4f(en(n), ...partes(colores[k]), 1));
    gl.uniform3f(en("circulo"), ...circulo);
    if (clave === "burbujas") {
      const [lugares, tonos] = burbujas(w / h, 40 + t * 1.6, musica);
      gl.uniform4fv(en("lugar_de"), lugares);
      gl.uniform4fv(en("tono_de"), tonos);
    }
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  };
  const dibujar = (t) => {
    gl.viewport(0, 0, lienzo.width, lienzo.height);
    if (!paso) return uno_solo(actual, t, [0, 0, -1]);
    const k = Math.min((performance.now() - paso.desde) / 700, 1), avance = k === 1 ? 1 : 1 - 2 ** (-9 * k);
    uno_solo(anterior, t, [0, 0, -1]);
    uno_solo(actual, t, [paso.x, paso.y, paso.lejos * avance]);
    if (k === 1) paso = null;
  };
  dibujar.apurado = () => paso !== null;

  elegir = (cual, e) => {
    pintar(cual);
    if (cual === actual && !paso) return;
    [anterior, actual] = [actual, cual];
    // El nuevo se abre desde donde se hizo clic.
    const r = lienzo.getBoundingClientRect(), e_x = lienzo.width / r.width, b = e?.currentTarget?.getBoundingClientRect();
    const x = (e?.clientX || (b ? b.x + b.width / 2 : r.width / 2)) - r.left, y = r.bottom - (e?.clientY || (b ? b.y + b.height / 2 : r.height / 2));
    const lejos = Math.max(...[[0, 0], [r.width, 0], [0, r.height], [r.width, r.height]].map(([a, c]) => Math.hypot(x - a, y - c)));
    paso = quieta.matches ? null : { desde: performance.now(), x: x * e_x, y: y * e_x, lejos: lejos * e_x };
    if (quieta.matches) dibujar(0);
  };
  new ResizeObserver(() => { medir(); dibujar(performance.now() / 1000); }).observe(lienzo);
  lienzo.addEventListener("webglcontextlost", () => lienzo.remove());
  animar(lienzo, dibujar);
}

// ---- El logo de metal ----

// De qué color es el estudio que se refleja, según la altura: -1 es el piso y 1 el techo.
const FRENTE = "-1 eef1f8,-.86 ffffff,-.72 b7bfd2,-.56 626b83,-.46 4a536b,-.405 e8edf8,-.36 ffffff,-.315 dfe5f2,-.26 3a4359,-.12 151b2a,-.02 101522,.03 e1e8f5,.1 ffffff,.31 f5f8fd,.53 bbc7df,.75 8090b4,.9 bfcbe5,1 f3f6fd";
const ATRAS = "-1 f2f5fa,-.9 a3aabd,-.7 4d5466,-.66 3c4357,-.4 1e2330,-.36 161b28,-.05 0c0f18,.2 151a29,.45 3b4762,.66 98a7c9,.8 ffffff,.9 e6edf9,1 f3f7fd";
const METAL = `#version 300 es
precision highp float;
uniform sampler2D relieve, frente, atras; uniform vec4 marco; uniform float giro, fase, onda, orilla, vuelta, cabeceo; in vec2 uv; out vec4 sale;
void main() {
  vec3 m = texture(relieve, vec2(uv.x, 1.0 - uv.y)).rgb;
  if (m.b < 0.004) discard;
  vec2 d = m.rg * 2.0 - 1.0;
  vec3 n = vec3(d, sqrt(max(1.0 - dot(d, d), 0.0004)));
  // La luz queda quieta y el logo se inclina.
  float a = cos(vuelta), b = sin(vuelta), c = cos(cabeceo), s = sin(cabeceo);
  n = vec3(a * n.x + b * n.z, n.y, a * n.z - b * n.x);
  n = vec3(n.x, c * n.y - s * n.z, max(s * n.y + c * n.z, 0.02));
  n = normalize(n);
  vec2 q = mix(marco.xy, marco.zw, uv);
  vec3 r = vec3(2.0 * n.z * n.xy, 2.0 * n.z * n.z - 1.0);
  r.xy = vec2(r.x * cos(giro) - r.y * sin(giro), r.x * sin(giro) + r.y * cos(giro));
  float e = r.y + sqrt(max(1.0 - r.y * r.y, 0.0)) * onda * (sin(2.3 * r.x + 1.5 * q.x + 0.8 * q.y + fase) + 0.45 * sin(4.6 * r.x - 2.2 * q.y + 1.7 * fase + 0.8));
  float k = smoothstep(-0.3, 0.45, r.z), donde = clamp(e, -1.0, 1.0) * 0.5 + 0.5;
  vec3 color = mix(texture(atras, vec2(donde, 0.5)).rgb, texture(frente, vec2(donde, 0.5)).rgb, k);
  color = mix(color, color * (0.75 * sin(vec3(2.6 * r.x + 1.4 * r.y) + vec3(0.2, 2.3, 4.3)) + 1.0), 0.05);
  color = mix(color, vec3(0.004, 0.006, 0.014), pow(clamp(1.0 - n.z / 0.42, 0.0, 1.0), 1.6) * orilla);
  vec3 foco = normalize(vec3(-0.45, 0.62, 0.64));
  color += 1.6 * pow(max(2.0 * n.z * dot(n, foco) - foco.z, 0.0), 90.0);
  sale = vec4(pow(min(color, 1.0), vec3(1.0 / 2.2)) * m.b, m.b);
}`;

function rampa(gl, texto) {
  const p = texto.split(",").map((x) => { const [a, c] = x.split(" "); return [+a, partes(c).map((v) => v ** 2.2)]; });
  const n = 1024, d = new Float32Array(n * 4);
  for (let i = 0, j = 0; i < n; i++) {
    const x = (i / (n - 1)) * 2 - 1;
    while (j < p.length - 2 && x > p[j + 1][0]) j++;
    const k = Math.min(Math.max((x - p[j][0]) / (p[j + 1][0] - p[j][0]), 0), 1);
    for (let c = 0; c < 3; c++) d[i * 4 + c] = p[j][1][c] * (1 - k) + p[j + 1][1][c] * k;
    d[i * 4 + 3] = 1;
  }
  const t = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, t);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, n, 1, 0, gl.RGBA, gl.FLOAT, d);
  for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
  return t;
}

async function metal() {
  const lienzo = uno(".metal"), sin = () => { lienzo.hidden = true; lienzo.style.display = "none"; uno(".sin-metal").hidden = false; };
  const gl = lienzo.getContext("webgl2", { antialias: false, depth: false });
  if (!gl) return sin();
  lienzo.addEventListener("webglcontextlost", sin);
  const abrir = async (ruta) => {
    const i = new Image();
    i.src = ruta;
    await i.decode();
    const t = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, t);
    // Son direcciones y no colores: que el navegador no los corrija.
    gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, i);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return { t, forma: i.naturalWidth / i.naturalHeight };
  };
  const [logo, nombre] = await Promise.all([abrir(aqui("imagenes/relieve_logo.webp")), abrir(aqui("imagenes/relieve_nombre.webp"))]);
  const { p, en } = programa(gl, METAL), frente = rampa(gl, FRENTE), atras = rampa(gl, ATRAS), [ANCHO, ALTO] = [900, 792];
  cuadrado(gl);
  gl.useProgram(p);
  ["relieve", "frente", "atras"].forEach((n, i) => gl.uniform1i(en(n), i));
  gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, frente);
  gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_2D, atras);
  gl.activeTexture(gl.TEXTURE0);
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

  // Hacia dónde está el mouse, de -1 a 1. Si no se mueve, el reflejo pasea solo.
  let mouse = null, x = 0, y = 0, antes = 0;
  addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse") return;
    const r = lienzo.getBoundingClientRect(), hasta = (v) => Math.min(Math.max(v, -1), 1);
    mouse = { x: hasta((e.clientX - r.x - r.width / 2) / (innerWidth / 2)), y: hasta((e.clientY - r.y - r.height / 2) / (innerHeight / 2)), cuando: performance.now() };
  }, { passive: true });
  const poner = (que, [a, b, w, h], marco, onda, orilla, t) => {
    gl.bindTexture(gl.TEXTURE_2D, que.t);
    gl.uniform4f(en("caja"), (a / ANCHO) * 2 - 1, 1 - ((b + h) / ALTO) * 2, ((a + w) / ANCHO) * 2 - 1, 1 - (b / ALTO) * 2);
    gl.uniform4f(en("marco"), ...marco);
    for (const [n, v] of Object.entries({ onda, orilla, giro: -0.3 + x * 0.45, fase: 3.4 + t * 0.22 + x * 0.6, vuelta: x * 0.46, cabeceo: y * 0.36 })) gl.uniform1f(en(n), v);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  };
  const dibujar = (t) => {
    const paso = Math.min(t - antes, 0.1), sigue = mouse && performance.now() - mouse.cuando < 5000, k = 1 - Math.exp(-paso * (sigue ? 7 : 1.6));
    antes = t;
    x += ((sigue ? mouse.x : Math.sin(t * 0.5) * 0.55) - x) * k;
    y += ((sigue ? mouse.y : Math.cos(t * 0.37) * 0.35) - y) * k;
    gl.viewport(0, 0, lienzo.width, lienzo.height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    poner(logo, [138, -14, 624, 624], [-1, -1, 1, 1], 0.06, 0.95, t);
    const alto = 860 / nombre.forma;
    poner(nombre, [20, 662, 860, alto], [-nombre.forma / 2, -0.5, nombre.forma / 2, 0.5], 0.05, 0.9, t);
  };
  new ResizeObserver(() => {
    const w = Math.round(lienzo.getBoundingClientRect().width * Math.min(devicePixelRatio || 1, 2));
    if (w > 0 && Math.abs(w - lienzo.width) > 1) { lienzo.width = w; lienzo.height = Math.round((w * ALTO) / ANCHO); }
    dibujar(performance.now() / 1000);
  }).observe(lienzo);
  animar(lienzo, dibujar);
}

// ---- La hora y el calendario ----

function reloj() {
  let del_dia = "";
  const poner = (dato, texto) => todos(`[data-dato="${dato}"]`).forEach((e) => { if (e.textContent !== texto) e.textContent = texto; });
  const ver = () => {
    const h = new Date(), [dia, mes] = [T.dias[h.getDay()], T.meses[h.getMonth()]];
    poner("hora", `${h.getHours()}:${String(h.getMinutes()).padStart(2, "0")}`);
    poner("fecha", T.fecha(dia, h.getDate(), mes));
    poner("fecha-larga", T.fecha_larga(dia, h.getDate(), mes));
    poner("mes", `${mes[0].toUpperCase()}${mes.slice(1)} ${h.getFullYear()}`);
    if (del_dia !== h.toDateString()) {
      del_dia = h.toDateString();
      // La semana parte el lunes o el domingo, según la primera letra de la fila de los días.
      const primero = new Date(h.getFullYear(), h.getMonth(), 1).getDay(), vacios = T.semana === TEXTOS.es.semana ? (primero + 6) % 7 : primero, cuantos = new Date(h.getFullYear(), h.getMonth() + 1, 0).getDate();
      uno(".dias").replaceChildren(...[...T.semana].map((n) => ["nombre", n]).concat(Array(vacios).fill(["", ""]), Array.from({ length: cuantos }, (_, i) => [i + 1 === h.getDate() ? "hoy" : "", i + 1])).map(([clase, texto]) => Object.assign(document.createElement("span"), { className: clase, textContent: texto })));
    }
    setTimeout(ver, 1000 - (Date.now() % 1000));
  };
  ver();
}

// ---- El dock ----

/// Crece con la misma cuenta que en `dock.rs`: lo que está debajo del mouse no se mueve, y lo demás se corre.
function dock() {
  const d = uno(".dock"), piezas = todos(".dock > a, .dock > i"), AUMENTO = 0.55, ALCANCE = 2.4;
  let mouse = null, crecido = 0, antes = 0, andando = false;
  const pintarlo = () => {
    const total = d.clientWidth, sitios = piezas.map((p) => ({ p, x: p.offsetLeft - total / 2, w: p.offsetWidth }));
    for (const s of sitios) {
      const cerca = Math.abs((mouse - s.x - s.w / 2) / (44 * ALCANCE));
      s.f = s.p.tagName === "A" && cerca < 1 ? 1 + AUMENTO * crecido * Math.cos((cerca * Math.PI) / 2) ** 2 : 1;
    }
    const extra = sitios.reduce((a, s) => a + s.w * (s.f - 1), 0);
    const izquierda = sitios.reduce((a, s) => a + Math.min(Math.max((mouse - s.x) / s.w, 0), 1) * s.w * (s.f - 1), 0);
    let corrido = -izquierda;
    for (const s of sitios) {
      const mas = s.w * (s.f - 1);
      s.p.style.transform = crecido ? `translateX(${(corrido + mas / 2).toFixed(2)}px) scale(${s.f.toFixed(4)})` : "";
      s.p.style.setProperty("--crece", s.f.toFixed(4));
      corrido += mas;
    }
    d.style.setProperty("--izquierda", `${izquierda.toFixed(2)}px`);
    d.style.setProperty("--derecha", `${(extra - izquierda).toFixed(2)}px`);
  };
  let encima = false;
  const vuelta = (ahora) => {
    const meta = encima ? 1 : 0, paso = Math.min((ahora - antes) / 1000, 0.05) / 0.11;
    antes = ahora;
    crecido = meta > crecido ? Math.min(crecido + paso, 1) : Math.max(crecido - paso, 0);
    pintarlo();
    andando = crecido !== meta;
    if (andando) requestAnimationFrame(vuelta);
  };
  const partir = () => { if (!andando) { andando = true; antes = performance.now(); requestAnimationFrame(vuelta); } };
  d.addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse" || quieta.matches) return;
    const r = d.getBoundingClientRect();
    mouse = e.clientX - r.x - r.width / 2;
    encima = true;
    partir();
  });
  d.addEventListener("pointerleave", () => { encima = false; if (mouse !== null) partir(); });

  // Al leer hacia abajo se esconde. Vuelve al subir, o al llevar el mouse a su borde, como en la app.
  let arriba = scrollY, en_su_parte = false, cerca = false, bajando = false;
  const ver = () => d.classList.toggle("escondido", bajando && !cerca && !en_su_parte && !d.matches(":focus-within") && scrollY > innerHeight * 0.5);
  addEventListener("scroll", () => {
    if (Math.abs(scrollY - arriba) < 6) return;
    bajando = scrollY > arriba;
    arriba = scrollY;
    ver();
  }, { passive: true });
  addEventListener("pointermove", (e) => {
    const ahora = e.pointerType === "mouse" && e.clientY > innerHeight - (cerca ? 90 : 14);
    if (ahora !== cerca) { cerca = ahora; ver(); }
  }, { passive: true });
  d.addEventListener("focusin", ver);
  new IntersectionObserver(([e]) => { en_su_parte = e.isIntersecting; ver(); }, { threshold: 0.6, rootMargin: "0px 0px -84px" }).observe(uno("#dock .texto"));
}

// La barra y el dock se transparentan solo al comienzo, donde no les pasan textos por detrás.
function tapar() { document.body.classList.toggle("con-texto-detras", scrollY > 40); }
addEventListener("scroll", tapar, { passive: true });
tapar();

// ---- Los widgets se arrastran ----

function mover(e) {
  if (e.button !== 0 || e.target.closest("button, label, a, input")) return;
  const w = e.currentTarget, donde = w.parentElement.getBoundingClientRect(), r = w.getBoundingClientRect();
  if (getComputedStyle(w).position !== "absolute") return;
  e.preventDefault();
  const [x0, y0] = (w.dataset.corrido ?? "0 0").split(" ").map(Number);
  mover.arriba = (mover.arriba ?? 2) + 1;
  w.style.zIndex = mover.arriba;
  w.classList.add("moviendo");
  w.setPointerCapture(e.pointerId);
  const seguir = (m) => {
    const hasta = (v, a, b) => Math.min(Math.max(v, a), b);
    const x = x0 + hasta(m.clientX - e.clientX, donde.left - r.left, donde.right - r.right), y = y0 + hasta(m.clientY - e.clientY, donde.top - r.top, donde.bottom - r.bottom);
    w.dataset.corrido = `${x} ${y}`;
    w.style.transform = `translate(${x}px, ${y}px)`;
  };
  const soltar = () => { w.classList.remove("moviendo"); w.removeEventListener("pointermove", seguir); };
  w.addEventListener("pointermove", seguir);
  w.addEventListener("pointerup", soltar, { once: true });
  w.addEventListener("pointercancel", soltar, { once: true });
}

// Qué widgets hay en la mesa: su imagen y su lugar en una de 1190 por 640. Qué se ve en cada uno está con los textos.
const MESA = [
  ["semana", 28, 28, 340, 214], ["equipo", 28, 262, 330, 138], ["nota", 28, 420, 236, 200],
  ["agujas", 388, 28, 176, 176], ["bateria", 378, 254, 132, 132], ["cuenta", 284, 420, 220, 128],
  ["hoja", 584, 34, 150, 156], ["portada", 530, 224, 236, 334], ["ondas", 790, 28, 360, 150],
  ["calendario", 790, 198, 256, 248], ["accesos", 790, 466, 300, 104],
];

function mesa() {
  const m = uno(".mesa");
  for (const [clave, x, y, w, h] of MESA) {
    const i = new Image(w * 2, h * 2);
    Object.assign(i, { loading: "lazy", alt: T.mesa[clave], draggable: false, src: propia(`widget_${clave}.webp`) });
    i.dataset.mover = "";
    for (const [n, v] of Object.entries({ "--x": x, "--y": y, "--w": w })) i.style.setProperty(n, v);
    m.append(i);
  }
  todos("[data-mover]").forEach((w) => w.addEventListener("pointerdown", mover));
}

// ---- Las muestras que cambian con un botón ----

function muestra(botones, imagen, ruta, alt) {
  const abiertas = {};
  const abrir = (i) => (abiertas[i] ??= Object.assign(new Image(), { src: ruta(i) }));
  botones.forEach((b, i) => {
    b.addEventListener("pointerenter", () => abrir(i));
    b.addEventListener("click", async () => {
      botones.forEach((o) => o.setAttribute("aria-pressed", o === b));
      await abrir(i).decode().catch(() => {});
      if (b.getAttribute("aria-pressed") === "true") Object.assign(imagen, { src: ruta(i), alt: alt(i) });
    });
  });
}

function muestras() {
  // En una pantalla angosta la barra no cabe: se parte mostrando el centro.
  const riel = uno(".riel");
  riel.scrollLeft = (riel.scrollWidth - riel.clientWidth) / 2;
  muestra(todos("[data-barra]"), uno(".riel img"), (i) => propia(`barra_${i}.webp`), (i) => T.barras[i]);
  const lista = uno("#estilos .opciones");
  const botones = T.estilos.map((nombre, i) => {
    const b = Object.assign(document.createElement("button"), { type: "button", textContent: nombre });
    b.setAttribute("aria-pressed", i === 0);
    return b;
  });
  lista.append(...botones);
  muestra(botones, uno(".muestra"), (i) => propia(`estilo_${i}.webp`), (i) => T.estilo(T.estilos[i]));
}

idiomas();
reloj();
dock();
mesa();
muestras();
fondos().catch((e) => { console.warn("Los fondos quedan quietos:", e); uno(".fondo")?.remove(); });
metal().catch((e) => { console.warn("El logo queda quieto:", e); uno(".metal").style.display = "none"; uno(".sin-metal").hidden = false; });
