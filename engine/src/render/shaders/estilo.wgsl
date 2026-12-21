// [maqueta] Estilo visual (docs/sistemas/estilo-maqueta.md). Se antepone a los shaders que
// pintan color (terreno, flora, agentes, agua, cielo); usa `g.estilo` de sus globales:
// x = 1 con la Maqueta, 0 con Realista (con Realista nada de esto cambia un píxel).

fn maqueta() -> bool {
    return g.estilo.x > 0.5;
}

// Gradación de la Maqueta, en lineal y antes de la curva tonal: más saturación en los medios (no
// en los claros, que se quemarían), claros cálidos, sombras algo frías y levantadas (se leen,
// no son pozos grises) y un poco más de exposición.
fn gradacion(c: vec3<f32>) -> vec3<f32> {
    if (!maqueta()) {
        return c;
    }
    let l = dot(c, vec3(0.2126, 0.7152, 0.0722));
    let sat = 1.0 + 0.05 * (1.0 - smoothstep(0.5, 1.1, l));
    var o = max(vec3(l) + (c - vec3(l)) * sat, vec3(0.0));
    let k = smoothstep(0.03, 0.45, l);
    o *= mix(vec3(0.97, 0.99, 1.04), vec3(1.02, 1.0, 0.97), k);
    // De noche no se levantan (la noche se volvía gris).
    o += vec3(0.003, 0.0045, 0.008) * (1.0 - k) * (1.0 - g.params.y);
    return o * 1.03;
}
