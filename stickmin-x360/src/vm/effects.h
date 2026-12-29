// ParticleSystem, LineRenderer, Slider and Camera. Part of unity.cpp, after physics.h.

struct Key { float t, v, in, out; };
struct Curve {
    std::vector<Key> k;
    float at(float t) const {
        if (k.empty()) return 0;
        if (t <= k.front().t) return k.front().v;
        if (t >= k.back().t) return k.back().v;
        size_t i = 1;
        while (k[i].t < t) ++i;
        const Key &a = k[i - 1], &b = k[i];
        float d = b.t - a.t;
        if (d <= 0) return b.v;
        float u = (t - a.t) / d, u2 = u * u, u3 = u2 * u;  // Hermite
        return (2 * u3 - 3 * u2 + 1) * a.v + (u3 - 2 * u2 + u) * a.out * d + (3 * u2 - 2 * u3) * b.v + (u3 - u2) * b.in * d;
    }
};
struct Range {  // MinMaxCurve: constant, curve, two curves, two constants
    int state = 0;
    float hi = 0, lo = 0;
    Curve a, b;
    float at(float t, float r) const {
        switch (state) {
            case 1: return hi * a.at(t);
            case 2: { float x = hi * b.at(t); return x + (hi * a.at(t) - x) * r; }
            case 3: return lo + (hi - lo) * r;
        }
        return hi;
    }
};
struct Rgba { float r = 1, g = 1, b = 1, a = 1; };
Rgba unpack(uint32_t v) { return {float(v >> 24) / 255, float(v >> 16 & 255) / 255, float(v >> 8 & 255) / 255, float(v & 255) / 255}; }
uint32_t packed(const Rgba& c) {
    auto b = [](float v) { return uint32_t(f2i(std::min(1.0f, std::max(0.0f, v)) * 255 + 0.5f)); };
    return b(c.r) << 24 | b(c.g) << 16 | b(c.b) << 8 | b(c.a);
}
Rgba mix(const Rgba& a, const Rgba& b, float t) { return {a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t}; }
Rgba times(const Rgba& a, const Rgba& b) { return {a.r * b.r, a.g * b.g, a.b * b.b, a.a * b.a}; }
struct Gradient {
    int mode = 0;  // 1: fixed steps
    std::vector<std::pair<float, Rgba>> c;
    std::vector<std::pair<float, float>> a;
    Rgba at(float t) const {
        Rgba o;
        auto find = [&](const auto& k, float& u) {
            size_t i = 0;
            while (i < k.size() && k[i].first < t) ++i;
            u = 0;
            if (i == 0) return std::make_pair(size_t(0), size_t(0));
            if (i == k.size()) return std::make_pair(i - 1, i - 1);
            float d = k[i].first - k[i - 1].first;
            u = mode == 1 || d <= 0 ? 1 : (t - k[i - 1].first) / d;
            return std::make_pair(i - 1, i);
        };
        float u;
        if (!c.empty()) { auto i = find(c, u); o = mix(c[i.first].second, c[i.second].second, u); }
        o.a = 1;
        if (!a.empty()) { auto i = find(a, u); o.a = a[i.first].second + (a[i.second].second - a[i.first].second) * u; }
        return o;
    }
};
struct Shade {  // MinMaxGradient: colour, gradient, two colours, two gradients, random colour
    int state = 0;
    Rgba hi, lo;
    Gradient a, b;
    Rgba at(float t, float r) const {
        switch (state) {
            case 1: return a.at(t);
            case 2: return mix(lo, hi, r);
            case 3: return mix(b.at(t), a.at(t), r);
            case 4: return a.at(r);
        }
        return hi;
    }
};
struct Skin { int image; bool add; Rgba tint; float sx, sy; };  // material

struct Props {  // reader of the exported table
    int p;
    uint32_t u() { return prop_u(p++); }
    int i() { return int(u()); }
    float f() { return prop_f(p++); }
    bool b() { return u() != 0; }
    Rgba rgba() { return unpack(u()); }
    Curve curve() { Curve c; for (int n = i(); n > 0; --n) { Key k; k.t = f(); k.v = f(); k.in = f(); k.out = f(); c.k.push_back(k); } return c; }
    Range range() { Range r; r.state = i(); r.hi = f(); r.lo = f(); r.a = curve(); r.b = curve(); return r; }
    Gradient gradient() {
        Gradient g;
        g.mode = i();
        int n = i(), m = i();
        while (n-- > 0) { float t = f(); g.c.push_back({t, rgba()}); }
        while (m-- > 0) { float t = f(); g.a.push_back({t, f()}); }
        return g;
    }
    Shade shade() { Shade s; s.state = i(); s.hi = rgba(); s.lo = rgba(); s.a = gradient(); s.b = gradient(); return s; }
    Skin skin() { Skin s; s.image = i(); s.add = b(); s.tint = rgba(); s.sx = f(); s.sy = f(); return s; }
    Vec3 v3() { Vec3 v; v.x = f(); v.y = f(); v.z = f(); return v; }
};

