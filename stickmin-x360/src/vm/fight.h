// What the scripts of the fight ask of the engine beyond the menu. Part of unity.cpp, inside namespace h.

#define H(name) void name([[maybe_unused]] Cpu& c)

inline int at_node(Cpu& c) { return node_of(c.x[0]); }
inline void ret2(Cpu& c, float x, float y) { ss(c, 0, x); ss(c, 1, y); }
inline Vec3 vec(Cpu& c, int i) { return {gs(c, i), gs(c, i + 1), gs(c, i + 2)}; }
inline void retv(Cpu& c, Vec3 v) { ret3(c, v.x, v.y, v.z); }
inline Quat quat(Cpu& c, int i) { return {gs(c, i), gs(c, i + 1), gs(c, i + 2), gs(c, i + 3)}; }
inline void retq(Cpu& c, const Quat& q) { ss(c, 0, q.x); ss(c, 1, q.y); ss(c, 2, q.z); ss(c, 3, q.w); }

void refresh_camera() {
    if (!menu->live || main_eye < 0 || comps[main_eye].node < 0) return;
    const Eye& e = eye_state(main_eye);
    int n = comps[main_eye].node;
    float x = 0, y = 0;
    ui::Affine m = menu->world(n);  // the camera is not under a canvas
    x = (m.x - 640) / 72; y = (360 - m.y) / 72;
    if (menu->camera.x == x && menu->camera.y == y && menu->camera.size == e.size && menu->camera.back == e.back) return;
    menu->camera.x = x; menu->camera.y = y; menu->camera.size = e.size; menu->camera.back = e.back;
    menu->dirty = true;
}

// ---------- transforms

H(w_get_position) { refresh_camera(); int n = at_node(c); ui::Affine m = units(n); float z = 0, s; if (!space(n)) world_depth(n, z, s); ret3(c, m.x, m.y, z); }
H(w_set_position) { refresh_camera(); int n = at_node(c); move_to(n, gs(c, 0), gs(c, 1)); if (!space(n)) depth_to(n, gs(c, 2)); }
H(w_get_local) { ui::Node& n = nd(c); ret3(c, n.x, n.y, n.z); }
H(w_get_rotation) { retq(c, world_turn(at_node(c))); }
H(w_get_local_rotation) { retq(c, objs[at_node(c)].q); }
H(w_set_rotation) { turn_to(at_node(c), quat(c, 0)); }
H(w_set_local_rotation) { turn(at_node(c), quat(c, 0)); }
H(w_get_euler) { retv(c, euler_of(world_turn(at_node(c)))); }
H(w_get_local_euler) { retv(c, euler_of(objs[at_node(c)].q)); }
H(w_set_euler) { turn_to(at_node(c), from_euler(vec(c, 0))); }
H(w_set_local_euler) { turn(at_node(c), from_euler(vec(c, 0))); }
Vec3 whole_scale(int n) { return frame_of(n, 0).s; }
H(w_lossy) { retv(c, whole_scale(at_node(c))); }
H(w_root) { int n = at_node(c); while (menu->nodes[n].parent >= 0) n = menu->nodes[n].parent; ret(c, objs[n].tr); }
H(w_up) { retv(c, spin(world_turn(at_node(c)), {0, 1, 0})); }
H(w_right) { retv(c, spin(world_turn(at_node(c)), {1, 0, 0})); }
H(w_point) { retv(c, to_world3(frame_of(at_node(c), 0), vec(c, 0))); }
H(w_unpoint) { retv(c, to_local3(frame_of(at_node(c), 0), vec(c, 0))); }
H(w_direction) { retv(c, spin(world_turn(at_node(c)), vec(c, 0))); }
H(w_vector) { Frame f = frame_of(at_node(c), 0); f.at = {0, 0, 0}; retv(c, to_world3(f, vec(c, 0))); }
H(w_unvector) { Frame f = frame_of(at_node(c), 0); f.at = {0, 0, 0}; retv(c, to_local3(f, vec(c, 0))); }
void shift(int n, Vec3 v, bool own) {
    if (own) v = spin(world_turn(n), v);
    ui::Affine m = units(n);
    float z, s;
    world_depth(n, z, s);
    move_to(n, m.x + v.x, m.y + v.y);
    if (!space(n)) depth_to(n, z + v.z);
}
H(w_translate) { shift(at_node(c), vec(c, 0), true); }
H(w_translate_in) { shift(at_node(c), vec(c, 0), uint32_t(c.x[1]) == 1); }  // Space: World 0, Self 1
void spin_by(int n, const Quat& q, bool own) { if (own) turn(n, objs[n].q * q); else turn_to(n, q * world_turn(n)); }
H(w_rotate) { spin_by(at_node(c), from_euler(vec(c, 0)), true); }
H(w_rotate_in) { spin_by(at_node(c), from_euler(vec(c, 0)), uint32_t(c.x[1]) == 1); }
H(w_rotate_axis) { spin_by(at_node(c), about(vec(c, 0), gs(c, 3)), true); }
H(w_child_of) { int n = at_node(c), p = c.x[1] ? node_of(c.x[1]) : -1; while (n >= 0 && n != p) n = menu->nodes[n].parent; ret(c, p >= 0 && n == p); }
H(w_changed) {
    int n = at_node(c);
    ui::Affine m = units(n);
    for (const auto& e : unchanged) if (e.first == objs[n].tr) return ret(c, std::memcmp(&e.second, &m, sizeof m) != 0);
    ret(c, 1);
}
H(w_set_changed) {
    int n = at_node(c);
    unchanged.erase(std::remove_if(unchanged.begin(), unchanged.end(), [&](const std::pair<uint32_t, ui::Affine>& e) { return e.first == objs[n].tr; }), unchanged.end());
    if (!b(c, 1)) unchanged.push_back({objs[n].tr, units(n)});
}
void adopt_child(int n, int p, bool stay) {
    int old = menu->nodes[n].parent;
    if (old == p) return;
    bool was = menu->visible(n);
    ui::Affine w = units(n);
    Quat q = world_turn(n);
    Vec3 s = whole_scale(n);
    float z, sz;
    world_depth(n, z, sz);
    if (old >= 0) { auto& k = objs[old].kids; k.erase(std::remove(k.begin(), k.end(), n), k.end()); relink(old); }
    menu->nodes[n].parent = p;
    if (p >= 0) { objs[p].kids.push_back(n); relink(p); }
    if (stay) {
        Vec3 r = p >= 0 ? whole_scale(p) : Vec3{1, 1, 1};
        auto over = [](float a, float b) { return std::fabs(b) > 1e-6f ? a / b : a; };
        // between the world and a canvas the unit of length changes too
        int from = old < 0 ? 0 : space(old), to = p < 0 ? 0 : space(p);
        auto unit_of = [](int k) { return k == 1 ? 1.0f : k == 2 ? menu->camera.size / 360 : 1.0f; };
        float f = unit_of(from) / unit_of(to);
        ui::Node& d = menu->nodes[n];
        d.sx = over(s.x, r.x) * f; d.sy = over(s.y, r.y) * f; d.sz = over(s.z, r.z);
        turn_to(n, q);
        move_to(n, w.x, w.y);
        depth_to(n, z);
        if (objs[n].rect && p >= 0) derive(n);
    } else if (objs[n].rect && p >= 0) place(n);
    if (p >= 0) arrange(p);
    if (old >= 0) arrange(old);
    trace("parent", n);
    menu->dirty = true;
    if (!was && menu->visible(n)) wake(n);
    else if (was && !menu->visible(n)) hush(n);
    else if (was) reattach(n);
}
H(w_set_parent) { adopt_child(at_node(c), c.x[1] ? node_of(c.x[1]) : -1, true); }
H(w_set_parent_b) { adopt_child(at_node(c), c.x[1] ? node_of(c.x[1]) : -1, b(c, 2)); }

// foreach over a Transform
uint32_t walker = 0, walker_slots = 0, generic_method = 0;  // its class and the entry points behind IEnumerator
void make_walker() {
    walker = alloc(0x400); walker_slots = alloc(0x40); generic_method = alloc(32);
    w64(generic_method, kSpecialEntry); w64(generic_method + 8, kSpecialEntry);
    for (uint32_t i = 0; i < 4; ++i) { w64(walker_slots + 16 * i, kSpecialEntry + 4 * (i + 1)); }
}
H(w_enumerate) { uint32_t p = alloc(48); w64(p, walker); w64(p + 16, objs[at_node(c)].tr); w32(p + 24, 0); ret(c, p); }
H(w_interface) { if (r32(c.x[0]) == walker) return ret(c, walker_slots + 16 * uint32_t(c.x[2])); rt_interface(c); }

// ---------- quaternions and vectors

H(q_axis) { retq(c, about(vec(c, 1), gs(c, 0))); }
H(q_times) { retv(c, spin(quat(c, 0), vec(c, 4))); }
H(q_inverse) { retq(c, conj(quat(c, 0))); }
H(q_to_euler) { Vec3 e = euler_of(quat(c, 0)); ret3(c, e.x * kRad, e.y * kRad, e.z * kRad); }
H(q_positive) { Vec3 v = vec(c, 0); ret3(c, positive(v.x), positive(v.y), positive(v.z)); }
H(v_smooth) {  // Vector3.SmoothDamp
    Vec3 cur = vec(c, 0), to = vec(c, 3);
    uint64_t ref = c.x[0];
    float t = std::max(0.0001f, gs(c, 6)), most = gs(c, 7) * t, dt = asf(r32(c.sp)), w = 2 / t, x = w * dt, e = 1 / (1 + x + 0.48f * x * x + 0.235f * x * x * x);
    if (dt <= 0) return retv(c, cur);
    float a[3] = {cur.x, cur.y, cur.z}, g[3] = {to.x, to.y, to.z}, d[3], out[3], len = 0;
    for (int i = 0; i < 3; ++i) { d[i] = a[i] - g[i]; len += d[i] * d[i]; }
    len = std::sqrt(len);
    float dot = 0;
    for (int i = 0; i < 3; ++i) {
        if (len > most) d[i] *= most / len;
        float v = asf(r32(ref + 4 * uint32_t(i))), tmp = (v + w * d[i]) * dt;
        w32(ref + 4 * uint32_t(i), asu((v - w * tmp) * e));
        out[i] = a[i] - d[i] + (d[i] + tmp) * e;
        dot += (g[i] - a[i]) * (out[i] - g[i]);
    }
    if (dot > 0) for (int i = 0; i < 3; ++i) { out[i] = g[i]; w32(ref + 4 * uint32_t(i), 0); }
    ret3(c, out[0], out[1], out[2]);
}
H(rnd_value) { retf(c, fixed_random ? 0 : float(int(roll() >> 8)) / 16777215.0f); }
H(rnd_circle) { float a = 6.2831853f * float(int(roll() >> 8)) / 16777216.0f, r = std::sqrt(float(int(roll() >> 8)) / 16777216.0f); ret2(c, r * std::cos(a), r * std::sin(a)); }

// ---------- objects

