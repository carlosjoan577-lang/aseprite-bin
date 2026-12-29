#pragma once
#include <cstdint>
#include <string>
#include <vector>

#include "ui.h"
#include "vm/vm.h"

// The slice of the Unity engine that the menu code relies on, running over the scene held by ui::Menu.
namespace unity {

enum Kind : uint32_t {
    kTransform, kImage, kTmp, kText, kSprite, kTextMesh, kMeshRenderer, kButton, kCollider, kAudio, kScrollbar, kScrollRect,
    kInput, kToggle, kDropdown, kCanvas, kCanvasRenderer, kLayoutGroup, kFitter, kEventTrigger, kLayoutElement, kOutline, kMask,
    kScript = 40, kOther
};
enum CompFlags : uint32_t { kEnabled = 1, kAwoken = 2, kStarted = 4, kRaycast = 8, kSeen = 16 };

struct Comp {
    uint32_t ptr, klass;
    int node;
    uint32_t kind, flags;
    int draw;
    uint32_t aux[4];
    std::vector<std::string> options;  // Dropdown only
};

struct Object {  // what ui::Node does not know about a GameObject
    uint32_t go = 0, tr = 0;
    const char* tag = "";
    float a0[2], a1[2], pivot[2], ap[2] = {0, 0}, sd[2] = {0, 0};
    std::vector<int> comps, kids;
    int layout = -1;
    bool prefab = false, rect = false, dead = false;
};

struct Voice { int clip; float volume; };

// Takes over the scene. Null on success.
const char* start(ui::Menu& menu);
void step(float dt);
void pointer(float x, float y, bool down);  // screen pixels, y down
bool hot(float x, float y, float& cx, float& cy);  // is there something to press here, and its centre
void targets(std::vector<std::pair<float, float>>& out);  // centres of everything that can be pressed
bool press(const char* path);  // host tests: click the button or tap the collider with this path suffix

std::vector<Voice>& sounds();  // one-shots started since the last call; the mixer drains it
int music(float& volume);      // clip index, -1 when silent
const char* scene();           // scene requested by the game, null while it stays in the menu
void resume();                 // forget the request and go on with the menu

struct Fight {                 // what the player chose; names as tools/xpack.py writes them
    const char* arena;         // null: random, or an arena the pack does not have
    const char* weapon[2];     // left, right; null: random
    bool human[2];
};
Fight fight();
int pref(const char* key, int def);

void dump();  // host tests: reports the state of every object

extern bool (*save)(const uint8_t* data, size_t size);  // persists PlayerPrefs; may be null
bool restore(const uint8_t* data, size_t size);
extern uint32_t language;   // UnityEngine.SystemLanguage
extern uint64_t now_ticks;  // System.DateTime ticks of the console clock at start
extern bool fixed_random;   // tests: Random.Range returns its lower bound

}  // namespace unity
