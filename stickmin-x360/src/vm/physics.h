// UnityEngine.Physics2D over Box2D. Part of unity.cpp: works on its objects and components.
// Transforms move bodies right before a step, bodies move transforms right after it, as with autoSyncTransforms off.

constexpr float kRad = 0.01745329251994f;

Quat operator*(const Quat& a, const Quat& b) {
    return {a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y, a.w * b.y + a.y * b.w + a.z * b.x - a.x * b.z,
            a.w * b.z + a.z * b.w + a.x * b.y - a.y * b.x, a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z};
}
Quat conj(const Quat& q) { return {-q.x, -q.y, -q.z, q.w}; }
struct Vec3 { float x, y, z; };
Vec3 spin(const Quat& q, Vec3 v) {
    float tx = 2 * (q.y * v.z - q.z * v.y), ty = 2 * (q.z * v.x - q.x * v.z), tz = 2 * (q.x * v.y - q.y * v.x);
    return {v.x + q.w * tx + q.y * tz - q.z * ty, v.y + q.w * ty + q.z * tx - q.x * tz, v.z + q.w * tz + q.x * ty - q.y * tx};
}
Quat around_z(float radians) { return {0, 0, std::sin(radians / 2), std::cos(radians / 2)}; }
float angle_z(const Quat& q) { return std::atan2(2 * (q.x * q.y + q.w * q.z), 1 - 2 * (q.x * q.x + q.z * q.z)); }

float positive(float d) { d = std::fmod(d, 360.0f); return d < -0.0057295797f ? d + 360 : d > 359.994f ? d - 360 : d; }
Vec3 euler_of(const Quat& q) {  // degrees, the order Unity uses
    float s = 2 * (q.w * q.x - q.y * q.z);
    Vec3 e;
    if (std::fabs(s) > 0.99999f) e = {s > 0 ? 90.0f : -90.0f, 2 * std::atan2(q.y, q.w) / kRad, 0};
    else e = {std::atan2(s, std::sqrt(std::max(0.0f, 1 - s * s))) / kRad, std::atan2(2 * (q.w * q.y + q.z * q.x), 1 - 2 * (q.x * q.x + q.y * q.y)) / kRad,
              std::atan2(2 * (q.w * q.z + q.x * q.y), 1 - 2 * (q.z * q.z + q.x * q.x)) / kRad};
    return {positive(e.x), positive(e.y), positive(e.z)};
}
Quat about(Vec3 a, float degrees) {
    float l = std::sqrt(a.x * a.x + a.y * a.y + a.z * a.z);
    if (l < 1e-5f) return {};
    float s = std::sin(degrees * kRad / 2) / l;
    return {a.x * s, a.y * s, a.z * s, std::cos(degrees * kRad / 2)};
}

void turn(int n, const Quat& q) {  // local rotation
    objs[n].q = q;
    ui::Node& d = menu->nodes[n];
    d.m[0] = 1 - 2 * (q.y * q.y + q.z * q.z); d.m[1] = 2 * (q.x * q.y - q.z * q.w);
    d.m[2] = 2 * (q.x * q.y + q.z * q.w); d.m[3] = 1 - 2 * (q.x * q.x + q.z * q.z);
    menu->dirty = true;
}

Quat world_turn(int n) {
    Quat q;
    for (; n >= 0; n = menu->nodes[n].parent) q = objs[n].q * q;
    return q;
}

void world_depth(int n, float& z, float& sz) {  // of a node's own space
    z = 0; sz = 1;
    for (; n >= 0; n = menu->nodes[n].parent) { const ui::Node& d = menu->nodes[n]; z = d.z + z * d.sz; sz *= d.sz; }
}

// 0: world, 1: overlay canvas (pixels), 2: canvas in front of the camera
int space(int n) {
    int root = n;
    for (; n >= 0; n = menu->nodes[n].parent) { if (menu->nodes[n].flags & ui::kOverlay) return 1; root = n; }
    return canvas_root(root) ? 2 : 0;
}

ui::Affine units(int n) {  // local space to world units
    ui::Affine m = menu->world(n);
    int s = space(n);
    if (s == 1) return {m.a, -m.b, m.c, -m.d, m.x, 720 - m.y};
    float k = 1 / 72.0f, x = 0, y = 0;
    if (s == 2) { k *= menu->camera.size / 5; x = menu->camera.x; y = menu->camera.y; }
    return {m.a * k, -m.b * k, m.c * k, -m.d * k, x + (m.x - 640) * k, y + (360 - m.y) * k};
}

void move_to(int n, float x, float y) {  // world units
    int p = menu->nodes[n].parent;
    if (p < 0) return set_local(n, x, y);
    float u, v;
    if (inverse(units(p), x, y, u, v)) set_local(n, u, v);
}

void depth_to(int n, float z) {
    if (canvas_root(n)) return;
    int p = menu->nodes[n].parent;
    float pz = 0, ps = 1;
    if (p >= 0) world_depth(p, pz, ps);
    menu->nodes[n].z = ps != 0 ? (z - pz) / ps : z - pz;
}

void turn_to(int n, const Quat& q) {  // world rotation
    int p = menu->nodes[n].parent;
    turn(n, p < 0 ? q : conj(world_turn(p)) * q);
}

// ---------- state of the components, made from the exported parameters when first needed

float prop_f(int at) { return tables[kProp][uint32_t(at)].f(0); }
uint32_t prop_u(int at) { return tables[kProp][uint32_t(at)][0]; }