H(o_layer) { ret(c, objs[at_node(c)].layer); }
H(o_set_layer) { int n = at_node(c); uint32_t l = uint32_t(c.x[1]) & 31; if (objs[n].layer == l) return; objs[n].layer = l; refilter(n); }
H(o_tag) { ret(c, str(objs[at_node(c)].tag)); }
H(o_set_tag) { objs[at_node(c)].tag = lasting(str(c.x[1])); }
H(o_find) {
    std::string n = str(c.x[0]);
    size_t slash = n.rfind('/');
    std::string last = slash == std::string::npos ? n : n.substr(slash + 1);
    for (size_t i = 0; i < objs.size(); ++i) {
        if (objs[i].dead || objs[i].prefab || last != menu->nodes[i].name || !menu->visible(int(i))) continue;
        if (slash != std::string::npos) { std::string p = "/" + path(int(i)), w = n[0] == '/' ? n : "/" + n; if (p.size() < w.size() || p.compare(p.size() - w.size(), w.size(), w)) continue; }
        return ret(c, objs[i].go);
    }
    ret(c, 0);
}
H(o_find_tag) { std::string t = str(c.x[0]); for (size_t i = 0; i < objs.size(); ++i) if (!objs[i].dead && t == objs[i].tag && menu->visible(int(i))) return ret(c, objs[i].go); ret(c, 0); }
std::vector<uint32_t> all_of(uint32_t k, bool one) {
    std::vector<uint32_t> v;
    static uint32_t script = klass("UnityEngine.MonoBehaviour");
    if (menu->live && is_a(k, script)) {
        for (int i : order) if (comps[i].node >= 0 && is_a(comps[i].klass, k) && menu->visible(comps[i].node)) { v.push_back(comps[i].ptr); if (one) return v; }
        if (!v.empty()) return v;
    }
    for (const Comp& i : comps) if (i.node >= 0 && !objs[i.node].prefab && is_a(i.klass, k) && menu->visible(i.node)) { v.push_back(i.ptr); if (one) break; }
    return v;
}
void ret_list(Cpu& c, uint32_t array_class, const std::vector<uint32_t>& v) {
    uint32_t a = array(array_class, uint32_t(v.size()));
    for (size_t i = 0; i < v.size(); ++i) w64(a + 32 + 8 * i, v[i]);
    ret(c, a);
}
H(o_first) { auto v = all_of(wanted(c.x[0]), true); ret(c, v.empty() ? 0 : v[0]); }
H(o_all) { ret_list(c, r32(c.x[0] + kMethodArray), all_of(wanted(c.x[0]), false)); }
H(o_in_parent) { uint32_t k = wanted(c.x[1]); for (int n = at_node(c); n >= 0; n = menu->nodes[n].parent) for (int i : objs[n].comps) if (is_a(comps[i].klass, k)) return ret(c, comps[i].ptr); ret(c, 0); }
H(o_try) { std::vector<uint32_t> v; gather(at_node(c), wanted(c.x[2]), false, true, v); w64(c.x[1], v.empty() ? 0 : v[0]); ret(c, !v.empty()); }
int make_object(uint32_t go, const std::string& name, bool rect) {
    int n = new_node();
    ui::Node d{};
    d.name = lasting(name); d.parent = -1; d.draw = -1; d.flags = ui::kActive; d.m[0] = d.m[3] = 1; d.sx = d.sy = d.sz = 1; d.first = d.next = -1; d.tint = ~0u;
    objs[n] = Object{};
    Object& o = objs[n];
    for (int i = 0; i < 2; ++i) o.a0[i] = o.a1[i] = o.pivot[i] = 0.5f;
    o.go = go; o.rect = rect; o.tag = "Untagged";
    if (rect) { o.sd[0] = o.sd[1] = 100; d.rect = {-50, -50, 100, 100}; }
    menu->nodes[n] = d;
    w64(go + 16, 1);
    bind(go, kNodeRef, n);
    static uint32_t plain = klass("UnityEngine.Transform"), shaped = klass("UnityEngine.RectTransform");
    Comp t{};
    t.klass = rect && shaped ? shaped : plain; t.node = n; t.kind = kTransform; t.flags = kEnabled; t.draw = -1;
    t.ptr = object(t.klass, 0x40);
    w64(t.ptr + 16, 1);
    int i = new_comp(t);
    bind(t.ptr, kCompRef, i);
    objs[n].tr = t.ptr;
    objs[n].comps.push_back(i);
    menu->dirty = true;
    return n;
}
uint32_t add_to(int n, uint32_t k) {
    Cpu keep = cpu;
    uint32_t mi = alloc(0x60);
    w64(mi + kMethodClass, k);
    cpu.x[0] = objs[n].go; cpu.x[1] = mi;
    add_component(cpu);
    uint32_t p = uint32_t(cpu.x[0]);
    cpu = keep;
    if (std::string(class_name(k)) == "UnityEngine.UI.Image") {
        ui::Draw d{};
        d.kind = ui::kImage; d.res = -1; d.color = ~0u; d.flags = 1;
        int i = new_draw(d);
        menu->nodes[n].draw = i;
        Comp& q = comp_of(p);
        q.kind = kImage; q.draw = i;
    }
    return p;
}
H(o_ctor) { make_object(uint32_t(c.x[0]), str(c.x[1]), false); }
H(o_ctor_types) {
    std::vector<uint32_t> k;
    bool rect = false;
    for (uint32_t i = 0; i < r32(c.x[2] + 24); ++i) { uint64_t t = r64(c.x[2] + 32 + 8 * i); if (t) k.push_back(r32(t)); }
    for (uint32_t i : k) { std::string s = class_name(i); if (s == "UnityEngine.RectTransform" || s.compare(0, 15, "UnityEngine.UI.") == 0) rect = true; }
    int n = make_object(uint32_t(c.x[0]), str(c.x[1]), rect);
    for (uint32_t i : k) if (std::string s = class_name(i); s != "UnityEngine.RectTransform" && s != "UnityEngine.CanvasRenderer") add_to(n, i);
}
H(o_keep) { int n = at_node(c); while (menu->nodes[n].parent >= 0) n = menu->nodes[n].parent; objs[n].stays = true; }
H(o_inst_parent_b) { int from = node_of(c.x[0]); (void)from; bool stay = b(c, 2); clone(c, c.x[1], false); if (stay && c.x[1]) note("instantiate keeping the world position", c.x[0]); }
H(w_enable) {
    Ref r = look(c.x[0]);
    if (r.type != kCompRef) fault(c.x[0]);
    int i = r.index;
    bool on = b(c, 1), was = comps[i].flags & kEnabled;
    int n = comps[i].node;
    uint32_t k = comps[i].kind;
    if (on != was && !on) physics_off(i);
    enable(c);
    if (on != was && on && physical(k) && menu->visible(n)) physics_on({n});
}

// ---------- rigid bodies

int body_index(Cpu& c) { Ref r = look(c.x[0]); if (r.type != kCompRef || comps[r.index].kind != kRigidbody) fault(c.x[0]); return r.index; }
Body& body(Cpu& c) { return body_state(body_index(c)); }
H(pointer_at) { ret2(c, asf(r32(c.x[0] + 260)), asf(r32(c.x[0] + 264))); }
H(b_velocity) { Body& b = body(c); b2Vec2 v = b.b ? b.b->GetLinearVelocity() : b2Vec2(0, 0); ret2(c, v.x, v.y); }
H(b_set_velocity) { Body& b = body(c); if (b.b) b.b->SetLinearVelocity({gs(c, 0), gs(c, 1)}); }
H(b_spin) { Body& b = body(c); retf(c, b.b ? b.b->GetAngularVelocity() / kRad : 0); }
H(b_set_spin) { Body& b = body(c); if (b.b) b.b->SetAngularVelocity(gs(c, 0) * kRad); }
H(b_position) { int i = body_index(c); Body& b = body_state(i); if (b.b) { b2Vec2 p = b.b->GetPosition(); return ret2(c, p.x, p.y); } ui::Affine m = units(comps[i].node); ret2(c, m.x, m.y); }
H(b_set_position) { int i = body_index(c); Body& b = body_state(i); if (b.b) { b.b->SetTransform({gs(c, 0), gs(c, 1)}, b.b->GetAngle()); b.b->SetAwake(true); } else move_to(comps[i].node, gs(c, 0), gs(c, 1)); }
H(b_rotation) { int i = body_index(c); Body& b = body_state(i); retf(c, (b.b ? b.b->GetAngle() : angle_z(world_turn(comps[i].node))) / kRad); }
H(b_set_rotation) { int i = body_index(c); Body& b = body_state(i); float a = gs(c, 0) * kRad; if (b.b) { b.b->SetTransform(b.b->GetPosition(), a); b.b->SetAwake(true); } else turn_to(comps[i].node, around_z(a)); }
H(b_move) { Body& b = body(c); if (b.b) { b.moving = true; b.mx = gs(c, 0); b.my = gs(c, 1); b.b->SetAwake(true); } }
H(b_turn) { Body& b = body(c); if (b.b) { b.turning = true; b.ma = gs(c, 0) * kRad; b.b->SetAwake(true); } }
H(b_turn_q) { Body& b = body(c); if (b.b) { b.turning = true; float a = angle_z(quat(c, 0)), now = b.b->GetAngle(); b.ma = now + std::remainder(a - now, 6.28318530718f); b.b->SetAwake(true); } }
void push(Body& b, b2Vec2 f, bool impulse) { if (!b.b || b.b->GetType() != b2_dynamicBody) return; if (impulse) b.b->ApplyLinearImpulseToCenter(f, true); else b.b->ApplyForceToCenter(f, true); }
H(b_force) { push(body(c), {gs(c, 0), gs(c, 1)}, false); }
H(b_force_m) { push(body(c), {gs(c, 0), gs(c, 1)}, uint32_t(c.x[1]) == 1); }
H(b_own_force) { Body& b = body(c); if (b.b) push(b, b.b->GetWorldVector({gs(c, 0), gs(c, 1)}), false); }
H(b_own_force_m) { Body& b = body(c); if (b.b) push(b, b.b->GetWorldVector({gs(c, 0), gs(c, 1)}), uint32_t(c.x[1]) == 1); }
H(b_torque) { Body& b = body(c); if (b.b) b.b->ApplyTorque(gs(c, 0), true); }
H(b_torque_m) { Body& b = body(c); if (b.b) { if (uint32_t(c.x[1]) == 1) b.b->ApplyAngularImpulse(gs(c, 0), true); else b.b->ApplyTorque(gs(c, 0), true); } }
H(b_point) { int i = body_index(c); Body& b = body_state(i); if (b.b) { b2Vec2 p = b.b->GetWorldPoint({gs(c, 0), gs(c, 1)}); return ret2(c, p.x, p.y); } Vec3 v = to_world3(frame_of(comps[i].node, 0), {gs(c, 0), gs(c, 1), 0}); ret2(c, v.x, v.y); }
H(b_type) { ret(c, uint32_t(body(c).type)); }
H(b_set_type) { Body& b = body(c); b.type = i32(c, 1); apply_kind(b); }
H(b_mass) { retf(c, body(c).mass); }
H(b_set_mass) { Body& b = body(c); b.mass = std::min(1e6f, std::max(1e-4f, gs(c, 0))); set_mass(b); }
H(b_drag) { retf(c, body(c).drag); }
H(b_set_drag) { Body& b = body(c); b.drag = gs(c, 0); if (b.b) b.b->SetLinearDamping(b.drag); }
H(b_set_turn_drag) { Body& b = body(c); b.turn_drag = gs(c, 0); if (b.b) b.b->SetAngularDamping(b.turn_drag); }
H(b_gravity) { retf(c, body(c).gravity); }
H(b_set_gravity) { Body& b = body(c); b.gravity = gs(c, 0); if (b.b) { b.b->SetGravityScale(b.gravity); b.b->SetAwake(true); } }
H(b_freeze) { ret(c, body(c).freeze); }
void freeze_to(Body& b, uint32_t f) { if (b.freeze == f) return; b.freeze = f; apply_kind(b); if (b.b) { if (f & 4) b.b->SetAngularVelocity(0); b.b->SetAwake(true); } }
H(b_set_freeze) { freeze_to(body(c), uint32_t(c.x[1])); }
H(b_set_freeze_turn) { Body& b_ = body(c); freeze_to(b_, (b_.freeze & 3) | (b(c, 1) ? 4 : 0)); }
H(b_set_simulated) { Body& k = body(c); k.simulated = b(c, 1); if (k.b && k.b->IsEnabled() != k.simulated) k.b->SetEnabled(k.simulated); }

