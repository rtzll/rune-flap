// Draws the whole board: the frame, its modules and the leaves turning in them.
//
// rune_sample holds the lettering, every character once in a 16 x 4 grid. rune_tex0 holds the
// state of each module in two texels. A leaf is a rectangle hinged at the middle of its module, and
// every pixel finds the spot on it that the eye would see, so the perspective is exact.
//
// Everything is linear light, y points up inside a module and lengths are device pixels.
// Rune's WGSL checker takes vector constants for scalars and rejects `vector op= scalar`, hence the
// constant functions and the written-out assignments.

fn grid() -> vec2<f32> { return vec2<f32>(32.0, 8.0); }
fn letter_grid() -> vec2<f32> { return vec2<f32>(16.0, 4.0); }
// The first painted leaf; those before it carry lettering.
fn first_paint() -> f32 { return 59.0; }
fn pi() -> f32 { return 3.14159265; }

// Rune's Metal output has no float `%`.
fn rest(a: f32, n: f32) -> f32 { return a - n * floor(a / n); }

fn unit() -> f32 { return rune_param(4u); }
fn origin() -> vec2<f32> { return vec2<f32>(rune_param(0u), rune_param(1u)); }
fn pitch() -> vec2<f32> { return vec2<f32>(rune_param(2u), rune_param(3u)); }
fn half_leaf() -> vec2<f32> { return pitch() * vec2<f32>(0.447, 0.452); }

fn hash(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(0.1031, 0.1030));
    q += vec2<f32>(dot(q, q.yx + 33.33));
    return fract((q.x + q.y) * q.x * 7.13 + q.y);
}

