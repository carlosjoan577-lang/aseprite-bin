#include "sim.h"

#include <algorithm>
#include <cmath>
#include <cstring>

namespace sim {
namespace {

// Physics2DSettings of the shipped build.
constexpr float kGravity = -9.81f;
constexpr int kVelocityIters = 7, kPositionIters = 3;

// NOT from the game: the controller scripts live in libil2cpp.so, absent from the base split.
constexpr float kRunSpeed = 8.0f;
constexpr float kRunForce = 60.0f;
constexpr float kJumpSpeed = 13.0f;
constexpr float kMinHitSpeed = 3.0f;
constexpr float kChocToImpulse = 0.12f;
constexpr int kRoundPause = 100;

constexpr float kDeg = b2_pi / 180.0f;

float wrap(float a) {
    while (a > b2_pi) a -= 2 * b2_pi;
    while (a < -b2_pi) a += 2 * b2_pi;
    return a;
}

// Steers a body towards a world angle by blending its angular velocity.
void steer(b2Body* b, float target, float gain, float blend) {
    float want = b2Clamp(wrap(target - b->GetAngle()) * gain, -25.0f, 25.0f);
    b->SetAngularVelocity(b->GetAngularVelocity() * (1 - blend) + want * blend);
}

void set_mass(b2Body* b, float mass) {
    b2MassData d;
    b->GetMassData(&d);
    if (d.mass <= 0) return;
    float k = mass / d.mass;
    d.mass *= k;
    d.I *= k;
    b->SetMassData(&d);
}

int find(const pack::Pack& p, const char* name) {
    for (size_t i = 0; i < p.parts.size(); ++i)
        if (!std::strcmp(p.parts[i].name, name)) return int(i);
    return 0;
}

}  // namespace

Game::Game(const pack::Pack& p, uint32_t seed) : pack_(p), rng_(seed ? seed : 1) {
    head_ = find(p, "Tete");
    torso_ = find(p, "Corps");
    hip_ = find(p, "Corps 2");
    const char* side[2] = {"1", "2"};
    for (int i = 0; i < 2; ++i) {
        auto get = [&](const char* stem) {
            char n[17];
            std::strcpy(n, stem);
            std::strcat(n, side[i]);
            return find(p, n);
        };
        thigh_[i] = get("cuisse ");
        shin_[i] = get("pied ");
        arm_[i] = get("bras ");
        hand_[i] = get("main ");
    }
    for (const pack::Part& q : p.parts) {
        stand_ = std::max(stand_, q.hh - q.y);
        body_mass_ += q.mass;
    }
    // Stable addresses: fixtures keep pointers into this vector. Last entry is the kill zone.
    int n = int(p.parts.size());
    tags_.reserve(kPlayers * (n + 1) + 1);
    for (int pl = 0; pl < kPlayers; ++pl)
        for (int i = 0; i <= n; ++i) tags_.push_back({pl, i == n ? -1 : i});
    tags_.push_back({-1, 0});
}

Game::~Game() = default;

uint32_t Game::rnd() {
    rng_ ^= rng_ << 13;
    rng_ ^= rng_ >> 17;
    rng_ ^= rng_ << 5;
    return rng_;
}

void Game::load(int arena, int w0, int w1) {
    int nw = int(pack_.weapons.size()), na = int(pack_.arenas.size());
    arena_ = (arena % na + na) % na;
    f_[0].weapon_id = (w0 % nw + nw) % nw;
    f_[1].weapon_id = (w1 % nw + nw) % nw;
    hits_.clear();
    over_ = 0;
    world_.reset(new b2World(b2Vec2(0, kGravity)));
    world_->SetContactListener(this);
    b2BodyDef bd;
    b2Body* ground = world_->CreateBody(&bd);
    for (const pack::Collider& c : pack_.arenas[arena_].cols) {
        bool kill = c.flags & pack::kKill;
        if ((c.flags & pack::kTrigger) && !kill) continue;
        b2Vec2 v[pack::kMaxVerts];
        for (int i = 0; i < c.n; ++i) v[i].Set(c.v[i][0], c.v[i][1]);
        b2PolygonShape s;
        s.Set(v, c.n);
        b2FixtureDef fd;
        fd.shape = &s;
        fd.friction = c.friction;
        fd.restitution = c.bounce;
        fd.isSensor = kill;
        if (kill) fd.userData.pointer = reinterpret_cast<uintptr_t>(&tags_.back());
        ground->CreateFixture(&fd);
    }
    for (int i = 0; i < kPlayers; ++i) spawn(i);
}

bool Game::ground_below(float x, float from, float& y) const {
    struct Cb : b2RayCastCallback {
        float best = 1;
        bool kill = false, hit = false;
        float ReportFixture(b2Fixture* f, const b2Vec2&, const b2Vec2&, float t) override {
            if (f->GetBody()->GetType() != b2_staticBody) return -1;
            best = t;
            hit = true;
            kill = f->IsSensor();
            return t;
        }
    } cb;
    const float depth = 40;
    world_->RayCast(&cb, b2Vec2(x, from), b2Vec2(x, from - depth));
    y = from - depth * cb.best;
    return cb.hit && !cb.kill;
}

void Game::spawn(int i) {
    const pack::Arena& a = arena();
    Fighter& f = f_[i];
    float side = i ? 1.0f : -1.0f, x = a.cx, y = a.cy, best_y = 0;
    // Start at the usual fighting distance and slide until there is floor inside the picture.
    for (int k = 0; k < 30; ++k) {
        float d = 7.0f + (k & 1 ? -0.5f : 0.5f) * float((k + 1) / 2);
        float l, r, sx = a.cx + side * d, top = a.cy + a.half_h * 0.45f;
        if (ground_below(sx, top, best_y) && best_y > a.cy - a.half_h * 0.9f && ground_below(sx - 2, top, l) &&
            ground_below(sx + 2, top, r) && std::fabs(l - best_y) < 0.5f && std::fabs(r - best_y) < 0.5f) {
            x = a.cx + side * d;
            y = best_y;
            break;
        }
    }
    b2Vec2 hip(x, y + stand_ + 0.3f);

    int n = int(pack_.parts.size());
    f.parts.assign(n, nullptr);
    f.hp = 1;
    f.cooldown = f.jump_lock = 0;
    f.facing = i ? -1 : 1;
    f.phase = 0;
    b2FixtureDef fd;
    fd.friction = 0.4f;
    fd.filter.groupIndex = int16(-1 - i);
    for (int k = 0; k < n; ++k) {
        const pack::Part& p = pack_.parts[k];
        b2BodyDef bd;
        bd.type = b2_dynamicBody;
        bd.position = hip + b2Vec2(p.x, p.y);
        bd.angularDamping = 0.05f;
        bd.gravityScale = p.gravity;
        bd.allowSleep = false;
        f.parts[k] = world_->CreateBody(&bd);
        b2CircleShape c;
        b2PolygonShape s;
        if (p.hh > 0) {
            s.SetAsBox(p.hw, p.hh);
            fd.shape = &s;
        } else {
            c.m_radius = p.hw;
            fd.shape = &c;
        }
        fd.density = 1;
        fd.userData.pointer = reinterpret_cast<uintptr_t>(&tags_[i * (n + 1) + k]);
        f.parts[k]->CreateFixture(&fd);
        set_mass(f.parts[k], p.mass);
    }
    for (int k = 0; k < n; ++k) {
        const pack::Part& p = pack_.parts[k];
        if (!p.joint) continue;
        b2Vec2 at = f.parts[k]->GetWorldPoint(b2Vec2(p.ax, p.ay));
        if (p.joint == 1) {
            b2RevoluteJointDef jd;
            jd.Initialize(f.parts[p.parent], f.parts[k], at);
            jd.enableLimit = p.limits;
            jd.lowerAngle = p.lo * kDeg;
            jd.upperAngle = p.hi * kDeg;
            world_->CreateJoint(&jd);
        } else {
            b2WeldJointDef jd;
            jd.Initialize(f.parts[p.parent], f.parts[k], at);
            world_->CreateJoint(&jd);
        }
    }

    const pack::Weapon& w = pack_.weapons[f.weapon_id];
    int hand = hand_[0];
    b2BodyDef bd;
    bd.type = b2_dynamicBody;
    bd.position = f.parts[hand]->GetWorldPoint(b2Vec2(0, -pack_.parts[hand].hh));
    bd.gravityScale = 1.5f;
    bd.allowSleep = false;
    bd.bullet = true;
    f.weapon = world_->CreateBody(&bd);
    for (const pack::Collider& c : w.cols) {
        b2Vec2 v[pack::kMaxVerts];
        for (int k = 0; k < c.n; ++k) v[k].Set(c.v[k][0], c.v[k][1]);
        b2PolygonShape s;
        s.Set(v, c.n);
        fd.shape = &s;
        fd.density = 1;
        fd.friction = c.friction;
        fd.restitution = c.bounce;
        fd.userData.pointer = reinterpret_cast<uintptr_t>(&tags_[i * (n + 1) + n]);
        f.weapon->CreateFixture(&fd);
    }
    set_mass(f.weapon, w.mass);
    b2WeldJointDef jd;
    jd.Initialize(f.parts[hand], f.weapon, bd.position);
    world_->CreateJoint(&jd);
}

void Game::touch(b2Contact* c) {
    if (!c->IsTouching()) return;
    b2Fixture* fx[2] = {c->GetFixtureA(), c->GetFixtureB()};
    for (int s = 0; s < 2; ++s) {
        const Tag* me = reinterpret_cast<const Tag*>(fx[s]->GetUserData().pointer);
        const Tag* ot = reinterpret_cast<const Tag*>(fx[1 - s]->GetUserData().pointer);
        if (!me || !ot || ot->player < 0) continue;
        if (me->player < 0) {
            if (ot->part >= 0) hits_.push_back({-1, ot->player, ot->part, b2Vec2(0, 0)});
        } else if (me->part < 0 && ot->part >= 0 && me->player != ot->player) {
            b2WorldManifold m;
            c->GetWorldManifold(&m);
            b2Vec2 rel = fx[s]->GetBody()->GetLinearVelocityFromWorldPoint(m.points[0]) -
                         fx[1 - s]->GetBody()->GetLinearVelocityFromWorldPoint(m.points[0]);
            if (rel.Normalize() > kMinHitSpeed) hits_.push_back({me->player, ot->player, ot->part, rel});
        }
    }
}

void Game::drive(int i, const Input& in) {
    Fighter& f = f_[i];
    const std::vector<b2Body*>& b = f.parts;
    float y;
    b2Vec2 hip = b[hip_]->GetPosition();
    bool floor = ground_below(hip.x, hip.y, y);
    f.grounded = floor && hip.y - y < stand_ + 0.35f;
    if (f.hp <= 0) return;  // limp

    float move = b2Clamp(in.move, -1.0f, 1.0f);
    if (std::fabs(move) > 0.2f) f.facing = move > 0 ? 1 : -1;
    float lean = -move * 8 * kDeg;
    steer(b[torso_], lean, 12, 0.5f);
    steer(b[hip_], lean, 12, 0.5f);

    // Legs alone cannot carry a ragdoll: a one-sided spring holds the hip at standing height.
    if (f.grounded && f.jump_lock < 8) {
        float weight = (body_mass_ + pack_.weapons[f.weapon_id].mass) * 1.5f * -kGravity;
        float err = stand_ - 0.1f - (hip.y - y), vy = b[hip_]->GetLinearVelocity().y;
        float lift = b2Clamp(weight * 0.85f + err * 220 - vy * 22, 0.0f, weight * 3);
        b[torso_]->ApplyForceToCenter(b2Vec2(0, lift * 0.6f), true);
        b[hip_]->ApplyForceToCenter(b2Vec2(0, lift * 0.4f), true);
    }

    f.phase += std::fabs(move) * 11 * kDt;
    for (int k = 0; k < 2; ++k) {
        float swing = std::sin(f.phase + (k ? b2_pi : 0.0f)) * 38 * kDeg * std::fabs(move);
        float stance = (k ? 9 : -9) * kDeg;
        float bend = std::max(0.0f, std::cos(f.phase + (k ? b2_pi : 0.0f))) * 45 * kDeg * std::fabs(move);
        steer(b[thigh_[k]], swing * f.facing + stance, 14, 0.5f);
        steer(b[shin_[k]], swing * f.facing + stance - bend * f.facing, 14, 0.5f);
    }

    float vx = b[hip_]->GetLinearVelocity().x;
    float force = b2Clamp((move * kRunSpeed - vx) * 25, -kRunForce, kRunForce) * (f.grounded ? 1.0f : 0.5f);
    b[hip_]->ApplyForceToCenter(b2Vec2(force, 0), true);
    b[torso_]->ApplyForceToCenter(b2Vec2(force * 0.6f, 0), true);

    if (f.jump_lock) --f.jump_lock;
    if (in.jump && f.grounded && !f.jump_lock) {
        f.jump_lock = 15;
        for (b2Body* p : b) p->SetLinearVelocity(b2Vec2(p->GetLinearVelocity().x, kJumpSpeed));
        f.weapon->SetLinearVelocity(b2Vec2(f.weapon->GetLinearVelocity().x, kJumpSpeed));
    }

    // Limbs hang along -Y, so rotating by a points them at (sin a, -cos a).
    bool aiming = in.aim_x * in.aim_x + in.aim_y * in.aim_y > 0.1f;
    float a = aiming ? std::atan2(in.aim_x, -in.aim_y) : f.facing * 55 * kDeg;
    float gain = aiming ? 16.0f : 9.0f;
    steer(b[arm_[0]], a, gain, 0.45f);
    steer(b[hand_[0]], a, gain, 0.45f);
    steer(b[arm_[1]], -f.facing * 25 * kDeg, 8, 0.3f);
    steer(b[hand_[1]], f.facing * 20 * kDeg, 8, 0.3f);
}

void Game::step(const Input (&in)[kPlayers]) {
    ++tick_;
    for (int i = 0; i < kPlayers; ++i) {
        if (f_[i].cooldown) --f_[i].cooldown;
        drive(i, in[i]);
    }
    hits_.clear();
    world_->Step(kDt, kVelocityIters, kPositionIters);

    for (const Hit& h : hits_) {
        Fighter& v = f_[h.victim];
        if (h.attacker < 0) {
            v.hp = 0;
            continue;
        }
        Fighter& a = f_[h.attacker];
        if (a.cooldown || a.hp <= 0 || v.hp <= 0) continue;
        const pack::Weapon& w = pack_.weapons[a.weapon_id];
        a.cooldown = int(w.recollide);
        v.hp = std::max(0.0f, v.hp - w.damage);
        float choc = h.part == head_ ? w.choc_head : h.part == torso_ || h.part == hip_ ? w.choc_member : w.choc_small;
        v.parts[h.part]->ApplyLinearImpulseToCenter(choc * kChocToImpulse * h.dir, true);
        sound_ = w.hit_sound;
    }
    const pack::Arena& ar = arena();
    float half_w = ar.half_h * float(ar.img.w) / float(ar.img.h);
    for (Fighter& f : f_) {
        b2Vec2 p = f.parts[hip_]->GetPosition();
        if (std::fabs(p.x - ar.cx) > half_w * 1.2f || p.y < ar.cy - ar.half_h * 1.2f) f.hp = 0;
    }

    if (!over_ && (f_[0].hp <= 0 || f_[1].hp <= 0)) {
        over_ = kRoundPause;
        for (int i = 0; i < kPlayers; ++i)
            if (f_[i].hp > 0) ++f_[i].wins;
    } else if (over_ && !--over_) {
        int nw = int(pack_.weapons.size());
        int w0 = int(rnd() % uint32_t(nw)), w1 = int(rnd() % uint32_t(nw));
        load(arena_, w0, w1);
    }
}

Input Game::ai(int self) {
    Input in;
    const Fighter &me = f_[self], &foe = f_[1 - self];
    if (me.hp <= 0) return in;
    b2Vec2 p = me.parts[hip_]->GetPosition(), d = foe.parts[torso_]->GetPosition() - p;
    float dir = d.x > 0 ? 1.0f : -1.0f, y;
    in.move = std::fabs(d.x) > 2.2f ? dir : (tick_ / 25 + self) % 3 ? 0.0f : -dir;
    if (!me.grounded) in.move = dir;  // never brake over a gap
    else if (in.move != 0 && !(ground_below(p.x + in.move * 1.8f, p.y, y) && y > p.y - 8)) {
        if (std::fabs(d.x) > 4) in.jump = true;
        else in.move = 0;
    }
    if (d.y > 2.5f || rnd() % 90 == 0) in.jump = true;
    if (std::fabs(d.x) < 6) {  // sweep the weapon through the opponent
        float a = std::atan2(d.y, d.x) + std::sin(float(tick_) * 0.22f + self) * 1.3f;
        in.aim_x = std::cos(a);
        in.aim_y = std::sin(a);
    }
    return in;
}

uint32_t Game::hash() const {
    uint32_t h = 2166136261u;
    auto mix = [&](float v) {
        uint32_t u;
        std::memcpy(&u, &v, 4);
        for (int i = 0; i < 4; ++i) h = (h ^ (u >> (8 * i) & 255)) * 16777619u;
    };
    for (const Fighter& f : f_) {
        mix(f.hp);
        for (const b2Body* b : f.parts) { mix(b->GetPosition().x); mix(b->GetPosition().y); mix(b->GetAngle()); }
    }
    return h;
}

}  // namespace sim