struct Body {
    int type; bool simulated, bullet; float mass, drag, turn_drag, gravity; uint32_t freeze; int sleeping; float friction, bounce;
    b2Body* b; float x, y, a;       // pose at the last exchange with the transform
    bool moving, turning; float mx, my, ma; float vx, vy, w;  // MovePosition and MoveRotation wait for the next step
};
struct Collider {
    int shape; bool trigger, effector; float density, ox, oy, w, h, edge; int dir; float friction, bounce;
    std::vector<std::vector<b2Vec2>> paths;
    std::vector<b2Fixture*> fixtures;
    b2Body* own;                    // static body of a collider without a Rigidbody2D
    ui::Affine rel;
};
struct Joint {
    int type; uint32_t other; bool collide, automatic; float ax, ay, bx, by;
    bool limits; float lo, hi; bool motor; float speed, torque;   // hinge
    float damping, frequency;                                      // fixed
    float distance; bool at_most;                                  // distance
    b2Joint* j;
};
struct Effector { bool area, masked; uint32_t mask; float force, variation, drag, turn_drag; int target; float extra; int mode, kind; };  // extra: angle or distance scale
struct Constant { float x, y, rx, ry, torque; };

template <class T> struct Pool {
    std::vector<T> all;
    std::vector<int> free;
    int add(const T& v) {
        T copy = v;
        if (free.empty()) { all.push_back(copy); return int(all.size()) - 1; }
        int i = free.back();
        free.pop_back();
        all[i] = copy;
        return i;
    }
    void drop(int i) { all[i] = T{}; free.push_back(i); }
};
Pool<Body> bodies;
Pool<Collider> colliders;
Pool<Joint> joints;
Pool<Effector> effectors;
Pool<Constant> constants;

Body& body_state(int c) {
    if (comps[c].data < 0) {
        Body b{0, true, false, 1, 0, 0.05f, 1, 0, 1, -1, -1, nullptr, 0, 0, 0, false, false, 0, 0, 0, 0, 0, 0};
        if (int p = comps[c].prop) {
            b.type = int(prop_u(p)); b.simulated = prop_u(p + 1); b.mass = prop_f(p + 3); b.drag = prop_f(p + 4); b.turn_drag = prop_f(p + 5); b.gravity = prop_f(p + 6);
            b.freeze = prop_u(p + 7); b.bullet = prop_u(p + 8); b.sleeping = int(prop_u(p + 9)); b.friction = prop_f(p + 11); b.bounce = prop_f(p + 12);
        }
        comps[c].data = bodies.add(b);
    }
    return bodies.all[comps[c].data];
}

Collider& collider_state(int c) {
    if (comps[c].data < 0) {
        const std::string cn = class_name(comps[c].klass);
        Collider k{cn == "UnityEngine.CircleCollider2D" ? 1 : cn == "UnityEngine.CapsuleCollider2D" ? 2 : 0, false, false, 1, 0, 0, 1, 1, 0, 0, -1, -1, {}, {}, nullptr, {}};
        if (int p = comps[c].prop) {
            k.shape = int(prop_u(p)); k.trigger = prop_u(p + 1); k.effector = prop_u(p + 2); k.density = prop_f(p + 3); k.ox = prop_f(p + 4); k.oy = prop_f(p + 5);
            k.w = prop_f(p + 6); k.h = prop_f(p + 7); k.edge = prop_f(p + 8); k.dir = int(prop_u(p + 9)); k.friction = prop_f(p + 10); k.bounce = prop_f(p + 11);
            if (k.shape >= 3) {
                p += 12;
                for (uint32_t n = prop_u(p++); n--;) {
                    k.paths.emplace_back();
                    for (uint32_t m = prop_u(p++); m--; p += 2) k.paths.back().push_back({prop_f(p), prop_f(p + 1)});
                }
            }
        }
        comps[c].data = colliders.add(k);
    }
    return colliders.all[comps[c].data];
}

Joint& joint_state(int c) {
    if (comps[c].data < 0) {
        Joint j{};
        j.motor = false; j.torque = 10000;
        std::string k = class_name(comps[c].klass);
        j.type = k == "UnityEngine.HingeJoint2D" ? 0 : k == "UnityEngine.FixedJoint2D" ? 1 : 2;
        j.automatic = true;
        if (int p = comps[c].prop) {
            j.type = int(prop_u(p)); j.other = prop_u(p + 1); j.collide = prop_u(p + 2); j.automatic = prop_u(p + 3);
            j.ax = prop_f(p + 4); j.ay = prop_f(p + 5); j.bx = prop_f(p + 6); j.by = prop_f(p + 7);
            if (j.type == 0) { j.limits = prop_u(p + 10); j.lo = prop_f(p + 11); j.hi = prop_f(p + 12); j.motor = prop_u(p + 13); j.speed = prop_f(p + 14); j.torque = prop_f(p + 15); }
            if (j.type == 1) { j.damping = prop_f(p + 10); j.frequency = prop_f(p + 11); }
            if (j.type == 2) { j.distance = prop_f(p + 11); j.at_most = prop_u(p + 12); }
        }
        comps[c].data = joints.add(j);
    }
    return joints.all[comps[c].data];
}

Effector& effector_state(int c) {
    if (comps[c].data < 0) {
        int p = comps[c].prop;
        comps[c].data = effectors.add({prop_u(p) != 0, prop_u(p + 1) != 0, prop_u(p + 2), prop_f(p + 3), prop_f(p + 4), prop_f(p + 5), prop_f(p + 6), int(prop_u(p + 7)), prop_f(p + 8), int(prop_u(p + 9)), int(prop_u(p + 10))});
    }
    return effectors.all[comps[c].data];
}

Constant& constant_state(int c) {
    if (comps[c].data < 0) { int p = comps[c].prop; comps[c].data = constants.add({prop_f(p), prop_f(p + 1), prop_f(p + 2), prop_f(p + 3), prop_f(p + 4)}); }
    return constants.all[comps[c].data];
}

// ---------- the simulated world