// ---------- joints and effectors

int joint_index(Cpu& c) { Ref r = look(c.x[0]); if (r.type != kCompRef || comps[r.index].kind != kJoint) fault(c.x[0]); return r.index; }
void rejoint(int i) { if (simulating && comps[i].flags & kEnabled && menu->visible(comps[i].node)) build_joint(i); }
b2RevoluteJoint* hinge(Joint& j) { return j.type == 0 ? static_cast<b2RevoluteJoint*>(j.j) : nullptr; }
H(j_body) { int n = comps[joint_index(c)].node; for (int k : objs[n].comps) if (comps[k].kind == kRigidbody) return ret(c, comps[k].ptr); ret(c, 0); }
H(j_other) { ret(c, joint_state(joint_index(c)).other); }
H(j_set_other) { int i = joint_index(c); Joint& j = joint_state(i); if (j.other == c.x[1]) return; j.other = uint32_t(c.x[1]); rejoint(i); }
H(j_set_collide) { int i = joint_index(c); joint_state(i).collide = b(c, 1); rejoint(i); }
H(j_anchor) { Joint& j = joint_state(joint_index(c)); ret2(c, j.ax, j.ay); }
H(j_set_anchor) { int i = joint_index(c); Joint& j = joint_state(i); if (j.ax == gs(c, 0) && j.ay == gs(c, 1)) return; j.ax = gs(c, 0); j.ay = gs(c, 1); rejoint(i); }
H(j_far_anchor) {
    int i = joint_index(c);
    Joint& j = joint_state(i);
    if (!j.automatic) return ret2(c, j.bx, j.by);
    b2Vec2 w;
    if (j.j) w = j.j->GetAnchorB(); else { ui::Affine m = units(comps[i].node); w = {m.px(j.ax, j.ay), m.py(j.ax, j.ay)}; }
    float x = w.x, y = w.y;
    if (j.other && look(j.other).type == kCompRef) inverse(units(comps[look(j.other).index].node), w.x, w.y, x, y);
    ret2(c, x, y);
}
H(j_set_far_anchor) { int i = joint_index(c); Joint& j = joint_state(i); j.automatic = false; if (j.bx == gs(c, 0) && j.by == gs(c, 1) && j.j) return; j.bx = gs(c, 0); j.by = gs(c, 1); rejoint(i); }
H(j_angle) { Joint& j = joint_state(joint_index(c)); retf(c, hinge(j) ? hinge(j)->GetJointAngle() / kRad : 0); }
H(j_limits) { Joint& j = joint_state(joint_index(c)); ret2(c, j.lo, j.hi); }
void limit(Joint& j) { if (b2RevoluteJoint* h = hinge(j)) { h->SetLimits(std::min(j.lo, j.hi) * kRad, std::max(j.lo, j.hi) * kRad); h->EnableLimit(j.limits); } }
H(j_set_limits) { Joint& j = joint_state(joint_index(c)); j.lo = gs(c, 0); j.hi = gs(c, 1); j.limits = true; limit(j); }
H(j_use_limits) { Joint& j = joint_state(joint_index(c)); j.limits = b(c, 1); limit(j); }
void drive(Joint& j) { if (b2RevoluteJoint* h = hinge(j)) { h->SetMotorSpeed(j.speed * kRad); h->SetMaxMotorTorque(j.torque); h->EnableMotor(j.motor); } }
H(j_motor) { Joint& j = joint_state(joint_index(c)); ret2(c, j.speed, j.torque); }
H(j_set_motor) { Joint& j = joint_state(joint_index(c)); j.speed = gs(c, 0); j.torque = gs(c, 1); j.motor = true; drive(j); }
H(j_use_motor) { Joint& j = joint_state(joint_index(c)); j.motor = b(c, 1); drive(j); }
H(j_distance) { retf(c, joint_state(joint_index(c)).distance); }
H(j_set_distance) {
    int i = joint_index(c);
    Joint& j = joint_state(i);
    j.distance = gs(c, 0);
    if (j.type == 2 && j.j) {
        auto* d = static_cast<b2DistanceJoint*>(j.j);
        float l = std::max(0.005f, j.distance);
        d->SetMinLength(0); d->SetMaxLength(l); d->SetMinLength(j.at_most ? 0 : l); d->SetLength(l);
        d->GetBodyA()->SetAwake(true); d->GetBodyB()->SetAwake(true);
    }
}
H(j_at_most) { int i = joint_index(c); joint_state(i).at_most = b(c, 1); rejoint(i); }
template <int At> H(word_set) { w32(c.x[0] + At, asu(gs(c, 0))); }
int effector_index(Cpu& c) { Ref r = look(c.x[0]); if (r.type != kCompRef || comps[r.index].kind != kEffector) fault(c.x[0]); return r.index; }
H(e_force) { retf(c, effector_state(effector_index(c)).force); }
H(e_set_force) { effector_state(effector_index(c)).force = gs(c, 0); }
H(e_set_angle) { effector_state(effector_index(c)).extra = gs(c, 0); }
H(e_set_drag) { effector_state(effector_index(c)).drag = gs(c, 0); }
H(e_mask) { ret(c, effector_state(effector_index(c)).mask); }
H(e_set_mask) { effector_state(effector_index(c)).mask = uint32_t(c.x[1]); }

// ---------- colliders, contacts, queries

int collider_index(Cpu& c) { Ref r = look(c.x[0]); if (r.type != kCompRef || comps[r.index].kind != kCollider) fault(c.x[0]); return r.index; }
void reshape(int i) {
    const Collider& k = collider_state(i);
    comps[i].aux[0] = asu(k.ox); comps[i].aux[1] = asu(k.oy); comps[i].aux[2] = asu(k.w); comps[i].aux[3] = asu(k.h);
    if (simulating && std::find(live_colliders.begin(), live_colliders.end(), i) != live_colliders.end()) build_fixtures(i);
}
H(c_offset) { Collider& k = collider_state(collider_index(c)); ret2(c, k.ox, k.oy); }
H(c_set_offset) { int i = collider_index(c); Collider& k = collider_state(i); if (k.ox == gs(c, 0) && k.oy == gs(c, 1)) return; k.ox = gs(c, 0); k.oy = gs(c, 1); reshape(i); }
H(c_size) { Collider& k = collider_state(collider_index(c)); ret2(c, k.w, k.h); }
H(c_set_size) { int i = collider_index(c); Collider& k = collider_state(i); if (k.w == gs(c, 0) && k.h == gs(c, 1)) return; k.w = gs(c, 0); k.h = gs(c, 1); reshape(i); }
H(c_set_radius) { int i = collider_index(c); Collider& k = collider_state(i); if (k.w == 2 * gs(c, 0)) return; k.w = k.h = 2 * gs(c, 0); reshape(i); }
H(c_trigger) { ret(c, collider_state(collider_index(c)).trigger); }
H(c_set_trigger) { int i = collider_index(c); Collider& k = collider_state(i); bool on = b(c, 1); if (k.trigger == on) return; k.trigger = on; for (Touch& t : touches) if (!t.gone && (t.a == i || t.b == i)) t.over = true; reshape(i); }
H(c_body) { int k = body_over(comps[collider_index(c)].node); ret(c, k >= 0 ? comps[k].ptr : 0); }
H(c_closest) {
    int i = collider_index(c);
    b2Vec2 p(gs(c, 0), gs(c, 1)), best = p;
    float least = 1e30f;
    for (b2Fixture* f : collider_state(i).fixtures) {
        if (f->TestPoint(p)) return ret2(c, p.x, p.y);
        b2CircleShape dot;
        dot.m_radius = 0;
        for (int k = 0; k < f->GetShape()->GetChildCount(); ++k) {
            b2DistanceInput in;
            in.proxyA.Set(f->GetShape(), k); in.proxyB.Set(&dot, 0); in.transformA = f->GetBody()->GetTransform(); in.transformB = b2Transform(p, b2Rot(0)); in.useRadii = true;
            b2SimplexCache cache;
            cache.count = 0;
            b2DistanceOutput out;
            b2Distance(&out, &cache, &in);
            if (out.distance < least) { least = out.distance; best = out.pointA; }
        }
    }
    ret2(c, best.x, best.y);
}
H(hit_other) { ret(c, r32(c.x[0] + 16)); }
H(hit_own) { ret(c, r32(c.x[0] + 20)); }
H(hit_body) { ret(c, r32(c.x[0] + 24)); }
H(hit_own_body) { ret(c, r32(c.x[0] + 28)); }
int hit_node(Cpu& c) { uint32_t p = r32(c.x[0] + 24); return node_of(p ? p : r32(c.x[0] + 16)); }
H(hit_object) { ret(c, objs[hit_node(c)].go); }
H(hit_transform) { ret(c, objs[hit_node(c)].tr); }
H(hit_speed) { ret2(c, asf(r32(c.x[0] + 32)), asf(r32(c.x[0] + 36))); }
H(hit_count) { ret(c, r32(c.x[0] + 44)); }
H(hit_contact) {  // ContactPoint2D by value, 56 bytes
    uint64_t p = c.x[0], o = c.x[8];
    uint32_t i = uint32_t(c.x[1]), n = r32(p + 44);
    if (i >= n) { if (!n) { for (uint32_t k = 0; k < 56; k += 4) w32(o + k, 0); return; } unreachable(c.x[30]); }
    w64(o, r64(p + 0x50 + 8 * i)); w64(o + 8, r64(p + 0x60)); w64(o + 16, r64(p + 32));
    w32(o + 24, 0); w32(o + 28, 0); w32(o + 32, 0);
    for (uint32_t k = 0; k < 4; ++k) w32(o + 36 + 4 * k, r32(p + 16 + 4 * k));
    w32(o + 52, 1);
}
template <int At> H(pair_at) { ret2(c, asf(r32(c.x[0] + At)), asf(r32(c.x[0] + At + 4))); }
template <int At> H(float_at) { retf(c, asf(r32(c.x[0] + At))); }
H(ray_collider) { ret(c, r32(c.x[0] + 32)); }
H(ray_body) { uint32_t k = r32(c.x[0] + 32); if (!k) return ret(c, 0); int i = body_over(node_of(k)); ret(c, i >= 0 ? comps[i].ptr : 0); }
H(ray_transform) { uint32_t k = r32(c.x[0] + 32); if (!k) return ret(c, 0); int i = body_over(node_of(k)); ret(c, objs[i >= 0 ? comps[i].node : node_of(k)].tr); }
void hits(Cpu& c, const std::vector<Hit>& v) {
    uint64_t a = c.x[0];
    uint32_t n = std::min(uint32_t(v.size()), r32(a + 24));
    for (uint32_t i = 0; i < n; ++i) {
        uint64_t p = a + 32 + 36 * i;
        const float f[8] = {v[i].centre.x, v[i].centre.y, v[i].at.x, v[i].at.y, v[i].normal.x, v[i].normal.y, v[i].distance, v[i].fraction};
        for (uint32_t k = 0; k < 8; ++k) w32(p + 4 * k, asu(f[k]));
        w32(p + 32, comps[v[i].c].ptr);
    }
    ret(c, n);
}
constexpr uint32_t kUsual = ~4u;  // Physics2D.DefaultRaycastLayers: everything but Ignore Raycast
H(ray_line) { b2Vec2 a(gs(c, 0), gs(c, 1)), z(gs(c, 2), gs(c, 3)); hits(c, sweep(a, z - a, (z - a).Length(), 0, uint32_t(c.x[1]))); }
H(ray_cast) { hits(c, sweep({gs(c, 0), gs(c, 1)}, {gs(c, 2), gs(c, 3)}, gs(c, 4), 0, uint32_t(c.x[1]))); }
H(ray_circle) { hits(c, sweep({gs(c, 0), gs(c, 1)}, {gs(c, 3), gs(c, 4)}, gs(c, 5), gs(c, 2), kUsual)); }
H(p_ignore) {
    if (!c.x[0] || !c.x[1]) return;
    ignored.push_back({uint32_t(c.x[0]), uint32_t(c.x[1])});
    for (int i = 0; i < 2; ++i) if (Ref r = look(c.x[i]); r.type == kCompRef && comps[r.index].data >= 0) for (b2Fixture* f : collider_state(r.index).fixtures) f->Refilter();
}
H(p_gravity) { ret2(c, gravity_x, gravity_y); }
H(p_set_gravity) { gravity_x = gs(c, 0); gravity_y = gs(c, 1); for (int i : live_bodies) if (body_state(i).b->GetType() == b2_dynamicBody) body_state(i).b->SetAwake(true); }
H(layer_name) {
    static const char* const names[32] = {"Default", "TransparentFX", "Ignore Raycast", "", "Water", "UI", "", "UI_Stickman", "blue", "arme", "map", "red", "arme2", "end", "ray", "Press", "Ball", "Menu", "SolBleu", "SolRouge",
                                          "invicible", "AIAvoid", "green", "purple", "arme3", "arme4", "SolVert", "SolViolet", "PlayerSprite", "", "", ""};
    std::string n = str(c.x[0]);
    for (uint32_t i = 0; i < 32; ++i) if (*names[i] && n == names[i]) return ret(c, i);
    ret(c, ~0u);
}