struct Emitter {  // what does not change while it runs, unless code sets it
    float length, speed; bool loop, prewarm, play; int stop, space, scaling, most; bool spin3; int gravity_source; float flip;
    Range delay, life, velocity, size, turn, gravity;
    Shade color;
    struct { bool on; int type; float angle, radius, thick, arc, length, random_dir, sphere_dir, random_pos; bool align; Vec3 at, turn, scale; float donut; } shape;
    struct Burst { float time; int cycles; float gap, chance; Range count; };
    struct { bool on; Range time, way; std::vector<Burst> bursts; } emit;
    struct { bool on = false; Range v; } size_over, spin_over;
    struct { bool on = false; Shade v; } color_over;
    struct { bool on = false, world = false; Range x, y, orbit, radial, speed; } push;
    struct { bool on = false; float dampen = 0; Range most, drag; } brake;
    struct { bool on = false, world = false; Range x, y; } force;
    struct { bool on = false; Range v; float lo = 0, hi = 1; } size_speed;
    struct { bool on = false; Range strength; float freq = 0; bool damp = false; int octaves = 1; float gain = 0, step = 0; Range scroll; } noise;
    struct { bool on = false; int mode = 0; float ratio = 1; Range life; float gap = 0; bool world = false, dies = false, sized = false, size_life = false, tinted = false; Shade color; Range width; Shade along; } trail;
    struct { bool on = false; int nx = 1, ny = 1, type = 0, row_mode = 0, row = 0; float cycles = 1; Range frame, start; } sheet;
    struct { bool on; int mode, layer, order; float stretch, stretch_speed, largest; int align; Skin skin, trail; float px, py; } draw;
};

struct Particle {
    Vec3 p, v;      // in the space of the simulation
    float age, life, size, turn;
    Rgba color;
    float r[4];     // its own random numbers
    float speed_k;
    std::vector<std::pair<Vec3, float>> tail;  // positions and when they were left
};
struct System {
    std::shared_ptr<Emitter> e;
    std::vector<Particle> live;
    float time = 0, wait = 0, owed = 0, clock = 0;
    bool playing = false, emitting = false;
    int cycle = 0;
    Vec3 last{0, 0, 0};
    bool moved = false;
};
Pool<System> systems;
uint32_t effect_seed = 0x9E3779B9;
float chance() { effect_seed ^= effect_seed << 13; effect_seed ^= effect_seed >> 17; effect_seed ^= effect_seed << 5; return float(int(effect_seed >> 8)) / 16777216.0f; }

std::shared_ptr<Emitter> emitter_of(int prop) {
    static std::vector<std::pair<int, std::shared_ptr<Emitter>>> known;
    for (const auto& k : known) if (k.first == prop) return k.second;
    auto e = std::make_shared<Emitter>();
    Emitter& q = *e;
    Props p{prop};
    q.length = p.f(); q.speed = p.f(); q.loop = p.b(); q.prewarm = p.b(); q.play = p.b(); q.stop = p.i(); q.space = p.i(); q.scaling = p.i(); q.most = p.i(); q.spin3 = p.b(); q.gravity_source = p.i(); q.flip = p.f();
    q.delay = p.range(); q.life = p.range(); q.velocity = p.range(); q.size = p.range(); q.turn = p.range(); q.gravity = p.range();
    q.color = p.shade();
    auto& s = q.shape;
    s.on = p.b(); s.type = p.i(); s.angle = p.f(); s.radius = p.f(); s.thick = p.f(); s.arc = p.f(); s.length = p.f(); s.random_dir = p.f(); s.sphere_dir = p.f(); s.random_pos = p.f(); s.align = p.b(); s.at = p.v3(); s.turn = p.v3(); s.scale = p.v3(); s.donut = p.f();
    q.emit.on = p.b(); q.emit.time = p.range(); q.emit.way = p.range();
    for (int n = p.i(); n > 0; --n) { Emitter::Burst b; b.time = p.f(); b.cycles = p.i(); b.gap = p.f(); b.chance = p.f(); b.count = p.range(); q.emit.bursts.push_back(b); }
    if ((q.size_over.on = p.b())) q.size_over.v = p.range();
    if ((q.color_over.on = p.b())) q.color_over.v = p.shade();
    if ((q.spin_over.on = p.b())) q.spin_over.v = p.range();
    if ((q.push.on = p.b())) { q.push.world = p.b(); q.push.x = p.range(); q.push.y = p.range(); q.push.orbit = p.range(); q.push.radial = p.range(); q.push.speed = p.range(); }
    else q.push.speed.hi = 1;
    if ((q.brake.on = p.b())) { q.brake.dampen = p.f(); q.brake.most = p.range(); q.brake.drag = p.range(); }
    if ((q.force.on = p.b())) { q.force.world = p.b(); q.force.x = p.range(); q.force.y = p.range(); }
    if ((q.size_speed.on = p.b())) { q.size_speed.v = p.range(); q.size_speed.lo = p.f(); q.size_speed.hi = p.f(); }
    if ((q.noise.on = p.b())) { q.noise.strength = p.range(); q.noise.freq = p.f(); q.noise.damp = p.b(); q.noise.octaves = p.i(); q.noise.gain = p.f(); q.noise.step = p.f(); q.noise.scroll = p.range(); }
    if ((q.trail.on = p.b())) {
        q.trail.mode = p.i(); q.trail.ratio = p.f(); q.trail.life = p.range(); q.trail.gap = p.f(); q.trail.world = p.b(); q.trail.dies = p.b(); q.trail.sized = p.b(); q.trail.size_life = p.b(); q.trail.tinted = p.b();
        q.trail.color = p.shade(); q.trail.width = p.range(); q.trail.along = p.shade();
    } else { q.trail.life.hi = 1; q.trail.width.hi = 1; q.trail.sized = q.trail.tinted = true; }
    if ((q.sheet.on = p.b())) { q.sheet.nx = std::max(1, p.i()); q.sheet.ny = std::max(1, p.i()); q.sheet.type = p.i(); q.sheet.row_mode = p.i(); q.sheet.row = p.i(); q.sheet.cycles = p.f(); q.sheet.frame = p.range(); q.sheet.start = p.range(); }
    q.draw.on = p.b(); q.draw.mode = p.i(); q.draw.layer = p.i(); q.draw.order = p.i(); q.draw.stretch = p.f(); q.draw.stretch_speed = p.f(); q.draw.largest = p.f(); q.draw.align = p.i();
    q.draw.skin = p.skin(); q.draw.trail = p.skin(); q.draw.px = p.f(); q.draw.py = p.f();
    known.push_back({prop, e});
    return e;
}