const uint32_t kMatrix[32] = {4292706271u, 4026532041u, 4026532041u, 4294967295u, 4026532041u, 4026532040u, 4294967295u, 4294967295u, 4293491913u, 4291377353u, 4242361801u,
                              4293224393u, 4291109833u, 4292680649u, 4229778889u, 4026532040u, 4292706249u, 4026532040u, 4291394761u, 4291127241u, 4026623177u, 4039117256u,
                              4205658057u, 4117577673u, 4203559881u, 4115479497u, 4203577289u, 4115496905u, 4294967295u, 4294967295u, 4294967295u, 4294967295u};  // ProjectSettings/Physics2DSettings

struct Touch {
    int a, b;            // collider components
    uint32_t pa, pb;     // and their objects: the slots may be reused
    int fixtures;        // touching pairs of fixtures
    bool sensor, told, over, gone;  // entered and left, and whether the scripts know
    float vax, vay, vbx, vby;
    int points; b2Vec2 at[2]; b2Vec2 normal;  // out of a
};
std::vector<Touch> touches;
std::vector<std::pair<uint32_t, uint32_t>> ignored;
std::vector<int> live_bodies, live_joints, live_effectors, live_constants, live_colliders;
bool simulating = false;  // there is a world only while a fight runs
float gravity_y = -9.81f, gravity_x = 0;

int comp_at(b2Fixture* f) { return int(f->GetUserData().pointer) - 1; }

struct Filter : b2ContactFilter {
    bool ShouldCollide(b2Fixture* fa, b2Fixture* fb) override {
        const Comp &a = comps[comp_at(fa)], &b = comps[comp_at(fb)];
        if (fa->GetBody()->GetType() != b2_dynamicBody && fb->GetBody()->GetType() != b2_dynamicBody && !fa->IsSensor() && !fb->IsSensor()) return false;
        if (!(kMatrix[objs[a.node].layer] >> objs[b.node].layer & 1)) return false;
        for (const auto& i : ignored) if ((i.first == a.ptr && i.second == b.ptr) || (i.first == b.ptr && i.second == a.ptr)) return false;
        return true;
    }
} filter;

struct Contacts : b2ContactListener {
    Touch* find(int a, int b, bool lost = false) {
        for (Touch& t : touches) if (!t.gone && (lost || !t.over) && ((t.a == a && t.b == b) || (t.a == b && t.b == a))) return &t;
        return nullptr;
    }
    void read(b2Contact* c, Touch& t) {
        t.points = c->GetManifold()->pointCount;
        if (!t.points) return;
        b2WorldManifold w;
        c->GetWorldManifold(&w);
        bool same = comp_at(c->GetFixtureA()) == t.a;
        t.normal = same ? w.normal : -w.normal;
        for (int i = 0; i < t.points; ++i) t.at[i] = w.points[i];
    }
    void BeginContact(b2Contact* c) override {
        int a = comp_at(c->GetFixtureA()), b = comp_at(c->GetFixtureB());
        Touch* t = find(a, b, true);
        if (t && t->over) { t->over = false; t->fixtures = 0; }  // shapes were rebuilt
        if (!t) {
            touches.push_back({a, b, comps[a].ptr, comps[b].ptr, 0, c->GetFixtureA()->IsSensor() || c->GetFixtureB()->IsSensor(), false, false, false, 0, 0, 0, 0, 0, {}, {}});
            t = &touches.back();
            b2Vec2 va = c->GetFixtureA()->GetBody()->GetLinearVelocity(), vb = c->GetFixtureB()->GetBody()->GetLinearVelocity();
            t->vax = va.x; t->vay = va.y; t->vbx = vb.x; t->vby = vb.y;
            read(c, *t);
        }
        ++t->fixtures;
    }
    void EndContact(b2Contact* c) override {
        if (Touch* t = find(comp_at(c->GetFixtureA()), comp_at(c->GetFixtureB()))) if (--t->fixtures <= 0) t->over = true;
    }
} contacts;

struct Farewell : b2DestructionListener {
    void SayGoodbye(b2Joint* j) override {
        int c = int(j->GetUserData().pointer) - 1;
        if (c >= 0 && comps[c].data >= 0) joints.all[comps[c].data].j = nullptr;
    }
    void SayGoodbye(b2Fixture*) override {}
} farewell;

std::unique_ptr<b2World> world;

int body_over(int n) {  // component index of the nearest Rigidbody2D, -1 when there is none
    for (; n >= 0; n = menu->nodes[n].parent)
        for (int c : objs[n].comps) if (comps[c].kind == kRigidbody && comps[c].ptr) return c;
    return -1;
}

void set_mass(Body& b) {
    if (!b.b || b.b->GetType() != b2_dynamicBody) return;
    b.b->ResetMassData();
    b2MassData m;
    b.b->GetMassData(&m);
    bool shaped = false;
    for (b2Fixture* f = b.b->GetFixtureList(); f; f = f->GetNext()) shaped |= f->GetDensity() > 0;
    float mass = std::max(b.mass, 0.0001f);
    if (shaped && m.mass > 0) { m.I *= mass / m.mass; m.mass = mass; }
    else { m.mass = mass; m.I = mass; m.center.SetZero(); }
    b.b->SetMassData(&m);
}

void apply_kind(Body& b) {
    if (!b.b) return;
    // a body that may not move at all behaves like one of infinite mass
    b2BodyType want = b.type == 2 || (b.type == 0 && (b.freeze & 7) == 7) ? b2_staticBody : b.type == 1 ? b2_kinematicBody : b2_dynamicBody;
    if (b.b->GetType() != want) { b.b->SetType(want); set_mass(b); }
    b.b->SetFixedRotation(b.freeze & 4);
    if (b.b->GetType() == b2_dynamicBody && !(b.freeze & 4)) set_mass(b);
}

float cross(b2Vec2 a, b2Vec2 b, b2Vec2 c) { return (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x); }