// ---------- camera and canvases

int eye_index(uint64_t p) { Ref r = look(p); if (r.type != kCompRef || comps[r.index].kind != kCamera) fault(p); return r.index; }
H(eye_main) { if (menu->live) return ret(c, main_eye >= 0 ? comps[main_eye].ptr : 0); main_camera(c); }
H(eye_size) { retf(c, eye_state(eye_index(c.x[0])).size); }
H(eye_set_size) { eye_state(eye_index(c.x[0])).size = std::max(0.01f, gs(c, 0)); refresh_camera(); }
H(eye_set_back) { eye_state(eye_index(c.x[0])).back = pack(c) | 255; refresh_camera(); }
H(eye_to_world) { refresh_camera(); const ui::Camera& e = menu->camera; float k = menu->live ? e.size / 360 : 1 / 72.0f; ret3(c, e.x + (gs(c, 0) - 640) * k, e.y + (gs(c, 1) - 360) * k, gs(c, 2)); }
H(world_to_screen) {  // (camera, point)
    float x = gs(c, 0), y = gs(c, 1);
    if (!c.x[0]) return ret2(c, x, y);
    refresh_camera();
    const ui::Camera& e = menu->camera;
    float k = menu->live ? 360 / e.size : 72;
    ret2(c, 640 + (x - e.x) * k, 360 + (y - e.y) * k);
}
ui::Affine on_screen(int n) { ui::Affine m = menu->world(n); return menu->live && !space(n) ? menu->eye() * m : m; }
H(screen_to_rect) { refresh_camera(); float u = 0, v = 0; bool ok = inverse(on_screen(at_node(c)), gs(c, 0), 720 - gs(c, 1), u, v); w32(c.x[2], asu(u)); w32(c.x[2] + 4, asu(v)); ret(c, ok); }
int canvas_over(int n, bool top) { int f = -1; for (; n >= 0; n = menu->nodes[n].parent) for (int i : objs[n].comps) if (comps[i].kind == kCanvas) { f = i; if (!top) return f; } return f; }
H(g_canvas) { int i = canvas_over(at_node(c), false); ret(c, i >= 0 ? comps[i].ptr : 0); }
H(g_root_canvas) { int i = canvas_over(at_node(c), true); ret(c, i >= 0 ? comps[i].ptr : 0); }
H(g_mode) { ret(c, uint32_t(space(at_node(c)) == 1 ? 0 : space(at_node(c)) == 2 ? 1 : 2)); }
H(g_camera) { if (space(at_node(c)) == 1) return ret(c, 0); eye_main(c); }
H(g_corners) { refresh_camera(); int n = at_node(c); ui::Affine m = units(n); const ui::Rect r = menu->nodes[n].rect; const float u[4] = {r.x, r.x, r.x + r.w, r.x + r.w}, v[4] = {r.y, r.y + r.h, r.y + r.h, r.y}; for (uint32_t i = 0; i < 4; ++i) { w32(c.x[1] + 32 + 12 * i, asu(m.px(u[i], v[i]))); w32(c.x[1] + 36 + 12 * i, asu(m.py(u[i], v[i]))); w32(c.x[1] + 40 + 12 * i, 0); } }
H(g_pivot) { Object& o = objs[at_node(c)]; ret2(c, o.pivot[0], o.pivot[1]); }
H(g_alpha) { retf(c, float(menu->nodes[at_node(c)].tint & 255) / 255); }
H(g_set_alpha) { uint32_t a = uint32_t(f2i(std::min(1.0f, std::max(0.0f, gs(c, 0))) * 255 + 0.5f)); walk(at_node(c), [&](int k) { menu->nodes[k].tint = 0xFFFFFF00u | a; }); menu->dirty = true; }

// ---------- renderers

H(r_flip_y) { ui::Draw* d = draw_of(c.x[0]); if (d) { d->flags = (d->flags & ~4u) | (b(c, 1) ? 4 : 0); menu->dirty = true; } }
H(r_size) { ui::Draw* d = draw_of(c.x[0]); ret2(c, d ? d->f(1) : 1, d ? d->f(2) : 1); }
H(r_set_size) { ui::Draw* d = draw_of(c.x[0]); if (d) { d->w[1] = asu(gs(c, 0)); d->w[2] = asu(gs(c, 1)); menu->dirty = true; } }
H(r_layer_name) {
    static const char* const names[7] = {"Default", "ArenaBackground", "ArenaElements", "Background", "Player", "Weapons", "Level"};
    std::string n = str(c.x[1]);
    ui::Draw* d = draw_of(c.x[0]);
    for (uint32_t i = 0; d && i < 7; ++i) if (n == names[i] && d->kind == ui::kSprite) { d->w[16] = i; menu->dirty = true; }
}
int line_index(Cpu& c) { Ref r = look(c.x[0]); if (r.type != kCompRef || comps[r.index].kind != kLine) fault(c.x[0]); return r.index; }
Line& line(Cpu& c) { return line_state(line_index(c)); }
H(l_get) { Line& l = line(c); uint32_t i = uint32_t(c.x[1]); if (i >= l.at.size()) return ret3(c, 0, 0, 0); retv(c, l.at[i]); }
H(l_set) { Line& l = line(c); uint32_t i = uint32_t(c.x[1]); if (i < l.at.size()) l.at[i] = vec(c, 0); }
H(l_set_all) { Line& l = line(c); uint32_t n = std::min(uint32_t(l.at.size()), r32(c.x[1] + 24)); for (uint32_t i = 0; i < n; ++i) l.at[i] = {asf(r32(c.x[1] + 32 + 12 * i)), asf(r32(c.x[1] + 36 + 12 * i)), asf(r32(c.x[1] + 40 + 12 * i))}; }
H(l_count) { ret(c, line(c).at.size()); }
H(l_set_count) { line(c).at.resize(std::min(4096u, uint32_t(std::max(0, i32(c, 1))))); }
H(l_world) { line(c).world = b(c, 1); }
void line_color(Line& l, const Rgba& v, bool end) {  // two keys each, as the setters of Unity leave it
    Rgba a = l.color.at(0), z = l.color.at(1);
    (end ? z : a) = v;
    l.color.mode = 0;
    l.color.c = {{0, a}, {1, z}}; l.color.a = {{0, a.a}, {1, z.a}};
}
Rgba rgba(Cpu& c, int i) { return {gs(c, i), gs(c, i + 1), gs(c, i + 2), gs(c, i + 3)}; }
void ret_rgba(Cpu& c, const Rgba& v) { ss(c, 0, v.r); ss(c, 1, v.g); ss(c, 2, v.b); ss(c, 3, v.a); }
H(l_start) { ret_rgba(c, line(c).color.at(0)); }
H(l_end) { ret_rgba(c, line(c).color.at(1)); }
H(l_set_start) { line_color(line(c), rgba(c, 0), false); }
H(l_set_end) { line_color(line(c), rgba(c, 0), true); }
// Slider.m_Value lives here; the few places that read it go through the getter
H(s_value) { retf(c, slider_state(look(c.x[0]).index).v); }
void slide(int i, float v, bool tell_) {
    Slide& s = slider_state(i);
    v = std::min(s.hi, std::max(s.lo, v));
    if (s.whole) v = std::floor(v + 0.5f);
    bool same = v == s.v;
    s.v = v;
    slider_show(i);
    (void)same; (void)tell_;
}
H(s_set_value) { slide(look(c.x[0]).index, gs(c, 0), true); }
H(s_max) { int i = look(c.x[0]).index; slider_state(i).hi = gs(c, 0); slide(i, slider_state(i).v, true); }

// ---------- curves and gradients: m_Ptr holds a place in the exported table, or in this list