System& system_state(int c) {
    if (comps[c].data < 0) { System s; if (comps[c].prop) s.e = emitter_of(comps[c].prop); comps[c].data = systems.add(s); }
    return systems.all[comps[c].data];
}
Emitter& edit(int c) {  // settings of one system, about to change
    System& s = system_state(c);
    if (s.e.use_count() > 1) s.e = std::make_shared<Emitter>(*s.e);
    return *s.e;
}

void particles_play(int c) {
    System& s = system_state(c);
    if (!s.e) return;
    s.playing = s.emitting = true;
    s.time = 0; s.owed = 0; s.cycle = 0; s.moved = false;
    s.wait = s.e->delay.at(0, chance());
}
void particles_awake(int c) { if (comps[c].prop) if (System& s = system_state(c); s.e->play && !s.playing) particles_play(c); }
void particles_clear(int c) { if (comps[c].data >= 0) { System& s = system_state(c); s.live.clear(); s.playing = s.emitting = false; } }

struct Frame { Vec3 at; Quat q; Vec3 s; };  // of a node in the world
Frame frame_of(int n, int scaling) {
    ui::Affine m = units(n);
    float z, sz;
    world_depth(n, z, sz);
    Frame f{{m.x, m.y, z}, world_turn(n), {1, 1, 1}};
    const ui::Node& d = menu->nodes[n];
    if (scaling == 1) f.s = {d.sx, d.sy, d.sz};
    else {
        for (int k = n; k >= 0; k = menu->nodes[k].parent) { const ui::Node& e = menu->nodes[k]; f.s.x *= e.sx; f.s.y *= e.sy; f.s.z *= e.sz; }
    }
    return f;
}
Vec3 to_world3(const Frame& f, Vec3 v) { Vec3 r = spin(f.q, {v.x * f.s.x, v.y * f.s.y, v.z * f.s.z}); return {r.x + f.at.x, r.y + f.at.y, r.z + f.at.z}; }
Vec3 to_local3(const Frame& f, Vec3 v) {
    Vec3 r = spin(conj(f.q), {v.x - f.at.x, v.y - f.at.y, v.z - f.at.z});
    auto d = [](float a, float b) { return std::fabs(b) > 1e-6f ? a / b : 0; };
    return {d(r.x, f.s.x), d(r.y, f.s.y), d(r.z, f.s.z)};
}
Quat from_euler(Vec3 d) {
    float r = kRad / 2, cx = std::cos(d.x * r), cy = std::cos(d.y * r), cz = std::cos(d.z * r), sx = std::sin(d.x * r), sy = std::sin(d.y * r), sz = std::sin(d.z * r);
    return {cy * sx * cz + sy * cx * sz, sy * cx * cz - cy * sx * sz, cy * cx * sz - sy * sx * cz, cy * cx * cz + sy * sx * sz};
}
Vec3 unit(Vec3 v) { float l = std::sqrt(v.x * v.x + v.y * v.y + v.z * v.z); return l > 1e-6f ? Vec3{v.x / l, v.y / l, v.z / l} : Vec3{0, 0, 1}; }
Vec3 anywhere() { float z = 2 * chance() - 1, a = 6.2831853f * chance(), r = std::sqrt(std::max(0.0f, 1 - z * z)); return {r * std::cos(a), r * std::sin(a), z}; }