void add_polygon(std::vector<b2PolygonShape>& out, const b2Vec2* p, int n) {
    if (n < 3) return;
    float area = 0;
    for (int i = 1; i + 1 < n; ++i) area += cross(p[0], p[i], p[i + 1]);
    if (std::fabs(area) < 1e-5f) return;
    b2Vec2 q[b2_maxPolygonVertices];  // without the points Box2D would weld; it insists on three
    int k = 0;
    for (int i = 0; i < n && k < b2_maxPolygonVertices; ++i) {
        bool fresh = true;
        for (int j = 0; j < k; ++j) fresh &= b2DistanceSquared(p[i], q[j]) >= 0.25f * b2_linearSlop * b2_linearSlop;
        if (fresh) q[k++] = p[i];
    }
    if (k < 3) return;
    b2PolygonShape s;
    s.Set(q, k);
    out.push_back(s);
}

void triangulate(std::vector<b2PolygonShape>& out, std::vector<b2Vec2> p) {
    float area = 0;
    for (size_t i = 0; i < p.size(); ++i) { b2Vec2 a = p[i], b = p[(i + 1) % p.size()]; area += a.x * b.y - a.y * b.x; }
    if (area < 0) std::reverse(p.begin(), p.end());
    bool convex = p.size() <= b2_maxPolygonVertices;
    for (size_t i = 0; convex && i < p.size(); ++i) convex = cross(p[i], p[(i + 1) % p.size()], p[(i + 2) % p.size()]) >= 0;
    if (convex) return add_polygon(out, p.data(), int(p.size()));
    while (p.size() > 3) {
        size_t n = p.size(), i = 0;
        for (; i < n; ++i) {
            b2Vec2 a = p[(i + n - 1) % n], b = p[i], c = p[(i + 1) % n];
            if (cross(a, b, c) <= 1e-9f) continue;
            bool clear = true;
            for (size_t k = 0; clear && k < n; ++k) {
                if (k == i || k == (i + 1) % n || k == (i + n - 1) % n) continue;
                clear = !(cross(a, b, p[k]) > 0 && cross(b, c, p[k]) > 0 && cross(c, a, p[k]) > 0);
            }
            if (!clear) continue;
            b2Vec2 t[3] = {a, b, c};
            add_polygon(out, t, 3);
            break;
        }
        if (i == n) break;
        p.erase(p.begin() + long(i));
    }
    if (p.size() == 3) add_polygon(out, p.data(), 3);
}

void remove_fixtures(int c) {
    if (comps[c].data < 0) return;
    Collider& k = colliders.all[comps[c].data];
    if (k.own) { world->DestroyBody(k.own); k.own = nullptr; }
    else for (b2Fixture* f : k.fixtures) f->GetBody()->DestroyFixture(f);
    k.fixtures.clear();
}

ui::Affine rel_to(int n, float x, float y, float a) {  // node space to the space of a body at that pose
    ui::Affine m = units(n);
    float c = std::cos(a), s = std::sin(a), dx = m.x - x, dy = m.y - y;
    return {c * m.a + s * m.b, c * m.b - s * m.a, c * m.c + s * m.d, c * m.d - s * m.c, c * dx + s * dy, c * dy - s * dx};
}

bool close(const ui::Affine& a, const ui::Affine& b) {
    float s = std::max(1e-3f, std::fabs(b.a) + std::fabs(b.b) + std::fabs(b.c) + std::fabs(b.d)) * 1e-3f;
    return std::fabs(a.a - b.a) < s && std::fabs(a.b - b.b) < s && std::fabs(a.c - b.c) < s && std::fabs(a.d - b.d) < s && std::fabs(a.x - b.x) < 1e-3f && std::fabs(a.y - b.y) < 1e-3f;
}

void build_fixtures(int c) {
    remove_fixtures(c);
    Collider& k = collider_state(c);
    int n = comps[c].node, bc = body_over(n);
    b2Body* to = nullptr;
    Body* body = nullptr;
    if (bc >= 0) {
        body = &body_state(bc);
        to = body->b;
        if (!to) return;
        k.rel = rel_to(n, body->x, body->y, body->a);
    } else {
        b2BodyDef d;
        ui::Affine m = units(n);
        d.position.Set(m.x, m.y);
        k.own = to = world->CreateBody(&d);
        k.rel = rel_to(n, m.x, m.y, 0);
    }
    const ui::Affine& m = k.rel;
    float sx = std::sqrt(m.a * m.a + m.b * m.b), sy = std::sqrt(m.c * m.c + m.d * m.d);
    b2FixtureDef d;
    d.userData.pointer = uintptr_t(c) + 1;
    d.isSensor = k.trigger;
    d.density = k.density;
    d.friction = k.friction >= 0 ? k.friction : body && body->friction >= 0 ? body->friction : 0.4f;
    d.restitution = k.bounce >= 0 ? k.bounce : body && body->bounce >= 0 ? body->bounce : 0;
    auto add = [&](const b2Shape& s) { d.shape = &s; k.fixtures.push_back(to->CreateFixture(&d)); };
    auto map = [&](float x, float y) { return b2Vec2(m.px(x, y), m.py(x, y)); };
    std::vector<b2PolygonShape> polys;
    b2CircleShape round;
    switch (k.shape) {
        case 0: {
            float w = k.w / 2, h = k.h / 2;
            b2Vec2 p[4] = {map(k.ox - w, k.oy - h), map(k.ox + w, k.oy - h), map(k.ox + w, k.oy + h), map(k.ox - w, k.oy + h)};
            if (cross(p[0], p[1], p[2]) < 0) std::swap(p[1], p[3]);
            add_polygon(polys, p, 4);
            break;
        }
        case 1:
            round.m_p = map(k.ox, k.oy);
            round.m_radius = std::max(0.0001f, k.w / 2 * std::max(sx, sy));
            add(round);
            break;
        case 2: {
            float w = k.w * sx, h = k.h * sy, r = (k.dir ? h : w) / 2, half = (k.dir ? w : h) / 2 - r;
            round.m_radius = std::max(0.0001f, half > 0 ? r : std::min(w, h) / 2);
            b2Vec2 mid = map(k.ox, k.oy), axis = k.dir ? b2Vec2(m.a, m.b) : b2Vec2(m.c, m.d);
            axis.Normalize();
            if (half <= 0) { round.m_p = mid; add(round); break; }
            b2Vec2 side(-axis.y * r, axis.x * r), e = half * axis;
            round.m_p = mid + e; add(round);
            round.m_p = mid - e; add(round);
            b2Vec2 p[4] = {mid - e - side, mid - e + side, mid + e + side, mid + e - side};
            if (cross(p[0], p[1], p[2]) < 0) std::swap(p[1], p[3]);
            add_polygon(polys, p, 4);
            break;
        }
        case 3:
            for (const auto& path : k.paths) { std::vector<b2Vec2> p; for (b2Vec2 v : path) p.push_back(map(v.x + k.ox, v.y + k.oy)); triangulate(polys, p); }
            break;
        case 4:
            for (const auto& path : k.paths)
                for (size_t i = 0; i + 1 < path.size(); ++i) {
                    b2EdgeShape e;
                    e.SetTwoSided(map(path[i].x + k.ox, path[i].y + k.oy), map(path[i + 1].x + k.ox, path[i + 1].y + k.oy));
                    e.m_radius = std::max(e.m_radius, k.edge * std::max(sx, sy));
                    add(e);
                }
            break;
    }
    for (const b2PolygonShape& s : polys) add(s);
    if (body) set_mass(*body);
}