constexpr uint32_t kMade = 0x40000000;
Gradient gradient_at(uint64_t p) {
    uint32_t i = p ? r32(p + 16) : 0;
    if (!i) return {};
    if (i & kMade) return gradients[(i & ~kMade) % gradients.size()];
    Props q{int(i)};
    return q.gradient();
}
void store_gradient(uint64_t p, const Gradient& g) {
    static uint32_t next = 0;
    uint32_t i = r32(p + 16);
    if (!(i & kMade)) { if (gradients.size() < 4096) { gradients.push_back({}); i = uint32_t(gradients.size()) - 1; } else i = next++ % 4096; w64(p + 16, i | kMade); }
    gradients[i & ~kMade] = g;
}
uint32_t make_gradient(const Gradient& g) { static uint32_t k = klass("UnityEngine.Gradient"); uint32_t p = object(k, 32); store_gradient(p, g); return p; }
H(curve_eval) { uint32_t i = r32(c.x[0] + 16); if (!i) return retf(c, 0); Props p{int(i)}; retf(c, p.curve().at(gs(c, 0))); }
H(grad_new) { store_gradient(c.x[0], {0, {{0, {}}, {1, {}}}, {{0, 1}, {1, 1}}}); }
H(grad_eval) { ret_rgba(c, gradient_at(c.x[0]).at(gs(c, 0))); }
H(grad_set) {
    Gradient g;
    uint64_t a = c.x[1], z = c.x[2];
    for (uint32_t i = 0; a && i < r32(a + 24); ++i) { uint64_t p = a + 32 + 20 * i; g.c.push_back({asf(r32(p + 16)), {asf(r32(p)), asf(r32(p + 4)), asf(r32(p + 8)), asf(r32(p + 12))}}); }
    for (uint32_t i = 0; z && i < r32(z + 24); ++i) { uint64_t p = z + 32 + 8 * i; g.a.push_back({asf(r32(p + 4)), asf(r32(p))}); }
    store_gradient(c.x[0], g);
}
H(grad_colors) {
    static uint32_t k = klass("GradientColorKey[]");
    Gradient g = gradient_at(c.x[0]);
    if (!k) { note("no class GradientColorKey[]", 0); return ret(c, 0); }
    uint32_t a = array(k, uint32_t(g.c.size()));
    for (uint32_t i = 0; i < g.c.size(); ++i) { const Rgba& v = g.c[i].second; const float f[5] = {v.r, v.g, v.b, v.a, g.c[i].first}; for (uint32_t j = 0; j < 5; ++j) w32(a + 32 + 20 * i + 4 * j, asu(f[j])); }
    ret(c, a);
}
H(grad_alphas) {
    static uint32_t k = klass("GradientAlphaKey[]");
    Gradient g = gradient_at(c.x[0]);
    if (!k) { note("no class GradientAlphaKey[]", 0); return ret(c, 0); }
    uint32_t a = array(k, uint32_t(g.a.size()));
    for (uint32_t i = 0; i < g.a.size(); ++i) { w32(a + 32 + 8 * i, asu(g.a[i].second)); w32(a + 36 + 8 * i, asu(g.a[i].first)); }
    ret(c, a);
}
// MinMaxCurve {mode, multiplier, min, max, constant min, constant max}
void put_range(uint64_t p, int mode, float lo, float hi) { w32(p, uint32_t(mode)); w32(p + 4, 0); w64(p + 8, 0); w64(p + 16, 0); w32(p + 24, asu(lo)); w32(p + 28, asu(hi)); }
H(range_one) { put_range(c.x[8], 0, 0, gs(c, 0)); }
H(range_two) { put_range(c.x[0], 3, gs(c, 0), gs(c, 1)); }
Range range_from(uint64_t p) { Range r; r.state = int(r32(p)); r.lo = asf(r32(p + 24)); r.hi = asf(r32(p + 28)); return r; }
// MinMaxGradient {mode, gradient min, max, colour min, max}
void put_shade(uint64_t p, int mode, uint64_t g, const Rgba& v) { w64(p, uint32_t(mode)); w64(p + 8, 0); w64(p + 16, g); for (uint32_t i = 0; i < 16; i += 4) w32(p + 24 + i, 0); const float f[4] = {v.r, v.g, v.b, v.a}; for (uint32_t i = 0; i < 4; ++i) w32(p + 40 + 4 * i, asu(f[i])); }
H(shade_color) { put_shade(c.x[8], 0, 0, rgba(c, 0)); }
H(shade_color_new) { put_shade(c.x[0], 0, 0, rgba(c, 0)); }
H(shade_grad) { put_shade(c.x[8], 1, c.x[0], {0, 0, 0, 0}); }
H(shade_grad_new) { put_shade(c.x[0], 1, c.x[1], {0, 0, 0, 0}); }
H(shade_get_grad) { ret(c, r64(c.x[0] + 16)); }
Shade shade_from(uint64_t p) {
    Shade s;
    s.state = int(r32(p));
    auto col = [&](uint32_t o) { return Rgba{asf(r32(p + o)), asf(r32(p + o + 4)), asf(r32(p + o + 8)), asf(r32(p + o + 12))}; };
    s.lo = col(24); s.hi = col(40);
    if (r64(p + 16)) s.a = gradient_at(r64(p + 16));
    if (r64(p + 8)) s.b = gradient_at(r64(p + 8));
    return s;
}

// ---------- particle systems; a module is a structure with the system in it

int system_index(uint64_t p) { Ref r = look(p); if (r.type != kCompRef || comps[r.index].kind != kParticles) fault(p); return r.index; }
Emitter& module(Cpu& c) { return edit(system_index(r64(c.x[0]))); }
H(m_play) { particles_play(system_index(c.x[0])); }
H(m_stop) { system_state(system_index(c.x[0])).emitting = false; }
H(m_color) { module(c).color = shade_from(c.x[1]); }
H(m_life) { module(c).life = range_from(c.x[1]); }
H(m_size) { module(c).size = range_from(c.x[1]); }
H(m_speed) { module(c).velocity = range_from(c.x[1]); }
H(m_fade) { module(c).color_over.v = shade_from(c.x[1]); }
H(m_fade_on) { module(c).color_over.on = b(c, 1); }
H(m_orbit) { Emitter& e = module(c); e.push.orbit = range_from(c.x[1]); }
H(m_trail_on) { ret(c, system_state(system_index(r64(c.x[0]))).e->trail.on); }
H(m_set_trail_on) { module(c).trail.on = b(c, 1); }
H(m_trail_color) {
    const Shade s = system_state(system_index(r64(c.x[0]))).e->trail.color;
    uint64_t o = c.x[8];
    put_shade(o, s.state, s.a.c.empty() ? 0 : make_gradient(s.a), s.hi);
    if (!s.b.c.empty()) w64(o + 8, make_gradient(s.b));
}
H(m_set_trail_color) { module(c).trail.color = shade_from(c.x[1]); }
H(m_set_trail_along) { module(c).trail.along = shade_from(c.x[1]); }

// ---------- time, coroutines, audio

H(t_time) { retf(c, float(in_fixed ? fixed_clock : clock_)); }
H(t_real) { retf(c, float(real_)); }
H(t_real_delta) { retf(c, real_delta); }
H(t_scale) { retf(c, scale_); }
H(t_set_scale) { scale_ = std::min(100.0f, std::max(0.0f, gs(c, 0))); trace("timescale", -1, fixed(scale_, 2)); }
H(until_new) { w64(c.x[0] + 16, c.x[1]); }
H(a_pitch) { retf(c, tone(uint32_t(c.x[0])).pitch); }
H(a_set_pitch) { tone(uint32_t(c.x[0])).pitch = gs(c, 0); }
H(a_mute) { tone(uint32_t(c.x[0])).mute = b(c, 1); if (b(c, 1)) voices.push_back({-1, 0, 1, false, true, uint32_t(c.x[0])}); }
H(a_shot) { emit(uint32_t(c.x[0]), c.x[1], asf(comp_of(c.x[0]).aux[1]), false); }
H(a_shot_v) { emit(uint32_t(c.x[0]), c.x[1], asf(comp_of(c.x[0]).aux[1]) * gs(c, 0), false); }
H(a_play) { Comp& k = comp_of(c.x[0]); emit(k.ptr, k.aux[0], asf(k.aux[1]), k.aux[2], 0, true); }
H(a_play_later) { Comp& k = comp_of(c.x[0]); emit(k.ptr, k.aux[0], asf(k.aux[1]), k.aux[2], gs(c, 0), true); }
H(a_stop) { voices.push_back({-1, 0, 1, false, true, uint32_t(c.x[0])}); }
H(a_volume) { Comp& k = comp_of(c.x[0]); k.aux[1] = asu(gs(c, 0)); if (k.aux[2]) { Voice v{-1, gs(c, 0)}; v.source = k.ptr; voices.push_back(v); } }  // a loop follows its source
H(a_length) { Ref r = look(c.x[0]); retf(c, r.type == kClipRef ? float(tables[kAudio][uint32_t(r.index)][1]) / 48000 : 0); }

// ---------- assets by reference (Addressables)

uint32_t asset_of(uint64_t reference) {
    std::string k = str(r64(reference + 16)) + "|" + str(r64(reference + 24));
    const Table& t = tables[kGuid];
    for (uint32_t i = 0; i < t.rows; ++i) if (k == text(t[i][0])) return t[i][2];
    if (r64(reference + 16)) note(("no asset " + k).c_str(), reference);
    return 0;
}
void special(Cpu& c, uint32_t which) {
    if (which == 0) { uint32_t a = asset_of(c.x[0]); uint64_t o = c.x[8]; w64(o, a); w64(o + 8, 0); w64(o + 16, 0); trace("load", -1, str(r64(c.x[0] + 16))); return; }
    uint64_t e = c.x[0];
    int n = node_of(r64(e + 16));
    uint32_t i = r32(e + 24);
    if (which == 1) { bool more = i < objs[n].kids.size(); if (more) w32(e + 24, i + 1); return ret(c, more); }
    if (which == 2) return ret(c, i && i <= objs[n].kids.size() ? objs[objs[n].kids[i - 1]].tr : 0);
    w32(e + 24, 0);
}
H(rt_virtual) { ret(c, generic_method); }
H(h_done) { loads.push_back({uint32_t(c.x[1]), r32(c.x[0])}); }
H(h_result) { ret(c, r64(c.x[0])); }
H(h_status) { ret(c, r64(c.x[0]) ? 1 : 2); }
H(d_add) { held.push_back({uint32_t(c.x[0]), uint32_t(c.x[1])}); }
H(d_has) { ret(c, std::find(held.begin(), held.end(), std::make_pair(uint32_t(c.x[0]), uint32_t(c.x[1]))) != held.end()); }
H(d_remove) { auto i = std::find(held.begin(), held.end(), std::make_pair(uint32_t(c.x[0]), uint32_t(c.x[1]))); bool on = i != held.end(); if (on) held.erase(i); ret(c, on); }

// ---------- class library

