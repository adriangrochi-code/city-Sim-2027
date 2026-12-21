// Cielo: degradado del horizonte al cenit, con el disco y el halo del sol.
struct Globals {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    cam_pos: vec4<f32>,
    sun_dir: vec4<f32>,
    sun_color: vec4<f32>,
    sky_top: vec4<f32>,
    sky_horizon: vec4<f32>,
    params: vec4<f32>, // x: densidad de niebla, y: noche (0..1), z: tiempo, w: luz ambiente
    extra: vec4<f32>, // x: suavizado de escalones del terreno (1 = activo)
    estilo: vec4<f32>, // [maqueta] x: Maqueta (1) o Realista (0)
};
@group(0) @binding(0) var<uniform> g: Globals;

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VOut {
    var p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    var o: VOut;
    o.pos = vec4(p[i], 0.0, 1.0);
    o.ndc = p[i];
    return o;
}

@fragment
fn fs_main(v: VOut) -> @location(0) vec4<f32> {
    let far = g.inv_view_proj * vec4(v.ndc, 0.0001, 1.0);
    let dir = normalize(far.xyz / far.w - g.cam_pos.xyz);
    let up = clamp(dir.y, 0.0, 1.0);
    var col = mix(g.sky_horizon.rgb, g.sky_top.rgb, pow(up, 0.55));
    if (dir.y < 0.0) {
        col = g.sky_horizon.rgb * 0.9;
    }
    let s = max(dot(dir, g.sun_dir.xyz), 0.0);
    col += g.sun_color.rgb * (pow(s, 600.0) * 6.0 + pow(s, 12.0) * 0.25) * (1.0 - g.params.y);
    // [maqueta] Cúmulos suaves (ruido de valor de dos octavas sobre un techo plano), que se
    // mueven con el reloj; más ralos cerca del horizonte.
    if (maqueta() && dir.y > 0.0) {
        let pc = dir.xz / (dir.y + 0.12) * 2.2 + vec2(g.params.z * 0.0015, g.params.z * 0.0006);
        let n = ruido_nube(pc) * 0.62 + ruido_nube(pc * 2.3 + 7.1) * 0.38;
        let cob = smoothstep(0.56, 0.74, n) * smoothstep(0.03, 0.22, dir.y);
        let luz = g.sky_horizon.rgb * 1.06 + g.sun_color.rgb * 0.2 * (1.0 - g.params.y);
        col = mix(col, luz * mix(0.8, 1.0, smoothstep(0.56, 0.82, n)), cob * 0.85);
    }
    return vec4(curva_tonal(gradacion(col)), 1.0);
}

// Curva tonal suave: hasta 0,75 de luminancia, un contraste leve en los medios ([render]: las
// sombras ~5 % más hondas, los medios ~3 % más claros; continua en 0 y en 0,75); más arriba
// comprime de a poco (sin cambiar el tono), así los claros al sol no se queman en amarillo
// saturado. La misma curva en el cielo, el agua, la flora y los agentes.
fn curva_tonal(c: vec3<f32>) -> vec3<f32> {
    let l = dot(c, vec3(0.2126, 0.7152, 0.0722));
    if (l <= 0.0) {
        return c;
    }
    if (l <= 0.75) {
        let l2 = l + 0.6 * l * (0.75 - l) * (l - 0.3);
        return c * (l2 / l);
    }
    let x = l - 0.75;
    let l2 = 0.75 + x / (1.0 + x * 2.5);
    return c * (l2 / l);
}

// [maqueta] Ruido de valor 2D (0..1) para las nubes.
fn hash_nube(p: vec2<f32>) -> f32 {
    let q = vec2<u32>(vec2<i32>(floor(p)) + vec2(4096));
    var h = q.x * 0x8da6b343u ^ q.y * 0xd8163841u;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = h ^ (h >> 12u);
    return f32(h & 0xffffu) / 65535.0;
}
fn ruido_nube(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash_nube(i);
    let b = hash_nube(i + vec2(1.0, 0.0));
    let c = hash_nube(i + vec2(0.0, 1.0));
    let d = hash_nube(i + vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}
