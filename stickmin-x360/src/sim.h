#pragma once
#include <cstdint>
#include <memory>
#include <vector>

#include "box2d/box2d.h"
#include "pack.h"

namespace sim {

constexpr float kDt = 0.02f;  // TimeManager: Fixed Timestep
constexpr int kPlayers = 2;

struct Input {
    float move = 0;          // -1..1
    float aim_x = 0, aim_y = 0;
    bool jump = false;
};

struct Fighter {
    std::vector<b2Body*> parts;
    b2Body* weapon = nullptr;
    int weapon_id = 0;
    float hp = 1;
    int wins = 0;
    int facing = 1;
    int cooldown = 0;        // frames until this fighter's weapon can hurt again
    int jump_lock = 0;
    float phase = 0;
    bool grounded = false;
};

class Game : b2ContactListener {
public:
    Game(const pack::Pack& p, uint32_t seed);
    ~Game() override;
    void load(int arena, int w0, int w1);
    void step(const Input (&in)[kPlayers]);
    Input ai(int self);
    // Index into pack.sounds of a hit that happened in the last step, or -1.
    int take_sound() { int s = sound_; sound_ = -1; return s; }

    const pack::Arena& arena() const { return pack_.arenas[arena_]; }
    int arena_id() const { return arena_; }
    const Fighter& fighter(int i) const { return f_[i]; }
    uint32_t hash() const;

private:
    struct Tag { int player; int part; };  // part -1: weapon; player -1: kill zone
    struct Hit { int attacker, victim, part; b2Vec2 dir; };

    void BeginContact(b2Contact* c) override { touch(c); }
    void PreSolve(b2Contact* c, const b2Manifold*) override { touch(c); }
    void touch(b2Contact* c);
    void spawn(int i);
    void drive(int i, const Input& in);
    bool ground_below(float x, float from, float& y) const;
    uint32_t rnd();

    const pack::Pack& pack_;
    std::unique_ptr<b2World> world_;
    Fighter f_[kPlayers];
    std::vector<Tag> tags_;
    std::vector<Hit> hits_;
    int arena_ = 0, over_ = 0, sound_ = -1;
    int torso_, hip_, thigh_[2], shin_[2], arm_[2], hand_[2], head_;
    float stand_ = 0, body_mass_ = 0;  // hip height over the floor when upright; whole ragdoll
    uint32_t rng_, tick_ = 0;
};

}  // namespace sim