void drop_joint(int c) {
    if (comps[c].data < 0) return;
    Joint& j = joints.all[comps[c].data];
    if (j.j) { b2Joint* k = j.j; j.j = nullptr; world->DestroyJoint(k); }
}

b2Body* ground = nullptr;

void build_joint(int c) {
    drop_joint(c);
    if (!(comps[c].flags & kEnabled) || !menu->visible(comps[c].node)) return;
    Joint& j = joint_state(c);
    int own = -1;
    for (int k : objs[comps[c].node].comps) if (comps[k].kind == kRigidbody) own = k;
    if (own < 0) return;
    b2Body *a = body_state(own).b, *b = ground;
    if (j.other) {
        Ref r = look(j.other);
        if (r.type != kCompRef) return;
        b = body_state(r.index).b;
    }
    if (!a || !b || a == b) return;
    auto anchor = [&](int comp, float x, float y) {  // given in the scaled space of the transform
        const Body& w = body_state(comp);
        ui::Affine m = rel_to(comps[comp].node, w.x, w.y, w.a);
        return b2Vec2(m.px(x, y), m.py(x, y));
    };
    b2Vec2 la = anchor(own, j.ax, j.ay), lb = j.other ? anchor(look(j.other).index, j.bx, j.by) : b2Vec2(j.bx, j.by);
    if (j.automatic) { lb = b->GetLocalPoint(a->GetWorldPoint(la)); }
    b2RevoluteJointDef hinge;
    b2WeldJointDef weld;
    b2DistanceJointDef rod;
    b2JointDef* d = &hinge;
    if (j.type == 0) {
        hinge.localAnchorA = la; hinge.localAnchorB = lb;
        hinge.referenceAngle = b->GetAngle() - a->GetAngle();
        hinge.enableLimit = j.limits; hinge.lowerAngle = std::min(j.lo, j.hi) * kRad; hinge.upperAngle = std::max(j.lo, j.hi) * kRad;
        hinge.enableMotor = j.motor; hinge.motorSpeed = j.speed * kRad; hinge.maxMotorTorque = j.torque;
    } else if (j.type == 1) {
        weld.localAnchorA = la; weld.localAnchorB = lb;
        weld.referenceAngle = b->GetAngle() - a->GetAngle();
        if (j.frequency > 0) b2AngularStiffness(weld.stiffness, weld.damping, j.frequency, j.damping, a, b);
        d = &weld;
    } else {
        rod.localAnchorA = la; rod.localAnchorB = lb;
        rod.length = std::max(j.distance, 0.005f);
        rod.minLength = j.at_most ? 0 : rod.length; rod.maxLength = rod.length;
        d = &rod;
    }
    d->bodyA = a; d->bodyB = b; d->collideConnected = j.collide;
    d->userData.pointer = uintptr_t(c) + 1;
    j.j = world->CreateJoint(d);
}

void pose_of(int n, float& x, float& y, float& a) { ui::Affine m = units(n); x = m.x; y = m.y; a = angle_z(world_turn(n)); }

void build_body(int c) {
    Body& b = body_state(c);
    if (b.b) return;
    pose_of(comps[c].node, b.x, b.y, b.a);
    b2BodyDef d;
    d.position.Set(b.x, b.y); d.angle = b.a;
    d.type = b.type == 2 ? b2_staticBody : b.type == 1 ? b2_kinematicBody : b2_dynamicBody;
    d.linearDamping = b.drag; d.angularDamping = b.turn_drag; d.gravityScale = b.gravity;
    d.bullet = b.bullet; d.allowSleep = b.sleeping != 0; d.awake = b.sleeping != 2; d.enabled = b.simulated;
    d.userData.pointer = uintptr_t(c) + 1;
    b.b = world->CreateBody(&d);
    live_bodies.push_back(c);
}

template <class T> void take_out(std::vector<T>& v, T x) { v.erase(std::remove(v.begin(), v.end(), x), v.end()); }

bool physical(uint32_t kind) { return kind == kCollider || kind == kRigidbody || kind == kJoint || kind == kEffector || kind == kConstant; }