void place_particle(const Emitter& e, Vec3& p, Vec3& d) {  // in the space of the emitter
    const auto& s = e.shape;
    p = {0, 0, 0}; d = {0, 0, 1};
    if (!s.on) return;
    float arc = s.arc * kRad * chance(), ca = std::cos(arc), sa = std::sin(arc);
    float inner = 1 - s.thick, ring = std::sqrt(inner * inner + (1 - inner * inner) * chance()) * s.radius;
    switch (s.type) {
        case 0: case 1: case 2: case 3: {
            d = anywhere();
            if (s.type >= 2) d.z = std::fabs(d.z);
            float r = s.radius * (s.thick <= 0 ? 1 : std::exp(std::log(std::max(1e-6f, inner * inner * inner + (1 - inner * inner * inner) * chance())) / 3));
            p = {d.x * r, d.y * r, d.z * r};
            break;
        }
        case 4: case 7: case 8: case 9: {
            float t = s.radius > 0 ? ring / s.radius : chance(), a = s.angle * kRad * t;
            p = {ca * ring, sa * ring, 0};
            d = {ca * std::sin(a), sa * std::sin(a), std::cos(a)};
            if (s.type >= 8) { float l = s.length * chance(); p = {p.x + d.x * l, p.y + d.y * l, p.z + d.z * l}; }
            break;
        }
        case 5: p = {chance() - 0.5f, chance() - 0.5f, chance() - 0.5f}; break;
        case 15: case 16: {
            float v[3] = {chance() - 0.5f, chance() - 0.5f, chance() - 0.5f};
            int k = int(chance() * 3) % 3;
            v[k] = v[k] < 0 ? -0.5f : 0.5f;
            if (s.type == 16) { k = (k + 1) % 3; v[k] = v[k] < 0 ? -0.5f : 0.5f; }
            p = {v[0], v[1], v[2]};
            break;
        }
        case 10: case 11: p = {ca * ring, sa * ring, 0}; d = {ca, sa, 0}; break;
        case 12: p = {(2 * chance() - 1) * s.radius, 0, 0}; d = {0, 1, 0}; break;
        case 17: { float b = 6.2831853f * chance(), r = s.donut * std::sqrt(chance()); d = {ca * std::cos(b), sa * std::cos(b), std::sin(b)}; p = {ca * s.radius + d.x * r, sa * s.radius + d.y * r, d.z * r}; break; }
        case 18: p = {chance() - 0.5f, chance() - 0.5f, 0}; break;
    }
    if (s.random_dir > 0) { Vec3 q = anywhere(); d = unit({d.x + (q.x - d.x) * s.random_dir, d.y + (q.y - d.y) * s.random_dir, d.z + (q.z - d.z) * s.random_dir}); }
    if (s.sphere_dir > 0) { Vec3 q = unit(p); d = unit({d.x + (q.x - d.x) * s.sphere_dir, d.y + (q.y - d.y) * s.sphere_dir, d.z + (q.z - d.z) * s.sphere_dir}); }
    if (s.random_pos > 0) { Vec3 q = anywhere(); float r = s.random_pos * chance(); p = {p.x + q.x * r, p.y + q.y * r, p.z + q.z * r}; }
    Quat q = from_euler(s.turn);
    p = spin(q, {p.x * s.scale.x, p.y * s.scale.y, p.z * s.scale.z});
    p = {p.x + s.at.x, p.y + s.at.y, p.z + s.at.z};
    d = unit(spin(q, {d.x * s.scale.x, d.y * s.scale.y, d.z * s.scale.z}));
}

void spawn(System& s, const Frame& f, float early) {
    const Emitter& e = *s.e;
    if (int(s.live.size()) >= std::min(e.most, 600)) return;
    Particle k{};
    float t = e.length > 0 ? s.time / e.length : 0;
    for (float& r : k.r) r = chance();
    k.life = std::max(0.001f, e.life.at(t, chance()));
    k.size = e.size.at(t, chance());
    k.turn = e.turn.at(t, chance());
    if (e.flip > 0 && chance() < e.flip) k.turn = -k.turn;
    k.color = e.color.at(t, chance());
    Vec3 d;
    place_particle(e, k.p, d);
    float v = e.velocity.at(t, chance());
    if (e.scaling == 2) { k.p = {k.p.x * f.s.x, k.p.y * f.s.y, k.p.z * f.s.z}; }
    k.v = {d.x * v, d.y * v, d.z * v};
    if (e.space) {
        Frame g = f;
        if (e.scaling == 2) g.s = {1, 1, 1};
        k.p = to_world3(g, k.p);
        k.v = spin(g.q, {k.v.x * g.s.x, k.v.y * g.s.y, k.v.z * g.s.z});
    }
    k.age = early;
    s.live.push_back(k);
}