H(type_of) { ret(c, c.x[0]); }
H(enum_values) { ret(c, r64(c.x[0] + 8)); }
H(array_value) {
    static uint32_t k = klass("System.Int32");
    uint32_t i = uint32_t(c.x[1]), z = r32(r32(c.x[0]) + kClassSize);
    if (i >= r32(c.x[0] + 24)) unreachable(c.x[30]);
    if (r32(r32(c.x[0]) + 0x1C)) return ret(c, r64(c.x[0] + 32 + 8 * i));
    uint32_t p = object(k, 32);
    w32(p + 16, z == 1 ? r8(c.x[0] + 32 + i) : r32(c.x[0] + 32 + uint64_t(i) * z));
    ret(c, p);
}
H(array_length) { ret(c, r32(c.x[0] + 24)); }
H(enum_str) { uint32_t v = r32(c.x[0] + 16); uint32_t n = constant(("enum." + dec(r32(c.x[0])) + "." + dec(int32_t(v))).c_str()); ret(c, str(n ? std::string(text(n)) : dec(int32_t(v)))); }
H(list_set) { List l(c.x[0]); if (uint32_t(c.x[1]) >= l.count()) unreachable(c.x[30]); l.put(uint32_t(c.x[1]), value(c, l, 2)); }
H(str_compare) { std::string a = str(c.x[0]), z = str(c.x[1]); ret(c, uint32_t(a < z ? -1 : a > z)); }
H(float_compare) { float a = asf(r32(c.x[0])), z = gs(c, 0); ret(c, uint32_t(a < z ? -1 : a > z)); }
H(float_str_c) { ret(c, str(format(asf(r32(c.x[0])), str(c.x[1])))); }
H(path_join) { ret(c, str(str(c.x[0]) + "/" + str(c.x[1]))); }
H(path_join3) { ret(c, str(str(c.x[0]) + "/" + str(c.x[1]) + "/" + str(c.x[2]))); }
H(m_acos) { sd(c, 0, std::atan2(std::sqrt(std::max(0.0, 1 - gd(c, 0) * gd(c, 0))), gd(c, 0))); }
H(m_atan2) { retf(c, std::atan2(gs(c, 0), gs(c, 1))); }
H(m_cos) { retf(c, std::cos(gs(c, 0))); }
H(m_sin) { retf(c, std::sin(gs(c, 0))); }
H(m_sincos) { float a = gs(c, 0); w32(c.x[0], asu(std::sin(a))); w32(c.x[1], asu(std::cos(a))); }
H(m_pow) {
    float a = gs(c, 0), e = gs(c, 1);
    if (e == 2) return retf(c, a * a);
    if (a == 0) return retf(c, e == 0 ? 1 : 0);
    float r = std::exp(e * std::log(std::fabs(a)));
    retf(c, a < 0 && (f2i(e) & 1) ? -r : r);
}
H(m_log10) { retf(c, std::log(std::max(1e-30f, gs(c, 0))) / 2.302585093f); }
H(m_modf) { double v = gd(c, 0), w = v < 0 ? -std::floor(-v) : std::floor(v); w64(c.x[0], asq(w)); sd(c, 0, v - w); }
H(scene_name) { ret(c, str(menu->live ? "fight1" : "men")); }
H(rt_metadata) { ret(c, r64(c.x[0])); }
H(rt_context) { if (!r64(c.x[0] + 0x38)) { uint32_t p = alloc(0x80); w64(c.x[0] + 0x38, p); } }
H(rt_unbox) { ret(c, c.x[0] + 16); }
H(rt_empty) { ret(c, str("")); }
H(sync_float) { w32(c.x[1], asu(gs(c, 0))); }          // GeneratedSyncVarSetter(value, ref field, ...)

// ---------- tweens

H(lt_world_x) { int n = at_node(c); ret(c, handle(tween(n, kWorldX, gs(c, 0), 0, 0, gs(c, 1)))); }
H(lt_scale_x) { int n = at_node(c); ret(c, handle(tween(n, kScaleX, gs(c, 0), 0, 0, gs(c, 1)))); }
H(lt_spin) { int n = at_node(c); float a = gs(c, 3), t = gs(c, 4); Vec3 x = vec(c, 0); ret(c, handle(tween(n, kSpin, x.x * a, x.y * a, x.z * a, t))); }
H(lt_clamp) { if (Tween* t = find_tween(c.x[0])) { t->yoyo = false; t->loop = -1; } }
H(do_scale_x) { int n = at_node(c); ret(c, dot(n, kScaleX, gs(c, 0), 0, 0, gs(c, 1)).handle); }
void turn_tween(Cpu& c, int what) {
    int n = at_node(c), mode = i32(c, 1);
    Vec3 to = vec(c, 0), at = euler_of(what == kTurnWorld ? world_turn(n) : objs[n].q);
    auto goal = [&](float a, float z) { if (mode >= 2) return a + z; if (mode == 1) return z; float d = std::remainder(z - a, 360.0f); return a + d; };
    Tween& t = dot(n, what, goal(at.x, to.x), goal(at.y, to.y), goal(at.z, to.z), gs(c, 3));
    t.from[0] = at.x; t.from[1] = at.y; t.from[2] = at.z;
    ret(c, t.handle);
}
H(do_turn) { turn_tween(c, kTurnWorld); }
H(do_turn_local) { turn_tween(c, kTurn); }
H(do_turn_q) { Vec3 e = euler_of(quat(c, 0)); float t = gs(c, 4); ss(c, 0, e.x); ss(c, 1, e.y); ss(c, 2, e.z); ss(c, 3, t); c.x[1] = 0; turn_tween(c, kTurnWorld); }
H(do_move) { int n = at_node(c); ret(c, dot(n, kWorld, gs(c, 0), gs(c, 1), gs(c, 2), gs(c, 3)).handle); }
H(do_punch_scale) { int n = at_node(c); Tween& t = dot(n, kPunchScale, gs(c, 0), gs(c, 1), float(i32(c, 1)), gs(c, 3)); ret(c, t.handle); }
H(do_punch_spin) { int n = at_node(c); Tween& t = dot(n, kPunchSpin, gs(c, 2), 0, float(i32(c, 1)), gs(c, 3)); ret(c, t.handle); }
H(do_scroll) { int n = at_node(c); ret(c, dot(n, kScroll, gs(c, 0), 0, 0, gs(c, 1)).handle); }
H(do_float) { uint32_t g = uint32_t(c.x[0]), s = uint32_t(c.x[1]); Tween& t = dot(-1, kFloat, gs(c, 0), 0, 0, gs(c, 1)); t.get = g; t.set = s; ret(c, t.handle); }
H(do_int) { uint32_t g = uint32_t(c.x[0]), s = uint32_t(c.x[1]); Tween& t = dot(-1, kInteger, float(i32(c, 2)), 0, 0, gs(c, 0)); t.get = g; t.set = s; ret(c, t.handle); }
void sequence_real(Sequence& s, bool on) {
    if (s.real == on) return;
    s.real = on;
    double was = on ? clock_ : real_, now = on ? real_ : clock_;
    s.t0 += now - was;
    for (Tween& t : tweens) if (t.sequence == s.handle) { t.t0 += now - was; t.real = on; }
}
H(do_update) {
    bool on = b(c, 1);
    if (Tween* t = find_tween(c.x[0])) { if (t->real != on) { t->t0 += on ? real_ - clock_ : clock_ - real_; t->real = on; } }
    else if (Sequence* s = seq(c.x[0])) sequence_real(*s, on);
}
H(do_on_kill) { if (Tween* t = find_tween(c.x[0])) t->kill = uint32_t(c.x[1]); }
void put_in(Sequence* s, Tween* t, float at) { t->real = s->real; t->t0 = s->t0 + at; t->sequence = s->handle; s->last = at; s->cursor = std::max(s->cursor, at + t->delay + t->time * float(std::max(1, t->loop))); }
H(w_append) { Sequence* s = seq(c.x[0]); Tween* t = find_tween(c.x[1]); if (s && t) put_in(s, t, s->cursor); }
H(seq_join) { Sequence* s = seq(c.x[0]); Tween* t = find_tween(c.x[1]); if (s && t) put_in(s, t, s->last); }
H(seq_insert) { Sequence* s = seq(c.x[0]); Tween* t = find_tween(c.x[1]); if (s && t) { float last = s->last; put_in(s, t, gs(c, 0)); s->last = last; } }
void call_in(Cpu& c, float at) {
    uint64_t keep = c.x[0];
    if (Sequence* s = seq(c.x[0])) { double t0 = s->t0; bool real = s->real; uint32_t h = s->handle; s->cursor = std::max(s->cursor, at); Tween& t = tween(-1, kWait, 0, 0, 0, 0); t.t0 = t0; t.real = real; t.delay = at; t.done = uint32_t(c.x[1]); t.sequence = h; }
    c.x[0] = keep;
}
H(seq_insert_call) { call_in(c, gs(c, 0)); }
H(seq_append_call) { if (Sequence* s = seq(c.x[0])) call_in(c, s->cursor); }
bool running(uint64_t h) { if (find_tween(h)) return true; for (const Tween& t : tweens) if (h && t.sequence == h && !t.dead) return true; return false; }
H(do_active) { ret(c, running(c.x[0])); }
H(do_finished) { ret(c, !running(c.x[0])); }
H(do_duration) { Tween* t = find_tween(c.x[0]); Sequence* s = t ? nullptr : seq(c.x[0]); retf(c, t ? t->time * float(std::max(1, t->loop)) : s ? s->cursor : 0); }
H(do_elapsed) { Tween* t = find_tween(c.x[0]); Sequence* s = t ? nullptr : seq(c.x[0]); retf(c, t ? float((t->real ? real_ : clock_) - t->t0 - t->delay) : s ? float((s->real ? real_ : clock_) - s->t0) : 0); }

// ---------- scenes

uint32_t loading() { static uint32_t k = klass("UnityEngine.AsyncOperation"); return k ? object(k, 32) : 0; }
H(go_scene) { std::string s = str(c.x[0]); trace("scene", -1, s); if (s == "fight1") want_scene = 2; else if (s == "men") want_scene = 1; else next_scene = s; ret(c, loading()); }
H(load_done) { ret(c, menu->live && !want_scene); }
H(go_scene_i) { int i = i32(c, 0); trace("scene", -1, dec(i)); if (i == 1 || i == 2) want_scene = i; else next_scene = "level" + dec(i); ret(c, loading()); }

// ---------- touches

H(in_count) { ret(c, fingers.size()); }
H(in_touch) {
    for (uint32_t i = 0; i < 0x44; i += 4) w32(c.x[8] + i, 0);
    uint32_t i = uint32_t(c.x[0]);
    if (i >= fingers.size()) return;
    const Finger& f = fingers[i];
    w32(c.x[8], uint32_t(f.id));
    for (uint32_t k = 4; k <= 12; k += 8) { w32(c.x[8] + k, asu(f.x)); w32(c.x[8] + k + 4, asu(720 - f.y)); }
    w32(c.x[8] + 36, uint32_t(f.phase));
}
template <int At> H(word_at) { ret(c, r32(c.x[0] + At)); }

#undef H