void rejoin(uint32_t body) { for (int j : std::vector<int>(live_joints)) if (joint_state(j).other == body && !joint_state(j).j) build_joint(j); }

void physics_on(const std::vector<int>& nodes) {
    if (!simulating) return;
    for (int n : nodes) for (int c : objs[n].comps) if (comps[c].kind == kRigidbody && !body_state(c).b) build_body(c);
    for (int n : nodes)
        for (int c : objs[n].comps) {
            uint32_t k = comps[c].kind;
            if (k == kCollider && comps[c].flags & kEnabled && collider_state(c).fixtures.empty()) { build_fixtures(c); take_out(live_colliders, c); live_colliders.push_back(c); }
            if (k == kEffector) { take_out(live_effectors, c); live_effectors.push_back(c); }
            if (k == kConstant) { take_out(live_constants, c); live_constants.push_back(c); }
        }
    for (int n : nodes) for (int c : objs[n].comps) if (comps[c].kind == kRigidbody) { Body& b = body_state(c); set_mass(b); apply_kind(b); }
    for (int n : nodes) for (int c : objs[n].comps) if (comps[c].kind == kJoint) { take_out(live_joints, c); live_joints.push_back(c); if (!joint_state(c).j) build_joint(c); }
    for (int n : nodes) for (int c : objs[n].comps) if (comps[c].kind == kRigidbody) rejoin(comps[c].ptr);
}

void physics_off(int c) {
    if (!simulating || !physical(comps[c].kind)) return;
    switch (comps[c].kind) {
        case kCollider: remove_fixtures(c); take_out(live_colliders, c); break;
        case kJoint: drop_joint(c); take_out(live_joints, c); break;
        case kEffector: take_out(live_effectors, c); break;
        case kConstant: take_out(live_constants, c); break;
        case kRigidbody: {
            Body& b = body_state(c);
            if (b.b) {
                for (int k : live_colliders) { Collider& s = collider_state(k); if (!s.fixtures.empty() && s.fixtures[0]->GetBody() == b.b) s.fixtures.clear(); }
                world->DestroyBody(b.b);
                b.b = nullptr;
            }
            b.moving = b.turning = false;
            take_out(live_bodies, c);
            break;
        }
    }
}

void reattach(int n) {  // colliders of the subtree whose body may have changed
    if (!simulating) return;
    walk(n, [&](int k) { for (int c : objs[k].comps) if (comps[c].kind == kCollider && std::find(live_colliders.begin(), live_colliders.end(), c) != live_colliders.end()) build_fixtures(c); });
}

void refilter(int n) { if (simulating) for (int c : objs[n].comps) if (comps[c].kind == kCollider && comps[c].data >= 0) for (b2Fixture* f : collider_state(c).fixtures) f->Refilter(); }

void write_pose(int c) {
    Body& b = body_state(c);
    b2Vec2 p = b.b->GetPosition();
    float a = b.b->GetAngle();
    if (p.x == b.x && p.y == b.y && a == b.a) return;
    int n = comps[c].node;
    float turned = a - b.a;
    move_to(n, p.x, p.y);
    if (turned != 0) turn_to(n, around_z(turned) * world_turn(n));
    b.x = p.x; b.y = p.y; b.a = a;
}

void push_transforms() {
    for (int c : live_bodies) {
        Body& b = body_state(c);
        float x, y, a;
        pose_of(comps[c].node, x, y, a);
        float da = std::remainder(a - b.a, 6.28318530718f);
        if (std::fabs(x - b.x) < 1e-4f && std::fabs(y - b.y) < 1e-4f && std::fabs(da) < 1e-4f) continue;
        b.x = x; b.y = y; b.a += da;
        b.b->SetTransform({b.x, b.y}, b.a);
        b.b->SetAwake(true);
    }
    for (size_t i = 0; i < live_colliders.size(); ++i) {
        int c = live_colliders[i];
        Collider& k = collider_state(c);
        int bc = body_over(comps[c].node);
        if (bc >= 0) {
            const Body& b = body_state(bc);
            if (!close(rel_to(comps[c].node, b.x, b.y, b.a), k.rel) || k.fixtures.empty()) build_fixtures(c);
        } else {
            if (!k.own) { build_fixtures(c); continue; }
            ui::Affine m = units(comps[c].node);
            if (!close(rel_to(comps[c].node, m.x, m.y, 0), k.rel)) { build_fixtures(c); continue; }
            b2Vec2 p = k.own->GetPosition();
            if (p.x != m.x || p.y != m.y) k.own->SetTransform({m.x, m.y}, 0);
        }
    }
}

b2Vec2 collider_centre(int c) {
    const Collider& k = collider_state(c);
    if (k.fixtures.empty() || !k.fixtures[0]->GetBody()->IsEnabled()) { ui::Affine m = units(comps[c].node); return {m.x, m.y}; }
    b2AABB box = k.fixtures[0]->GetAABB(0);
    for (size_t i = 1; i < k.fixtures.size(); ++i) box.Combine(k.fixtures[i]->GetAABB(0));
    return box.GetCenter();
}