// Smooth pseudo random field for the noise module; it does not repeat Unity's values.
float wobble(float x, float y, float s) { return std::sin(x * 1.7f + s) * std::cos(y * 1.3f - s * 0.7f) + 0.5f * std::sin(x * 3.1f - y * 2.3f + s * 1.9f); }

void run_system(int c, float dt) {
    System& s = system_state(c);
    if (!s.playing) return;
    const Emitter& e = *s.e;
    dt *= e.speed;
    if (dt <= 0) return;
    int n = comps[c].node;
    Frame f = frame_of(n, e.scaling);
    s.clock += dt;
    const float gravity = 1;
    for (Particle& p : s.live) {
        p.age += dt;
        float t = std::min(1.0f, p.age / p.life);
        float g = e.gravity.at(s.time / std::max(e.length, 0.01f), p.r[3]) * gravity;
        if (g != 0) {
            Vec3 w{gravity_x * g * dt, gravity_y * g * dt, 0};
            if (!e.space) w = spin(conj(f.q), w);
            p.v = {p.v.x + w.x, p.v.y + w.y, p.v.z + w.z};
        }
        if (e.force.on) {
            Vec3 w{e.force.x.at(t, p.r[0]) * dt, e.force.y.at(t, p.r[1]) * dt, 0};
            if (e.force.world && !e.space) w = spin(conj(f.q), w);
            else if (!e.force.world && e.space) w = spin(f.q, w);
            p.v = {p.v.x + w.x, p.v.y + w.y, p.v.z + w.z};
        }
        if (e.brake.on) {
            float len = std::sqrt(p.v.x * p.v.x + p.v.y * p.v.y + p.v.z * p.v.z), most = e.brake.most.at(t, p.r[0]), k = 1;
            if (len > most && len > 0) { float damp = 1 - std::exp(std::log(std::max(1e-4f, 1 - e.brake.dampen)) * dt * 30); k = (len + (most - len) * damp) / len; }
            k *= std::max(0.0f, 1 - e.brake.drag.at(t, p.r[1]) * dt);
            p.v = {p.v.x * k, p.v.y * k, p.v.z * k};
        }
        Vec3 v = p.v;
        if (e.push.on) {
            Vec3 w{e.push.x.at(t, p.r[0]), e.push.y.at(t, p.r[1]), 0};
            if (e.push.world && !e.space) w = spin(conj(f.q), w);
            else if (!e.push.world && e.space) w = spin(f.q, w);
            v = {v.x + w.x, v.y + w.y, v.z + w.z};
            float orbit = e.push.orbit.at(t, p.r[2]), radial = e.push.radial.at(t, p.r[2]), k = e.push.speed.at(t, p.r[3]);
            Vec3 mid = e.space ? f.at : Vec3{0, 0, 0};
            float dx = p.p.x - mid.x, dy = p.p.y - mid.y;
            if (orbit != 0) { float a = orbit * dt, ca = std::cos(a), sa = std::sin(a); p.p.x = mid.x + dx * ca - dy * sa; p.p.y = mid.y + dx * sa + dy * ca; }
            if (radial != 0) { float l = std::sqrt(dx * dx + dy * dy); if (l > 1e-5f) { v.x += dx / l * radial; v.y += dy / l * radial; } }
            v = {v.x * k, v.y * k, v.z * k};
        }
        if (e.noise.on) {
            float st = e.noise.strength.at(t, p.r[0]) / (e.noise.damp && e.noise.freq > 0 ? e.noise.freq : 1), q = e.noise.freq, sc = e.noise.scroll.at(t, p.r[1]) * s.clock;
            v.x += st * wobble(p.p.x * q * 6, p.p.y * q * 6, sc + 1.3f); v.y += st * wobble(p.p.y * q * 6, p.p.x * q * 6, sc + 7.9f);
        }
        p.p = {p.p.x + v.x * dt, p.p.y + v.y * dt, p.p.z + v.z * dt};
        p.speed_k = std::sqrt(v.x * v.x + v.y * v.y + v.z * v.z);
        if (e.spin_over.on) p.turn += e.spin_over.v.at(t, p.r[2]) * dt;
        if (e.trail.on && p.r[3] <= e.trail.ratio) {
            Vec3 at = p.p;
            float keep = e.trail.life.at(0, p.r[1]) * p.life;
            if (e.trail.world && !e.space) at = to_world3(f, at);
            float dx = 1, dy = 1;
            if (!p.tail.empty()) { dx = at.x - p.tail.back().first.x; dy = at.y - p.tail.back().first.y; }
            if (p.tail.empty() || dx * dx + dy * dy >= e.trail.gap * e.trail.gap) p.tail.push_back({at, s.clock});
            size_t old = 0;
            while (old < p.tail.size() && s.clock - p.tail[old].second > keep) ++old;
            if (p.tail.size() - old > 40) old = p.tail.size() - 40;
            p.tail.erase(p.tail.begin(), p.tail.begin() + long(old));
        }
    }
    s.live.erase(std::remove_if(s.live.begin(), s.live.end(), [](const Particle& p) { return p.age >= p.life; }), s.live.end());
    if (!s.emitting) { if (s.live.empty()) s.playing = false; return; }
    if (s.wait > 0) { s.wait -= dt; if (s.wait > 0) return; dt = -s.wait; s.wait = 0; }
    if (e.prewarm && e.loop && s.cycle == 0 && s.time == 0 && s.live.empty()) {  // as if it had run for a cycle already
        s.cycle = 1;
        for (int i = 0; i < 30; ++i) run_system(c, e.length / 30 / std::max(0.01f, e.speed));
        return;
    }
    float from = s.time, to = s.time + dt;
    if (e.emit.on) {
        for (const auto& b : e.emit.bursts)
            for (int i = 0; i < (b.cycles > 0 ? b.cycles : 1000); ++i) {
                float at = b.time + float(i) * b.gap;
                if (at >= std::min(to, e.length) && !(at == 0 && from == 0)) break;
                if (at < from || chance() > b.chance) continue;
                for (int k = f2i(b.count.at(from / std::max(e.length, 0.01f), chance()) + 0.5f); k > 0; --k) spawn(s, f, 0);
                if (b.gap <= 0) break;
            }
        s.owed += std::max(0.0f, e.emit.time.at(from / std::max(e.length, 0.01f), chance())) * dt;
        if (s.moved) { float dx = f.at.x - s.last.x, dy = f.at.y - s.last.y; s.owed += e.emit.way.at(0, chance()) * std::sqrt(dx * dx + dy * dy); }
        while (s.owed >= 1) { s.owed -= 1; spawn(s, f, 0); if (int(s.live.size()) >= e.most) { s.owed = 0; break; } }
    }
    s.last = f.at; s.moved = true;
    s.time = to;
    if (s.time >= e.length) {
        if (e.loop) { s.time -= e.length * std::floor(s.time / std::max(e.length, 0.01f)); ++s.cycle; }
        else s.emitting = false;
    }
}