fn box_distance(p: vec2<f32>, half: vec2<f32>, radius: f32) -> f32 {
    let q = abs(p) - half + radius;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

struct Module {
    before: f32,
    after: f32,
    ink_before: f32,
    ink_after: f32,
    angle: f32,
    sweep: f32,
}

fn read_module(id: vec2<f32>) -> Module {
    let size = vec2<f32>(64.0, 8.0);
    let a = round(rune_tex0_srgb((vec2<f32>(id.x * 2.0, id.y) + 0.5) / size) * 255.0);
    let b = rune_tex0_srgb((vec2<f32>(id.x * 2.0 + 1.0, id.y) + 0.5) / size);
    return Module(a.r, a.g, rest(a.b, 2.0), floor(a.b / 2.0), b.r * pi(), b.g * pi());
}

// Whether the leaf is in the air. It also counts as down for the instant a bounce touches the stack.
fn in_air(m: Module) -> bool {
    return m.angle < pi() - 0.006 || m.sweep > 0.006;
}

// The lamp hangs above and in front of the board and follows the pointer a little.
fn lamp() -> vec3<f32> {
    return normalize(vec3<f32>((rune_param(12u) - 0.5) * 0.7, 0.72 - rune_param(13u) * 0.25, 0.80));
}

fn paint(index: f32) -> vec3<f32> {
    let i = i32(index - first_paint() + 0.5);
    if (i == 0) { return vec3<f32>(0.74, 0.71, 0.63); }
    if (i == 1) { return vec3<f32>(0.56, 0.022, 0.012); }
    if (i == 2) { return vec3<f32>(0.80, 0.190, 0.012); }
    if (i == 3) { return vec3<f32>(0.86, 0.500, 0.015); }
    if (i == 4) { return vec3<f32>(0.050, 0.310, 0.060); }
    if (i == 5) { return vec3<f32>(0.026, 0.125, 0.470); }
    return vec3<f32>(0.200, 0.062, 0.330);
}

// How much of the spot is covered by the character. `p` runs from -1 to 1 across the whole leaf
// pair, `spread` is the size of a pixel in the same measure.
fn lettering(index: f32, p: vec2<f32>, spread: vec2<f32>) -> f32 {
    let cell = vec2<f32>(rest(index, letter_grid().x), floor(index / letter_grid().x));
    // M and W are drawn narrower, as sign makers do to fit them on a leaf.
    let wide = abs(index - 13.0) < 0.5 || abs(index - 23.0) < 0.5 || abs(index - 55.0) < 1.5;
    let reach = vec2<f32>(select(0.485, 0.575, wide), -0.365);
    var sum = 0.0;
    for (var i = 0; i < 4; i++) {
        let jitter = vec2<f32>(f32(i & 1) - 0.5, f32(i >> 1u) - 0.5) * 0.5 * spread;
        // The leaves show the middle of the cell; lettering is centred on its capitals.
        let q = (p + jitter) * reach + 0.5;
        if (all(q > vec2<f32>(0.0)) && all(q < vec2<f32>(1.0))) {
            sum += rune_sample((cell + q) / letter_grid()).a;
        }
    }
    return sum * 0.25;
}

fn leaf_color(index: f32, ink: f32, p: vec2<f32>, spread: vec2<f32>, id: vec2<f32>) -> vec3<f32> {
    let wear = hash(id * 3.1 + index * 7.7);
    if (index >= first_paint()) {
        return paint(index) * (0.94 + 0.08 * wear);
    }
    let black = vec3<f32>(0.0078, 0.0080, 0.0085) * (0.85 + 0.3 * wear);
    if (index < 0.5) {
        return black;
    }
    let white = mix(vec3<f32>(0.80, 0.775, 0.70), vec3<f32>(0.90, 0.54, 0.030), ink);
    return mix(black, white * (0.96 + 0.06 * wear), lettering(index, p, spread));
}

// Satin plastic under the lamp.
fn light(color: vec3<f32>, normal: vec3<f32>, eye: vec3<f32>) -> vec3<f32> {
    let l = lamp();
    let diffuse = 0.34 + 0.92 * max(dot(normal, l), 0.0);
    let shine = pow(max(dot(normal, normalize(l + eye)), 0.0), 22.0);
    return color * diffuse + vec3<f32>(0.95, 0.98, 1.0) * shine * 0.021;
}

// 1 inside a leaf that reaches from the hinge to `r` = half height; its outer corners are round and
// the inner ones are cut out around the axle.
fn leaf_shape(x: f32, r: f32, squeeze: f32) -> f32 {
    let half = half_leaf();
    let radius = 2.6 * unit();
    let d = box_distance(vec2<f32>(x, r - half.y * 0.5), vec2<f32>(half.x, half.y * 0.5), radius);
    let square = max(abs(x) - half.x, max(-r + 0.35 * unit(), r - half.y));
    var edge = select(d, square, r < half.y * 0.5);
    let notch = box_distance(
        vec2<f32>(abs(x) - half.x, r), vec2<f32>(2.1, 3.7) * unit(), 0.8 * unit());
    edge = max(edge, -notch);
    // Foreshortening thins the soft rim as well.
    return 1.0 - smoothstep(-0.6, 0.6, edge * mix(1.0, squeeze, step(abs(x) / half.x, r / half.y)));
}

// The leaf of one module at one angle, seen at `s` from the middle of the module. Premultiplied.
fn turning_leaf(m: Module, id: vec2<f32>, s: vec2<f32>, eye: vec3<f32>, angle: f32) -> vec4<f32> {
    let half = half_leaf();
    let up = cos(angle);
    let out = sin(angle);
    let toward = up + (s.y - eye.y) * out / eye.z;
    if (abs(toward) < 0.004) {
        return vec4<f32>(0.0);
    }
    let r = s.y / toward;
    if (r <= 0.0 || r > half.y + 2.0) {
        return vec4<f32>(0.0);
    }
    let z = r * out;
    let x = eye.x + (1.0 - z / eye.z) * (s.x - eye.x);
    let cover = leaf_shape(x, r, abs(toward));
    if (cover <= 0.0) {
        return vec4<f32>(0.0);
    }
    let view = normalize(eye - vec3<f32>(x, r * up, z));
    let front = toward > 0.0;
    let face = select(-1.0, 1.0, front);
    let normal = vec3<f32>(0.0, -out, up) * face;
    let p = vec2<f32>(x, r * face) / half;
    let spread = vec2<f32>(1.0, 1.0 / max(abs(toward), 0.15)) / half;
    let printed = leaf_color(
        select(m.after, m.before, front), select(m.ink_after, m.ink_before, front), p, spread, id);
    return vec4<f32>(light(printed, normal, view), 1.0) * cover;
}

// All leaves in the air above this pixel, averaged over the time the shutter is open.
fn moving(id: vec2<f32>, s: vec2<f32>, eye: vec3<f32>, grain: f32) -> vec4<f32> {
    if (any(id < vec2<f32>(0.0)) || any(id >= grid())) {
        return vec4<f32>(0.0);
    }
    let m = read_module(id);
    if (!in_air(m)) {
        return vec4<f32>(0.0);
    }
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 12; i++) {
        sum += turning_leaf(m, id, s, eye, m.angle - m.sweep * 0.55 * (f32(i) + grain) / 12.0);
    }
    return sum / 12.0;
}