// Looked up before kEntries.
struct WorldEntry { const char* name; Handler fn; };
const WorldEntry kWorldEntries[] = {
    {"Transform.get_position", w_get_position}, {"Transform.set_position", w_set_position}, {"Transform.get_localPosition", w_get_local}, {"Transform.get_rotation", w_get_rotation}, {"Transform.get_localRotation", w_get_local_rotation},
    {"Transform.set_rotation", w_set_rotation}, {"Transform.set_localRotation", w_set_local_rotation}, {"Transform.get_eulerAngles", w_get_euler}, {"Transform.get_localEulerAngles", w_get_local_euler},
    {"Transform.set_eulerAngles", w_set_euler}, {"Transform.set_localEulerAngles", w_set_local_euler}, {"Transform.get_lossyScale", w_lossy}, {"Transform.get_root", w_root}, {"Transform.get_up", w_up}, {"Transform.get_right", w_right},
    {"Transform.TransformPoint(Vector3)", w_point}, {"Transform.InverseTransformPoint(Vector3)", w_unpoint}, {"Transform.TransformDirection(Vector3)", w_direction}, {"Transform.TransformVector(Vector3)", w_vector}, {"Transform.InverseTransformVector(Vector3)", w_unvector},
    {"Transform.Translate(Vector3)", w_translate}, {"Transform.Translate(Vector3,Space)", w_translate_in}, {"Transform.Translate(float,float,float,Space)", w_translate_in},
    {"Transform.Rotate(Vector3)", w_rotate}, {"Transform.Rotate(Vector3,Space)", w_rotate_in}, {"Transform.Rotate(float,float,float,Space)", w_rotate_in}, {"Transform.Rotate(Vector3,float)", w_rotate_axis},
    {"Transform.IsChildOf", w_child_of}, {"Transform.get_hasChanged", w_changed}, {"Transform.set_hasChanged", w_set_changed}, {"Transform.GetEnumerator", w_enumerate}, {"rt:1755090", w_interface},
    {"Transform.SetParent(Transform)", w_set_parent}, {"Transform.set_parent(Transform)", w_set_parent}, {"Transform.SetParent(Transform,bool)", w_set_parent_b},
    {"Quaternion.AngleAxis", q_axis}, {"Quaternion.op_Multiply(Quaternion,Vector3)", q_times}, {"Quaternion.Inverse", q_inverse}, {"Quaternion.Internal_ToEulerRad", q_to_euler}, {"Quaternion.Internal_MakePositive", q_positive},
    {"Vector3.SmoothDamp(Vector3,Vector3,Vector3,float,float,float)", v_smooth}, {"Random.get_value", rnd_value}, {"Random.get_insideUnitCircle", rnd_circle},
    {"GameObject.get_layer", o_layer}, {"GameObject.set_layer", o_set_layer}, {"GameObject.get_tag", o_tag}, {"Component.get_tag", o_tag}, {"GameObject.set_tag", o_set_tag}, {"Component.set_tag", o_set_tag}, {"GameObject.set_isStatic", nothing},
    {"GameObject.Find", o_find}, {"GameObject.FindGameObjectWithTag", o_find_tag}, {"G:Object.FindObjectOfType<object>", o_first}, {"G:Object.FindFirstObjectByType<object>", o_first}, {"G:Object.FindObjectsOfType<object>", o_all},
    {"G:Component.GetComponentInParent<object>", o_in_parent}, {"G:GameObject.GetComponentInParent<object>", o_in_parent}, {"G:Component.TryGetComponent<object>", o_try}, {"G:GameObject.TryGetComponent<object>", o_try},
    {"G:Component.GetComponentsInChildren<object>()", all_in_children}, {"GameObject..ctor(string)", o_ctor}, {"GameObject..ctor(string,Type[])", o_ctor_types}, {"Object.DontDestroyOnLoad", o_keep}, {"Object.Destroy(Object,float)", destroy_later},
    {"G:Object.Instantiate<object>(T1131,Transform,bool)", o_inst_parent_b}, {"Behaviour.set_enabled", w_enable}, {"Collider2D.set_enabled", w_enable},
    {"Rigidbody2D.get_velocity", b_velocity}, {"Rigidbody2D.set_velocity", b_set_velocity}, {"Rigidbody2D.get_angularVelocity", b_spin}, {"Rigidbody2D.set_angularVelocity", b_set_spin}, {"Rigidbody2D.get_position", b_position}, {"Rigidbody2D.set_position", b_set_position},
    {"Rigidbody2D.get_rotation", b_rotation}, {"Rigidbody2D.set_rotation", b_set_rotation}, {"Rigidbody2D.MovePosition", b_move}, {"Rigidbody2D.MoveRotation(float)", b_turn}, {"Rigidbody2D.MoveRotation(Quaternion)", b_turn_q},
    {"Rigidbody2D.AddForce(Vector2)", b_force}, {"Rigidbody2D.AddForce(Vector2,ForceMode2D)", b_force_m}, {"Rigidbody2D.AddRelativeForce(Vector2)", b_own_force}, {"Rigidbody2D.AddRelativeForce(Vector2,ForceMode2D)", b_own_force_m}, {"Rigidbody2D.AddTorque(float)", b_torque}, {"Rigidbody2D.AddTorque(float,ForceMode2D)", b_torque_m},
    {"Rigidbody2D.GetRelativePoint", b_point}, {"Rigidbody2D.get_bodyType", b_type}, {"Rigidbody2D.set_bodyType", b_set_type}, {"Rigidbody2D.get_mass", b_mass}, {"Rigidbody2D.set_mass", b_set_mass}, {"Rigidbody2D.get_drag", b_drag}, {"Rigidbody2D.set_drag", b_set_drag}, {"Rigidbody2D.set_angularDrag", b_set_turn_drag},
    {"Rigidbody2D.get_gravityScale", b_gravity}, {"Rigidbody2D.set_gravityScale", b_set_gravity}, {"Rigidbody2D.get_constraints", b_freeze}, {"Rigidbody2D.set_constraints", b_set_freeze}, {"Rigidbody2D.set_freezeRotation", b_set_freeze_turn}, {"Rigidbody2D.set_simulated", b_set_simulated},
    {"Joint2D.get_attachedRigidbody", j_body}, {"Joint2D.get_connectedBody", j_other}, {"Joint2D.set_connectedBody", j_set_other}, {"Joint2D.set_enableCollision", j_set_collide}, {"AnchoredJoint2D.get_anchor", j_anchor}, {"AnchoredJoint2D.set_anchor", j_set_anchor},
    {"AnchoredJoint2D.get_connectedAnchor", j_far_anchor}, {"AnchoredJoint2D.set_connectedAnchor", j_set_far_anchor}, {"HingeJoint2D.get_jointAngle", j_angle}, {"HingeJoint2D.get_limits", j_limits}, {"HingeJoint2D.set_limits", j_set_limits}, {"HingeJoint2D.set_useLimits", j_use_limits},
    {"HingeJoint2D.get_motor", j_motor}, {"HingeJoint2D.set_motor", j_set_motor}, {"HingeJoint2D.set_useMotor", j_use_motor}, {"DistanceJoint2D.get_distance", j_distance}, {"DistanceJoint2D.set_distance", j_set_distance}, {"DistanceJoint2D.set_maxDistanceOnly", j_at_most},
    {"JointAngleLimits2D.set_min", word_set<0>}, {"JointAngleLimits2D.set_max", word_set<4>}, {"JointMotor2D.set_motorSpeed", word_set<0>},
    {"AreaEffector2D.get_forceMagnitude", e_force}, {"AreaEffector2D.set_forceMagnitude", e_set_force}, {"AreaEffector2D.set_forceAngle", e_set_angle}, {"AreaEffector2D.set_drag", e_set_drag}, {"PointEffector2D.get_forceMagnitude", e_force}, {"PointEffector2D.set_forceMagnitude", e_set_force}, {"Effector2D.get_colliderMask", e_mask}, {"Effector2D.set_colliderMask", e_set_mask},
    {"Collider2D.get_offset", c_offset}, {"Collider2D.set_offset", c_set_offset}, {"BoxCollider2D.get_size", c_size}, {"BoxCollider2D.set_size", c_set_size}, {"CircleCollider2D.set_radius", c_set_radius}, {"Collider2D.get_isTrigger", c_trigger}, {"Collider2D.set_isTrigger", c_set_trigger},
    {"Collider2D.get_attachedRigidbody", c_body}, {"Collider2D.ClosestPoint(Vector2)", c_closest},
    {"Collision2D.get_collider", hit_other}, {"Collision2D.get_otherCollider", hit_own}, {"Collision2D.get_rigidbody", hit_body}, {"Collision2D.get_otherRigidbody", hit_own_body}, {"Collision2D.get_gameObject", hit_object}, {"Collision2D.get_transform", hit_transform}, {"Collision2D.get_relativeVelocity", hit_speed},
    {"Collision2D.get_contactCount", hit_count}, {"Collision2D.GetContact", hit_contact}, {"ContactPoint2D.get_point", pair_at<0>}, {"ContactPoint2D.get_normal", pair_at<8>},
    {"RaycastHit2D.get_point", pair_at<8>}, {"RaycastHit2D.get_normal", pair_at<16>}, {"RaycastHit2D.get_distance", float_at<24>}, {"RaycastHit2D.get_collider", ray_collider}, {"RaycastHit2D.get_rigidbody", ray_body}, {"RaycastHit2D.get_transform", ray_transform},
    {"Physics2D.LinecastNonAlloc(Vector2,Vector2,RaycastHit2D[],int)", ray_line}, {"Physics2D.RaycastNonAlloc(Vector2,Vector2,RaycastHit2D[],float,int)", ray_cast}, {"Physics2D.CircleCastNonAlloc(Vector2,float,Vector2,RaycastHit2D[],float)", ray_circle},
    {"Physics2D.IgnoreCollision(Collider2D,Collider2D)", p_ignore}, {"Physics2D.get_gravity", p_gravity}, {"Physics2D.set_gravity", p_set_gravity}, {"LayerMask.NameToLayer", layer_name}, {"LayerMask.op_Implicit", self},
    {"Camera.get_main", eye_main}, {"Camera.get_orthographicSize", eye_size}, {"Camera.set_orthographicSize", eye_set_size}, {"Camera.set_backgroundColor", eye_set_back}, {"Camera.ScreenToWorldPoint", eye_to_world}, {"RectTransformUtility.WorldToScreenPoint", world_to_screen},
    {"PointerEventData.get_position", pointer_at}, {"AbstractEventData.Use", nothing}, {"S_FirebaseAnalytics.SetData", nothing}, {"S_FirebaseAnalytics.SetGameMode", nothing}, {"S_FirebaseAnalytics.RoundEnd", nothing}, {"S_FirebaseAnalytics.MatchEnd", nothing},
    {"FirebaseManager.Log*", nothing}, {"FirebaseAnalytics.LogEvent", nothing}, {"Parameter..ctor", nothing},
    {"RectTransformUtility.ScreenPointToLocalPointInRectangle", screen_to_rect}, {"Graphic.get_canvas", g_canvas}, {"Canvas.get_rootCanvas", g_root_canvas}, {"Canvas.get_renderMode", g_mode}, {"Canvas.get_worldCamera", g_camera}, {"PointerEventData.get_pressEventCamera", zero},
    {"RectTransform.GetWorldCorners", g_corners}, {"RectTransform.get_pivot", g_pivot}, {"CanvasGroup.get_alpha", g_alpha}, {"CanvasGroup.set_alpha", g_set_alpha},
    {"SpriteRenderer.set_flipY", r_flip_y}, {"SpriteRenderer.get_size", r_size}, {"SpriteRenderer.set_size", r_set_size}, {"Renderer.set_sortingLayerName", r_layer_name}, {"SpriteShapeRenderer.set_color", nothing}, {"Material.set_mainTextureOffset", nothing}, {"Image.set_pixelsPerUnitMultiplier", nothing},
    {"LineRenderer.GetPosition", l_get}, {"LineRenderer.SetPosition", l_set}, {"LineRenderer.SetPositions(Vector3[])", l_set_all}, {"LineRenderer.get_positionCount", l_count}, {"LineRenderer.set_positionCount", l_set_count}, {"LineRenderer.set_useWorldSpace", l_world},
    {"LineRenderer.get_startColor", l_start}, {"LineRenderer.get_endColor", l_end}, {"LineRenderer.set_startColor", l_set_start}, {"LineRenderer.set_endColor", l_set_end}, {"Slider.get_value", s_value}, {"Slider.set_value", s_set_value}, {"Slider.Set", s_set_value}, {"Slider.SetValueWithoutNotify", s_set_value}, {"Slider.set_maxValue", s_max},
    {"AnimationCurve.Evaluate", curve_eval}, {"Gradient..ctor", grad_new}, {"Gradient.Evaluate", grad_eval}, {"Gradient.SetKeys", grad_set}, {"Gradient.get_colorKeys", grad_colors}, {"Gradient.get_alphaKeys", grad_alphas},
    {"MinMaxCurve.op_Implicit(float)", range_one}, {"MinMaxCurve..ctor(float,float)", range_two}, {"MinMaxGradient.op_Implicit(Color)", shade_color}, {"MinMaxGradient..ctor(Color)", shade_color_new}, {"MinMaxGradient.op_Implicit(Gradient)", shade_grad}, {"MinMaxGradient..ctor(Gradient)", shade_grad_new}, {"MinMaxGradient.get_gradient", shade_get_grad},
    {"ParticleSystem.Play()", m_play}, {"ParticleSystem.Stop()", m_stop}, {"ParticleSystem.get_main", self}, {"ParticleSystem.get_trails", self}, {"ParticleSystem.get_colorOverLifetime", self}, {"ParticleSystem.get_velocityOverLifetime", self},
    {"MainModule.set_startColor", m_color}, {"MainModule.set_startLifetime", m_life}, {"MainModule.set_startSize", m_size}, {"MainModule.set_startSpeed", m_speed}, {"ColorOverLifetimeModule.set_color", m_fade}, {"ColorOverLifetimeModule.set_enabled", m_fade_on}, {"VelocityOverLifetimeModule.set_orbitalZ", m_orbit},
    {"TrailModule.get_enabled", m_trail_on}, {"TrailModule.set_enabled", m_set_trail_on}, {"TrailModule.get_colorOverLifetime", m_trail_color}, {"TrailModule.set_colorOverLifetime", m_set_trail_color}, {"TrailModule.set_colorOverTrail", m_set_trail_along},
    {"Time.get_time", t_time}, {"Time.get_unscaledTime", t_real}, {"Time.get_realtimeSinceStartup", t_real}, {"Time.get_unscaledDeltaTime", t_real_delta}, {"Time.get_timeScale", t_scale}, {"Time.set_timeScale", t_set_scale},
    {"WaitUntil..ctor", until_new}, {"WaitForEndOfFrame..ctor", nothing}, {"WaitForFixedUpdate..ctor", nothing},
    {"AudioSource.PlayOneShot(AudioClip)", a_shot}, {"AudioSource.PlayOneShot(AudioClip,float)", a_shot_v}, {"AudioSource.Play()", a_play}, {"AudioSource.PlayDelayed", a_play_later}, {"AudioSource.Stop()", a_stop}, {"AudioSource.get_pitch", a_pitch}, {"AudioSource.set_pitch", a_set_pitch}, {"AudioSource.set_mute", a_mute}, {"AudioSource.set_volume", a_volume}, {"AudioClip.get_length", a_length}, {"AudioMixer.SetFloat", one},
    {"rt:17720a0", rt_virtual}, {"G:AsyncOperationHandle<object>.add_Completed", h_done}, {"G:AsyncOperationHandle<object>.get_Result", h_result}, {"G:AsyncOperationHandle<object>.get_Status", h_status},
    {"G:Dictionary<int,AsyncOperationHandle<object>>.Add", d_add}, {"G:Dictionary<int,AsyncOperationHandle<object>>.ContainsKey", d_has}, {"G:Dictionary<int,AsyncOperationHandle<object>>.Remove", d_remove},
    {"Type.GetTypeFromHandle", type_of}, {"Enum.GetValues", enum_values}, {"Array.GetValue(int)", array_value}, {"Array.get_Length", array_length}, {"Enum.ToString()", enum_str}, {"Animator.Play", nothing}, {"Debug.DrawLine", nothing},
    {"G:List<Int32Enum>..ctor()", list_ctor}, {"G:List<float>..ctor()", list_ctor}, {"G:List<Int32Enum>.AddWithResize", list_add}, {"G:List<float>.AddWithResize", list_add}, {"G:List<float>.Add", list_add}, {"G:List<float>.RemoveAt", list_remove_at}, {"G:List<object>.RemoveAt", list_remove_at}, {"G:List<int>.Remove", list_remove},
    {"G:List<float>.set_Item", list_set}, {"G:List<int>.set_Item", list_set}, {"G:List<object>.set_Item", list_set}, {"G:List<int>.Clear", list_clear}, {"G:List<float>.Clear", list_clear},
    {"String.CompareTo(string)", str_compare}, {"Single.CompareTo(float)", float_compare}, {"Single.ToString(string,IFormatProvider)", float_str_c}, {"Path.Combine(string,string)", path_join}, {"Path.Combine(string,string,string)", path_join3}, {"Application.get_temporaryCachePath", app_data},
    {"libc:acos", m_acos}, {"libc:atan2f", m_atan2}, {"libc:cosf", m_cos}, {"libc:sinf", m_sin}, {"libc:sincosf", m_sincos}, {"libc:powf", m_pow}, {"libc:log10f", m_log10}, {"libc:modf", m_modf},
    {"Input.get_touchCount", in_count}, {"Input.GetTouch", in_touch}, {"Touch.get_phase", word_at<36>}, {"Touch.get_fingerId", word_at<0>}, {"Touch.get_position", pair_at<4>}, {"AsyncOperation.get_isDone", load_done},
    {"Scene.get_name", scene_name}, {"Application.get_loadedLevelName", scene_name}, {"SceneManager.LoadScene(int)", go_scene_i}, {"SceneManager.LoadSceneAsync(int)", go_scene_i}, {"SceneManager.LoadScene(string)", go_scene}, {"SceneManager.LoadSceneAsync(string)", go_scene}, {"SceneManager.LoadSceneAsync(string,LoadSceneMode)", go_scene}, {"Application.LoadLevel(string)", go_scene},
    {"rt:1957a30", nothing}, {"rt:1772094", rt_throw}, {"rt:17721e4", rt_throw}, {"rt:17366c0", rt_throw}, {"rt:1818994", rt_throw}, {"rt:153cb48", nothing}, {"rt:1771f84", rt_metadata}, {"rt:1754fe8", rt_context}, {"rt:1754f8c", self}, {"rt:17720b0", rt_unbox}, {"rt:17725ec", zero},
    {"rt:18f9ce0", rt_empty}, {"rt:18dc660", rt_empty}, {"rt:198f5dc", rt_empty}, {"rt:19ba7dc", sync_float}, {"libc:__cxa_allocate_exception", zero}, {"libc:__cxa_begin_catch", zero}, {"libc:__cxa_end_catch", nothing},
    {"NetworkBehaviour.get_isServer", zero}, {"NetworkBehaviour.get_isClient", zero}, {"NetworkBehaviour.get_isOwned", zero}, {"NetworkClient.get_active", zero}, {"NetworkBehaviour.SendRPCInternal", nothing}, {"NetworkBehaviour.SendCommandInternal", nothing}, {"NetworkServer.Spawn", nothing}, {"NetworkWriterPool.Get", zero},
    {"NetworkWriterExtensions.WriteBool", nothing}, {"NetworkWriterExtensions.WriteFloat", nothing}, {"NetworkWriterExtensions.WriteQuaternion", nothing}, {"NetworkWriterExtensions.WriteString", nothing}, {"NetworkWriterExtensions.WriteVarInt", nothing}, {"NetworkWriterExtensions.WriteVarULong", nothing}, {"NetworkWriterExtensions.WriteVector2", nothing}, {"NetworkWriterExtensions.WriteVector3", nothing},
    {"LeanTween.rotateAround(GameObject,Vector3,float,float)", lt_spin}, {"LeanTween.scaleX", lt_scale_x}, {"JDHCCHCCDFIJGHH.LeanMoveX(GameObject,float,float)", lt_world_x}, {"EFFGEDFDJJCHGIE.setEaseInOutCubic()", lt_ease<kInOutCubic>}, {"EFFGEDFDJJCHGIE.setLoopClamp()", lt_clamp},
    {"ShortcutExtensions.DORotate(Transform,Vector3,float,RotateMode)", do_turn}, {"ShortcutExtensions.DOLocalRotate(Transform,Vector3,float,RotateMode)", do_turn_local}, {"ShortcutExtensions.DORotateQuaternion", do_turn_q}, {"ShortcutExtensions.DOMove(Transform,Vector3,float,bool)", do_move},
    {"ShortcutExtensions.DOPunchScale", do_punch_scale}, {"ShortcutExtensions.DOPunchRotation", do_punch_spin}, {"DOTweenModuleUI.DOFade(Graphic,float,float)", do_fade}, {"DOTweenModuleUI.DOHorizontalNormalizedPos", do_scroll},
    {"DOTween.To(DOGetter<float>,DOSetter<float>,float,float)", do_float}, {"DOTween.To(DOGetter<int>,DOSetter<int>,int,float)", do_int},
    {"G:TweenSettingsExtensions.SetUpdate<object>(T2478,bool)", do_update}, {"G:TweenSettingsExtensions.SetTarget<object>", self}, {"G:TweenSettingsExtensions.SetLink<object>", self}, {"G:TweenSettingsExtensions.SetAutoKill<object>", self}, {"G:TweenSettingsExtensions.OnKill<object>", do_on_kill},
    {"TweenSettingsExtensions.Append(Sequence,Tween)", w_append}, {"TweenSettingsExtensions.AppendCallback", seq_append_call}, {"TweenSettingsExtensions.Join(Sequence,Tween)", seq_join}, {"TweenSettingsExtensions.Insert(Sequence,float,Tween)", seq_insert}, {"TweenSettingsExtensions.InsertCallback", seq_insert_call},
    {"TweenExtensions.IsActive", do_active}, {"TweenExtensions.IsComplete", do_finished}, {"TweenExtensions.Duration", do_duration}, {"TweenExtensions.Elapsed", do_elapsed},
};