// ---------- pictures

struct Line { int layer, order; bool world, loop; int mode; float width; Skin skin; Curve along; Gradient color; std::vector<Vec3> at; };
Pool<Line> lines;
Line& line_state(int c) {
    if (comps[c].data < 0) {
        Line l{};
        l.width = 1; l.world = true; l.skin = {-1, false, {}, 1, 1};
        if (int at = comps[c].prop) {
            Props p{at};
            l.layer = p.i(); l.order = p.i(); l.world = p.b(); l.loop = p.b(); p.i(); p.i(); l.mode = p.i(); l.width = p.f(); l.skin = p.skin(); l.along = p.curve(); l.color = p.gradient();
            for (int n = p.i(); n > 0; --n) l.at.push_back(p.v3());
        }
        comps[c].data = lines.add(l);
    }
    return lines.all[comps[c].data];
}

ui::Vertex vertex(float x, float y, float u, float v, const Rgba& c) { return {640 + x * 72, 360 - y * 72, u, v, packed(c)}; }
void quad(ui::Mesh& m, const ui::Vertex& a, const ui::Vertex& b, const ui::Vertex& c, const ui::Vertex& d) { for (const ui::Vertex* v : {&a, &b, &c, &a, &c, &d}) m.v.push_back(*v); }

// Joined quads through the points; width and colour by position along the strip.
template <class W, class C> void strip(ui::Mesh& m, const std::vector<Vec3>& p, W width, C color, float tile) {
    size_t n = p.size();
    if (n < 2) return;
    float total = 0, run = 0;
    for (size_t i = 1; i < n; ++i) { float dx = p[i].x - p[i - 1].x, dy = p[i].y - p[i - 1].y; total += std::sqrt(dx * dx + dy * dy); }
    if (total <= 0) return;
    ui::Vertex a{}, b{};
    for (size_t i = 0; i < n; ++i) {
        size_t q = i ? i - 1 : 0, r = i + 1 < n ? i + 1 : i;
        float dx = p[r].x - p[q].x, dy = p[r].y - p[q].y, l = std::sqrt(dx * dx + dy * dy);
        if (i) { float ex = p[i].x - p[i - 1].x, ey = p[i].y - p[i - 1].y; run += std::sqrt(ex * ex + ey * ey); }
        if (l < 1e-6f) { dx = 1; dy = 0; l = 1; }
        float t = run / total, w = width(t) / 2, nx = -dy / l * w, ny = dx / l * w, u = tile > 0 ? run * tile : t;
        Rgba c = color(t);
        ui::Vertex e = vertex(p[i].x + nx, p[i].y + ny, u, 0, c), f = vertex(p[i].x - nx, p[i].y - ny, u, 1, c);
        if (i) quad(m, a, e, f, b);
        a = e; b = f;
    }
}