void run_effectors(float dt) {
    for (int e : live_effectors) {
        if (!(comps[e].flags & kEnabled)) continue;
        const Effector f = effector_state(e);
        int n = comps[e].node;
        for (const Touch& t : touches) {
            if (t.over || (comps[t.a].node != n && comps[t.b].node != n)) continue;
            int mine = comps[t.a].node == n ? t.a : t.b, its = mine == t.a ? t.b : t.a;
            if (!collider_state(mine).effector) continue;
            uint32_t layer = objs[comps[its].node].layer;
            if (!((f.masked ? f.mask : kMatrix[objs[n].layer]) >> layer & 1)) continue;
            int bc = body_over(comps[its].node);
            if (bc < 0) continue;
            b2Body* b = body_state(bc).b;
            if (!b || b->GetType() != b2_dynamicBody) continue;
            b2Vec2 at = f.target ? b->GetWorldCenter() : collider_centre(its), force;
            float size = f.force + (f.variation != 0 && !fixed_random ? f.variation * float(int(roll() >> 8)) / 16777216.0f : 0);
            if (f.area) {
                float a = f.extra * kRad + (f.kind ? 0 : angle_z(world_turn(n)));
                force = {std::cos(a) * size, std::sin(a) * size};
            } else {
                int own = body_over(n);
                b2Vec2 from = f.mode && own >= 0 && body_state(own).b ? body_state(own).b->GetWorldCenter() : collider_centre(mine);
                b2Vec2 d = at - from;
                float len = d.Normalize(), far = std::max(len * f.extra, 1e-3f);
                if (len < 1e-6f) continue;
                if (f.kind) size /= f.kind == 1 ? far : far * far;
                force = size * d;
            }
            b->ApplyForce(force, at, true);
            if (f.drag > 0) b->SetLinearVelocity((1 / (1 + dt * f.drag)) * b->GetLinearVelocity());
            if (f.turn_drag > 0) b->SetAngularVelocity(b->GetAngularVelocity() / (1 + dt * f.turn_drag));
        }
    }
}

// ---------- callbacks

uint32_t collision(const Touch& t, bool first) {  // as seen by the script on t.a
    static uint32_t k = klass("UnityEngine.Collision2D");
    uint32_t p = alloc(0x80);
    w64(p, k);
    int ba = body_over(comps[t.a].node), bb = body_over(comps[t.b].node);
    w32(p + 16, t.pb); w32(p + 20, t.pa);
    w32(p + 24, bb >= 0 ? comps[bb].ptr : 0); w32(p + 28, ba >= 0 ? comps[ba].ptr : 0);
    float rx = t.vbx - t.vax, ry = t.vby - t.vay;
    if (!first) {
        b2Vec2 va = ba >= 0 && body_state(ba).b ? body_state(ba).b->GetLinearVelocity() : b2Vec2(0, 0), vb = bb >= 0 && body_state(bb).b ? body_state(bb).b->GetLinearVelocity() : b2Vec2(0, 0);
        rx = vb.x - va.x; ry = vb.y - va.y;
    }
    w32(p + 32, asu(rx)); w32(p + 36, asu(ry)); w32(p + 40, 1); w32(p + 44, uint32_t(t.points));
    for (int i = 0; i < t.points; ++i) { w32(p + 0x50 + 8 * uint32_t(i), asu(t.at[i].x)); w32(p + 0x54 + 8 * uint32_t(i), asu(t.at[i].y)); }
    w32(p + 0x60, asu(-t.normal.x)); w32(p + 0x64, asu(-t.normal.y));  // out of the other one
    return p;
}

void tell(const Touch& t, int when) {  // 0 enter, 1 stay, 2 exit
    if (comps[t.a].ptr != t.pa || comps[t.a].node < 0) return;
    int n = comps[t.a].node, bc = body_over(n), nodes[2] = {n, bc >= 0 ? comps[bc].node : n};
    uint32_t arg = 0;
    for (int i = 0; i < (nodes[0] == nodes[1] ? 1 : 2); ++i) {
        std::vector<int> list = objs[nodes[i]].comps;
        for (int c : list) {
            if (comps[c].kind != kScript || !(comps[c].flags & kAwoken) || comps[c].node != nodes[i]) continue;
            uint32_t code = life(c).touch[t.sensor ? 3 + when : when];
            if (!code) continue;
            if (!arg) arg = t.sensor ? t.pb : collision(t, when == 0);
            send(comps[c].ptr, code, arg);
            if (comps[t.b].ptr != t.pb) return;
        }
    }
}

void both(const Touch& t, int when) {
    tell(t, when);
    Touch o = t;
    std::swap(o.a, o.b); std::swap(o.pa, o.pb); std::swap(o.vax, o.vbx); std::swap(o.vay, o.vby);
    o.normal = -t.normal;
    if (comps[t.b].ptr == t.pb && comps[t.a].ptr == t.pa) tell(o, when);
}

void refresh_points() {  // of contacts that last
    for (b2Contact* c = world->GetContactList(); c; c = c->GetNext())
        if (c->IsTouching() && !c->GetFixtureA()->IsSensor() && !c->GetFixtureB()->IsSensor())
            if (Touch* t = contacts.find(comp_at(c->GetFixtureA()), comp_at(c->GetFixtureB()))) if (t->told) contacts.read(c, *t);
}

void dispatch() {
    refresh_points();
    size_t n = touches.size();
    for (size_t i = 0; i < n; ++i) {
        Touch t = touches[i];
        if (!t.told) { touches[i].told = true; both(t, 0); }
        else if (!t.over) both(t, 1);
        if (touches[i].over && !touches[i].gone) { touches[i].gone = true; t = touches[i]; both(t, 2); }
    }
    touches.erase(std::remove_if(touches.begin(), touches.end(), [](const Touch& t) { return t.gone; }), touches.end());
}