fn frame_metal(px: vec2<f32>, size: vec2<f32>) -> vec3<f32> {
    // Brushed along its length and anodised black.
    let brush = hash(vec2<f32>(floor(px.x / 90.0) * 0.13, floor(px.y))) * 0.5
        + hash(vec2<f32>(floor(px.x / 23.0), floor(px.y) * 1.7)) * 0.5;
    let sweep = exp(-pow((px.x / size.x - 0.15 - 0.7 * rune_param(12u)) * 2.6, 2.0));
    let fall = mix(1.25, 0.65, px.y / size.y);
    var c = vec3<f32>(0.0118, 0.0120, 0.0126) * (0.80 + 0.40 * brush) * fall * (1.0 + 0.65 * sweep);
    c += vec3<f32>(0.055) * exp(-px.y / (1.1 * unit()));
    return c * (1.0 - 0.5 * exp(-(size.y - px.y) / (2.5 * unit())));
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = u_rune.pixel_size;
    let screen = in.uv * size;
    let u = unit();
    let half = half_leaf();
    let extent = grid() * pitch();
    let center = origin() + extent * 0.5;

    var color = frame_metal(screen, size);
    let window = box_distance(screen - center, extent * 0.5 + 5.0 * u, 5.0 * u);
    // A milled lip around the modules: in shade above, lit below.
    let facing = clamp((screen.y - center.y) / (extent.y * 0.5), -1.0, 1.0);
    let lip = 1.0 - smoothstep(0.0, 1.8 * u, abs(window - 1.2 * u));
    let below = (screen.y - center.y - extent.y * 0.5) - max(abs(screen.x - center.x) - extent.x * 0.5, 0.0);
    let lit = mix(0.002, 0.050, smoothstep(-3.0 * u, 3.0 * u, below));
    color = mix(color, vec3<f32>(lit), lip * 0.9);

    let inside = 1.0 - smoothstep(-0.7, 0.7, window);
    if (inside > 0.0) {
        let focus = vec2<f32>(rune_param(9u), rune_param(10u));
        let px = origin() + pitch() * focus + (screen - center) / rune_param(8u);
        let q = (px - origin()) / pitch();
        let id = clamp(floor(q), vec2<f32>(0.0), grid() - 1.0);
        let s = (px - origin() - (id + 0.5) * pitch()) * vec2<f32>(1.0, -1.0);
        // The eye, seen from the middle of this module.
        let eye_at = (size * 0.5 - origin() - (id + 0.5) * pitch()) * vec2<f32>(1.0, -1.0);
        let eye = vec3<f32>(eye_at, 1750.0 * u);
        let view = normalize(eye - vec3<f32>(s, 0.0));
        let m = read_module(id);

        // Cast frame with one opening per module.
        let opening = box_distance(s, half + vec2<f32>(0.9, 1.5) * u, 3.2 * u);
        var c = vec3<f32>(0.0036, 0.0037, 0.0039) * (0.9 + 0.2 * hash(px));
        let rim = 1.0 - smoothstep(0.0, 1.1 * u, abs(opening - 0.5 * u));
        c += vec3<f32>(0.022) * rim * smoothstep(0.2, 1.0, -s.y / half.y);
        c = mix(c, vec3<f32>(0.0012), 1.0 - smoothstep(-0.6, 0.6, opening));

        // The two leaves at rest. No two hang at quite the same angle.
        let upper = s.y > 0.0;
        let turning = in_air(m);
        let turned = upper || !turning;
        let index = select(m.before, m.after, turned);
        let ink = select(m.ink_before, m.ink_after, turned);
        let shape = leaf_shape(s.x, abs(s.y), 1.0);
        let lean = (hash(id * 1.7 + index + f32(upper) * 9.0) - 0.5) * 0.11;
        let bow = s.y / half.y * 0.10 * select(1.0, 0.7, upper);
        let normal = normalize(vec3<f32>(lean * 0.4, lean + bow, 1.0));
        var still = light(leaf_color(index, ink, s / half, 1.0 / half, id), normal, view);

        if (turning) {
            let middle = m.angle - m.sweep * 0.3;
            if (upper) {
                // Light reaches the next leaf only once the falling one gives way.
                still = still * mix(0.22, 1.0, smoothstep(0.0, 1.1, middle));
            } else {
                // The falling leaf keeps the lamp off the one below.
                let l = lamp();
                let tip = half.y * (cos(middle) - sin(middle) * l.y / l.z);
                let soft = 1.0 * u + 0.16 * half.y * sin(middle);
                let shade = smoothstep(tip - soft, tip + soft, s.y);
                still = still * (1.0 - 0.74 * shade);
            }
        }
        // The opening shades the top of the upper leaf.
        still = still * mix(0.45, 1.0, smoothstep(0.0, 5.0 * u, half.y + 1.5 * u - s.y));
        c = mix(c, still, shape);

        // Edges of the leaves stacked behind the lower one.
        let stack = abs(s.y + half.y + 0.75 * u);
        c += vec3<f32>(0.020) * (1.0 - smoothstep(0.2 * u, 0.6 * u, stack))
            * (1.0 - smoothstep(half.x - 4.0 * u, half.x - 2.5 * u, abs(s.x)));

        // A leaf in the air leans outwards, away from the eye's axis, so the neighbour on the inside
        // may cover this pixel too.
        let inward = sign(eye_at);
        let grain = hash(px * 1.31);
        let air = moving(id, s, eye, grain);
        c = c * (1.0 - air.a) + air.rgb;
        for (var i = 0; i < 3; i++) {
            let step = select(vec2<f32>(0.0), inward, vec2<bool>(i != 1, i != 0));
            let shift = step * pitch();
            let other = moving(
                id + step * vec2<f32>(1.0, -1.0), s - shift, vec3<f32>(eye_at - shift, eye.z), grain);
            c = c * (1.0 - other.a) + other.rgb;
        }

        // The axle: a steel pin on each side of the gap between the leaves.
        let pin = vec2<f32>(abs(s.x) - half.x + 0.55 * u, s.y);
        let pin_d = box_distance(pin, vec2<f32>(1.15, 2.9) * u, 0.7 * u);
        let round_light = 0.020 + 0.20 * exp(-pow((s.y / u - 0.9) * 0.9, 2.0));
        c = mix(c, vec3<f32>(round_light), 1.0 - smoothstep(-0.5, 0.5, pin_d));

        // The cursor: a small lamp in the frame under its module.
        let cursor = rune_param(5u);
        if (cursor >= 0.0) {
            let at = vec2<f32>(rest(cursor, grid().x), floor(cursor / grid().x));
            let lamp_px = origin() + (at + vec2<f32>(0.5, 1.0)) * pitch();
            let d = box_distance(px - lamp_px, vec2<f32>(half.x * 0.62, 0.9 * u), 0.9 * u);
            let amber = vec3<f32>(1.0, 0.42, 0.02);
            c = mix(c, vec3<f32>(1.0, 0.66, 0.16), 1.0 - smoothstep(-0.5, 0.6, d));
            c += amber * 0.20 * exp(-max(d, 0.0) / (3.4 * u));
        }

        // A playhead light can travel faster than the drum.
        if (rune_param(6u) == id.x) {
            c += vec3<f32>(0.35, 0.19, 0.02) * (0.25 + 0.75 * shape);
        }

        // The lamp doesn't reach the corners as well.
        let reach = (px - size * vec2<f32>(0.2 + 0.6 * rune_param(12u), 0.1)) / size.x;
        c = c * (1.10 - 0.62 * dot(reach, reach));
        c = c * mix(0.55, 1.0, smoothstep(0.0, 7.0 * u, -window + max(facing, 0.0) * 7.0 * u));
        color = mix(color, c * rune_param(11u), inside);
    }

    // Break up banding in the dark gradients.
    color += vec3<f32>((hash(screen + 0.5) - 0.5) * 0.0009);
    color = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
    if (u_rune.srgb_blend != 0u) {
        color = rune_linear_to_srgb(color);
    }
    return vec4<f32>(color, 1.0);
}