ui::Mesh mesh_for(const Skin& s, int layer, int order, float z) {
    ui::Mesh m{};
    m.layer = layer; m.order = order; m.z = z; m.res = s.image; m.add = s.add;
    return m;
}

void draw_line(int c) {
    const Line& l = line_state(c);
    if (l.at.size() < 2) return;
    std::vector<Vec3> p = l.at;
    if (!l.world) { Frame f = frame_of(comps[c].node, 0); for (Vec3& v : p) v = to_world3(f, v); }
    if (l.loop) p.push_back(p[0]);
    ui::Mesh m = mesh_for(l.skin, l.layer, l.order, p[0].z);
    strip(m, p, [&](float t) { return l.width * (l.along.k.empty() ? 1 : l.along.at(t)); }, [&](float t) { return times(l.color.at(t), l.skin.tint); }, 0);
    menu->meshes.push_back(m);
}

void draw_system(int c) {
    const System& s = system_state(c);
    if (s.live.empty() || !s.e->draw.on) return;
    const Emitter& e = *s.e;
    Frame f = frame_of(comps[c].node, e.scaling);
    if (e.scaling == 2) f.s = {1, 1, 1};
    float grow = (std::fabs(f.s.x) + std::fabs(f.s.y)) / 2, largest = e.draw.largest * 2 * menu->camera.size;
    if (e.draw.mode != 5 && e.draw.mode != 2) {
        ui::Mesh m = mesh_for(e.draw.skin, e.draw.layer, e.draw.order, f.at.z);
        for (const Particle& p : s.live) {
            float t = std::min(1.0f, p.age / p.life), size = p.size;
            if (e.size_over.on) size *= e.size_over.v.at(t, p.r[0]);
            if (e.size_speed.on) size *= e.size_speed.v.at(std::min(1.0f, std::max(0.0f, (p.speed_k - e.size_speed.lo) / std::max(1e-4f, e.size_speed.hi - e.size_speed.lo))), p.r[0]);
            size = std::min(size * grow, largest);
            if (!(size > 0)) continue;
            Rgba col = times(p.color, e.draw.skin.tint);
            if (e.color_over.on) col = times(col, e.color_over.v.at(t, p.r[1]));
            Vec3 at = e.space ? p.p : to_world3(f, p.p);
            float u0 = 0, v0 = 0, u1 = 1, v1 = 1;
            if (e.sheet.on) {
                int all = e.sheet.type == 1 ? e.sheet.nx : e.sheet.nx * e.sheet.ny;
                float at_ = (e.sheet.start.at(0, p.r[2]) + e.sheet.frame.at(t, p.r[3]) * e.sheet.cycles);
                int k = std::max(0, int(at_ * float(all))) % all, row = e.sheet.type == 1 ? (e.sheet.row_mode == 1 ? int(p.r[1] * float(e.sheet.ny)) : e.sheet.row) : k / e.sheet.nx, col_ = k % e.sheet.nx;
                u0 = float(col_) / float(e.sheet.nx); u1 = u0 + 1 / float(e.sheet.nx); v0 = float(row) / float(e.sheet.ny); v1 = v0 + 1 / float(e.sheet.ny);
            }
            float ax, ay, bx, by;  // half axes
            if (e.draw.mode == 1) {
                Vec3 v = e.space ? p.v : spin(f.q, {p.v.x * f.s.x, p.v.y * f.s.y, p.v.z * f.s.z});
                float l = std::sqrt(v.x * v.x + v.y * v.y), len = size * e.draw.stretch + l * e.draw.stretch_speed;
                if (l < 1e-5f) { v.x = 1; v.y = 0; l = 1; }
                ax = v.x / l * len / 2; ay = v.y / l * len / 2; bx = -v.y / l * size / 2; by = v.x / l * size / 2;
                at.x -= ax; at.y -= ay;
            } else {
                float a = -p.turn;  // clockwise seen from the camera
                if (e.draw.align == 2 || (e.draw.align == 1 && !e.space)) a = angle_z(f.q) - p.turn;
                ax = std::cos(a) * size / 2; ay = std::sin(a) * size / 2; bx = -ay; by = ax;
                at.x += 2 * (ax * e.draw.px + bx * e.draw.py); at.y += 2 * (ay * e.draw.px + by * e.draw.py);
            }
            quad(m, vertex(at.x - ax + bx, at.y - ay + by, u0, v0, col), vertex(at.x + ax + bx, at.y + ay + by, u1, v0, col), vertex(at.x + ax - bx, at.y + ay - by, u1, v1, col), vertex(at.x - ax - bx, at.y - ay - by, u0, v1, col));
        }
        if (!m.v.empty()) menu->meshes.push_back(m);
    }
    if (e.trail.on) {
        ui::Mesh m = mesh_for(e.draw.trail.image >= 0 ? e.draw.trail : e.draw.skin, e.draw.layer, e.draw.order, f.at.z);
        const Rgba tint = e.draw.trail.image >= 0 ? e.draw.trail.tint : e.draw.skin.tint;
        for (const Particle& p : s.live) {
            if (p.tail.size() < 2) continue;
            std::vector<Vec3> w;
            for (size_t i = p.tail.size(); i-- > 0;) w.push_back(e.space || e.trail.world ? p.tail[i].first : to_world3(f, p.tail[i].first));
            float t = std::min(1.0f, p.age / p.life), size = (e.trail.sized ? p.size * (e.size_over.on ? e.size_over.v.at(t, p.r[0]) : 1) : 1) * grow;
            Rgba base = times(tint, e.trail.color.at(t, p.r[1]));
            if (e.trail.tinted) { base = times(base, p.color); if (e.color_over.on) base = times(base, e.color_over.v.at(t, p.r[1])); }
            strip(m, w, [&](float u) { return size * e.trail.width.at(u, p.r[2]); }, [&](float u) { return times(base, e.trail.along.at(u, p.r[2])); }, 0);
        }
        if (!m.v.empty()) menu->meshes.push_back(m);
    }
}

