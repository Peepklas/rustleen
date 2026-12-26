// RUSTLEEN · Copyright © 2026 Peepklas · Condiciones adicionales en AVISO.md
// SPDX-License-Identifier: GPL-3.0-or-later

// Los fondos animados. La tarjeta de video corre `main` una vez por cada punto de la pantalla, unos sesenta millones de
// veces por segundo. Por eso cada uno se salta lo que en ese punto no se alcanza a ver.
//
// Se compila solo el que se va a mostrar: `EFECTO` es su lugar en el orden de `Efecto`.

#define BURBUJAS 26

cbuffer Datos : register(b0) {
    float2 medida;             // ancho y alto, en puntos
    float tiempo;              // segundos, ya con la velocidad elegida
    float musica;              // qué tan fuerte suena, de 0 a 1
    float4 fondo;              // los tres colores: el del fondo,
    float4 color;              // el principal
    float4 luz;                // y el de la luz
    float4 lugar_de[BURBUJAS]; // de cada burbuja: su centro, uno partido por su radio, y hasta dónde es nítida
    float4 tono_de[BURBUJAS];  // su color, entre el principal y la luz, y cuánto se ve
};

float azar(float2 p) {
    p = frac(p * float2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return frac(p.x * p.y);
}

// Manchas suaves, sin bordes.
float ruido(float2 p) {
    float2 i = floor(p), f = frac(p);
    f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    float a = lerp(azar(i), azar(i + float2(1.0, 0.0)), f.x);
    float b = lerp(azar(i + float2(0.0, 1.0)), azar(i + float2(1.0, 1.0)), f.x);
    return lerp(a, b, f.y);
}

float2 girar(float2 p, float a) {
    float s = sin(a), c = cos(a);
    return float2(c * p.x - s * p.y, s * p.x + c * p.y);
}

// Varias capas de manchas, cada una más fina. La última casi no se nota: donde da lo mismo, va una menos.
float nube(float2 p, int capas) {
    float suma = 0.0, peso = 0.5;
    for (int i = 0; i < capas; i++) {
        suma += ruido(p) * peso;
        p = girar(p, 0.6) * 2.03 + 11.7;
        peso *= 0.5;
    }
    return suma / (1.0 - 2.0 * peso);
}

float estrellas(float2 p, float cuantas, float t) {
    float2 q = p * cuantas, i = floor(q);
    float n = azar(i);
    if (n < 0.86) return 0.0; // en ese cuadro no hay
    float2 centro = 0.5 + 0.7 * (float2(azar(i + 3.1), azar(i + 7.7)) - 0.5);
    float brillo = 0.55 + 0.45 * sin(t * (0.6 + n * 1.7) + n * 40.0);
    float2 d = frac(q) - centro;
    return brillo * exp(-dot(d, d) * 420.0);
}

float3 aurora(float2 uv, float2 p, float t) {
    float3 c = lerp(fondo.rgb * 1.5 + color.rgb * 0.05, fondo.rgb * 0.55, uv.y);
    c += estrellas(p, 26.0, t) * 0.75 * smoothstep(0.25, 0.8, uv.y);
    for (int i = 0; i < 4; i++) {
        float k = float(i);
        float x = p.x * (0.75 + 0.22 * k) + k * 5.3 + t * (0.012 + 0.006 * k);
        float onda = ruido(float2(x * 1.25, k * 9.0 + t * 0.06)) + 0.35 * ruido(float2(x * 3.1, k * 4.0 - t * 0.09));
        float d = uv.y - (0.2 + 0.1 * k + 0.42 * (onda - 0.6));
        if (d > -0.02) {
            float cortina = smoothstep(-0.02, 0.05, d) * exp(-d * (3.4 - 0.35 * k));
            float rayos = 0.45 + 0.75 * ruido(float2(x * 17.0 + onda * 8.0, t * 0.28 + k * 3.0));
            float3 tinte = lerp(color.rgb, luz.rgb, saturate(d * 2.3 + 0.18 * k));
            c += tinte * cortina * rayos * (0.42 + 0.4 * musica) * (1.0 - 0.16 * k);
        }
    }
    return c;
}

float3 olas(float2 uv, float2 p, float t) {
    float3 c = 0.0;
    float punto = 1.5 / medida.y;
    // De la más cercana a la más lejana: apenas una tapa el punto, las de atrás ya no importan.
    float falta = 1.0;
    for (int i = 6; i >= 0; i--) {
        float k = float(i) / 6.0;
        float alto = 0.62 - 0.6 * k;
        float x = p.x * lerp(2.6, 1.1, k) + k * 9.0;
        float amplitud = lerp(0.018, 0.05, k) * (1.0 + 0.9 * musica);
        float y = alto + amplitud * (sin(x * 2.1 + t * (0.35 + 0.25 * k)) + 0.55 * sin(x * 4.7 - t * (0.5 + 0.2 * k) + k * 4.0));
        float d = y - uv.y;
        if (d > 0.0) {
            float3 agua = lerp(lerp(color.rgb, luz.rgb, 0.42 * (1.0 - k)), fondo.rgb, k * 0.82);
            agua += luz.rgb * (0.3 * exp(-d * 34.0) + 0.05 * exp(-d * 7.0)) * (1.0 - 0.45 * k);
            float tapa = smoothstep(0.0, punto, d);
            c += agua * tapa * falta;
            falta *= 1.0 - tapa;
            if (falta <= 0.0) return c;
        }
    }
    float3 cielo = lerp(lerp(color.rgb, luz.rgb, 0.35) * 0.75, fondo.rgb, smoothstep(0.35, 1.0, uv.y));
    float sol = length(p - float2(0.28, 0.16));
    cielo += luz.rgb * (0.34 * exp(-sol * 4.5) + 0.5 * smoothstep(0.105, 0.1, sol)) * (0.8 + 0.4 * musica);
    return c + cielo * falta;
}

float3 nebulosa(float2 uv, float2 p, float t) {
    float2 q = p * 1.35;
    float a = nube(q + float2(t * 0.018, -t * 0.011), 4);
    float b = nube(q * 1.3 + a * 2.1 + float2(-t * 0.014, 4.7), 4);
    float f = nube(q + float2(a, b) * 1.7 + 2.3, 5);
    float3 c = lerp(fondo.rgb, color.rgb, smoothstep(0.32, 0.86, f) * 0.95);
    c = lerp(c, luz.rgb, pow(saturate(b * 1.25 - 0.18), 4.0) * smoothstep(0.35, 0.8, f) * (0.85 + 0.5 * musica));
    c *= 0.55 + 0.75 * smoothstep(0.2, 0.75, a);
    float cielo = 1.0 - smoothstep(0.4, 0.75, f) * 0.7;
    return c + (estrellas(p, 34.0, t) * 0.8 + estrellas(p + 3.3, 17.0, t * 0.7)) * cielo;
}

float3 viaje(float2 uv, float2 p, float t) {
    float r = length(p);
    float3 c = fondo.rgb + color.rgb * 0.16 * exp(-r * 2.6) * (1.0 + 1.2 * musica);
    c += color.rgb * 0.1 * nube(p * 1.6 + t * 0.01, 3) * smoothstep(1.1, 0.1, r);
    // Todo gira muy de a poco. Las estrellas se estiran hacia el centro, como si pasaran rápido.
    float2 giro = girar(p, t * 0.012), rumbo = girar(p / max(r, 0.001), t * 0.012);
    for (int i = 0; i < 9; i++) {
        // Cada capa nace al fondo, chica y tenue, y crece hasta pasar de largo.
        float z = frac(float(i) / 9.0 + t * 0.028);
        float2 q = giro * lerp(17.0, 0.8, z) + float(i) * 31.7;
        float2 celda = floor(q);
        float n = azar(celda);
        if (n > 0.42) {
            float2 d = frac(q) - 0.5 - 0.62 * (float2(azar(celda + 1.7), azar(celda + 9.2)) - 0.5);
            float largo = dot(d, rumbo);
            float lejos = (dot(d, d) - largo * largo * 0.62) * lerp(2600.0, 900.0, n);
            if (lejos < 9.0) {
                float estrella = exp(-lejos) * smoothstep(0.0, 0.35, z) * smoothstep(1.0, 0.8, z);
                c += lerp(luz.rgb, color.rgb + 0.25, frac(n * 17.0) * 0.6) * estrella * (0.9 + 0.8 * musica);
            }
        }
    }
    return c;
}

float3 burbujas(float2 uv, float2 p, float t) {
    float3 c = lerp(fondo.rgb * 1.15 + color.rgb * 0.34, fondo.rgb * 0.8, smoothstep(0.0, 0.95, uv.y + 0.12 * sin(p.x * 1.6 + t * 0.1)));
    c += luz.rgb * 0.13 * exp(-length(p - float2(-0.45, -0.42)) * 2.2);
    for (int i = 0; i < BURBUJAS; i++) {
        float2 v = (p - lugar_de[i].xy) * lugar_de[i].z;
        float d = dot(v, v);
        if (d < 1.0) {
            d = sqrt(d);
            float disco = smoothstep(1.0, lugar_de[i].w, d);
            float orilla = disco * smoothstep(0.55, 1.0, d);
            float3 tinte = lerp(color.rgb, luz.rgb, saturate(tono_de[i].x - 0.18 * d));
            c += tinte * (disco * 0.11 + orilla * 0.15) * tono_de[i].y;
        }
    }
    return c;
}

float3 neon(float2 uv, float2 p, float t) {
    float horizonte = -0.06, punto = 1.0 / medida.y;
    if (p.y < horizonte) {
        // El piso: una cuadrícula en perspectiva que avanza.
        float z = 0.1 / (horizonte - p.y);
        float2 g = float2(p.x * z * 5.2, z * 2.1 + t * 0.42);
        float2 grosor = float2(z * 5.2, z * z * 21.0) * punto * 1.4 + 0.012;
        float2 linea = abs(frac(g + 0.5) - 0.5);
        // A lo lejos las líneas se juntan: en vez de parpadear, se funden en un brillo parejo.
        float2 junto = smoothstep(0.1, 0.36, grosor);
        float2 trazo = lerp(smoothstep(grosor * 1.6, grosor * 0.35, linea), float2(0.3, 0.3), junto);
        float halo = exp(-min(linea.x, linea.y) * 9.0) * 0.2 * (1.0 - max(junto.x, junto.y));
        float lejos = smoothstep(9.0, 0.6, z);
        float3 piso = fondo.rgb * 0.6 + color.rgb * 0.18 * smoothstep(0.0, 0.3, horizonte - p.y);
        piso += lerp(luz.rgb, color.rgb, saturate(0.25 + (horizonte - p.y) * 1.6)) * (max(trazo.x, trazo.y) * 0.95 + halo) * lejos * (0.75 + 0.7 * musica);
        return piso + color.rgb * 0.45 * exp(-(horizonte - p.y) * 24.0);
    }
    float3 c = lerp(color.rgb * 0.5 + fondo.rgb, fondo.rgb * 0.75, smoothstep(-0.1, 0.46, p.y));
    c += estrellas(p, 30.0, t) * smoothstep(0.08, 0.3, p.y) * 0.8;
    // El sol, con franjas que se ensanchan hacia abajo.
    float2 s = p - float2(0.0, 0.13);
    float radio = 0.215, d = length(s);
    float altura = (s.y + radio) / (2.0 * radio);
    float franjas = step(frac(altura * 9.0 - t * 0.12), lerp(0.42, 1.0, smoothstep(0.05, 0.62, altura)));
    float3 cara = lerp(color.rgb, lerp(luz.rgb, float3(1.0, 0.85, 0.45), 0.75), smoothstep(0.05, 0.95, altura));
    c = lerp(c, cara, smoothstep(radio, radio - 2.0 * punto, d) * franjas);
    c += color.rgb * 0.55 * exp(-max(d - radio, 0.0) * 7.5) * (0.55 + 0.9 * musica);
    // Los cerros. Más arriba de esto no llegan, ni su brillo.
    if (p.y < 0.24) {
        float cerro = horizonte + 0.025 + 0.13 * smoothstep(0.24, 0.85, abs(p.x)) * (0.35 + ruido(float2(p.x * 7.0 + 3.0, 1.0)) + 0.35 * ruido(float2(p.x * 23.0, 5.0)));
        c = lerp(c, fondo.rgb * 0.85, smoothstep(punto, -punto, p.y - cerro));
        c += luz.rgb * 0.5 * exp(-abs(p.y - cerro) * 230.0) * smoothstep(0.2, 0.34, abs(p.x));
    }
    return c;
}

float4 main(float4 lugar : SV_Position) : SV_Target {
    float2 uv = float2(lugar.x / medida.x, 1.0 - lugar.y / medida.y);
    float2 p = float2((uv.x - 0.5) * medida.x / medida.y, uv.y - 0.5);
#if EFECTO == 0
    float3 c = aurora(uv, p, tiempo);
#elif EFECTO == 1
    float3 c = olas(uv, p, tiempo);
#elif EFECTO == 2
    float3 c = nebulosa(uv, p, tiempo);
#elif EFECTO == 3
    float3 c = viaje(uv, p, tiempo);
#elif EFECTO == 4
    float3 c = burbujas(uv, p, tiempo);
#else
    float3 c = neon(uv, p, tiempo);
#endif
    // Un granito casi invisible evita que se noten escalones en los degradados.
    c += (azar(lugar.xy + frac(tiempo)) - 0.5) / 160.0;
    return float4(saturate(c), 1.0);
}

// Un triángulo que cubre toda la pantalla. Va en el sentido del reloj: al revés, no se dibuja.
float4 vertices(uint i : SV_VertexID) : SV_Position {
    return float4(i == 2 ? 3.0 : -1.0, i == 1 ? 3.0 : -1.0, 0.0, 1.0);
}
