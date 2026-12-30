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
    kRigidbody, kJoint, kEffector, kConstant, kLine, kParticles, kCamera, kSlider, kAnimator, kShape,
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
    int prop = 0;                      // parameters in the exported table
    int data = -1;                     // state of the kinds only the fight has
    int life = -1;
};

struct Quat { float x = 0, y = 0, z = 0, w = 1; };

struct Object {  // what ui::Node does not know about a GameObject
    uint32_t go = 0, tr = 0;
    const char* tag = "";
    float a0[2], a1[2], pivot[2], ap[2] = {0, 0}, sd[2] = {0, 0};
    std::vector<int> comps, kids;
    int layout = -1;
    bool prefab = false, rect = false, dead = false;
    int scene = 0; bool stays = false, shown = false;  // build index of the scene it is a root of; DontDestroyOnLoad; active in the prefab
    uint32_t layer = 0;
    Quat q;                            // local rotation
};

struct Voice { int clip; float volume, pitch = 1; bool loop = false, stop = false; uint32_t source = 0; float delay = 0; };  // stop: silences the source

// Takes over the scene. Null on success.
const char* start(ui::Menu& menu);
void step(float dt);
void pointer(float x, float y, bool down);  // screen pixels, y down
void stick(int pad, float x, float y);      // -1..1, y up; turned into a touch on the joystick of that player
bool hot(float x, float y, float& cx, float& cy);  // is there something to press here, and its centre
void targets(std::vector<std::pair<float, float>>& out);  // centres of everything that can be pressed
bool press(const char* path);  // host tests: click the button or tap the collider with this path suffix

std::vector<Voice>& sounds();  // one-shots started since the last call; the mixer drains it
int music(float& volume);      // clip index, -1 when silent
const char* scene();           // scene requested by the game that is not part of the port, null otherwise
bool fighting();
bool ad();          // a button of the menu asked for a video; ad_done() after it pays the reward
void ad_done();
void buttons();  // reports what press() can reach
bool poke(const char* klass, uint32_t offset, uint32_t value);  // a field of the first live component; tests
bool peek(const char* klass, uint32_t offset, uint32_t& value);
void resume();                 // load the menu scene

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