// ---------- slider

struct Slide { uint32_t fill, handle; int dir; float lo, hi, v; bool whole; };
Pool<Slide> slides;
Slide& slider_state(int c, Pairs* map = nullptr) {
    if (comps[c].data < 0) {
        Slide s{0, 0, 0, 0, 1, 0, false};
        if (int at = comps[c].prop) { Props p{at}; s.fill = p.u(); s.handle = p.u(); s.dir = p.i(); s.lo = p.f(); s.hi = p.f(); s.v = p.f(); s.whole = p.b(); }
        comps[c].data = slides.add(s);
    }
    Slide& s = slides.all[comps[c].data];
    if (map) { if (uint32_t q = map->find(s.fill)) s.fill = q; if (uint32_t q = map->find(s.handle)) s.handle = q; }
    return s;
}
void slider_show(int c) {
    const Slide& s = slider_state(c);
    float t = s.hi > s.lo ? std::min(1.0f, std::max(0.0f, (s.v - s.lo) / (s.hi - s.lo))) : 0;
    int axis = s.dir >= 2;
    bool back = s.dir & 1;
    if (s.fill && look(s.fill).type) {
        int n = node_of(s.fill), d = menu->nodes[n].draw;
        if (d >= 0 && menu->draws[d].kind == ui::kImage && menu->draws[d].w[0] == 3) menu->draws[d].w[3] = asu(t);
        else { objs[n].a0[axis] = back ? 1 - t : 0; objs[n].a1[axis] = back ? 1 : t; place(n); }
    }
    if (s.handle && look(s.handle).type) { int n = node_of(s.handle); objs[n].a0[axis] = objs[n].a1[axis] = back ? 1 - t : t; place(n); }
    menu->dirty = true;
}

// ---------- camera

struct Eye { float size; uint32_t back; };
Pool<Eye> eyes;
Eye& eye_state(int c) {
    if (comps[c].data < 0) { Eye e{5, 0x31304DFF}; if (int p = comps[c].prop) e = {prop_f(p), prop_u(p + 1)}; comps[c].data = eyes.add(e); }
    return eyes.all[comps[c].data];
}
int main_eye = -1;  // Camera.main

// ---------- pools

int copy_effect(const Comp& c) {
    switch (c.kind) {
        case kParticles: { System s = systems.all[c.data]; System n; n.e = s.e; return systems.add(n); }
        case kLine: return lines.add(lines.all[c.data]);
        case kSlider: return slides.add(slides.all[c.data]);
        case kCamera: return eyes.add(eyes.all[c.data]);
    }
    return -1;
}
void drop_effect(const Comp& c) {
    switch (c.kind) {
        case kParticles: systems.drop(c.data); break;
        case kLine: lines.drop(c.data); break;
        case kSlider: slides.drop(c.data); break;
        case kCamera: eyes.drop(c.data); break;
    }
}

void run_effects(float dt) {  // once per frame, after the scripts
    for (size_t c = 0; c < comps.size(); ++c)
        if (comps[c].kind == kParticles && comps[c].node >= 0 && comps[c].data >= 0 && system_state(int(c)).playing && menu->visible(comps[c].node)) run_system(int(c), dt);
}
void draw_effects() {
    menu->meshes.clear();
    for (size_t c = 0; c < comps.size(); ++c) {
        if (comps[c].node < 0 || (comps[c].kind != kParticles && comps[c].kind != kLine) || !(comps[c].flags & kEnabled) || objs[comps[c].node].prefab || !menu->visible(comps[c].node)) continue;
        if (comps[c].kind == kLine) draw_line(int(c)); else if (comps[c].data >= 0) draw_system(int(c));
    }
    menu->dirty = true;
}
