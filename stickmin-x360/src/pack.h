#pragma once
#include <cstdint>
#include <cstddef>
#include <vector>

// XPK1: big-endian container written by tools/xpack.py. Field order mirrors its struct formats.
namespace pack {

enum ColliderFlags : uint32_t { kKill = 1, kDynamic = 2, kTrigger = 4 };
constexpr int kMaxVerts = 8;

struct Collider {
    uint32_t flags;
    int n;
    float v[kMaxVerts][2];
    float friction, bounce;
};

struct Part {
    char name[17];
    float x, y;    // relative to the hip ("Corps 2")
    float hw, hh;  // hh == 0: circle of radius hw
    float mass, gravity;
    int parent;    // -1 when unjointed
    int joint;     // 0 none, 1 hinge, 2 fixed
    float ax, ay;  // joint anchor in this part's space
    bool limits;
    float lo, hi;  // degrees
};

struct Image {
    int w, h;
    uint32_t* px;  // B<<24 | G<<16 | R<<8 | A, host order after load
};

struct Arena {
    char name[25];
    float cx, cy, half_h;
    Image img;
    std::vector<Collider> cols;
};

struct Weapon {
    char name[25];
    int hit_sound;
    float damage, choc_weapon, choc_head, choc_member, choc_small, recollide, mass, ppu;
    Image img;
    std::vector<Collider> cols;
};

struct Sound {
    char name[25];
    const uint8_t* pcm;  // s16 big-endian stereo, 48 kHz
    uint32_t frames;
};

struct Pack {
    std::vector<Part> parts;
    std::vector<Arena> arenas;
    std::vector<Weapon> weapons;
    std::vector<Sound> sounds;
    int music = -1;
};

// Takes the raw file; pixels are byte-swapped in place on little-endian hosts and referenced, not copied.
// Returns nullptr on success, otherwise a static description of the first problem found.
const char* parse(uint8_t* data, size_t size, Pack& out);

}  // namespace pack