void physics_step(float dt) {
    if (!simulating) return;
    push_transforms();
    for (int c : live_constants) {
        if (!(comps[c].flags & kEnabled)) continue;
        const Constant& f = constant_state(c);
        int bc = body_over(comps[c].node);
        if (bc < 0 || !body_state(bc).b) continue;
        b2Body* b = body_state(bc).b;
        b->ApplyForceToCenter(b2Vec2(f.x, f.y) + b->GetWorldVector({f.rx, f.ry}), true);
        b->ApplyTorque(f.torque, true);
    }
    run_effectors(dt);
    world->SetGravity({gravity_x, gravity_y});
    for (int c : live_bodies) {
        Body& b = body_state(c);
        b2Vec2 v = b.b->GetLinearVelocity();
        if (b.freeze & 3) { if (b.freeze & 1) v.x = 0; if (b.freeze & 2) v.y = 0; b.b->SetLinearVelocity(v); }
        if (b.moving) {
            b.vx = v.x; b.vy = v.y;
            b.b->SetLinearVelocity({(b.mx - b.b->GetPosition().x) / dt, (b.my - b.b->GetPosition().y) / dt});
            b.b->SetLinearDamping(0); b.b->SetGravityScale(0);
        }
        if (b.turning) { b.w = b.b->GetAngularVelocity(); b.b->SetAngularVelocity((b.ma - b.b->GetAngle()) / dt); b.b->SetAngularDamping(0); }
    }
    world->Step(dt, 7, 3);
    for (int c : live_bodies) {
        Body& b = body_state(c);
        if (b.freeze & 3 && b.b->GetType() == b2_dynamicBody) {
            b2Vec2 p = b.b->GetPosition(), v = b.b->GetLinearVelocity();
            if (b.freeze & 1) { p.x = b.x; v.x = 0; }
            if (b.freeze & 2) { p.y = b.y; v.y = 0; }
            b.b->SetLinearVelocity(v);
            if (p != b.b->GetPosition()) b.b->SetTransform(p, b.b->GetAngle());
        }
        if (b.moving) { b.b->SetLinearVelocity({b.vx, b.vy}); b.b->SetLinearDamping(b.drag); b.b->SetGravityScale(b.gravity); b.moving = false; }
        if (b.turning) { b.b->SetAngularVelocity(b.w); b.b->SetAngularDamping(b.turn_drag); b.turning = false; }
    }
    for (int c : live_bodies) write_pose(c);
    dispatch();
}

void physics_start() {
    world.reset(new b2World({0, -9.81f}));
    world->SetContactFilter(&filter);
    world->SetContactListener(&contacts);
    world->SetDestructionListener(&farewell);
    b2BodyDef d;
    ground = world->CreateBody(&d);
    simulating = true;
    gravity_x = 0; gravity_y = -9.81f;
}

void physics_stop() {
    simulating = false;
    for (Body& b : bodies.all) { b.b = nullptr; b.moving = b.turning = false; }
    for (Collider& c : colliders.all) { c.fixtures.clear(); c.own = nullptr; }
    for (Joint& j : joints.all) j.j = nullptr;
    touches.clear(); ignored.clear(); live_bodies.clear(); live_joints.clear(); live_effectors.clear(); live_constants.clear(); live_colliders.clear();
    if (world) { world->SetContactListener(nullptr); world->SetDestructionListener(nullptr); world.reset(); }
}

// ---------- queries

struct Hit { int c; b2Vec2 at, normal, centre; float distance, fraction; };

// everything a ray, or a circle moving along it, meets; nearest first, once per collider
std::vector<Hit> sweep(b2Vec2 from, b2Vec2 dir, float length, float radius, uint32_t mask) {
    std::vector<Hit> out;
    if (!simulating) return out;
    push_transforms();
    float len = dir.Normalize();
    if (len < 1e-6f || !(length > 0)) length = 0;
    length = std::min(length, 1e5f);
    b2Vec2 to = from + length * dir;
    struct Query : b2QueryCallback {
        std::vector<b2Fixture*> found;
        bool ReportFixture(b2Fixture* f) override { found.push_back(f); return true; }
    } q;
    b2AABB box;
    box.lowerBound = b2Min(from, to) - b2Vec2(radius, radius); box.upperBound = b2Max(from, to) + b2Vec2(radius, radius);
    world->QueryAABB(&q, box);
    std::sort(q.found.begin(), q.found.end());
    q.found.erase(std::unique(q.found.begin(), q.found.end()), q.found.end());
    for (b2Fixture* f : q.found) {
        int c = comp_at(f);
        if (!(mask >> objs[comps[c].node].layer & 1)) continue;
        Hit h{c, {}, {}, {}, 0, 0};
        const b2Transform& xf = f->GetBody()->GetTransform();
        if (radius <= 0) {
            if (f->TestPoint(from)) h = {c, from, -dir, from, 0, 0};
            else {
                b2RayCastInput in{from, to, 1};
                b2RayCastOutput o;
                if (length <= 0 || !f->RayCast(&o, in, 0)) continue;
                h = {c, from + o.fraction * length * dir, o.normal, from + o.fraction * length * dir, o.fraction * length, o.fraction};
            }
        } else {
            b2CircleShape ball;
            ball.m_radius = radius;
            b2Transform at(from, b2Rot(0));
            b2DistanceInput near;
            near.proxyA.Set(f->GetShape(), 0); near.proxyB.Set(&ball, 0); near.transformA = xf; near.transformB = at; near.useRadii = false;
            b2SimplexCache cache;
            cache.count = 0;
            b2DistanceOutput gap;
            b2Distance(&gap, &cache, &near);
            if (f->TestPoint(from) || gap.distance <= near.proxyA.m_radius + radius) h = {c, gap.distance > 0 ? gap.pointA : from, -dir, from, 0, 0};
            else {
                b2ShapeCastInput in;
                in.proxyA = near.proxyA; in.proxyB = near.proxyB; in.transformA = xf; in.transformB = at; in.translationB = length * dir;
                b2ShapeCastOutput o;
                if (length <= 0 || !b2ShapeCast(&o, &in)) continue;
                h = {c, o.point, o.normal, from + o.lambda * length * dir, o.lambda * length, o.lambda};
            }
        }
        bool known = false;
        for (Hit& k : out) if (k.c == c) { known = true; if (h.fraction < k.fraction) k = h; }
        if (!known) out.push_back(h);
    }
    std::sort(out.begin(), out.end(), [](const Hit& a, const Hit& b) { return a.fraction != b.fraction ? a.fraction < b.fraction : a.c < b.c; });
    return out;
}
