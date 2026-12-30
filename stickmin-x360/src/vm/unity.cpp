#include "vm/unity.h"

#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <memory>
#include <tuple>

#include <box2d/b2_distance.h>
#include <box2d/box2d.h>

using namespace vm;

namespace unity {

bool (*save)(const uint8_t*, size_t) = nullptr;
uint32_t language = 10;  // English
uint64_t now_ticks = 0x08DE46000000000ull;
bool fixed_random = false;

namespace {

ui::Menu* menu = nullptr;
std::vector<Object> objs;  // parallel to menu->nodes
std::vector<Comp> comps;
std::vector<int> free_nodes, free_comps, free_draws;
std::vector<int> order;     // script components, in the order they woke up
std::vector<int> starting;
double clock_ = 0, real_ = 0;  // scaled and unscaled time
float scale_ = 1;
bool in_fixed = false;
float delta = 1.0f / 30, real_delta = 1.0f / 30;
double fixed_clock = 0;
float fixed_delta = 0.02f, fixed_rest = 0;
uint32_t frame = 0;

struct Invoke { double at; uint32_t obj; std::string name; float repeat; };
std::vector<Invoke> invokes;
enum Until { kTime, kReal, kPredicate, kFixed, kEnd, kNested, kLoads };
struct Coroutine { uint32_t it, owner, code, current; double at; bool dead; int until = kTime; uint32_t what = 0; };
std::vector<Coroutine> routines;
struct Listener { uint32_t event, delegate; };
std::vector<Listener> listeners;

enum What { kMoveX, kMoveY, kScale, kMove, kAlpha, kWait, kFade, kScaleY, kAnchor, kShake, kScaleX, kSpin, kTurn, kWorldX, kWorld, kPunchSpin, kPunchScale, kFloat, kInteger, kScroll, kTurnWorld };
enum Ease { kLinear, kInBack, kInCubic, kInOutBack, kInOutSine, kOutBack, kOutCubic, kOutElastic, kOutQuad, kOutCirc, kInQuad, kInOutQuad,
            kInOutCubic, kInSine, kOutSine, kOutBounce, kInElastic };
struct Tween {
    uint32_t handle;
    int node, what;
    float from[3], to[3], time, delay;
    int ease;
    int loop;      // cycles left, -1 for ever
    bool yoyo;
    double t0;
    bool begun, dead;
    uint32_t done;  // delegate
    uint32_t sequence;
    bool real;           // unscaled time
    uint32_t get, set;   // DOTween.To
    uint32_t kill;
};
std::vector<Tween> tweens;
struct Sequence { uint32_t handle; double t0; float cursor; float last = 0; bool real = false; };
std::vector<Sequence> sequences;

struct Pref { std::string key; uint32_t type, value; std::string text; };  // 0 int, 1 float, 2 string
std::vector<Pref> prefs;
bool prefs_dirty = false;

std::vector<Voice> voices;
int music_clip = -1;
std::string next_scene;
uint32_t ad_wanted = 0;  // AdManager that waits for the end of a video
int want_scene = 0;  // build index of the scene to load when the frame is over

uint32_t seed = 0x2545F491;
uint32_t roll() { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; return seed; }

struct Pointer { float x = 0, y = 0; bool down = false, was = false; int phase = -1; int drag = -1; float gx = 0, gy = 0; } finger;
struct Finger { int id; int phase; float x, y; };  // Input.touches; phases: 0 began, 1 moved, 2 stationary, 3 ended
std::vector<Finger> fingers;

// ---------- pointer -> object

struct Ref { uint32_t ptr = 0; uint8_t type = 0; int index = 0; };
enum { kNoRef, kNodeRef, kCompRef, kSpriteRef, kClipRef, kPrefabRef };
std::vector<Ref> refs;
uint32_t ref_count = 0;

uint32_t hash(uint32_t p) { return (p >> 4) * 2654435761u; }

void bind(uint32_t p, uint8_t type, int index) {
    if (ref_count * 2 >= refs.size()) {
        std::vector<Ref> old;
        old.swap(refs);
        refs.resize(old.empty() ? 32768 : old.size() * 2);
        ref_count = 0;
        for (const Ref& r : old) if (r.ptr) bind(r.ptr, r.type, r.index);
    }
    uint32_t m = uint32_t(refs.size()) - 1, i = hash(p) & m;
    while (refs[i].ptr && refs[i].ptr != p) i = (i + 1) & m;
    if (!refs[i].ptr) ++ref_count;
    refs[i] = {p, type, index};
}

Ref look(uint64_t p) {
    if (p && refs.size()) {
        uint32_t m = uint32_t(refs.size()) - 1, i = hash(uint32_t(p)) & m;
        for (; refs[i].ptr; i = (i + 1) & m)
            if (refs[i].ptr == p) return refs[i];
    }
    return {};
}

// ---------- tracing and small helpers

std::string path(int n) {
    std::string s;
    for (; n >= 0; n = menu->nodes[n].parent) s = s.empty() ? menu->nodes[n].name : std::string(menu->nodes[n].name) + "/" + s;
    return s;
}

std::string dec(int64_t v) {
    char b[24];
    int n = 0;
    bool neg = v < 0;
    uint64_t u = neg ? 0 - uint64_t(v) : uint64_t(v);
    do { b[n++] = char('0' + u % 10); u /= 10; } while (u);
    std::string s = neg ? "-" : "";
    while (n) s += b[--n];
    return s;
}

std::string fixed(double v, int digits) {
    bool neg = v < 0;
    if (neg) v = -v;
    double scale = 1;
    for (int i = 0; i < digits; ++i) scale *= 10;
    uint64_t u = f2u64(std::floor(v * scale + 0.5));
    uint64_t whole = u / uint64_t(uint32_t(scale)), rest = u % uint64_t(uint32_t(scale));
    std::string s = (neg && u ? "-" : "") + dec(int64_t(whole));
    if (digits) {
        std::string r = dec(int64_t(rest));
        s += "." + std::string(digits > int(r.size()) ? size_t(digits) - r.size() : 0, '0') + r;
    }
    return s;
}

std::string general(float v) {  // System.Single.ToString(): shortest of up to seven digits
    if (v != v) return "NaN";
    int digits = 6;
    for (double a = std::fabs(double(v)); a >= 10 && digits > 0; a /= 10) --digits;
    std::string s = fixed(v, digits);
    if (s.find('.') != std::string::npos) {
        while (s.back() == '0') s.pop_back();
        if (s.back() == '.') s.pop_back();
    }
    return s;
}

// Custom and standard numeric formats seen in the game: F0..F9, N0, D2, "0.0", "00", "0.##"
std::string format(double v, const std::string& f) {
    if (f.empty()) return general(float(v));
    char c = char(f[0] | 32);
    if ((c == 'f' || c == 'n' || c == 'd') && (f.size() == 1 || (f[1] >= '0' && f[1] <= '9'))) {
        int n = f.size() > 1 ? std::atoi(f.c_str() + 1) : c == 'd' ? 0 : 2;
        if (c == 'd') {
            std::string s = dec(f2i(v));
            while (int(s.size()) < n) s = "0" + s;
            return s;
        }
        std::string s = fixed(v, n);
        if (c == 'n') {
            size_t p = s.find('.');
            if (p == std::string::npos) p = s.size();
            for (int i = int(p) - 3; i > (s[0] == '-' ? 1 : 0); i -= 3) s.insert(size_t(i), ",");
        }
        return s;
    }
    size_t dot = f.find('.');
    int must = 0, may = 0;
    if (dot != std::string::npos)
        for (size_t i = dot + 1; i < f.size(); ++i) { if (f[i] == '0') { ++must; ++may; } else if (f[i] == '#') ++may; }
    std::string s = fixed(v, may);
    for (int i = may; i > must && s.back() == '0'; --i) s.pop_back();
    if (s.back() == '.') s.pop_back();
    size_t whole = 0;
    for (size_t i = 0; i < std::min(dot, f.size()); ++i) whole += f[i] == '0';
    size_t p = s.find('.');
    if (p == std::string::npos) p = s.size();
    while (p++ < whole) s = "0" + s;
    return s;
}

void trace(const char* what, int node, const std::string& rest = "") {
    if (!report) return;
    report((std::string(what) + " " + (node >= 0 ? path(node) : "-") + " " + rest).c_str());
}

uint32_t constant(const char* name) {
    const Table& t = tables[kConst];
    for (uint32_t i = 0; i < t.rows; ++i)
        if (!std::strcmp(text(t[i][0]), name)) return t[i][1];
    note(name, 0);
    return 0;
}

struct Offsets {
    uint32_t dropdown_value, dropdown_event, bar_value, bar_event, toggle_on, interactable, sprite, fill, input_text, game, survival, menu, arrows, button_event;
} off;

int node_of(uint64_t p) {
    Ref r = look(p);
    if (r.type == kNodeRef) return r.index;
    if (r.type == kCompRef) return comps[r.index].node;
    if (r.type == kPrefabRef) return r.index;
    fault(p);
}

Comp& comp_of(uint64_t p) {
    Ref r = look(p);
    if (r.type != kCompRef) fault(p);
    return comps[r.index];
}

ui::Draw* draw_of(uint64_t p) {
    Comp& c = comp_of(p);
    if (c.draw >= 0) return &menu->draws[c.draw];
    int d = menu->nodes[c.node].draw;
    return d >= 0 ? &menu->draws[d] : nullptr;
}

bool hidden_prefab(int n);
bool alive(uint64_t p) { return p && r64(p + 16) != 0; }

// ---------- hierarchy

void relink(int parent) {
    int last = -1;
    ui::Node& p = menu->nodes[parent];
    p.first = -1;
    for (int k : objs[parent].kids) {
        (last < 0 ? p.first : menu->nodes[last].next) = k;
        last = k;
        menu->nodes[k].next = -1;
    }
    menu->dirty = true;
}

template <class F> void walk(int n, F f) {
    f(n);
    std::vector<int> k = objs[n].kids;
    for (int c : k) walk(c, f);
}

// ---------- layout

bool canvas_root(int n) { return menu->nodes[n].parent < 0 && menu->nodes[n].flags & ui::kCanvas; }

void arrange(int n);

void anchor_base(int n, float& bx, float& by, float& bw, float& bh) {
    const Object& o = objs[n];
    int p = menu->nodes[n].parent;
    ui::Rect r = p >= 0 ? menu->nodes[p].rect : ui::Rect{0, 0, 0, 0};
    bw = r.w * (o.a1[0] - o.a0[0]);
    bh = r.h * (o.a1[1] - o.a0[1]);
    bx = r.x + r.w * o.a0[0] + bw * o.pivot[0];
    by = r.y + r.h * o.a0[1] + bh * o.pivot[1];
}

void derive(int n) {  // anchored position and size from the solved rectangle
    Object& o = objs[n];
    const ui::Node& d = menu->nodes[n];
    float bx, by, bw, bh;
    anchor_base(n, bx, by, bw, bh);
    o.ap[0] = d.x - bx; o.ap[1] = d.y - by;
    o.sd[0] = d.rect.w - bw; o.sd[1] = d.rect.h - bh;
}

void place(int n) {  // and back
    Object& o = objs[n];
    ui::Node& d = menu->nodes[n];
    if (!o.rect || canvas_root(n)) return;
    float bx, by, bw, bh;
    anchor_base(n, bx, by, bw, bh);
    d.x = bx + o.ap[0]; d.y = by + o.ap[1];
    float w = bw + o.sd[0], h = bh + o.sd[1];
    bool resized = w != d.rect.w || h != d.rect.h || d.rect.x != -w * o.pivot[0] || d.rect.y != -h * o.pivot[1];
    d.rect = {-w * o.pivot[0], -h * o.pivot[1], w, h};
    if (resized) {
        for (int k : o.kids) place(k);
        arrange(n);
    }
    menu->dirty = true;
}

struct Group { int grid, left, right, top, bottom, align; float sx, sy, cw, ch; int constraint, count, axis, corner; };
std::vector<Group> groups;

void put(int c, float left, float top, float w, float h) {
    Object& o = objs[c];
    ui::Node& d = menu->nodes[c];
    bool resized = w != d.rect.w || h != d.rect.h;
    d.rect = {-w * o.pivot[0], -h * o.pivot[1], w, h};
    d.x = left + w * o.pivot[0]; d.y = top - h * (1 - o.pivot[1]);
    derive(c);
    if (resized) for (int k : o.kids) place(k);
}

const Comp* find_kind(int n, uint32_t kind) {
    for (int c : objs[n].comps) if (comps[c].kind == kind) return &comps[c];
    return nullptr;
}

void resize(int n, float w, float h) {
    Object& o = objs[n];
    ui::Node& d = menu->nodes[n];
    if (w == d.rect.w && h == d.rect.h) return;
    d.rect = {-w * o.pivot[0], -h * o.pivot[1], w, h};
    derive(n);
}

// GridLayoutGroup / HorizontalLayoutGroup with an optional ContentSizeFitter
void arrange(int n) {
    int gi = objs[n].layout;
    if (gi < 0) return;
    const Comp* lc = find_kind(n, kLayoutGroup);
    if (!lc || !(lc->flags & kEnabled)) return;
    const Group& g = groups[gi];
    std::vector<int> kids;
    for (int k : objs[n].kids) {
        const Comp* le = find_kind(k, kLayoutElement);
        if (menu->nodes[k].active() && objs[k].rect && !(le && le->aux[0])) kids.push_back(k);
    }
    if (kids.empty()) return;
    const Comp* fit = find_kind(n, kFitter);
    float fx = float(g.align % 3) * 0.5f, fy = float(g.align / 3) * 0.5f;
    int count = int(kids.size());
    ui::Rect r = menu->nodes[n].rect;
    if (g.grid) {
        int cols, rows;
        if (g.constraint == 1) { cols = g.count; rows = (count + cols - 1) / cols; }
        else if (g.constraint == 2) { rows = g.count; cols = (count + rows - 1) / rows; }
        else {
            cols = g.cw + g.sx > 0 ? std::max(1, f2i(std::floor((r.w - g.left - g.right + g.sx + 0.001f) / (g.cw + g.sx)))) : 1;
            rows = std::max(1, f2i(std::floor((r.h - g.top - g.bottom + g.sy + 0.001f) / (g.ch + g.sy))));
        }
        if (fit && fit->aux[1]) {
            resize(n, r.w, g.top + g.bottom + float((count + cols - 1) / cols) * (g.ch + g.sy) - g.sy);
            r = menu->nodes[n].rect;
        }
        int per = g.axis == 0 ? cols : rows, acx, acy;
        if (g.axis == 0) { acx = std::min(std::max(cols, 1), count); acy = std::min(std::max(rows, 1), (count + per - 1) / per); }
        else { acy = std::min(std::max(rows, 1), count); acx = std::min(std::max(cols, 1), (count + per - 1) / per); }
        float rw = float(acx) * (g.cw + g.sx) - g.sx, rh = float(acy) * (g.ch + g.sy) - g.sy;
        float ox = g.left + (r.w - g.left - g.right - rw) * fx, oy = g.top + (r.h - g.top - g.bottom - rh) * fy;
        for (int i = 0; i < count; ++i) {
            int gx = g.axis == 0 ? i % per : i / per, gy = g.axis == 0 ? i / per : i % per;
            if (g.corner % 2) gx = acx - 1 - gx;
            if (g.corner / 2) gy = acy - 1 - gy;
            put(kids[i], r.x + ox + float(gx) * (g.cw + g.sx), r.y + r.h - oy - float(gy) * (g.ch + g.sy), g.cw, g.ch);
        }
    } else {
        float total = g.sx * float(count - 1), tall = 0;
        for (int k : kids) { total += menu->nodes[k].rect.w; tall = std::max(tall, menu->nodes[k].rect.h); }
        if (fit) resize(n, fit->aux[0] ? total + g.left + g.right : r.w, fit->aux[1] ? tall + g.top + g.bottom : r.h);
        r = menu->nodes[n].rect;
        float room = r.w - g.left - g.right - total, extra = g.constraint && room > 0 ? room / float(count) : 0;
        float x = r.x + g.left + (extra != 0 ? 0 : room * fx);
        for (int k : kids) {
            float w = menu->nodes[k].rect.w, h = menu->nodes[k].rect.h;
            put(k, x + extra * fx, r.y + r.h - g.top - (r.h - g.top - g.bottom - h) * fy, w, h);
            x += w + extra + g.sx;
        }
    }
    menu->dirty = true;
}

void set_local(int n, float x, float y) {
    ui::Node& d = menu->nodes[n];
    if (canvas_root(n)) return;
    Object& o = objs[n];
    o.ap[0] += x - d.x; o.ap[1] += y - d.y;
    d.x = x; d.y = y;
    menu->dirty = true;
}

// ---------- world space: units of the orthographic camera, or pixels under overlay canvases

bool overlay(int n) {
    for (; n >= 0; n = menu->nodes[n].parent) if (menu->nodes[n].flags & ui::kOverlay) return true;
    return false;
}

void to_world(bool over, float px, float py, float& x, float& y) {
    if (over) { x = px; y = 720 - py; } else { x = (px - 640) / 72; y = (360 - py) / 72; }
}

void to_pixels(bool over, float x, float y, float& px, float& py) {
    if (over) { px = x; py = 720 - y; } else { px = x * 72 + 640; py = 360 - y * 72; }
}

bool inverse(const ui::Affine& m, float px, float py, float& u, float& v) {
    float det = m.a * m.d - m.b * m.c;
    if (std::fabs(det) < 1e-12f) return false;
    px -= m.x; py -= m.y;
    u = (m.d * px - m.c * py) / det;
    v = (m.a * py - m.b * px) / det;
    return true;
}

// ---------- scripts

const char* class_name(uint32_t k) {
    const Table& t = tables[kClass];
    for (uint32_t i = 0; i < t.rows; ++i) if (t[i][0] == k) return text(t[i][1]);
    return "?";
}

uint32_t method(uint32_t k, const char* name, uint32_t argc = 0) {
    const Table& t = tables[kMethod];
    for (uint32_t i = 0; i < t.rows; ++i)
        if (t[i][0] == k && t[i][3] == argc && !std::strcmp(text(t[i][1]), name)) return t[i][2];
    return 0;
}

struct Life { int rank; uint32_t klass, awake, enable, start, update, late, disable, fixed, destroy, seen, unseen, touch[6]; };
std::vector<Life> lives;

int rank_of(uint32_t k) {  // script execution order
    const Table& t = tables[kRank];
    for (uint32_t i = 0; i < t.rows; ++i) if (t[i][0] == k) return int(t[i][1]);
    return 0;
}

const Life life(int c) {
    if (comps[c].life >= 0) return lives[comps[c].life];
    uint32_t k = comps[c].klass;
    for (size_t i = 0; i < lives.size(); ++i) if (lives[i].klass == k) { comps[c].life = int(i); return lives[i]; }
    lives.push_back({rank_of(k), k, method(k, "Awake"), method(k, "OnEnable"), method(k, "Start"), method(k, "Update"), method(k, "LateUpdate"), method(k, "OnDisable"), method(k, "FixedUpdate"), method(k, "OnDestroy"), method(k, "OnBecameVisible"), method(k, "OnBecameInvisible"),
                     {method(k, "OnCollisionEnter2D", 1), method(k, "OnCollisionStay2D", 1), method(k, "OnCollisionExit2D", 1), method(k, "OnTriggerEnter2D", 1), method(k, "OnTriggerStay2D", 1), method(k, "OnTriggerExit2D", 1)}});
    comps[c].life = int(lives.size()) - 1;
    return lives.back();
}

bool send(uint32_t p, uint32_t code, uint64_t arg = 0) {
    if (!code) return true;
    if (guarded([&] { call(code, {p, arg}); })) return true;
    if (report) { Ref r = look(p); int n = r.type == kNodeRef ? r.index : r.type == kCompRef ? comps[r.index].node : -1; report(("  in " + std::string(class_name(r32(p))) + " of " + (n >= 0 ? path(n) : "?")).c_str()); note("  method", code); }
    return false;
}

struct Pairs {  // original object -> copy
    std::vector<std::pair<uint32_t, uint32_t>> all;
    bool sorted = false;
    void add(uint32_t from, uint32_t to) { all.push_back({from, to}); sorted = false; }
    uint32_t find(uint64_t p) {
        if (!sorted) { std::sort(all.begin(), all.end()); sorted = true; }
        auto i = std::lower_bound(all.begin(), all.end(), std::make_pair(uint32_t(p), 0u));
        return p < 0x100000000ull && i != all.end() && i->first == p ? i->second : 0;
    }
};

#include "vm/physics.h"
#include "vm/effects.h"

struct Load { uint32_t delegate, asset; };
std::vector<Load> loads;                             // Addressables, answered at the start of the next frame
std::vector<std::pair<uint32_t, uint32_t>> held;     // Dictionary<int, AsyncOperationHandle>: who and key
std::vector<std::pair<uint32_t, ui::Affine>> unchanged;  // Transform.hasChanged
std::vector<Gradient> gradients;                     // made by scripts

struct Tone { float pitch = 1; bool mute = false; };
std::vector<std::pair<uint32_t, Tone>> tones;  // sources whose pitch or mute was changed
Tone& tone(uint32_t p) { for (auto& t : tones) if (t.first == p) return t.second; if (tones.size() > 256) tones.erase(tones.begin()); tones.push_back({p, {}}); return tones.back().second; }
void emit(uint32_t source, uint64_t clip, float volume, bool loop, float delay = 0) {
    Ref r = look(clip);
    Tone t;
    for (auto& k : tones) if (k.first == source) t = k.second;
    if (r.type != kClipRef || (t.mute && !loop)) return;
    Voice v{r.index, t.mute ? 0 : volume, t.pitch};
    v.loop = loop; v.source = source; v.delay = delay;
    voices.push_back(v);
    trace("sound", -1, dec(r.index));
}

// Everything that starts when these objects appear, bodies before scripts.
void wake(const std::vector<int>& roots) {
    std::vector<int> list, nodes;
    for (int n : roots) walk(n, [&](int k) {
        if (!menu->visible(k)) return;
        nodes.push_back(k);
        for (int c : objs[k].comps) if (comps[c].kind == kScript) list.push_back(c);
    });
    physics_on(nodes);
    for (int k : nodes)
        for (int c : objs[k].comps) {
            if (comps[c].kind == kAudio && comps[c].flags & kEnabled && comps[c].aux[3]) { if (menu->live) emit(comps[c].ptr, comps[c].aux[0], asf(comps[c].aux[1]), comps[c].aux[2]); }
            else if (comps[c].kind == kParticles) { if (menu->live) particles_awake(c); }
            else if (comps[c].kind == kSlider && menu->live) slider_show(c);
        }
    if (menu->live) std::stable_sort(list.begin(), list.end(), [](int a, int b) { return life(a).rank < life(b).rank; });
    for (int c : list) {
        if (comps[c].node < 0) continue;
        const Life l = life(c);
        uint32_t p = comps[c].ptr;
        if (!(comps[c].flags & kAwoken)) {
            comps[c].flags |= kAwoken;
            order.push_back(c);
            send(p, l.awake);
        }
        if (comps[c].node >= 0 && comps[c].ptr == p && comps[c].flags & kEnabled && menu->visible(comps[c].node)) send(p, l.enable);
        if (comps[c].ptr == p && comps[c].flags & kEnabled && !(comps[c].flags & kStarted)) { comps[c].flags |= kStarted; starting.push_back(c); }
    }
}
void wake(int n) { wake(std::vector<int>{n}); }

void hush(int n) {
    std::vector<int> list, rest;
    walk(n, [&](int k) {
        for (int c : objs[k].comps)
            if (comps[c].kind == kScript) { if (comps[c].flags & kEnabled && comps[c].flags & kAwoken) list.push_back(c); }
            else rest.push_back(c);
    });
    for (int c : list) if (comps[c].node >= 0) send(comps[c].ptr, life(c).disable);
    for (int c : rest) {
        if (comps[c].node < 0 || menu->visible(comps[c].node)) continue;
        physics_off(c);
        if (comps[c].kind == kParticles) particles_clear(c);
        if (comps[c].kind == kAudio) voices.push_back({-1, 0, 1, false, true, comps[c].ptr});
    }
    if (!routines.empty()) walk(n, [&](int k) { for (int c : objs[k].comps) if (comps[c].kind == kScript) for (Coroutine& r : routines) if (r.owner == comps[c].ptr) r.dead = true; });
}

// no advertising during fights: the "remove ads" badge stays in the menu only
bool fight_ad(int n) { return menu->live && !std::strcmp(menu->nodes[n].name, "Noads"); }

void set_active(int n, bool on) {
    ui::Node& d = menu->nodes[n];
    if (d.active() == on || (on && fight_ad(n))) return;
    trace("active", n, on ? "1" : "0");
    bool was = menu->visible(n);
    std::vector<int> chain;
    d.flags ^= ui::kActive;
    menu->dirty = true;
    if (d.parent >= 0) arrange(d.parent);
    if (on && menu->visible(n)) { arrange(n); wake(n); }
    else if (was) hush(n);
}

// ---------- copies and removal

int new_node() {
    if (!free_nodes.empty()) { int n = free_nodes.back(); free_nodes.pop_back(); return n; }
    menu->nodes.emplace_back();
    objs.emplace_back();
    return int(menu->nodes.size()) - 1;
}

int new_draw(const ui::Draw& d) {
    ui::Draw copy = d;
    if (!free_draws.empty()) { int n = free_draws.back(); free_draws.pop_back(); menu->draws[n] = copy; return n; }
    menu->draws.push_back(copy);
    return int(menu->draws.size()) - 1;
}

int new_comp(const Comp& c) {
    Comp copy = c;
    if (!free_comps.empty()) { int n = free_comps.back(); free_comps.pop_back(); comps[n] = copy; return n; }
    comps.push_back(copy);
    return int(comps.size()) - 1;
}

uint32_t duplicate(uint32_t p) {
    uint32_t k = r32(p), size = std::max(0x20u, r32(k + kClassSize)), q = alloc(size);
    for (uint32_t i = 0; i < size; i += 8) w64(q + i, r64(p + i));
    return q;
}

bool guest(uint64_t v) { return v >= 0x10000000 && v < 0x20000000 && !(v & 7); }

// What a copied component refers to: copies of the same tree, shared assets, or data of its own.
uint64_t renew(uint64_t v, Pairs& map, Pairs& data, int depth) {
    if (!guest(v)) return v;
    if (uint32_t q = map.find(v)) return q;
    if (look(v).type) return v;
    uint64_t k = r64(v);
    if (!guest(k)) return v;
    static uint32_t text_class = klass("System.String"), base = klass("UnityEngine.Object");
    if (k == text_class || is_a(uint32_t(k), base) || depth > 12) return v;
    if (uint32_t q = data.find(v)) return q;
    uint32_t shape = r32(k + 0x1C), size = r32(k + kClassSize);
    const std::string name = class_name(uint32_t(k));
    bool arr = name.size() > 2 && !name.compare(name.size() - 2, 2, "[]");
    if (!arr && shape != 2 && name.compare(0, 5, "List<")) {  // an object
        if (is_a(uint32_t(k), klass("System.Delegate"))) return v;
        uint32_t q = duplicate(uint32_t(v)), n = std::max(0x20u, size);
        data.add(uint32_t(v), q);
        for (uint32_t a = q + 16; a + 8 <= q + n; a += 8) w64(a, renew(r64(a), map, data, depth + 1));
        return q;
    }
    if (!arr) {
        uint32_t q = object(uint32_t(k), 0x28);
        data.add(uint32_t(v), q);
        w64(q + 16, renew(r64(v + 16), map, data, depth + 1));
        w32(q + 24, r32(v + 24));
        return q;
    }
    uint32_t n = r32(v + 24), q = array(uint32_t(k), n), bytes = n * size;
    data.add(uint32_t(v), q);
    for (uint32_t i = 0; i + 8 <= bytes; i += 8) w64(q + 32 + i, shape || size >= 16 ? renew(r64(v + 32 + i), map, data, depth + 1) : r64(v + 32 + i));
    for (uint32_t i = bytes & ~7u; i < bytes; ++i) w8(q + 32 + i, r8(v + 32 + i));
    return q;
}

void patch(uint32_t p, Pairs& map, Pairs& data) {
    uint32_t size = std::max(0x20u, r32(r32(p) + kClassSize));
    for (uint32_t a = p + 24; a + 8 <= p + size; a += 8) w64(a, renew(r64(a), map, data, 0));
}

int copy_data(const Comp& c) {
    if (c.data < 0) return -1;
    switch (c.kind) {
        case kRigidbody: { Body b = bodies.all[c.data]; b.b = nullptr; return bodies.add(b); }
        case kCollider: { Collider k = colliders.all[c.data]; k.fixtures.clear(); k.own = nullptr; return colliders.add(k); }
        case kJoint: { Joint j = joints.all[c.data]; j.j = nullptr; return joints.add(j); }
        case kEffector: return effectors.add(effectors.all[c.data]);
        case kConstant: return constants.add(constants.all[c.data]);
    }
    return copy_effect(c);
}

void drop_data(Comp& c) {
    if (c.data < 0) return;
    switch (c.kind) {
        case kRigidbody: bodies.drop(c.data); break;
        case kCollider: colliders.drop(c.data); break;
        case kJoint: joints.drop(c.data); break;
        case kEffector: effectors.drop(c.data); break;
        case kConstant: constants.drop(c.data); break;
        default: drop_effect(c);
    }
    c.data = -1;
}

int copy_tree(int n, int parent, Pairs& map) {
    int c = new_node();
    menu->nodes[c] = menu->nodes[n];
    ui::Node& d = menu->nodes[c];
    d.parent = parent; d.first = d.next = -1;
    if (d.draw >= 0) d.draw = new_draw(menu->draws[d.draw]);
    int draw = d.draw;
    objs[c] = objs[n];
    objs[c].comps.clear(); objs[c].kids.clear();
    if (objs[c].prefab) { objs[c].prefab = false; d.flags = (d.flags & ~ui::kActive) | (objs[c].shown ? ui::kActive : 0u); }
    objs[c].scene = 0; objs[c].stays = false;
    objs[c].go = duplicate(objs[n].go);
    map.add(objs[n].go, objs[c].go);
    bind(objs[c].go, kNodeRef, c);
    if (objs[c].layout >= 0) { Group g = groups[objs[c].layout]; groups.push_back(g); objs[c].layout = int(groups.size()) - 1; }
    std::vector<int> from = objs[n].comps, kids = objs[n].kids;
    for (int i : from) {
        Comp k = comps[i];
        k.ptr = duplicate(comps[i].ptr);
        k.node = c;
        k.flags &= ~(kAwoken | kStarted | kSeen);
        if (k.draw >= 0) k.draw = draw;
        k.data = copy_data(comps[i]);
        map.add(comps[i].ptr, k.ptr);
        if (objs[n].tr == comps[i].ptr) objs[c].tr = k.ptr;
        int at = new_comp(k);
        bind(k.ptr, kCompRef, at);
        objs[c].comps.push_back(at);
    }
    for (int i : kids) { int k = copy_tree(i, c, map); objs[c].kids.push_back(k); }
    relink(c);
    return c;
}

std::vector<const char*> names;  // names made at run time
const char* lasting(const std::string& name) {
    for (const char* s : names) if (name == s) return s;
    char* s = new char[name.size() + 1];
    std::memcpy(s, name.c_str(), name.size() + 1);
    names.push_back(s);
    return s;
}

void settle(int c, Pairs& map, Pairs& data) {  // references of a fresh copy
    walk(c, [&](int k) {
        for (int i : objs[k].comps) {
            patch(comps[i].ptr, map, data);
            for (uint32_t& a : comps[i].aux) if (uint32_t q = a >= 0x10000000 ? map.find(a) : 0) a = q;
            if (comps[i].kind == kJoint) { Joint& j = joint_state(i); if (uint32_t q = map.find(j.other)) j.other = q; }
            if (comps[i].kind == kSlider) slider_state(i, &map);
        }
    });
}

void adopt(Pairs& map);

int instantiate(int n, int parent, Pairs& map) {
    int c = copy_tree(n, -1, map);
    std::string name = std::string(menu->nodes[n].name) + "(Clone)";
    menu->nodes[c].name = lasting(name);
    Pairs data;
    settle(c, map, data);
    if (parent >= 0) {
        menu->nodes[c].parent = parent;
        objs[parent].kids.push_back(c);
        relink(parent);
        place(c);
        arrange(parent);
    }
    adopt(map);
    trace("instantiate", c);
    return c;
}

struct Doom { uint32_t p; double at; };
std::vector<Doom> doomed;  // Object.Destroy takes effect at the end of the frame

struct Origin {
    uint32_t copy, source;
    std::vector<std::pair<uint32_t, uint32_t>> moved;  // objects its serialized calls name -> their copies
    uint32_t now(uint32_t p) const { for (const auto& m : moved) if (m.first == p) return m.second; return p; }
};
std::vector<Origin> origins;  // clone component -> scene component whose serialized calls it shares

uint32_t source_of(uint32_t p) {
    for (const Origin& o : origins) if (o.copy == p) return o.source;
    return p;
}

void adopt(Pairs& map) {
    static uint32_t loader = klass("imageLoader");
    const Table& t = tables[kPersist];
    std::vector<std::pair<uint32_t, uint32_t>> kinds;
    for (const auto& e : map.all) if (look(e.second).type == kCompRef) {
        uint32_t k = comps[look(e.second).index].kind;
        if (k == kButton || (k == kScript && comps[look(e.second).index].klass == loader) || k == kEventTrigger || k == kScrollbar || k == kToggle || k == kScrollRect || k == kDropdown) kinds.push_back(e);
    }
    for (const auto& e : kinds) {
        Origin was{e.first, e.first, {}}, now;
        for (const Origin& o : origins) if (o.copy == e.first) { was = o; break; }
        now.copy = e.second; now.source = was.source;
        for (uint32_t i = 0; i < t.rows; ++i) if (t[i][0] == now.source)
            for (uint32_t w : {uint32_t(t[i][2]), uint32_t(t[i][5])}) {
                uint32_t at = was.now(w), to = w ? map.find(at) : 0;
                if (to || at != w) now.moved.push_back({w, to ? to : at});
            }
        origins.push_back(now);
    }
}

void remove_comp(int c) {
    uint32_t p = comps[c].ptr;
    if (comps[c].kind == kScript && comps[c].flags & kAwoken) send(p, life(c).destroy);
    physics_off(c);
    drop_data(comps[c]);
    if (comps[c].kind == kAudio) voices.push_back({-1, 0, 1, false, true, p});
    w64(p + 16, 0);
    bind(p, kNoRef, 0);
    for (Invoke& i : invokes) if (i.obj == p) i.obj = 0;
    for (Coroutine& r : routines) if (r.owner == p) r.dead = true;
    order.erase(std::remove(order.begin(), order.end(), c), order.end());
    starting.erase(std::remove(starting.begin(), starting.end(), c), starting.end());
    comps[c] = Comp{};
    comps[c].node = -1; comps[c].kind = kOther; comps[c].draw = -1;
    free_comps.push_back(c);
}

void destroy_node(int n) {
    if (objs[n].dead) return;
    trace("destroy", n);
    bool was = menu->visible(n);
    menu->nodes[n].flags &= ~ui::kActive;
    if (was) hush(n);
    int parent = menu->nodes[n].parent;
    if (parent >= 0) {
        auto& k = objs[parent].kids;
        k.erase(std::remove(k.begin(), k.end(), n), k.end());
        relink(parent);
        arrange(parent);
    }
    std::vector<int> all;
    walk(n, [&](int k) { all.push_back(k); });
    for (int k : all) {
        for (int c : std::vector<int>(objs[k].comps)) remove_comp(c);
        for (Tween& t : tweens) if (t.node == k) t.dead = true;
        w64(objs[k].go + 16, 0);
        bind(objs[k].go, kNoRef, 0);
        if (menu->nodes[k].draw >= 0) free_draws.push_back(menu->nodes[k].draw);
        objs[k] = Object{};
        objs[k].dead = true;
        ui::Node blank{};
        blank.name = "";
        blank.parent = -1; blank.draw = -1;
        menu->nodes[k] = blank;
        free_nodes.push_back(k);
    }
    menu->dirty = true;
}

// ---------- tweens

float ease(int kind, float t) {
    constexpr float pi = 3.14159265358979f, s = 1.70158f;
    float u = t - 1;
    switch (kind) {
        case kInBack: return t * t * ((s + 1) * t - s);
        case kOutBack: return u * u * ((s + 1) * u + s) + 1;
        case kInOutBack: {
            float k = s * 1.525f, v = t * 2;
            if (v < 1) return 0.5f * (v * v * ((k + 1) * v - k));
            v -= 2;
            return 0.5f * (v * v * ((k + 1) * v + k) + 2);
        }
        case kInCubic: return t * t * t;
        case kOutCubic: return u * u * u + 1;
        case kInOutCubic: return t < 0.5f ? 4 * t * t * t : 4 * u * u * u + 1;
        case kInOutSine: return -0.5f * (std::cos(pi * t) - 1);
        case kInSine: return 1 - std::cos(t * pi / 2);
        case kOutSine: return std::sin(t * pi / 2);
        case kInQuad: return t * t;
        case kOutQuad: return -t * (t - 2);
        case kInOutQuad: return t < 0.5f ? 2 * t * t : 1 - 2 * u * u;
        case kOutCirc: return std::sqrt(1 - u * u);
        case kOutElastic:
            if (t <= 0 || t >= 1) return t <= 0 ? 0.0f : 1.0f;
            return std::exp(-10 * t * 0.69314718f) * std::sin((t - 0.075f) * (2 * pi) / 0.3f) + 1;
        case kInElastic:
            if (t <= 0 || t >= 1) return t <= 0 ? 0.0f : 1.0f;
            return -(std::exp(10 * u * 0.69314718f) * std::sin((u - 0.075f) * (2 * pi) / 0.3f));
        case kOutBounce:
            if (t < 1 / 2.75f) return 7.5625f * t * t;
            if (t < 2 / 2.75f) { t -= 1.5f / 2.75f; return 7.5625f * t * t + 0.75f; }
            if (t < 2.5f / 2.75f) { t -= 2.25f / 2.75f; return 7.5625f * t * t + 0.9375f; }
            t -= 2.625f / 2.75f;
            return 7.5625f * t * t + 0.984375f;
    }
    return t;
}

uint32_t tween_class = 0;

Tween& tween(int node, int what, float x, float y, float z, float time) {
    Tween t{};
    t.handle = object(tween_class, 0x100);
    t.node = node; t.what = what;
    t.to[0] = x; t.to[1] = y; t.to[2] = z;
    t.time = time; t.t0 = clock_;
    tweens.push_back(t);
    static const char* const label[] = {"lx", "ly", "scale", "local", "alpha", "wait", "fade", "sy", "anchor", "shake", "sx", "spin", "turn", "wx", "world", "punchspin", "punchscale", "float", "int", "scroll", "turnworld"};
    trace("tween", node, std::string(label[what]) + " " + fixed(x, 2) + " " + fixed(time, 2));
    return tweens.back();
}

Tween* find_tween(uint64_t h) {
    for (Tween& t : tweens) if (t.handle == h && !t.dead) return &t;
    return nullptr;
}

void set_alpha(int n, float a) {
    uint32_t v = uint32_t(f2i(std::min(1.0f, std::max(0.0f, a)) * 255 + 0.5f));
    walk(n, [&](int k) { int d = menu->nodes[k].draw; if (d >= 0) menu->draws[d].color = (menu->draws[d].color & ~255u) | v; });
    menu->dirty = true;
}

bool scroll_range(const Comp& c, int& content, float& lo, float& hi, int axis);

void apply(size_t i, float p) {  // may run scripts, so nothing here holds on to an element of tweens
    Tween t = tweens[i];
    if (t.what == kFloat || t.what == kInteger) {
        auto target = [](uint32_t d) { return uint64_t(r64(d + 0x20)); };
        guarded([&] {
            if (!t.begun) {
                uint32_t m = r32(t.get + 0x28);
                uint64_t v = r32(m + kMethodStatic) ? call(r32(m), {}) : call(r32(m), {target(t.get)});
                t.from[0] = t.what == kFloat ? gs(cpu, 0) : float(int32_t(uint32_t(v)));
                tweens[i].from[0] = t.from[0]; tweens[i].begun = true;
            }
            float v = t.from[0] + (t.to[0] - t.from[0]) * ease(t.ease, p);
            uint32_t m = r32(t.set + 0x28);
            uint64_t whole = uint32_t(f2i(std::floor(v + 0.5f)));
            if (r32(m + kMethodStatic)) { if (t.what == kFloat) call(r32(m), {}, {v}); else call(r32(m), {whole}); }
            else if (t.what == kFloat) call(r32(m), {target(t.set)}, {v});
            else call(r32(m), {target(t.set), whole});
        });
        return;
    }
    if (t.node < 0) return;
    ui::Node& d = menu->nodes[t.node];
    float v[3];
    if (!t.begun) {
        t.begun = true;
        int dr = d.draw;
        switch (t.what) {
            case kMoveX: t.from[0] = d.x; break;
            case kMoveY: t.from[0] = d.y; break;
            case kMove: t.from[0] = d.x; t.from[1] = d.y; break;
            case kScale: case kShake: case kPunchScale: t.from[0] = d.sx; t.from[1] = d.sy; break;
            case kScaleX: t.from[0] = d.sx; break;
            case kScaleY: t.from[0] = d.sy; break;
            case kAlpha: t.from[0] = dr >= 0 ? float(menu->draws[dr].color & 255) / 255 : 1; break;
            case kFade: t.from[0] = float(d.tint & 255) / 255; break;
            case kAnchor: t.from[0] = objs[t.node].ap[0]; t.from[1] = objs[t.node].ap[1]; break;
            case kWorldX: case kWorld: { ui::Affine m = units(t.node); float z, s; world_depth(t.node, z, s); t.from[0] = m.x; t.from[1] = m.y; t.from[2] = z; break; }
            case kSpin: t.from[0] = 0; break;
            case kPunchSpin: t.from[0] = euler_of(objs[t.node].q).z; break;
            case kScroll: t.from[0] = d.x; break;
        }
        tweens[i] = t;
    }
    float e = ease(t.ease, p);
    for (int k = 0; k < 3; ++k) v[k] = t.from[k] + (t.to[k] - t.from[k]) * e;
    const float beat = p >= 1 ? 0 : (1 - p) * std::sin(p * t.to[2] * 3.14159265f);  // of a punch
    switch (t.what) {
        case kMoveX: set_local(t.node, v[0], d.y); break;
        case kMoveY: set_local(t.node, d.x, v[0]); break;
        case kMove: set_local(t.node, v[0], v[1]); break;
        case kScale: d.sx = v[0]; d.sy = v[1]; break;
        case kScaleX: d.sx = v[0]; break;
        case kScaleY: d.sy = v[0]; break;
        case kAlpha: set_alpha(t.node, v[0]); break;
        case kFade: d.tint = 0xFFFFFF00u | uint32_t(f2i(std::min(1.0f, std::max(0.0f, v[0])) * 255 + 0.5f)); break;
        case kAnchor: objs[t.node].ap[0] = v[0]; objs[t.node].ap[1] = v[1]; place(t.node); break;
        case kShake: {  // decaying oscillation around the rest pose
            float w = p >= 1 ? 0 : t.to[0] * (1 - p) * std::sin(p * t.to[1] * 3.14159265f * t.time);
            d.sx = t.from[0] + w; d.sy = t.from[1] - w;
            break;
        }
        case kWorldX: move_to(t.node, v[0], units(t.node).y); break;
        case kWorld: move_to(t.node, v[0], v[1]); if (!space(t.node)) depth_to(t.node, v[2]); break;
        case kSpin: {
            Vec3 a{t.to[0], t.to[1], t.to[2]};
            turn_to(t.node, about(a, std::sqrt(a.x * a.x + a.y * a.y + a.z * a.z) * (e - t.from[0])) * world_turn(t.node));
            tweens[i].from[0] = e;
            break;
        }
        case kTurn: turn(t.node, from_euler({v[0], v[1], v[2]})); break;
        case kTurnWorld: turn_to(t.node, from_euler({v[0], v[1], v[2]})); break;
        case kPunchScale: d.sx = t.from[0] + t.to[0] * beat; d.sy = t.from[1] + t.to[1] * beat; break;
        case kPunchSpin: turn(t.node, around_z((t.from[0] + t.to[0] * beat) * kRad)); break;
        case kScroll:
            if (const Comp* c = find_kind(t.node, kScrollRect)) {
                int content;
                float lo, hi;
                if (!scroll_range(*c, content, lo, hi, 0)) break;
                if (p <= 0 || t.from[1] == 0) { tweens[i].from[0] = t.from[0] = menu->nodes[content].x; tweens[i].from[1] = 1; }
                set_local(content, t.from[0] + (hi + (lo - hi) * t.to[0] - t.from[0]) * e, menu->nodes[content].y);
            }
            break;
    }
    menu->dirty = true;
}

void run_delegate(uint32_t d, std::initializer_list<uint64_t> extra = {}, std::initializer_list<float> f = {}) {
    if (!d) return;
    guarded([&] {
        uint32_t m = r32(d + 0x28), code = r32(m);
        uint64_t a = extra.size() ? *extra.begin() : 0;
        if (r32(m + kMethodStatic)) call(code, {a}, f);
        else call(code, {r64(d + 0x20), a}, f);
    });
}

void run_tweens() {
    size_t n = tweens.size();
    for (size_t i = 0; i < n; ++i) {
        const Tween t = tweens[i];
        if (t.dead) { if (t.kill) { tweens[i].kill = 0; run_delegate(t.kill); } continue; }
        double at = (t.real ? real_ : clock_) - t.t0 - t.delay;
        if (at < 0) continue;
        if (t.node >= 0 && objs[t.node].dead) { tweens[i].dead = true; continue; }
        if (t.loop || t.yoyo) {
            float cycle = t.time > 0 ? float(at / t.time) : 1;
            int whole = f2i(std::floor(cycle));
            if (t.loop > 0 && whole >= t.loop) { apply(i, t.yoyo && !(t.loop & 1) ? 0.0f : 1.0f); }
            else {
                float p = cycle - float(whole);
                apply(i, t.yoyo && whole & 1 ? 1 - p : p);
                continue;
            }
        } else {
            float p = t.time > 0 ? float(at / t.time) : 1;
            if (p < 1) { apply(i, p); continue; }
            apply(i, 1);
        }
        if (tweens[i].dead) continue;
        tweens[i].dead = true;
        run_delegate(t.done);
        if (t.kill) { tweens[i].kill = 0; run_delegate(t.kill); }
    }
    tweens.erase(std::remove_if(tweens.begin(), tweens.end(), [](const Tween& t) { return t.dead && !t.kill; }), tweens.end());
}

// ---------- coroutines

void advance(size_t i) {
    uint32_t it = routines[i].it, code = routines[i].code, cur = routines[i].current;
    bool more = false;
    if (!guarded([&] { more = call(code, {it}) & 1; })) more = false;
    if (!more) { routines[i].dead = true; return; }
    uint64_t y = r64(it + cur);
    static uint32_t secs = klass("UnityEngine.WaitForSeconds"), real = klass("UnityEngine.WaitForSecondsRealtime"), until = klass("UnityEngine.WaitUntil"),
                    fixed = klass("UnityEngine.WaitForFixedUpdate"), end = klass("UnityEngine.WaitForEndOfFrame"), nested = klass("UnityEngine.Coroutine"), load = klass("UnityEngine.AsyncOperation");
    Coroutine& r = routines[i];
    r.until = kTime; r.what = 0;
    float wait = 0;
    if (uint32_t k = y ? r32(y) : 0) {
        if (k == secs) wait = asf(r32(y + 16));
        else if (k == real) { r.until = kReal; r.at = real_ + asf(r32(y + 16)); return; }
        else if (k == until) { r.until = kPredicate; r.what = r32(y + 16); }
        else if (k == fixed) r.until = kFixed;
        else if (k == end) r.until = kEnd;
        else if (k == nested) { r.until = kNested; r.what = r32(y + 16); }
        else if (k == load) r.until = kLoads;
    }
    r.at = clock_ + std::max(wait, 1e-6f);
}

void run_routines(bool (*due)(const Coroutine&)) {
    size_t n = routines.size();
    for (size_t i = 0; i < n; ++i) if (!routines[i].dead && due(routines[i])) advance(i);
    routines.erase(std::remove_if(routines.begin(), routines.end(), [](const Coroutine& r) { return r.dead; }), routines.end());
}

bool after_update(const Coroutine& r) {
    switch (r.until) {
        case kTime: return r.at <= clock_;
        case kReal: return r.at <= real_;
        case kPredicate: {
            bool ok = false;
            uint32_t d = r.what;
            if (!guarded([&] { uint32_t m = r32(d + 0x28); ok = call(r32(m), {r64(d + 0x20)}) & 1; })) return false;
            return ok;
        }
        case kNested: for (const Coroutine& k : routines) if (k.it == r.what && !k.dead) return false; return true;
    }
    return false;
}

// ---------- events

void fire(uint32_t event) {
    std::vector<Listener> l = listeners;
    for (const Listener& e : l) if (e.event == event) run_delegate(e.delegate);
}

void persist(uint32_t owner, uint32_t which, uint64_t value = 0, float fvalue = 0) {
    Origin from{owner, owner, {}};
    for (const Origin& o : origins) if (o.copy == owner) { from = o; break; }
    owner = from.source;
    const Table& t = tables[kPersist];
    for (uint32_t i = 0; i < t.rows; ++i) {
        Row r = t[i];
        if (r[0] != owner || r[1] != which) continue;
        uint32_t mode = r[4], target = from.now(r[2]), code = r[3], arg = mode == 2 ? from.now(r[5]) : uint32_t(r[5]);
        guarded([&] {
            if (mode == 0) call(code, {target, value}, {fvalue});
            else if (mode == 1) call(code, {target});
            else if (mode == 4) call(code, {target}, {asf(arg)});
            else call(code, {target, mode == 3 ? uint64_t(uint32_t(arg)) : uint64_t(arg)});
        });
    }
}

void caption(Comp& c) {
    uint32_t v = r32(c.ptr + off.dropdown_value);
    if (c.aux[1]) if (ui::Draw* d = draw_of(c.aux[1])) { d->text = v < c.options.size() ? c.options[v] : ""; menu->dirty = true; }
}

void set_dropdown(uint32_t p, int v) {
    int i = look(p).index;
    int old = int(r32(p + off.dropdown_value));
    if (!comps[i].options.empty()) v = std::max(0, std::min(v, int(comps[i].options.size()) - 1));
    w32(p + off.dropdown_value, uint32_t(v));
    caption(comps[i]);
    if (old == v) return;
    trace("dropdown", comps[i].node, dec(v));
    uint32_t ev = r32(p + off.dropdown_event);
    std::vector<Listener> l = listeners;
    for (const Listener& e : l) if (e.event == ev) run_delegate(e.delegate, {uint64_t(uint32_t(v))});
    persist(p, 15, uint32_t(v));
}

void bar_handle(Comp& c) {
    if (!c.aux[0]) return;
    int h = node_of(c.aux[0]);
    float v = asf(r32(c.ptr + off.bar_value)), size = asf(c.aux[1]), at = v * (1 - size);
    int axis = c.aux[2] >= 2;
    if (c.aux[2] & 1) at = 1 - at - size;  // right to left, top to bottom
    if (c.aux[2] >= 2) at = c.aux[2] == 2 ? v * (1 - size) : 1 - v * (1 - size) - size;
    Object& o = objs[h];
    o.a0[axis] = at; o.a1[axis] = at + size;
    place(h);
}

void set_bar(uint32_t p, float v, bool notify) {
    int i = look(p).index;
    v = std::min(1.0f, std::max(0.0f, v));
    bool same = asf(r32(p + off.bar_value)) == v;
    w32(p + off.bar_value, asu(v));
    bar_handle(comps[i]);
    if (same || !notify) return;
    trace("scrollbar", comps[i].node, fixed(v, 3));
    uint32_t ev = r32(p + off.bar_event);
    std::vector<Listener> l = listeners;
    for (const Listener& e : l) if (e.event == ev) run_delegate(e.delegate, {}, {v});
    persist(p, 10, 0, v);
}

// scroll range of a ScrollRect, vertical: position of the content between 0 (bottom) and 1 (top)
bool scroll_range(const Comp& c, int& content, float& lo, float& hi, int axis) {
    if (!c.aux[0]) return false;
    content = node_of(c.aux[0]);
    int view = c.aux[1] ? node_of(c.aux[1]) : c.node;
    const ui::Node &k = menu->nodes[content], &v = menu->nodes[view];
    if (axis) { hi = v.rect.y + v.rect.h - (k.rect.y + k.rect.h) * k.sy; lo = v.rect.y - k.rect.y * k.sy; }
    else { hi = v.rect.x - k.rect.x * k.sx; lo = v.rect.x + v.rect.w - (k.rect.x + k.rect.w) * k.sx; }
    return (axis ? lo > hi : hi > lo);
}

void scroll_changed(int ci) {
    const Comp c = comps[ci];
    int content;
    float lo, hi;
    if (c.aux[2] && scroll_range(c, content, lo, hi, 1)) {
        Comp& b = comp_of(c.aux[2]);
        const ui::Node &k = menu->nodes[content], &v = menu->nodes[c.aux[1] ? node_of(c.aux[1]) : c.node];
        b.aux[1] = asu(std::min(1.0f, v.rect.h / std::max(1.0f, k.rect.h * k.sy)));
        set_bar(b.ptr, 1 - (k.y - hi) / (lo - hi), true);
    }
    persist(c.ptr, 11);
}

// ---------- prefs

Pref* find_pref(const std::string& k) {
    for (Pref& p : prefs) if (p.key == k) return &p;
    return nullptr;
}

void set_pref(const std::string& k, uint32_t type, uint32_t v, const std::string& s = "") {
    Pref* p = find_pref(k);
    if (!p) { prefs.push_back({k, 0, 0, ""}); p = &prefs.back(); }
    if (p->type != type || p->value != v || p->text != s) prefs_dirty = true;
    p->type = type; p->value = v; p->text = s;
    trace("pref", -1, k + "=" + (type == 0 ? dec(int32_t(v)) : type == 1 ? general(asf(v)) : s));
}

}  // namespace

// ---------- handlers

namespace h {

#define H(name) void name([[maybe_unused]] Cpu& c)
inline void ret(Cpu& c, uint64_t v) { c.x[0] = v; }
inline void retf(Cpu& c, float v) { ss(c, 0, v); }
inline int32_t i32(Cpu& c, int i) { return int32_t(uint32_t(c.x[i])); }
inline bool b(Cpu& c, int i) { return c.x[i] & 1; }

H(nothing) {}
H(self) {}
H(zero) { ret(c, 0); }
H(one) { ret(c, 1); }

H(game_object) { ret(c, objs[node_of(c.x[0])].go); }
H(transform) { ret(c, objs[node_of(c.x[0])].tr); }
H(set_active_) { set_active(node_of(c.x[0]), b(c, 1)); }
H(active_self) { ret(c, menu->nodes[node_of(c.x[0])].active()); }
H(active_all) { ret(c, menu->visible(node_of(c.x[0]))); }
bool equal(uint64_t a, uint64_t b) { return a == b || (!alive(a) && !alive(b)); }
H(op_eq) { ret(c, equal(c.x[0], c.x[1])); }
H(op_ne) { ret(c, !equal(c.x[0], c.x[1])); }
H(op_bool) { ret(c, alive(c.x[0])); }
H(name) { Ref r = look(c.x[0]); ret(c, str(r.type == kNodeRef || r.type == kCompRef ? menu->nodes[node_of(c.x[0])].name : "")); }
H(destroy_later) { Ref r = look(c.x[0]); if (r.type == kNodeRef || r.type == kCompRef) doomed.push_back({uint32_t(c.x[0]), clock_ + gs(c, 0)}); }
H(destroy) {
    Ref r = look(c.x[0]);
    if (r.type == kNodeRef || r.type == kCompRef) doomed.push_back({uint32_t(c.x[0]), 0});
}
H(compare_tag) { ret(c, str(c.x[1]) == objs[node_of(c.x[0])].tag); }
H(find) {
    std::string n = str(c.x[0]);
    for (size_t i = 0; i < objs.size(); ++i) {
        if (objs[i].dead || objs[i].prefab || !menu->visible(int(i))) continue;
        std::string p = path(int(i));
        if (p.size() >= n.size() && !p.compare(p.size() - n.size(), n.size(), n) && (p.size() == n.size() || p[p.size() - n.size() - 1] == '/')) return ret(c, objs[i].go);
    }
    ret(c, 0);
}
uint32_t go_array() {
    static uint32_t k = klass("GameObject[]");
    return k;
}
H(find_tagged) {
    std::string t = str(c.x[0]);
    std::vector<uint32_t> v;
    for (size_t i = 0; i < objs.size(); ++i) if (!objs[i].dead && t == objs[i].tag && menu->visible(int(i))) v.push_back(objs[i].go);
    uint32_t a = array(go_array(), uint32_t(v.size()));
    for (size_t i = 0; i < v.size(); ++i) w64(a + 32 + 8 * i, v[i]);
    ret(c, a);
}

// generic component queries: the method descriptor is the last argument
void gather(int n, uint32_t k, bool deep, bool hidden, std::vector<uint32_t>& out) {
    for (int i : objs[n].comps) if (is_a(comps[i].klass, k)) out.push_back(comps[i].ptr);
    if (deep) for (int i : objs[n].kids) if (hidden || menu->nodes[i].active()) gather(i, k, true, hidden, out);
}
uint32_t wanted(uint64_t mi) { uint32_t k = r32(mi + kMethodClass); if (!k) fault(mi); return k; }
H(get_component) {
    std::vector<uint32_t> v;
    gather(node_of(c.x[0]), wanted(c.x[1]), false, true, v);
    ret(c, v.empty() ? 0 : v[0]);
}
H(get_in_children) {
    std::vector<uint32_t> v;
    gather(node_of(c.x[0]), wanted(c.x[1]), true, false, v);
    ret(c, v.empty() ? 0 : v[0]);
}
void list_children(Cpu& c, uint64_t mi, bool hidden) {
    std::vector<uint32_t> v;
    gather(node_of(c.x[0]), wanted(mi), true, hidden, v);
    uint32_t a = array(r32(mi + kMethodArray), uint32_t(v.size()));
    for (size_t i = 0; i < v.size(); ++i) w64(a + 32 + 8 * i, v[i]);
    ret(c, a);
}
H(all_in_children) { list_children(c, c.x[1], false); }
H(all_in_children_b) { list_children(c, c.x[2], b(c, 1)); }
H(find_type) {
    uint32_t k = wanted(c.x[0]);
    for (const Comp& i : comps) if (i.node >= 0 && !objs[i.node].prefab && menu->visible(i.node) && is_a(i.klass, k)) return ret(c, i.ptr);
    ret(c, 0);
}
H(add_component);
H(add_component) {
    int n = node_of(c.x[0]);
    uint32_t k = wanted(c.x[1]);
    Comp q{};
    q.klass = k; q.node = n; q.draw = -1; q.flags = kEnabled;
    q.kind = kOther;
    std::string cn = class_name(k);
    if (cn.compare(0, 12, "UnityEngine.") == 0 && cn.size() > 19 && cn.compare(cn.size() - 7, 7, "Joint2D") == 0) {
        static uint32_t rigid = klass("UnityEngine.Rigidbody2D");
        bool has = false;
        for (int i : objs[n].comps) has |= comps[i].kind == kRigidbody;
        if (!has && rigid) { Cpu keep = c; uint32_t mi = alloc(0x60); w64(mi + kMethodClass, rigid); c.x[1] = mi; add_component(c); c = keep; }
        q.kind = kJoint;
    }
    if (cn == "UnityEngine.AudioSource") { q.kind = kAudio; q.aux[1] = asu(1.0f); }
    else if (cn == "UnityEngine.Rigidbody2D") q.kind = kRigidbody;
    else if (cn == "UnityEngine.BoxCollider2D" || cn == "UnityEngine.CircleCollider2D") { q.kind = kCollider; q.aux[2] = q.aux[3] = asu(1.0f); }
    else if (cn == "UnityEngine.LineRenderer") q.kind = kLine;
    else if (q.kind == kOther && (method(k, "Awake") || method(k, "Start") || method(k, "OnEnable") || method(k, "Update") || method(k, "FixedUpdate") || method(k, "OnBecameVisible"))) q.kind = kScript;
    q.ptr = object(k, std::max(0x60u, r32(k + kClassSize)));
    w64(q.ptr + 16, 1);
    int i = new_comp(q);
    bind(q.ptr, kCompRef, i);
    objs[n].comps.push_back(i);
    if (physical(q.kind) && menu->visible(n)) { physics_on({n}); if (q.kind == kRigidbody) reattach(n); }
    if (q.kind == kScript) {
        if (uint32_t ctor = method(k, ".ctor")) call(ctor, {q.ptr});  // initial values of its fields
        if (menu->visible(n)) wake(n);
    }
    ret(c, q.ptr);
}
void place_at(int n, float x, float y, float z, const Quat& q) {
    move_to(n, x, y);
    depth_to(n, z);
    turn_to(n, q);
}
void clone(Cpu& c, uint64_t parent, bool placed) {
    Ref r = look(c.x[0]);
    if (r.type != kNodeRef && r.type != kCompRef && r.type != kPrefabRef) fault(c.x[0]);
    uint64_t src = c.x[0];
    int from = node_of(src), p = parent ? node_of(parent) : -1;
    Pairs map;
    float x = gs(c, 0), y = gs(c, 1), z = gs(c, 2);
    Quat turned{gs(c, 3), gs(c, 4), gs(c, 5), gs(c, 6)};
    int n = instantiate(from, p, map);
    if (placed) {
        place_at(n, x, y, z, turned);
    }
    uint32_t out = r.type == kCompRef ? map.find(src) : objs[n].go;
    if (menu->visible(n)) wake(n);
    ret(c, out);
}
H(inst) { clone(c, 0, false); }
H(inst_parent) { clone(c, c.x[1], false); }
H(inst_at) { clone(c, 0, true); }
H(inst_at_parent) { clone(c, c.x[1], true); }

H(enable) {
    Comp& k = comp_of(c.x[0]);
    bool on = b(c, 1);
    if (bool(k.flags & kEnabled) == on) return;
    k.flags ^= kEnabled;
    trace("enabled", k.node, on ? "1" : "0");
    if (k.kind == kMeshRenderer || (k.draw >= 0 && k.kind <= kTextMesh)) if (ui::Draw* d = draw_of(k.ptr)) d->flags = (d->flags & ~1u) | on;
    menu->dirty = true;
    if (k.kind == kScript && k.flags & kAwoken && menu->visible(k.node)) {
        int i = look(c.x[0]).index;
        const Life l = life(i);
        uint32_t p = k.ptr;
        if (on && !(k.flags & kStarted)) { k.flags |= kStarted; starting.push_back(i); }
        send(p, on ? l.enable : l.disable);
    }
}
H(is_enabled) { ret(c, comp_of(c.x[0]).flags & kEnabled); }

H(invoke) { invokes.push_back({clock_ + gs(c, 0), uint32_t(c.x[0]), str(c.x[1]), 0}); }
H(invoke_repeat) { invokes.push_back({clock_ + gs(c, 0), uint32_t(c.x[0]), str(c.x[1]), std::max(0.01f, gs(c, 1))}); }
H(cancel_all) { for (Invoke& i : invokes) if (i.obj == c.x[0]) i.obj = 0; }
H(cancel_one) { std::string n = str(c.x[1]); for (Invoke& i : invokes) if (i.obj == c.x[0] && i.name == n) i.obj = 0; }
H(start_routine) {
    uint32_t owner = uint32_t(c.x[0]), it = uint32_t(c.x[1]);
    static uint32_t k = klass("UnityEngine.Coroutine");
    const Table& t = tables[kCoro];
    for (uint32_t i = 0; it && i < t.rows; ++i)
        if (t[i][0] == r32(it)) {
            routines.push_back({it, owner, t[i][1], t[i][2], 0, false});
            uint32_t h = alloc(32);
            w64(h, k);
            w64(h + 16, it);
            advance(routines.size() - 1);
            return ret(c, h);
        }
    note("coroutine without code", it);
    ret(c, 0);
}
H(stop_routines) { for (Coroutine& r : routines) if (r.owner == c.x[0]) r.dead = true; }
H(stop_routine) { if (c.x[1]) for (Coroutine& r : routines) if (r.it == r64(c.x[1] + 16) || r.it == c.x[1]) r.dead = true; }
H(wait_ctor) { w32(c.x[0] + 16, asu(gs(c, 0))); }

// transforms
inline ui::Node& nd(Cpu& c) { return menu->nodes[node_of(c.x[0])]; }
void ret3(Cpu& c, float x, float y, float z) { ss(c, 0, x); ss(c, 1, y); ss(c, 2, z); }
H(get_scale) { ui::Node& n = nd(c); ret3(c, n.sx, n.sy, n.sz); }
H(set_scale) {
    int n = node_of(c.x[0]);
    if (canvas_root(n)) return;
    menu->nodes[n].sx = gs(c, 0); menu->nodes[n].sy = gs(c, 1); menu->nodes[n].sz = gs(c, 2);
    menu->dirty = true;
    trace("scale", n, fixed(gs(c, 0), 3) + " " + fixed(gs(c, 1), 3));
}
H(get_local) { ui::Node& n = nd(c); ret3(c, n.x, n.y, 0); }
H(set_local_) { int n = node_of(c.x[0]); set_local(n, gs(c, 0), gs(c, 1)); if (!canvas_root(n)) menu->nodes[n].z = gs(c, 2); trace("localpos", n, fixed(gs(c, 0), 2) + " " + fixed(gs(c, 1), 2)); }
H(get_position) {
    int n = node_of(c.x[0]);
    ui::Affine m = menu->world(n);
    float x, y;
    to_world(overlay(n), m.x, m.y, x, y);
    ret3(c, x, y, 0);
}
H(set_position) {
    int n = node_of(c.x[0]), p = menu->nodes[n].parent;
    float px, py, u, v;
    to_pixels(overlay(n), gs(c, 0), gs(c, 1), px, py);
    if (p < 0) set_local(n, gs(c, 0), gs(c, 1));
    else if (inverse(menu->world(p), px, py, u, v)) set_local(n, u, v);
}
H(child_count) { ret(c, objs[node_of(c.x[0])].kids.size()); }
H(get_child) { auto& k = objs[node_of(c.x[0])].kids; uint32_t i = uint32_t(c.x[1]); if (i >= k.size()) unreachable(c.x[30]); ret(c, objs[k[i]].tr); }
H(get_parent) { int p = nd(c).parent; ret(c, p < 0 ? 0 : objs[p].tr); }
H(set_parent) {
    int n = node_of(c.x[0]), p = c.x[1] ? node_of(c.x[1]) : -1, old = menu->nodes[n].parent;
    if (old == p) return;
    bool was = menu->visible(n);
    ui::Affine w = menu->world(n);
    if (old >= 0) { auto& k = objs[old].kids; k.erase(std::remove(k.begin(), k.end(), n), k.end()); relink(old); }
    menu->nodes[n].parent = p;
    if (p >= 0) {
        objs[p].kids.push_back(n);
        relink(p);
        // the world transform stays
        ui::Affine q = menu->world(p);
        float u, v;
        if (inverse(q, w.x, w.y, u, v)) { menu->nodes[n].x = u; menu->nodes[n].y = v; }
        float kq = std::sqrt(std::fabs(q.a * q.d - q.b * q.c)), kw = std::sqrt(std::fabs(w.a * w.d - w.b * w.c));
        ui::Node& d = menu->nodes[n];
        float own = std::sqrt(std::fabs(d.sx * d.sy));
        if (kq > 1e-6f && own > 1e-6f) { float f = kw / kq / own; d.sx *= f; d.sy *= f; }
        if (objs[n].rect) derive(n);
        arrange(p);
    }
    trace("parent", n);
    menu->dirty = true;
    if (!was && menu->visible(n)) wake(n);
}
H(sibling_get) {
    int n = node_of(c.x[0]), p = menu->nodes[n].parent;
    if (p < 0) return ret(c, 0);
    auto& k = objs[p].kids;
    ret(c, uint64_t(std::find(k.begin(), k.end(), n) - k.begin()));
}
void sibling(int n, int i) {
    int p = menu->nodes[n].parent;
    if (p < 0) return;
    auto& k = objs[p].kids;
    k.erase(std::remove(k.begin(), k.end(), n), k.end());
    i = std::max(0, std::min(i, int(k.size())));
    k.insert(k.begin() + i, n);
    relink(p);
    arrange(p);
}
H(sibling_set) { sibling(node_of(c.x[0]), i32(c, 1)); }
H(sibling_last) { sibling(node_of(c.x[0]), 1 << 20); }
H(sibling_first) { sibling(node_of(c.x[0]), 0); }
H(get_rotation) { ui::Node& n = nd(c); float z = std::atan2(n.m[2], n.m[0]) / 2; ss(c, 0, 0); ss(c, 1, 0); ss(c, 2, std::sin(z)); ss(c, 3, std::cos(z)); }
void rotate(ui::Node& n, float x, float y, float z, float w) {
    n.m[0] = 1 - 2 * (y * y + z * z); n.m[1] = 2 * (x * y - z * w); n.m[2] = 2 * (x * y + z * w); n.m[3] = 1 - 2 * (x * x + z * z);
    menu->dirty = true;
}
H(set_rotation) { rotate(nd(c), gs(c, 0), gs(c, 1), gs(c, 2), gs(c, 3)); }
H(set_euler) { float r = 0.00872664626f; float z = gs(c, 2) * r; rotate(nd(c), 0, 0, std::sin(z), std::cos(z)); }
H(euler) {
    float cx = std::cos(gs(c, 0) / 2), cy = std::cos(gs(c, 1) / 2), cz = std::cos(gs(c, 2) / 2);
    float sx = std::sin(gs(c, 0) / 2), sy = std::sin(gs(c, 1) / 2), sz = std::sin(gs(c, 2) / 2);
    ss(c, 0, cy * sx * cz + sy * cx * sz); ss(c, 1, sy * cx * cz - cy * sx * sz);
    ss(c, 2, cy * cx * sz - sy * sx * cz); ss(c, 3, cy * cx * cz + sy * sx * sz);
}
H(get_anchored) { Object& o = objs[node_of(c.x[0])]; ss(c, 0, o.ap[0]); ss(c, 1, o.ap[1]); }
H(set_anchored) { int n = node_of(c.x[0]); objs[n].ap[0] = gs(c, 0); objs[n].ap[1] = gs(c, 1); place(n); trace("anchored", n, fixed(gs(c, 0), 2) + " " + fixed(gs(c, 1), 2)); }
H(get_size) { Object& o = objs[node_of(c.x[0])]; ss(c, 0, o.sd[0]); ss(c, 1, o.sd[1]); }
H(set_size) { int n = node_of(c.x[0]); objs[n].sd[0] = gs(c, 0); objs[n].sd[1] = gs(c, 1); place(n); trace("size", n, fixed(gs(c, 0), 2) + " " + fixed(gs(c, 1), 2)); }
H(get_rect) { ui::Rect r = nd(c).rect; ss(c, 0, r.x); ss(c, 1, r.y); ss(c, 2, r.w); ss(c, 3, r.h); }
H(set_anchor_min) { int n = node_of(c.x[0]); objs[n].a0[0] = gs(c, 0); objs[n].a0[1] = gs(c, 1); place(n); }
H(set_anchor_max) { int n = node_of(c.x[0]); objs[n].a1[0] = gs(c, 0); objs[n].a1[1] = gs(c, 1); place(n); }
H(set_pivot) { int n = node_of(c.x[0]); objs[n].pivot[0] = gs(c, 0); objs[n].pivot[1] = gs(c, 1); place(n); }
void offsets(Cpu& c, bool top) {
    int n = node_of(c.x[0]);
    Object& o = objs[n];
    for (int i = 0; i < 2; ++i) {
        float lo = o.ap[i] - o.sd[i] * o.pivot[i], hi = o.ap[i] + o.sd[i] * (1 - o.pivot[i]);
        (top ? hi : lo) = gs(c, i);
        o.sd[i] = hi - lo;
        o.ap[i] = lo + o.sd[i] * o.pivot[i];
    }
    place(n);
}
H(set_offset_min) { offsets(c, false); }
H(set_offset_max) { offsets(c, true); }
H(set_padding) {
    int n = node_of(c.x[0]);
    if (objs[n].layout < 0 || !c.x[1]) return;
    Group& g = groups[objs[n].layout];
    uint64_t r = c.x[1];
    g.left = int(r32(r + 0x20)); g.right = int(r32(r + 0x24)); g.top = int(r32(r + 0x28)); g.bottom = int(r32(r + 0x2C));
    arrange(n);
    trace("padding", n, dec(g.top));
}
H(rect_offset) { uint64_t r = c.x[0]; for (int i = 0; i < 4; ++i) w32(r + 0x20 + 4 * uint32_t(i), uint32_t(c.x[i + 1])); }

// visuals
uint32_t pack(Cpu& c) {
    uint32_t v = 0;
    for (int i = 0; i < 4; ++i) v = v << 8 | uint32_t(f2i(std::min(1.0f, std::max(0.0f, gs(c, i))) * 255 + 0.5f));
    return v;
}
H(set_color) {
    if (ui::Draw* d = draw_of(c.x[0])) {
        uint32_t v = pack(c);
        if (d->color != v) { d->color = v; menu->dirty = true; }
    }
}
H(get_color) {
    ui::Draw* d = draw_of(c.x[0]);
    uint32_t v = d ? d->color : ~0u;
    for (int i = 0; i < 4; ++i) ss(c, i, float(v >> (24 - 8 * i) & 255) / 255);
}
H(set_text) {
    ui::Draw* d = draw_of(c.x[0]);
    if (!d) return;
    std::string s = str(c.x[1]);
    if (d->text == s) return;
    d->text = s;
    menu->dirty = true;
    trace("text", node_of(c.x[0]), s);
}
H(get_text) { ui::Draw* d = draw_of(c.x[0]); ret(c, str(d ? d->text : "")); }
H(set_input) {
    uint32_t p = uint32_t(c.x[0]);
    w64(p + off.input_text, c.x[1]);
    Comp& k = comp_of(p);
    if (k.aux[0]) if (ui::Draw* d = draw_of(k.aux[0])) d->text = str(c.x[1]);
    if (k.aux[2]) if (ui::Draw* d = draw_of(k.aux[2])) d->flags = (d->flags & ~1u) | uint32_t(!c.x[1] || !r32(c.x[1] + 16));
    menu->dirty = true;
}
H(get_input) { ret(c, r64(c.x[0] + off.input_text)); }
void set_word(Cpu& c, int kind_text, int kind_tmp, int kind_mesh, float v) {
    ui::Draw* d = draw_of(c.x[0]);
    if (!d) return;
    int i = d->kind == ui::kText ? kind_text : d->kind == ui::kTmp ? kind_tmp : kind_mesh;
    if (i >= 0) { d->w[i] = asu(v); menu->dirty = true; }
}
H(font_size_i) { set_word(c, 2, 4, 3, float(i32(c, 1))); }
H(font_size_f) { set_word(c, 2, 4, 3, gs(c, 0)); }
H(alignment) {
    ui::Draw* d = draw_of(c.x[0]);
    if (d && d->kind == ui::kText) d->w[1] = uint32_t(c.x[1]);
    if (d && d->kind == ui::kTmp) { d->w[2] = uint32_t(c.x[1]) & 0xFF; d->w[3] = uint32_t(c.x[1]) & 0xFF00; }
    menu->dirty = true;
}
void sprite(uint32_t target, uint64_t s) {
    Comp& k = comp_of(target);
    if (k.kind == kImage) w64(target + off.sprite, s);
    ui::Draw* d = draw_of(target);
    int res = s ? look(s).index : -1;
    if (s && look(s).type != kSpriteRef) { note("not a sprite", s); return; }
    if (!d || (d->res == res)) return;
    d->res = res;
    menu->dirty = true;
    trace("sprite", k.node, dec(res));
}
std::vector<std::pair<uint32_t, uint32_t>> renderer_sprites;  // SpriteRenderer -> sprite object
H(set_sprite) {
    sprite(uint32_t(c.x[0]), c.x[1]);
    if (comp_of(c.x[0]).kind != kImage) {
        for (auto& e : renderer_sprites) if (e.first == c.x[0]) { e.second = uint32_t(c.x[1]); return; }
        renderer_sprites.push_back({uint32_t(c.x[0]), uint32_t(c.x[1])});
    }
}
H(get_sprite) {
    Comp& k = comp_of(c.x[0]);
    if (k.kind == kImage) return ret(c, r64(c.x[0] + off.sprite));
    for (auto& e : renderer_sprites) if (e.first == c.x[0]) return ret(c, e.second);
    ui::Draw* d = draw_of(c.x[0]);
    if (d && d->res >= 0) for (const Ref& r : refs) if (r.type == kSpriteRef && r.index == d->res) return ret(c, r.ptr);
    ret(c, 0);
}
H(set_fill) { ui::Draw* d = draw_of(c.x[0]); w32(c.x[0] + off.fill, asu(gs(c, 0))); if (d) { d->w[3] = asu(gs(c, 0)); menu->dirty = true; } }
H(set_aspect) { ui::Draw* d = draw_of(c.x[0]); if (d) { d->flags = (d->flags & ~2u) | (b(c, 1) ? 2 : 0); menu->dirty = true; } }
H(set_flip) { ui::Draw* d = draw_of(c.x[0]); if (d) { d->flags = (d->flags & ~2u) | (b(c, 1) ? 2 : 0); menu->dirty = true; } }
H(get_order) { ui::Draw* d = draw_of(c.x[0]); ret(c, d ? uint64_t(uint32_t(d->order)) : 0); }
H(set_order) { ui::Draw* d = draw_of(c.x[0]); if (d) { d->order = i32(c, 1); menu->dirty = true; } }
H(set_alpha_) { nd(c).tint = 0xFFFFFF00u | uint32_t(f2i(std::min(1.0f, std::max(0.0f, gs(c, 0))) * 255 + 0.5f)); menu->dirty = true; }
H(cross_fade) { tween(node_of(c.x[0]), kFade, gs(c, 0), 0, 0, gs(c, 1)); }
H(raycast_target) { Comp& k = comp_of(c.x[0]); k.flags = (k.flags & ~kRaycast) | (b(c, 1) ? uint32_t(kRaycast) : 0u); }
H(canvas_renderer) {
    int n = node_of(c.x[0]);
    if (const Comp* k = find_kind(n, kCanvasRenderer)) return ret(c, k->ptr);
    fault(c.x[0]);
}
H(set_interactable) { w8(c.x[0] + off.interactable, b(c, 1)); }
H(get_interactable) { ret(c, r8(c.x[0] + off.interactable)); }
uint32_t click_event(const Comp& k) {  // the survival mode gives its cards a new event before every choice
    const uint32_t own = r32(k.ptr + off.button_event);
    return guest(own) && r32(own + 16) == 1 ? own : k.aux[0];
}
H(new_click_event) { w32(c.x[0] + 16, 1); }  // marks the events made by the game itself (this is m_Calls, a pointer otherwise)
H(button_event) {  // Button.get_onClick: one event object per button
    ret(c, click_event(comp_of(c.x[0])));
}
H(selectable_image) { for (int i : objs[node_of(c.x[0])].comps) if (comps[i].kind == kImage) return ret(c, comps[i].ptr); ret(c, 0); }
H(add_listener) { listeners.push_back({uint32_t(c.x[0]), uint32_t(c.x[1])}); }
H(clear_listeners) { listeners.erase(std::remove_if(listeners.begin(), listeners.end(), [&](const Listener& l) { return l.event == c.x[0]; }), listeners.end()); }
H(toggle_set) {
    uint32_t p = uint32_t(c.x[0]);
    bool on = b(c, 1), was = r8(p + off.toggle_on);
    w8(p + off.toggle_on, on);
    Comp& k = comp_of(p);
    if (k.aux[0]) menu->nodes[node_of(k.aux[0])].tint = on ? 0xFFFFFFFFu : 0xFFFFFF00u;
    menu->dirty = true;
    if (was != on) persist(p, 14, on);
}
H(toggle_get) { ret(c, r8(c.x[0] + off.toggle_on)); }
H(dropdown_set) { set_dropdown(uint32_t(c.x[0]), i32(c, 1)); }
H(dropdown_get) { ret(c, r32(c.x[0] + off.dropdown_value)); }
H(dropdown_clear) { Comp& k = comp_of(c.x[0]); k.options.clear(); w32(c.x[0] + off.dropdown_value, 0); caption(k); }
H(dropdown_add) {
    Comp& k = comp_of(c.x[0]);
    uint64_t l = c.x[1], a = r64(l + 16);
    for (uint32_t i = 0; i < r32(l + 24); ++i) k.options.push_back(str(r64(a + 32 + 8 * i)));
    caption(k);
}
H(bar_set) { set_bar(uint32_t(c.x[0]), gs(c, 0), true); }
H(bar_get) { retf(c, asf(r32(c.x[0] + off.bar_value))); }
H(scroll_set) {
    int content, i = look(c.x[0]).index;
    float lo, hi, v = gs(c, 0);
    if (!scroll_range(comp_of(c.x[0]), content, lo, hi, 1)) return;
    set_local(content, menu->nodes[content].x, hi + (lo - hi) * (1 - v));
    scroll_changed(i);
}
H(scroll_get) {
    int content;
    float lo, hi;
    if (!scroll_range(comp_of(c.x[0]), content, lo, hi, 1)) return retf(c, 1);
    retf(c, 1 - (menu->nodes[content].y - hi) / (lo - hi));
}

// sound
void play(uint64_t clip, float volume) {
    Ref r = look(clip);
    if (r.type != kClipRef) return;
    voices.push_back({r.index, volume});
    trace("sound", -1, dec(r.index));
}
H(one_shot) { play(c.x[1], asf(comp_of(c.x[0]).aux[1])); }
H(one_shot_v) { play(c.x[1], asf(comp_of(c.x[0]).aux[1]) * gs(c, 0)); }
H(audio_play) { Comp& k = comp_of(c.x[0]); play(k.aux[0], asf(k.aux[1])); }
H(audio_clip) { comp_of(c.x[0]).aux[0] = uint32_t(c.x[1]); }
H(audio_volume) { comp_of(c.x[0]).aux[1] = asu(gs(c, 0)); }
H(audio_get_volume) { retf(c, asf(comp_of(c.x[0]).aux[1])); }

// prefs
std::string key(Cpu& c) { return str(c.x[0]); }
H(pref_int) { Pref* p = find_pref(key(c)); ret(c, p && p->type == 0 ? p->value : 0); }
H(pref_int_d) { Pref* p = find_pref(key(c)); ret(c, p && p->type == 0 ? p->value : uint32_t(c.x[1])); }
H(pref_float) { Pref* p = find_pref(key(c)); if (p && p->type == 1) retf(c, asf(p->value)); }  // the default already sits in s0
H(pref_float_0) { Pref* p = find_pref(key(c)); retf(c, p && p->type == 1 ? asf(p->value) : 0); }
H(pref_str) { Pref* p = find_pref(key(c)); ret(c, str(p && p->type == 2 ? p->text : "")); }
H(pref_str_d) { Pref* p = find_pref(key(c)); ret(c, p && p->type == 2 ? str(p->text) : c.x[1]); }
H(pref_set_int) { set_pref(key(c), 0, uint32_t(c.x[1])); }
H(pref_set_float) { set_pref(key(c), 1, asu(gs(c, 0))); }
H(pref_set_str) { set_pref(key(c), 2, 0, str(c.x[1])); }
H(pref_has) { ret(c, find_pref(key(c)) != nullptr); }
H(pref_delete) { std::string k = key(c); prefs.erase(std::remove_if(prefs.begin(), prefs.end(), [&](const Pref& p) { return p.key == k; }), prefs.end()); prefs_dirty = true; }
H(es3_load_int) { Pref* p = find_pref("es3:" + key(c)); ret(c, p ? p->value : uint32_t(c.x[1])); }
H(es3_save_int) { set_pref("es3:" + key(c), 0, uint32_t(c.x[1])); }
// objects: "class\n" followed by one line per element; values in hex, strings as they are with \ and newline escaped
std::string freeze(uint64_t p) {
    uint32_t k = r32(p), shape = r32(k + 0x1C);
    std::string name = class_name(k), s = name + "\n";
    if (name == "System.String") return s + str(p);
    bool list = name.compare(0, 5, "List<") == 0;
    if ((!list && name.compare(name.size() - 2, 2, "[]")) || (shape && name != "string[]" && name != "List<string>")) return "";
    uint64_t a = list ? r64(p + 16) : p;
    uint32_t n = r32(p + 24), z = r32(k + kClassSize);
    for (uint32_t i = 0; i < n; ++i) {
        if (shape) {
            for (char c : str(r64(a + 32 + 8 * i))) s += c == '\n' ? "\\n" : c == '\\' ? "\\\\" : std::string(1, c);
        } else for (uint32_t b = 0; b < z; ++b) { uint8_t v = r8(a + 32 + i * z + b); s += "0123456789abcdef"[v >> 4]; s += "0123456789abcdef"[v & 15]; }
        s += '\n';
    }
    return s;
}
uint32_t thaw(const std::string& s) {
    size_t e = s.find('\n');
    if (e == std::string::npos) return 0;
    std::string name = s.substr(0, e);
    if (name == "System.String") return str(s.substr(e + 1));
    uint32_t k = klass(name.c_str());
    if (!k) return 0;
    std::vector<std::string> v;
    for (size_t i = e + 1, j; i < s.size(); i = j + 1) { j = s.find('\n', i); if (j == std::string::npos) return 0; v.push_back(s.substr(i, j - i)); }
    bool list = name.compare(0, 5, "List<") == 0;
    uint32_t shape = r32(k + 0x1C), z = r32(k + kClassSize), n = uint32_t(v.size()), a = array(list ? r32(k + kClassArray) : k, n), p = a;
    for (uint32_t i = 0; i < n; ++i) {
        if (shape) {
            std::string t;
            for (size_t c = 0; c < v[i].size(); ++c) if (v[i][c] == '\\' && c + 1 < v[i].size()) t += v[i][++c] == 'n' ? '\n' : '\\'; else t += v[i][c];
            w64(a + 32 + 8 * i, str(t));
            continue;
        }
        auto nibble = [](char c) { return c <= '9' ? c - '0' : c - 'a' + 10; };
        for (uint32_t b = 0; b < z && 2 * b + 1 < v[i].size(); ++b) w8(a + 32 + i * z + b, uint8_t(nibble(v[i][2 * b]) << 4 | nibble(v[i][2 * b + 1])));
    }
    if (list) { p = object(k, 0x28); w64(p + 16, a); w32(p + 24, n); }
    return p;
}
H(es3_load_obj) { Pref* p = find_pref("es3:" + key(c)); uint32_t q = p && p->type == 2 ? thaw(p->text) : 0; ret(c, q ? q : c.x[1]); }
H(es3_save_obj) {
    std::string s = c.x[1] ? freeze(c.x[1]) : "";
    if (s.empty()) note(("ES3 object not stored " + str(c.x[0]) + " " + (c.x[1] ? class_name(r32(c.x[1])) : "null")).c_str(), c.x[1]);
    else set_pref("es3:" + key(c), 2, 0, s);
}
H(get_files) { static uint32_t k = klass("string[]"); ret(c, array(k, 0)); }
H(es3_exists) { ret(c, find_pref("es3:" + key(c)) != nullptr); }

// time, application, input
H(time) { retf(c, float(clock_)); }
H(delta_time) { retf(c, delta); }
H(set_fixed) { fixed_delta = std::max(0.001f, gs(c, 0)); }
H(get_fixed) { retf(c, fixed_delta); }
H(one_f) { retf(c, 1); }
H(frame_count) { ret(c, frame); }
template <int N> H(number) { ret(c, N); }
H(sys_language) { ret(c, language); }
H(app_version) { ret(c, str("4.0.7")); }
H(app_name) { ret(c, str("Supreme Duelist Stickman")); }
H(app_id) { ret(c, str("com.Neurononfire.SupremeDuelist")); }
H(reachable) { ret(c, 2); }  // coins and experience are only paid to a connected player
H(app_company) { ret(c, str("Neron's Brother")); }
H(app_unity) { ret(c, str("2022.3.62f3")); }
H(app_data) { ret(c, str("game:")); }
H(safe_area) { ss(c, 0, 0); ss(c, 1, 0); ss(c, 2, 1280); ss(c, 3, 720); }
H(range_i) { int lo = i32(c, 0), hi = i32(c, 1); ret(c, uint32_t((fixed_random && !menu->live) || hi <= lo ? lo : lo + int(roll() % uint32_t(hi - lo)))); }
H(range_f) { float lo = gs(c, 0), hi = gs(c, 1); retf(c, fixed_random && !menu->live ? lo : lo + (hi - lo) * float(int(roll() >> 8)) / 16777216.0f); }
H(load_level) { next_scene = "level"; }
H(load_level_i) { next_scene = "level" + dec(i32(c, 0)); trace("scene", -1, next_scene); }
H(load_level_s) { next_scene = str(c.x[0]); trace("scene", -1, next_scene); }
H(log) { if (report && c.x[0]) { static uint32_t s = klass("System.String"); if (r32(c.x[0]) == s) report(("log " + str(c.x[0])).c_str()); } }
H(log_ex) { if (report && c.x[1]) note("log exception", r64(c.x[1])); }
H(touch_count) { ret(c, finger.phase >= 0); }
H(get_touch) { for (int i = 0; i < 9; ++i) w64(c.x[8] + 8 * uint32_t(i), 0); }
H(touch_phase) { ret(c, finger.phase >= 0 ? uint32_t(finger.phase) : 4); }
H(touch_position) { ss(c, 0, finger.x); ss(c, 1, 720 - finger.y); }
H(screen_to_world) { float x = gs(c, 0), y = gs(c, 1); ret3(c, (x - 640) / 72, (y - 360) / 72, 0); }
H(main_camera) { static uint32_t k = klass("UnityEngine.Camera"); for (const Comp& i : comps) if (i.klass == k && i.node >= 0) return ret(c, i.ptr); ret(c, 0); }

bool in_collider(const Comp& k, float px, float py) {
    float u, v;
    if (!inverse(menu->world(k.node), px, py, u, v)) return false;
    float w = asf(k.aux[2]) / 2, t = asf(k.aux[3]) / 2;
    return std::fabs(u - asf(k.aux[0])) <= w && std::fabs(v - asf(k.aux[1])) <= t;
}
const Comp* collider_at(float px, float py) {
    if (menu->live) return nullptr;
    const Comp* best = nullptr;
    for (const Comp& k : comps)
        if (k.kind == kCollider && k.flags & kEnabled && k.node >= 0 && menu->visible(k.node) && !overlay(k.node) && in_collider(k, px, py)) best = &k;
    return best;
}
H(overlap) { const Comp* k = collider_at(gs(c, 0) * 72 + 640, 360 - gs(c, 1) * 72); ret(c, k ? k->ptr : 0); }

// loaders of the original's Addressables
uint32_t addressed(uint32_t kind, int i) {
    const Table& t = tables[kAddr];
    for (uint32_t r = 0; r < t.rows; ++r) if (t[r][0] == kind && int(t[r][1]) == i) return t[r][2];
    return 0;
}
void load_sprite(Cpu& c, uint32_t kind) {
    uint32_t s = addressed(kind, i32(c, 1));
    uint64_t self = c.x[0], list = r64(self + 32);
    if (!s) return;
    if (alive(c.x[2])) sprite(uint32_t(c.x[2]), s);
    if (alive(c.x[3])) sprite(uint32_t(c.x[3]), s);
    if (list && uint32_t(c.x[1]) < r32(list + 24)) w64(list + 32 + 8 * uint32_t(c.x[1]), s);
}
H(load_weapon) { load_sprite(c, 0); }
H(load_skin) { load_sprite(c, 1); }
H(load_map) {
    uint64_t self = c.x[0];
    int i = i32(c, 1), t = i32(c, 2);
    uint32_t s = addressed(2 + uint32_t(std::min(t, 3)), i);
    uint32_t game = r32(off.game), mm = r32(off.menu);
    bool survival = game && r8(game + off.survival);
    call(off.arrows, {mm, uint64_t(!survival)});
    if (int(r32(self + 72)) != i || int(r32(self + 76)) != t) {
        w32(self + 72, uint32_t(i)); w32(self + 76, uint32_t(t));
        if (s) {  // what the original does when the asset arrives
            uint64_t window = r64(self + 64);
            sprite(uint32_t(window), s);
            if (ui::Draw* d = draw_of(window)) { d->color = ~0u; menu->dirty = true; }
            w8(self + 80, 1);
        }
    }
}
H(load_music) {
    int i = i32(c, 1);
    if (int(r32(c.x[0] + 48)) == i || i < 0 || i >= int(r32(r64(c.x[0] + 32) + 24))) return;
    w32(c.x[0] + 48, uint32_t(i));
    music_clip = int(addressed(6, i));
    trace("music", -1, dec(i));
}
H(image_loader) {
    uint64_t self = c.x[0];
    const Table& t = tables[kAddr];
    for (uint32_t r = 0; r < t.rows; ++r)
        if (t[r][0] == 7 && (t[r][1] == self || t[r][1] == source_of(uint32_t(self)))) {
            if (uint64_t image = r64(self + 40); alive(image)) {
                sprite(uint32_t(image), t[r][2]);
                Cpu on = c;
                on.x[0] = image; on.x[1] = 1;
                enable(on);
            }
            w8(self + 32, 1); w8(self + 33, 0);
        }
}

// strings
H(concat2) { ret(c, str(str(c.x[0]) + str(c.x[1]))); }
H(concat3) { ret(c, str(str(c.x[0]) + str(c.x[1]) + str(c.x[2]))); }
H(concat4) { ret(c, str(str(c.x[0]) + str(c.x[1]) + str(c.x[2]) + str(c.x[3]))); }
H(concat_n) { std::string s; for (uint32_t i = 0; i < r32(c.x[0] + 24); ++i) s += str(r64(c.x[0] + 32 + 8 * i)); ret(c, str(s)); }
bool same(uint64_t a, uint64_t b) {
    if (a == b) return true;
    if (!a || !b) return false;
    uint32_t n = r32(a + 16);
    if (n != r32(b + 16)) return false;
    for (uint32_t i = 0; i < n; ++i) if (r16(a + 20 + 2 * i) != r16(b + 20 + 2 * i)) return false;
    return true;
}
H(str_eq) { ret(c, same(c.x[0], c.x[1])); }
H(str_ne) { ret(c, !same(c.x[0], c.x[1])); }
H(str_empty) { ret(c, !c.x[0] || !r32(c.x[0] + 16)); }
H(str_char) { if (uint32_t(c.x[1]) >= r32(c.x[0] + 16)) unreachable(c.x[30]); ret(c, r16(c.x[0] + 20 + 2 * uint32_t(c.x[1]))); }
H(str_contains) { ret(c, str(c.x[0]).find(str(c.x[1])) != std::string::npos); }
uint32_t slice(uint64_t s, uint32_t from, uint32_t n) {
    static uint32_t k = klass("System.String");
    uint32_t len = r32(s + 16);
    if (from > len || n > len - from) unreachable(cpu.x[30]);
    uint32_t p = object(k, 0x18 + 2 * n);
    w32(p + 16, n);
    for (uint32_t i = 0; i < n; ++i) w16(p + 20 + 2 * i, r16(s + 20 + 2 * (from + i)));
    return p;
}
H(str_sub) { ret(c, slice(c.x[0], uint32_t(c.x[1]), r32(c.x[0] + 16) - std::min(uint32_t(c.x[1]), r32(c.x[0] + 16)))); }
H(str_sub_n) { ret(c, slice(c.x[0], uint32_t(c.x[1]), uint32_t(c.x[2]))); }
H(str_replace) {
    std::string s = str(c.x[0]), a = str(c.x[1]), r = str(c.x[2]);
    if (!a.empty()) for (size_t p = 0; (p = s.find(a, p)) != std::string::npos; p += r.size()) s.replace(p, a.size(), r);
    ret(c, str(s));
}
H(str_insert) { uint32_t n = r32(c.x[0] + 16), at = uint32_t(c.x[1]); uint32_t l = slice(c.x[0], 0, at); ret(c, str(str(l) + str(c.x[2]) + str(slice(c.x[0], at, n - at)))); }
H(str_remove) { uint32_t n = r32(c.x[0] + 16), at = uint32_t(c.x[1]), k = uint32_t(c.x[2]); if (at > n || k > n - at) unreachable(c.x[30]); ret(c, str(str(slice(c.x[0], 0, at)) + str(slice(c.x[0], at + k, n - at - k)))); }
H(str_last) { int r = -1; for (uint32_t i = 0; i < r32(c.x[0] + 16); ++i) if (r16(c.x[0] + 20 + 2 * i) == uint16_t(c.x[1])) r = int(i); ret(c, uint32_t(r)); }
H(str_upper) { std::string s = str(c.x[0]); for (char& q : s) if (q >= 'a' && q <= 'z') q = char(q - 32); ret(c, str(s)); }
H(str_lower) { std::string s = str(c.x[0]); for (char& q : s) if (q >= 'A' && q <= 'Z') q = char(q + 32); ret(c, str(s)); }
H(str_trim) { std::string s = str(c.x[0]); while (!s.empty() && s.back() <= ' ') s.pop_back(); size_t i = 0; while (i < s.size() && s[i] <= ' ') ++i; ret(c, str(s.substr(i))); }
H(str_split_none) { ret(c, 0); }
std::string boxed(uint64_t p, const std::string& f) {
    if (!p) return "";
    std::string k = class_name(r32(p));
    if (k == "System.String") return str(p);
    if (k == "System.Int32") return f.empty() ? dec(int32_t(r32(p + 16))) : format(double(int32_t(r32(p + 16))), f);
    if (k == "System.Single") return f.empty() ? general(asf(r32(p + 16))) : format(asf(r32(p + 16)), f);
    if (k == "System.Boolean") return r8(p + 16) ? "True" : "False";
    return k;
}
std::string compose(const std::string& f, const uint64_t* a, int n) {
    std::string s;
    for (size_t i = 0; i < f.size(); ++i) {
        if (f[i] == '{' && i + 1 < f.size() && f[i + 1] != '{') {
            size_t e = f.find('}', i), k = f.find(':', i);
            if (e == std::string::npos) break;
            int at = std::atoi(f.c_str() + i + 1);
            if (at < n) s += boxed(a[at], k < e ? f.substr(k + 1, e - k - 1) : "");
            i = e;
        } else { s += f[i]; if ((f[i] == '{' || f[i] == '}') && i + 1 < f.size() && f[i + 1] == f[i]) ++i; }
    }
    return s;
}
template <int N> H(str_format) { ret(c, str(compose(str(c.x[0]), &c.x[1], N))); }
H(str_format_n) {
    std::vector<uint64_t> a;
    for (uint32_t i = 0; i < r32(c.x[1] + 24); ++i) a.push_back(r64(c.x[1] + 32 + 8 * i));
    ret(c, str(compose(str(c.x[0]), a.data(), int(a.size()))));
}
H(int_str) { ret(c, str(dec(int32_t(r32(c.x[0]))))); }
H(int_str_f) { ret(c, str(format(double(int32_t(r32(c.x[0]))), c.x[1] ? str(c.x[1]) : "D"))); }
H(long_str) { ret(c, str(dec(int64_t(r64(c.x[0]))))); }
H(byte_str) { ret(c, str(dec(r8(c.x[0])))); }
H(float_str) { ret(c, str(general(asf(r32(c.x[0]))))); }
H(float_str_f) { ret(c, str(format(asf(r32(c.x[0])), str(c.x[1])))); }
// Videos in the place of the advertisements: only asked for by the buttons of the menu. In a fight the reward comes at once.
H(ad_coins) { w32(c.x[0] + constant("AdManager.coins"), uint32_t(c.x[1])); ad_wanted = uint32_t(c.x[0]); trace("ad", -1, dec(int32_t(c.x[1]))); }
H(ad_weapon) { w32(c.x[0] + constant("AdManager.weaponIndex"), uint32_t(c.x[1])); ad_wanted = uint32_t(c.x[0]); trace("ad weapon", -1, dec(int32_t(c.x[1]))); }
H(daily_core) { static uint32_t k = klass("NiobiumStudios.DailyRewards"); for (const Comp& i : comps) if (i.klass == k && i.node >= 0 && !hidden_prefab(i.node)) return ret(c, i.ptr); ret(c, 0); }
H(text_str) { ret(c, c.x[0]); }
H(object_str) {
    uint32_t p = uint32_t(c.x[0]);
    std::string k = class_name(r32(p));
    Ref r = look(p);
    int n = r.type == kNodeRef ? r.index : r.type == kCompRef ? comps[r.index].node : -1;
    ret(c, str(n >= 0 ? std::string(menu->nodes[n].name) + " (" + k + ")" : k));
}
H(object_hash) { ret(c, uint32_t(c.x[0]) >> 3); }
H(bool_str) { ret(c, str(r8(c.x[0]) ? "True" : "False")); }
H(char_str) { uint32_t p = str(" "); w16(p + 20, r16(c.x[0])); ret(c, p); }
bool number_of(const std::string& s, int64_t& v) {
    size_t i = 0;
    while (i < s.size() && s[i] == ' ') ++i;
    bool neg = i < s.size() && s[i] == '-';
    if (i < s.size() && (s[i] == '-' || s[i] == '+')) ++i;
    if (i == s.size()) return false;
    v = 0;
    for (; i < s.size(); ++i) { if (s[i] < '0' || s[i] > '9') return false; v = v * 10 + (s[i] - '0'); }
    if (neg) v = -v;
    return true;
}
H(parse_int) { int64_t v; if (!number_of(str(c.x[0]), v)) unreachable(c.x[30]); ret(c, uint32_t(v)); }
H(parse_long) { int64_t v; if (!number_of(str(c.x[0]), v)) unreachable(c.x[30]); ret(c, uint64_t(v)); }
H(try_int) { int64_t v = 0; bool ok = number_of(str(c.x[0]), v); w32(c.x[1], ok ? uint32_t(v) : 0); ret(c, ok); }
H(try_long) { int64_t v = 0; bool ok = number_of(str(c.x[0]), v); w64(c.x[1], ok ? uint64_t(v) : 0); ret(c, ok); }
H(file_stem) { std::string s = str(c.x[0]); size_t p = s.find_last_of("/\\"); if (p != std::string::npos) s = s.substr(p + 1); p = s.rfind('.'); ret(c, str(p == std::string::npos ? s : s.substr(0, p))); }

// dates: ticks of 100 ns, the top two bits are the kind
constexpr uint64_t kTicks = 0x3FFFFFFFFFFFFFFFull;
constexpr double kHour = 36000000000.0;
H(now) { ret(c, now_ticks + f2u64(clock_ * 1e7)); }
H(ticks) { ret(c, r64(c.x[0]) & kTicks); }
H(date_minus) { ret(c, (c.x[0] & kTicks) - (c.x[1] & kTicks)); }
H(add_hours) { ret(c, r64(c.x[0]) + uint64_t(f2i64(gd(c, 0) * kHour))); }
H(add_seconds) { ret(c, r64(c.x[0]) + uint64_t(f2i64(gd(c, 0) * 1e7))); }
template <int Unit, int Wrap> H(span_part) {
    int64_t t = int64_t(r64(c.x[0]));
    ret(c, uint32_t(int32_t(t / (int64_t(Unit) * 10000000) % Wrap)));
}
H(span3) { w64(c.x[0], uint64_t((int64_t(i32(c, 1)) * 3600 + int64_t(i32(c, 2)) * 60 + i32(c, 3)) * 10000000)); }
H(span4) { w64(c.x[0], uint64_t((int64_t(i32(c, 1)) * 86400 + int64_t(i32(c, 2)) * 3600 + int64_t(i32(c, 3)) * 60 + i32(c, 4)) * 10000000)); }
H(span_add) { ret(c, r64(c.x[0]) + c.x[1]); }
H(span_sub) { ret(c, r64(c.x[0]) - c.x[1]); }
H(span_hours) { sd(c, 0, i2d64(int64_t(r64(c.x[0]))) / kHour); }
H(span_seconds) { sd(c, 0, i2d64(int64_t(r64(c.x[0]))) / 1e7); }
void civil(uint64_t t, int& y, int& m, int& d) {
    int z = int(t / 864000000000ull) + 306, era = z / 146097, doe = z - era * 146097;
    int yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365, doy = doe - (365 * yoe + yoe / 4 - yoe / 100), mp = (5 * doy + 2) / 153;
    d = doy - (153 * mp + 2) / 5 + 1; m = mp < 10 ? mp + 3 : mp - 9; y = yoe + era * 400 + (m <= 2);
}
H(date_str) {
    uint64_t t = r64(c.x[0]) & kTicks;
    int y, m, d;
    civil(t, y, m, d);
    int s = int(t / 10000000ull % 86400);
    int v[6] = {y, m, d, s / 3600, s / 60 % 60, s % 60};
    std::string f = str(c.x[1]), o;
    const char* k = "yMdHms";
    for (size_t i = 0; i < f.size();) {
        const char* p = std::strchr(k, f[i] == 'h' ? 'H' : f[i]);
        size_t n = 1;
        while (i + n < f.size() && f[i + n] == f[i]) ++n;
        if (p && f[i]) { std::string q = dec(v[p - k]); while (q.size() < n) q = "0" + q; o += q; } else o += f.substr(i, n);
        i += n;
    }
    ret(c, str(o));
}
H(date_parse) {
    std::string s = str(c.x[0]), f = str(c.x[1]);
    int v[6] = {1, 1, 1, 0, 0, 0};
    const char* k = "yMdHms";
    bool first[6] = {true, true, true, true, true, true};
    for (size_t i = 0; i < f.size() && i < s.size(); ++i)
        if (const char* p = f[i] ? std::strchr(k, f[i] == 'h' ? 'H' : f[i]) : nullptr) {
            if (s[i] < '0' || s[i] > '9') unreachable(c.x[30]);
            int q = int(p - k);
            if (first[q]) { v[q] = 0; first[q] = false; }
            v[q] = v[q] * 10 + s[i] - '0';
        }
    int y = v[0] - (v[1] <= 2), era = y / 400, yoe = y - era * 400, doy = (153 * (v[1] + (v[1] > 2 ? -3 : 9)) + 2) / 5 + v[2] - 1;
    int64_t days = int64_t(era) * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 306;
    ret(c, uint64_t((days * 86400 + v[3] * 3600 + v[4] * 60 + v[5]) * 10000000));
}

// delegates, arrays, collections
H(delegate_ctor) { uint64_t d = c.x[0], m = c.x[2]; w64(d + 0x20, c.x[1]); w64(d + 0x28, m); w64(d + 0x10, r64(m)); w64(d + 0x18, kDelegateEntry); w64(d + 0x40, d); }
H(delegate_invoke) {
    uint64_t d = c.x[0];
    uint32_t m = r32(d + 0x28);
    if (r32(m + kMethodStatic)) for (int i = 0; i < 7; ++i) c.x[i] = c.x[i + 1];
    else c.x[0] = r64(d + 0x20);
    icall(c, r64(m));
}
H(combine) { ret(c, c.x[1] ? c.x[1] : c.x[0]); }
H(array_clear) {
    uint32_t e = r32(r32(c.x[0]) + kClassSize), n = uint32_t(c.x[2]) * e, a = uint32_t(c.x[0]) + 32 + uint32_t(c.x[1]) * e;
    for (uint32_t i = 0; i < n; ++i) w8(a + i, 0);
}
struct List {
    uint64_t p; uint32_t k, size, kind;
    explicit List(uint64_t q) : p(q), k(r32(q)), size(r32(k + kClassSize)), kind(r32(k + kClassKind)) {}
    uint32_t count() const { return r32(p + 24); }
    uint64_t items() const { return r64(p + 16); }
    uint64_t get(uint32_t i) const { uint64_t a = items() + 32 + uint64_t(i) * size; return size == 8 ? r64(a) : size == 4 ? r32(a) : size == 2 ? r16(a) : r8(a); }
    void put(uint32_t i, uint64_t v) { uint64_t a = items() + 32 + uint64_t(i) * size; if (size == 8) w64(a, v); else if (size == 4) w32(a, uint32_t(v)); else if (size == 2) w16(a, uint16_t(v)); else w8(a, uint8_t(v)); }
    void set_count(uint32_t n) { w32(p + 24, n); w32(p + 28, r32(p + 28) + 1); }
    void reserve(uint32_t n) {
        uint32_t cap = items() ? r32(items() + 24) : 0;
        if (n <= cap) return;
        uint32_t a = array(r32(k + kClassArray), std::max(4u, 2 * n));
        for (uint32_t i = 0; i < count() * size; ++i) w8(a + 32 + i, r8(items() + 32 + i));
        w64(p + 16, a);
    }
    void add(uint64_t v) { uint32_t n = count(); reserve(n + 1); put(n, v); set_count(n + 1); }
    int index(uint64_t v) const { for (uint32_t i = 0; i < count(); ++i) if (get(i) == v || (kind == kKindString && same(get(i), v))) return int(i); return -1; }
    void remove(uint32_t i) { for (uint32_t j = i + 1; j < count(); ++j) put(j - 1, get(j)); set_count(count() - 1); }
};
uint64_t value(Cpu& c, const List& l, int i) { return l.kind == kKindFloat ? asu(gs(c, 0)) : l.size == 8 ? c.x[i] : l.size == 4 ? uint32_t(c.x[i]) : c.x[i] & 255; }
H(list_ctor) { List l(c.x[0]); w64(l.p + 16, array(r32(l.k + kClassArray), 0)); w32(l.p + 24, 0); }
H(list_ctor_from) {
    List l(c.x[0]);
    uint64_t s = c.x[1];
    w64(l.p + 16, array(r32(l.k + kClassArray), 0));
    w32(l.p + 24, 0);
    bool list = r32(r32(s) + 0x1C) == 2;
    uint64_t a = list ? r64(s + 16) : s;
    uint32_t n = r32(s + 24);
    for (uint32_t i = 0; i < n; ++i) l.add(r64(a + 32 + 8 * i));
}
H(list_add) { List l(c.x[0]); l.add(value(c, l, 1)); }
H(list_count) { ret(c, r32(c.x[0] + 24)); }
H(list_get) { List l(c.x[0]); if (uint32_t(c.x[1]) >= l.count()) unreachable(c.x[30]); uint64_t v = l.get(uint32_t(c.x[1])); if (l.kind == kKindFloat) retf(c, asf(uint32_t(v))); else ret(c, v); }
H(list_contains) { List l(c.x[0]); ret(c, l.index(value(c, l, 1)) >= 0); }
H(list_remove) { List l(c.x[0]); int i = l.index(value(c, l, 1)); if (i >= 0) l.remove(uint32_t(i)); ret(c, i >= 0); }
H(list_remove_at) { List l(c.x[0]); if (uint32_t(c.x[1]) >= l.count()) unreachable(c.x[30]); l.remove(uint32_t(c.x[1])); }
H(list_clear) { List(c.x[0]).set_count(0); }
H(list_enum) { uint64_t o = c.x[8]; w64(o, c.x[0]); w32(o + 8, 0); w32(o + 12, r32(c.x[0] + 28)); w64(o + 16, 0); }
H(enum_next) {
    uint64_t e = c.x[0];
    List l(r64(e));
    uint32_t i = r32(e + 8);
    if (i >= l.count()) { w64(e + 16, 0); return ret(c, 0); }
    uint64_t v = l.get(i);
    if (l.size == 8) w64(e + 16, v); else w32(e + 16, uint32_t(v));
    w32(e + 8, i + 1);
    ret(c, 1);
}
// Array.Sort of the original's class library. It is not stable, so equal items only land where the original puts them if
// every step is the same.
struct Sorter {
    List& l;
    uint32_t method;
    uint64_t target;
    bool is_static;

    int compare(uint64_t a, uint64_t b) { return int(uint32_t(is_static ? call(r32(method), {a, b}) : call(r32(method), {target, a, b}))); }
    void swap(int a, int b) { uint64_t v = l.get(uint32_t(a)); l.put(uint32_t(a), l.get(uint32_t(b))); l.put(uint32_t(b), v); }
    void order(int a, int b) { if (a != b && compare(l.get(uint32_t(a)), l.get(uint32_t(b))) > 0) swap(a, b); }
    void insertion(int lo, int hi) {
        for (int i = lo; i < hi; ++i) {
            uint64_t v = l.get(uint32_t(i + 1));
            int j = i;
            for (; j >= lo && compare(v, l.get(uint32_t(j))) < 0; --j) l.put(uint32_t(j + 1), l.get(uint32_t(j)));
            l.put(uint32_t(j + 1), v);
        }
    }
    void sift(int i, int n, int lo) {
        uint64_t v = l.get(uint32_t(lo + i - 1));
        while (i <= n / 2) {
            int k = 2 * i;
            if (k < n && compare(l.get(uint32_t(lo + k - 1)), l.get(uint32_t(lo + k))) < 0) ++k;
            if (compare(v, l.get(uint32_t(lo + k - 1))) >= 0) break;
            l.put(uint32_t(lo + i - 1), l.get(uint32_t(lo + k - 1)));
            i = k;
        }
        l.put(uint32_t(lo + i - 1), v);
    }
    void heap(int lo, int hi) {
        int n = hi - lo + 1;
        for (int i = n / 2; i >= 1; --i) sift(i, n, lo);
        for (int i = n; i > 1; --i) { swap(lo, lo + i - 1); sift(1, i - 1, lo); }
    }
    int partition(int lo, int hi) {
        int mid = lo + (hi - lo) / 2;
        order(lo, mid); order(lo, hi); order(mid, hi);
        uint64_t pivot = l.get(uint32_t(mid));
        swap(mid, hi - 1);
        int a = lo, b = hi - 1;
        while (a < b) {
            while (compare(l.get(uint32_t(++a)), pivot) < 0) if (a >= hi) unreachable(0);  // inconsistent comparison
            while (compare(pivot, l.get(uint32_t(--b))) < 0) if (b <= lo) unreachable(0);
            if (a >= b) break;
            swap(a, b);
        }
        swap(a, hi - 1);
        return a;
    }
    void run(int lo, int hi, int depth) {
        while (hi > lo) {
            int n = hi - lo + 1;
            if (n == 2) return order(lo, hi);
            if (n == 3) { order(lo, hi - 1); order(lo, hi); return order(hi - 1, hi); }
            if (n <= 16) return insertion(lo, hi);
            if (!depth--) return heap(lo, hi);
            int p = partition(lo, hi);
            run(p + 1, hi, depth);
            hi = p - 1;
        }
    }
};
H(list_sort) {
    List l(c.x[0]);
    uint64_t d = c.x[1];
    uint32_t m = r32(d + 0x28), n = l.count();
    int depth = 0;
    for (uint32_t k = n; k; k >>= 1) depth += 2;
    if (n > 1) Sorter{l, m, r64(d + 0x20), bool(r32(m + kMethodStatic))}.run(0, int(n) - 1, depth);
}
uint32_t make_list(uint32_t k, const std::vector<uint64_t>& v) {
    uint32_t p = object(k, 0x28);
    List l(p);
    w64(p + 16, array(r32(k + kClassArray), uint32_t(v.size())));
    for (uint32_t i = 0; i < v.size(); ++i) l.put(i, v[i]);
    w32(p + 24, uint32_t(v.size()));
    return p;
}
H(cast) {  // IEnumerable.Cast<Transform>(transform)
    std::vector<uint64_t> v;
    for (int k : objs[node_of(c.x[0])].kids) v.push_back(objs[k].tr);
    static uint32_t k = klass("List<Transform>");
    ret(c, make_list(k, v));
}
H(to_list) { List l(c.x[0]); std::vector<uint64_t> v; for (uint32_t i = 0; i < l.count(); ++i) v.push_back(l.get(i)); ret(c, make_list(l.k, v)); }

// runtime
H(rt_new) { uint32_t k = uint32_t(c.x[0]); ret(c, object(k, std::max(0x60u, r32(k + kClassSize)))); }
H(rt_new_array) { ret(c, array(uint32_t(c.x[0]), uint32_t(c.x[1]))); }
H(rt_box) {
    uint32_t k = uint32_t(c.x[0]), n = r32(k + kClassSize), p = object(k, 16 + std::max(8u, n));
    for (uint32_t i = 0; i < n; ++i) w8(p + 16 + i, r8(c.x[1] + i));
    ret(c, p);
}
H(rt_isinst) { static uint32_t type = klass("System.Type"); if (c.x[0] && c.x[1] != type && c.x[1] && !is_a(r32(c.x[0]), uint32_t(c.x[1]))) ret(c, 0); }
H(rt_interface) {  // (object, interface class, slot) -> vtable entry
    uint32_t k = r32(c.x[0]), n = r16(k + 0x12E);
    uint64_t o = r64(k + 0xB0);
    for (uint32_t i = 0; i < n; ++i)
        if (r64(o + 16 * i) == c.x[1]) return ret(c, k + 0x138 + 16 * (r32(o + 16 * i + 8) + uint32_t(c.x[2])));
    unreachable(c.x[30]);
}
H(rt_memcpy) { uint64_t d = c.x[0], s = c.x[1], n = c.x[2]; for (uint64_t i = 0; i < n; ++i) w8(d + i, r8(s + i)); }
H(rt_memmove) { uint64_t d = c.x[0], s = c.x[1], n = c.x[2]; if (d <= s) rt_memcpy(c); else while (n--) w8(d + n, r8(s + n)); }
H(rt_memset) { for (uint64_t i = 0; i < c.x[2]; ++i) w8(c.x[0] + i, uint8_t(c.x[1])); }
H(rt_fmodf) { float a = gs(c, 0), m = gs(c, 1); if (m == 0) return retf(c, 0); float q = float(f2i(a / m)); retf(c, a - q * m); }
H(rt_throw) { unreachable(c.x[30]); }

// tweens
uint32_t handle(const Tween& t) { return t.handle; }
template <int W> H(lt_axis) { int n = node_of(c.x[0]); float v = gs(c, 0), t = gs(c, 1); ret(c, handle(tween(n, W, v, 0, 0, t))); }
H(lt_scale) { int n = node_of(c.x[0]); ret(c, handle(tween(n, kScale, gs(c, 0), gs(c, 1), gs(c, 2), gs(c, 3)))); }
H(lt_delayed) { uint32_t d = uint32_t(c.x[0]); Tween& t = tween(-1, kWait, 0, 0, 0, gs(c, 0)); t.done = d; ret(c, t.handle); }
void stop(int n) { for (Tween& t : tweens) if (t.node == n) t.dead = true; }
H(lt_cancel) { stop(node_of(c.x[0])); }
template <int E> H(lt_ease) { if (Tween* t = find_tween(c.x[0])) t->ease = E; }
H(lt_delay) { if (Tween* t = find_tween(c.x[0])) t->delay = gs(c, 0); }
H(lt_done) { if (Tween* t = find_tween(c.x[0])) t->done = uint32_t(c.x[1]); }
H(lt_pingpong) { if (Tween* t = find_tween(c.x[0])) { t->yoyo = true; t->loop = -1; } }
H(lt_pingpong_n) { if (Tween* t = find_tween(c.x[0])) { t->yoyo = true; int n = i32(c, 1); t->loop = n < 0 ? -1 : 2 * n; } }
Tween& dot(int n, int w, float x, float y, float z, float t) { Tween& q = tween(n, w, x, y, z, t); q.ease = kOutQuad; return q; }
H(do_scale3) { int n = node_of(c.x[0]); ret(c, dot(n, kScale, gs(c, 0), gs(c, 1), gs(c, 2), gs(c, 3)).handle); }
H(do_scale) { int n = node_of(c.x[0]); float v = gs(c, 0); ret(c, dot(n, kScale, v, v, v, gs(c, 1)).handle); }
H(do_move_y) { int n = node_of(c.x[0]); ret(c, dot(n, kMoveY, gs(c, 0), 0, 0, gs(c, 1)).handle); }
H(do_anchor) { int n = node_of(c.x[0]); ret(c, dot(n, kAnchor, gs(c, 0), gs(c, 1), 0, gs(c, 2)).handle); }
H(do_fade) { int n = node_of(c.x[0]); ret(c, dot(n, kAlpha, gs(c, 0), 0, 0, gs(c, 1)).handle); }
H(do_shake) { int n = node_of(c.x[0]); float t = gs(c, 0), s = gs(c, 1); ret(c, dot(n, kShake, s, float(i32(c, 1)), 0, t).handle); }
H(do_shake_rot) { ret(c, dot(-1, kWait, 0, 0, 0, gs(c, 0)).handle); }
H(do_kill) { stop(node_of(c.x[0])); ret(c, 1); }
H(tween_kill) {
    if (Tween* t = find_tween(c.x[0])) t->dead = true;
    for (Tween& t : tweens) if (c.x[0] && t.sequence == c.x[0]) t.dead = true;
}
H(do_ease) {
    static const uint8_t map[] = {kOutQuad, kLinear, kInSine, kOutSine, kInOutSine, kInQuad, kOutQuad, kInOutQuad, kInCubic, kOutCubic, kInOutCubic,
                                  kInCubic, kOutCubic, kInOutCubic, kInCubic, kOutCubic, kInOutCubic, kInCubic, kOutCubic, kInOutCubic,
                                  kInQuad, kOutCirc, kInOutSine, kInElastic, kOutElastic, kOutElastic, kInBack, kOutBack, kInOutBack,
                                  kInQuad, kOutBounce, kOutBounce};
    if (Tween* t = find_tween(c.x[0])) t->ease = map[std::min(31u, uint32_t(c.x[1]))];
}
H(do_loops) { if (Tween* t = find_tween(c.x[0])) { t->loop = i32(c, 1); t->yoyo = uint32_t(c.x[2]) == 1; } }
H(do_done) {
    if (Tween* t = find_tween(c.x[0])) { t->done = uint32_t(c.x[1]); return; }
    for (Sequence& s : sequences) if (s.handle == c.x[0]) {
        uint64_t keep = c.x[0];
        Tween& t = tween(-1, kWait, 0, 0, 0, 0);
        t.delay = s.cursor; t.t0 = s.t0; t.real = s.real; t.done = uint32_t(c.x[1]); t.sequence = s.handle;
        c.x[0] = keep;
        return;
    }
}
H(do_sequence) { uint32_t h = object(tween_class, 0x100); sequences.push_back({h, clock_, 0}); if (sequences.size() > 64) sequences.erase(sequences.begin()); ret(c, h); }
Sequence* seq(uint64_t h) { for (Sequence& s : sequences) if (s.handle == h) return &s; return nullptr; }
H(seq_append) {
    Sequence* s = seq(c.x[0]);
    Tween* t = find_tween(c.x[1]);
    if (!s || !t) return;
    t->t0 = s->t0 + s->cursor;
    t->sequence = s->handle;
    s->cursor += t->delay + t->time * float(std::max(1, t->loop));
}
H(seq_interval) { if (Sequence* s = seq(c.x[0])) s->cursor += gs(c, 0); }
H(seq_callback) {
    uint64_t keep = c.x[0];
    if (Sequence* s = seq(c.x[0])) { Tween& t = tween(-1, kWait, 0, 0, 0, 0); t.t0 = s->t0; t.delay = s->cursor; t.done = uint32_t(c.x[1]); t.sequence = s->handle; }
    c.x[0] = keep;
}

#undef H
#include "vm/fight.h"
#define H(name) void name([[maybe_unused]] Cpu& c)

std::vector<uint8_t> told;
H(unknown) {  // logged once by name
    if (report) {
        told.resize(kImportCount);
        if (!told[last_import]) { told[last_import] = 1; report((std::string("unmodelled ") + kImports[last_import].name).c_str()); }
    }
    c.x[0] = 0;
    for (int i = 0; i < 4; ++i) ss(c, i, 0);
}

#undef H

struct Entry { const char* name; Handler fn; };
// "Class.Method" matches every overload; "Class.Method(args)" wins over it
const Entry kEntries[] = {
    {"GameObject.get_gameObject", self}, {"Component.get_gameObject", game_object}, {"GameObject.get_transform", transform}, {"Component.get_transform", transform},
    {"Graphic.get_rectTransform", transform}, {"TMP_Text.get_rectTransform", transform},
    {"GameObject.SetActive", set_active_}, {"GameObject.get_activeSelf", active_self}, {"GameObject.get_activeInHierarchy", active_all},
    {"Object.op_Equality", op_eq}, {"Object.op_Inequality", op_ne}, {"Object.op_Implicit", op_bool}, {"Object.get_name", name},
    {"Object.DontDestroyOnLoad", nothing}, {"Object.Destroy", destroy}, {"Object..ctor", nothing}, {"MonoBehaviour..ctor", nothing},
    {"Component.CompareTag", compare_tag}, {"GameObject.CompareTag", compare_tag}, {"GameObject.Find", find}, {"GameObject.FindGameObjectsWithTag", find_tagged},
    {"G:Component.GetComponent<object>", get_component}, {"G:GameObject.GetComponent<object>", get_component},
    {"G:Component.GetComponentInChildren<object>", get_in_children}, {"G:GameObject.GetComponentInChildren<object>", get_in_children},
    {"G:GameObject.GetComponentsInChildren<object>()", all_in_children}, {"G:GameObject.GetComponentsInChildren<object>(bool)", all_in_children_b},
    {"G:Object.FindObjectOfType<object>", find_type}, {"G:GameObject.AddComponent<object>", add_component},
    {"G:Object.Instantiate<object>(T1127)", inst}, {"G:Object.Instantiate<object>(T1130,Transform)", inst_parent}, {"G:Object.Instantiate<object>(T1131,Transform,bool)", inst_parent},
    {"G:Object.Instantiate<object>(T1128,Vector3,Quaternion)", inst_at}, {"G:Object.Instantiate<object>(T1129,Vector3,Quaternion,Transform)", inst_at_parent},
    {"Behaviour.set_enabled", enable}, {"Behaviour.get_enabled", is_enabled}, {"Renderer.set_enabled", enable}, {"Renderer.get_enabled", is_enabled},
    {"MonoBehaviour.Invoke", invoke}, {"MonoBehaviour.InvokeRepeating", invoke_repeat}, {"MonoBehaviour.CancelInvoke()", cancel_all}, {"MonoBehaviour.CancelInvoke(string)", cancel_one},
    {"MonoBehaviour.StartCoroutine(IEnumerator)", start_routine}, {"MonoBehaviour.StopAllCoroutines", stop_routines}, {"MonoBehaviour.StopCoroutine", stop_routine},
    {"WaitForSeconds..ctor", wait_ctor}, {"WaitForSecondsRealtime..ctor", wait_ctor},
    {"Transform.get_localScale", get_scale}, {"Transform.set_localScale", set_scale}, {"Transform.get_localPosition", get_local}, {"Transform.set_localPosition", set_local_},
    {"Transform.get_position", get_position}, {"Transform.set_position", set_position}, {"Transform.get_childCount", child_count}, {"Transform.GetChild", get_child},
    {"Transform.get_parent", get_parent}, {"Transform.SetParent", set_parent}, {"Transform.set_parent", set_parent},
    {"Transform.GetSiblingIndex", sibling_get}, {"Transform.SetSiblingIndex", sibling_set}, {"Transform.SetAsLastSibling", sibling_last}, {"Transform.SetAsFirstSibling", sibling_first},
    {"Transform.get_rotation", get_rotation}, {"Transform.get_localRotation", get_rotation}, {"Transform.set_rotation", set_rotation}, {"Transform.set_localRotation", set_rotation},
    {"Transform.set_localEulerAngles", set_euler}, {"Transform.set_eulerAngles", set_euler}, {"Quaternion.Internal_FromEulerRad", euler},
    {"RectTransform.get_anchoredPosition", get_anchored}, {"RectTransform.set_anchoredPosition", set_anchored}, {"RectTransform.get_sizeDelta", get_size}, {"RectTransform.set_sizeDelta", set_size},
    {"RectTransform.get_rect", get_rect}, {"RectTransform.set_anchorMin", set_anchor_min}, {"RectTransform.set_anchorMax", set_anchor_max}, {"RectTransform.set_pivot", set_pivot},
    {"RectTransform.set_offsetMin", set_offset_min}, {"RectTransform.set_offsetMax", set_offset_max},
    {"LayoutGroup.set_padding", set_padding}, {"RectOffset..ctor(int,int,int,int)", rect_offset}, {"LayoutRebuilder.ForceRebuildLayoutImmediate", nothing}, {"Canvas.ForceUpdateCanvases", nothing},
    {"Graphic.set_color", set_color}, {"Graphic.get_color", get_color}, {"TMP_Text.set_color", set_color}, {"TMP_Text.get_color", get_color},
    {"SpriteRenderer.set_color", set_color}, {"SpriteRenderer.get_color", get_color}, {"TextMesh.set_color", set_color}, {"TextMesh.get_color", get_color},
    {"TMP_Text.set_text", set_text}, {"Text.set_text", set_text}, {"TextMesh.set_text", set_text}, {"TMP_Text.get_text", get_text}, {"Text.get_text", get_text}, {"TextMesh.get_text", get_text},
    {"TMP_InputField.set_text", set_input}, {"TMP_InputField.get_text", get_input}, {"Text.set_fontSize", font_size_i}, {"TextMesh.set_fontSize", font_size_i}, {"TMP_Text.set_fontSize", font_size_f},
    {"Text.set_alignment", alignment}, {"TMP_Text.set_alignment", alignment}, {"TMP_Text.get_transform", transform}, {"ButtonClickedEvent..ctor", new_click_event}, {"Image.set_sprite", set_sprite}, {"Image.get_sprite", get_sprite}, {"SpriteRenderer.set_sprite", set_sprite}, {"SpriteRenderer.get_sprite", get_sprite},
    {"Image.set_fillAmount", set_fill}, {"Image.set_preserveAspect", set_aspect}, {"SpriteRenderer.set_flipX", set_flip}, {"Renderer.get_sortingOrder", get_order}, {"Renderer.set_sortingOrder", set_order},
    {"Renderer.set_sortingLayerName", nothing}, {"CanvasRenderer.SetAlpha", set_alpha_}, {"Graphic.CrossFadeAlpha", cross_fade}, {"Graphic.set_raycastTarget", raycast_target}, {"Graphic.get_canvasRenderer", canvas_renderer},
    {"Selectable.set_interactable", set_interactable}, {"Selectable.get_interactable", get_interactable}, {"Selectable.get_image", selectable_image}, {"Button.get_onClick", button_event},
    {"UnityEvent.AddListener", add_listener}, {"G:UnityEvent<Vector2>.AddListener", add_listener}, {"G:UnityEvent<float>.AddListener", add_listener}, {"G:UnityEvent<int>.AddListener", add_listener},
    {"G:UnityEvent<bool>.AddListener", add_listener}, {"UnityEventBase.RemoveAllListeners", clear_listeners},
    {"Toggle.set_isOn", toggle_set}, {"Toggle.get_isOn", toggle_get}, {"Dropdown.set_value", dropdown_set}, {"Dropdown.get_value", dropdown_get}, {"Dropdown.ClearOptions", dropdown_clear}, {"Dropdown.AddOptions(List<string>)", dropdown_add},
    {"Scrollbar.set_value", bar_set}, {"Scrollbar.get_value", bar_get}, {"ScrollRect.set_verticalNormalizedPosition", scroll_set}, {"ScrollRect.get_verticalNormalizedPosition", scroll_get},
    {"AudioSource.PlayOneShot(AudioClip)", one_shot}, {"AudioSource.PlayOneShot(AudioClip,float)", one_shot_v}, {"AudioSource.Play()", audio_play}, {"AudioSource.set_clip", audio_clip},
    {"AudioSource.set_volume", audio_volume}, {"AudioSource.get_volume", audio_get_volume}, {"AudioSource.set_playOnAwake", nothing}, {"AudioSource.set_spatialBlend", nothing}, {"AudioSource.set_pitch", nothing}, {"AudioSource.Stop()", nothing},
    {"PlayerPrefs.GetInt(string)", pref_int}, {"PlayerPrefs.GetInt(string,int)", pref_int_d}, {"PlayerPrefs.GetFloat(string,float)", pref_float}, {"PlayerPrefs.GetFloat(string)", pref_float_0},
    {"PlayerPrefs.GetString(string)", pref_str}, {"PlayerPrefs.GetString(string,string)", pref_str_d}, {"PlayerPrefs.SetInt", pref_set_int}, {"PlayerPrefs.SetFloat", pref_set_float}, {"PlayerPrefs.SetString", pref_set_str},
    {"PlayerPrefs.HasKey", pref_has}, {"PlayerPrefs.DeleteKey", pref_delete}, {"PlayerPrefs.Save", nothing},
    {"G:ES3.Load<int>(string,T798)", es3_load_int}, {"G:ES3.Save<int>(string,T799)", es3_save_int}, {"G:ES3.Load<object>(string,T798)", es3_load_obj}, {"G:ES3.Save<object>(string,T799)", es3_save_obj}, {"ES3.KeyExists", es3_exists},
    {"Time.get_time", time}, {"Time.get_unscaledTime", time}, {"Time.get_realtimeSinceStartup", time}, {"Time.get_deltaTime", delta_time}, {"Time.get_unscaledDeltaTime", delta_time}, {"Time.get_timeScale", one_f}, {"Time.get_frameCount", frame_count},
    {"Time.set_timeScale", nothing}, {"Time.set_fixedDeltaTime", set_fixed}, {"Time.get_fixedDeltaTime", get_fixed}, {"Time.set_maximumDeltaTime", nothing}, {"Application.set_targetFrameRate", nothing}, {"Screen.set_sleepTimeout", nothing},
    {"Application.get_systemLanguage", sys_language}, {"Application.get_isPlaying", one}, {"Application.get_platform", number<11>}, {"Application.get_version", app_version}, {"Application.get_internetReachability", reachable},
    {"Application.get_productName", app_name}, {"Application.get_identifier", app_id}, {"Application.get_companyName", app_company}, {"Application.get_unityVersion", app_unity}, {"Application.get_persistentDataPath", app_data},
    {"Application.get_isEditor", zero}, {"Application.get_genuineCheckAvailable", zero}, {"Application.get_genuine", one}, {"Application.OpenURL", nothing}, {"Application.Quit", nothing},
    {"Screen.get_width", number<1280>}, {"Screen.get_height", number<720>}, {"Screen.get_safeArea", safe_area}, {"SystemInfo.get_systemMemorySize", number<4096>}, {"SceneManager.get_sceneCountInBuildSettings", number<4>},
    {"Random.Range(int,int)", range_i}, {"Random.Range(float,float)", range_f}, {"SceneManager.LoadScene(int)", load_level_i}, {"SceneManager.LoadSceneAsync(int)", load_level_i}, {"SceneManager.LoadScene(string)", load_level_s}, {"SceneManager.LoadSceneAsync(string)", load_level_s},
    {"SceneManager.LoadScene", load_level}, {"SceneManager.LoadSceneAsync", load_level}, {"SceneManager.GetActiveScene", number<1>}, {"Scene.get_name", number<0>}, {"Application.LoadLevel(string)", load_level_s},
    {"Debug.Log", log}, {"Debug.LogWarning", log}, {"Debug.LogError", log}, {"MonoBehaviour.print", log}, {"Logger.LogException", log_ex}, {"Directory.Exists", zero}, {"Directory.GetFiles", get_files}, {"File.Exists", zero}, {"Directory.CreateDirectory", zero},
    {"Physics2D.set_gravity", nothing}, {"Physics2D.set_simulationMode", nothing}, {"Physics2D.set_positionIterations", nothing}, {"Physics2D.set_velocityIterations", nothing},
    {"Input.get_touchCount", touch_count}, {"Input.GetKeyDown", zero}, {"Input.GetKey", zero}, {"Input.GetTouch", get_touch}, {"Touch.get_phase", touch_phase}, {"Touch.get_position", touch_position}, {"Touch.get_fingerId", zero},
    {"Camera.ScreenToWorldPoint", screen_to_world}, {"Camera.get_main", main_camera}, {"Physics2D.OverlapPoint", overlap},
    {"weaponManagAdress.LoadSprite", load_weapon}, {"skinManagAdress.LoadSprite", load_skin}, {"MapManagerAddress.LoadMap", load_map}, {"musicManagAdress.LoadMusic", load_music}, {"weaponManagAdress.unLoadSprite", nothing}, {"skinManagAdress.unLoadSprite", nothing},
    {"imageLoader.LoadSprite", image_loader}, {"imageLoader.unLoadSprite", nothing}, {"imageLoader.OnDisable", nothing}, {"imageLoader.OnEnable", image_loader}, {"imageLoader.Awake", nothing},
    {"String.Concat(string,string)", concat2}, {"String.Concat(string,string,string)", concat3}, {"String.Concat(string,string,string,string)", concat4}, {"String.Concat(string[])", concat_n},
    {"String.op_Equality", str_eq}, {"String.Equals", str_eq}, {"String.op_Inequality", str_ne}, {"String.IsNullOrEmpty", str_empty}, {"String.get_Length", list_count}, {"String.get_Chars", str_char}, {"String.Contains(string)", str_contains},
    {"String.Substring(int)", str_sub}, {"String.Substring(int,int)", str_sub_n}, {"String.Replace(string,string)", str_replace}, {"String.Insert", str_insert}, {"String.Remove(int,int)", str_remove}, {"String.LastIndexOf(char)", str_last},
    {"String.ToUpperInvariant", str_upper}, {"String.ToUpper", str_upper}, {"String.ToLower", str_lower}, {"String.Trim()", str_trim},
    {"String.Format(string,object)", str_format<1>}, {"String.Format(string,object,object)", str_format<2>}, {"String.Format(string,object,object,object)", str_format<3>}, {"String.Format(string,object[])", str_format_n},
    {"Int32.ToString()", int_str}, {"Int32.ToString(string)", int_str_f}, {"Int64.ToString()", long_str}, {"UInt64.ToString()", long_str}, {"Byte.ToString()", byte_str}, {"Single.ToString()", float_str}, {"Single.ToString(string)", float_str_f},
    {"AdManager.ShowRewardVideo(int)", ad_coins}, {"AdManager.ShowRewardedWeaponAd(int)", ad_weapon}, {"AdManager.ShowVideo()", nothing}, {"AdManager.InitializeRewardedAds()", nothing}, {"AdManager.InitializeInterstitialAds()", nothing}, {"G:DailyRewardsCore<object>.get_instance()", daily_core},
    {"SystemInfo.get_systemMemorySize", zero}, {"QualitySettings.set_resolutionScalingFixedDPIFactor", nothing}, {"SystemInfo.get_graphicsDeviceType", zero},
    {"Boolean.ToString", bool_str}, {"String.ToString()", text_str}, {"Object.ToString()", object_str}, {"Object.Equals(object)", op_eq}, {"Object.GetHashCode()", object_hash}, {"Char.ToString()", char_str}, {"Int32.Parse(string)", parse_int}, {"UInt64.Parse(string)", parse_long}, {"Int64.Parse(string)", parse_long}, {"Int32.TryParse(string,int)", try_int}, {"UInt64.TryParse(string,ulong)", try_long},
    {"Path.GetFileNameWithoutExtension", file_stem},
    {"DateTime.get_Now", now}, {"DateTime.get_UtcNow", now}, {"DateTime.get_Ticks", ticks}, {"DateTime.op_Subtraction(DateTime,DateTime)", date_minus}, {"DateTime.AddHours", add_hours}, {"DateTime.AddSeconds", add_seconds}, {"TimeSpan.get_Days", span_part<86400, 100000000>}, {"TimeSpan.get_Hours", span_part<3600, 24>},
    {"TimeSpan.get_Minutes", span_part<60, 60>}, {"TimeSpan.get_Seconds", span_part<1, 60>}, {"Selectable.IsInteractable", get_interactable}, {"DateTime.ToString(string)", date_str}, {"DateTime.ParseExact", date_parse},
    {"TimeSpan..ctor(int,int,int)", span3}, {"TimeSpan..ctor(int,int,int,int)", span4}, {"TimeSpan.Add", span_add}, {"TimeSpan.Subtract", span_sub}, {"TimeSpan.get_TotalHours", span_hours}, {"TimeSpan.get_TotalSeconds", span_seconds},
    {"CultureInfo.get_InvariantCulture", zero}, {"Delegate.Combine", combine}, {"Delegate.Remove", zero}, {"Array.Clear", array_clear},
    {"G:List<object>..ctor()", list_ctor}, {"G:List<int>..ctor()", list_ctor}, {"G:List<object>..ctor(IEnumerable<T470>)", list_ctor_from}, {"G:List<object>.AddWithResize", list_add}, {"G:List<int>.AddWithResize", list_add}, {"G:List<int>.Add", list_add}, {"G:List<object>.Add", list_add},
    {"G:List<object>.get_Item", list_get}, {"G:List<int>.get_Item", list_get}, {"G:List<float>.get_Item", list_get}, {"G:List<Int32Enum>.get_Item", list_get}, {"G:List<int>.get_Count", list_count}, {"G:List<float>.get_Count", list_count}, {"G:List<object>.get_Count", list_count},
    {"G:List<int>.Contains", list_contains}, {"G:List<object>.Contains", list_contains}, {"G:List<object>.Remove", list_remove}, {"G:List<int>.RemoveAt", list_remove_at}, {"G:List<object>.Clear", list_clear}, {"G:List<object>.GetEnumerator", list_enum}, {"G:List<object>.Sort(Comparison<T470>)", list_sort},
    {"G:Enumerator<object>.MoveNext", enum_next}, {"G:Enumerator<object>.Dispose", nothing}, {"G:Enumerable.Cast<object>", cast}, {"G:Enumerable.ToList<object>", to_list},
    {"rt:17720a4", nothing}, {"rt:17720ac", rt_box}, {"rt:17721b8", rt_new}, {"rt:1772014", rt_new_array}, {"rt:17720a8", rt_isinst}, {"rt:1755090", rt_interface}, {"rt:177255c", rt_throw},
    {"libc:memcpy", rt_memcpy}, {"libc:memmove", rt_memmove}, {"libc:memset", rt_memset}, {"libc:fmodf", rt_fmodf}, {"libc:__cxa_throw", rt_throw},
    {"LeanTween.moveLocalX", lt_axis<kMoveX>}, {"LeanTween.moveLocalY", lt_axis<kMoveY>}, {"JDHCCHCCDFIJGHH.LeanMoveLocalX", lt_axis<kMoveX>}, {"JDHCCHCCDFIJGHH.LeanMoveLocalY", lt_axis<kMoveY>}, {"LeanTween.alpha", lt_axis<kAlpha>}, {"LeanTween.scaleY", lt_axis<kScaleY>},
    {"LeanTween.scale", lt_scale}, {"LeanTween.delayedCall(float,Action)", lt_delayed}, {"LeanTween.cancel(GameObject)", lt_cancel},
    {"EFFGEDFDJJCHGIE.setDelay", lt_delay}, {"EFFGEDFDJJCHGIE.setOnComplete(Action)", lt_done}, {"EFFGEDFDJJCHGIE.setLoopPingPong()", lt_pingpong}, {"EFFGEDFDJJCHGIE.setLoopPingPong(int)", lt_pingpong_n},
    {"EFFGEDFDJJCHGIE.setEaseInBack", lt_ease<kInBack>}, {"EFFGEDFDJJCHGIE.setEaseInCubic", lt_ease<kInCubic>}, {"EFFGEDFDJJCHGIE.setEaseInOutBack", lt_ease<kInOutBack>}, {"EFFGEDFDJJCHGIE.setEaseInOutSine", lt_ease<kInOutSine>},
    {"EFFGEDFDJJCHGIE.setEaseOutBack", lt_ease<kOutBack>}, {"EFFGEDFDJJCHGIE.setEaseOutCubic", lt_ease<kOutCubic>}, {"EFFGEDFDJJCHGIE.setEaseOutElastic", lt_ease<kOutElastic>}, {"EFFGEDFDJJCHGIE.setEaseOutCirc", lt_ease<kOutCirc>},
    {"ShortcutExtensions.DOScale(Transform,Vector3,float)", do_scale3}, {"ShortcutExtensions.DOScale(Transform,float,float)", do_scale}, {"ShortcutExtensions.DOLocalMoveY", do_move_y}, {"DOTweenModuleUI.DOAnchorPos", do_anchor}, {"DOTweenModuleUI.DOFade(Image,float,float)", do_fade},
    {"ShortcutExtensions.DOShakeScale", do_shake}, {"ShortcutExtensions.DOShakeRotation", do_shake_rot}, {"ShortcutExtensions.DOKill(Component,bool)", do_kill}, {"TweenExtensions.Kill", tween_kill},
    {"G:TweenSettingsExtensions.SetEase<object>", do_ease}, {"G:TweenSettingsExtensions.SetLoops<object>(T2475,int,LoopType)", do_loops}, {"G:TweenSettingsExtensions.OnComplete<object>", do_done}, {"G:TweenSettingsExtensions.SetDelay<object>", lt_delay},
    {"DOTween.Sequence()", do_sequence}, {"TweenSettingsExtensions.Append(Sequence,Tween)", seq_append}, {"TweenSettingsExtensions.AppendInterval", seq_interval}, {"TweenSettingsExtensions.AppendCallback", seq_callback},
};

}  // namespace h

// ---------- startup

namespace { void open_scene(int which, bool fresh); }
const char* start(ui::Menu& m) {
    menu = &m;
    if (tables[kNode].rows != m.nodes.size()) return "menu and code files do not match";
    off = {constant("Dropdown.m_Value"), constant("Dropdown.m_OnValueChanged"), constant("Scrollbar.m_Value"), constant("Scrollbar.m_OnValueChanged"),
           constant("Toggle.m_IsOn"), constant("Selectable.m_Interactable"), constant("Image.m_Sprite"), constant("Image.m_FillAmount"),
           constant("TMP_InputField.m_Text"), constant("GameManager.instance"), constant("GameManager.Survival"), constant("MenuManager.instance"),
           constant("MenuManager.SetArrowMap"), constant("Button.m_OnClick")};
    clock_ = real_ = asf(constant("time"));
    h::make_walker();
    special_entry = h::special;
    fixed_delta = asf(constant("fixed")); fixed_rest = asf(constant("fixed.rest"));
    tween_class = klass("System.Object");
    size_t n = m.nodes.size();
    objs.resize(n);
    comps.resize(tables[kComp].rows);
    for (size_t i = 0; i < comps.size(); ++i) {
        Row r = tables[kComp][uint32_t(i)];
        Comp& c = comps[i];
        c.ptr = r[0]; c.klass = r[1]; c.node = int(r[2]); c.kind = r[3]; c.flags = r[4]; c.draw = int(r[5]);
        for (int k = 0; k < 4; ++k) c.aux[k] = r[6 + k];
        c.prop = int(r[10]);
        if (c.node < 0 || c.node >= int(n) || c.draw >= int(m.draws.size())) return "bad component";
        bind(c.ptr, kCompRef, int(i));
    }
    for (uint32_t i = 0; i < tables[kLayout].rows; ++i) {
        Row r = tables[kLayout][i];
        groups.push_back({int(r[0]), int(r[1]), int(r[2]), int(r[3]), int(r[4]), int(r[5]), r.f(6), r.f(7), r.f(8), r.f(9), int(r[10]), int(r[11]), int(r[12]), int(r[13])});
    }
    for (size_t i = 0; i < n; ++i) {
        Row r = tables[kNode][uint32_t(i)];
        Object& o = objs[i];
        o.go = r[0]; o.tr = r[1]; o.tag = text(r[2]);
        for (int k = 0; k < 2; ++k) { o.a0[k] = r.f(3 + k); o.a1[k] = r.f(5 + k); o.pivot[k] = r.f(7 + k); }
        if (r[9] > comps.size() || r[10] > comps.size() - r[9] || int(r[11]) >= int(groups.size())) return "bad object";
        for (uint32_t k = 0; k < r[10]; ++k) o.comps.push_back(int(r[9] + k));
        o.layout = int(r[11]); o.prefab = r[12]; o.scene = r[12] == 2 ? 2 : r[12] == 3 ? 1 : 0; o.rect = r[13]; o.layer = r[14] & 31;
        o.q = {r.f(15), r.f(16), r.f(17), r.f(18)};
        o.shown = m.nodes[i].flags & ui::kActive;
        for (int k : o.comps) for (const char* name : {"GameManager", "S_RewardWeapon", "SURVIVAL_DATA", "FirebaseManager", "ScreenshotShareRunner"}) if (!std::strcmp(class_name(comps[k].klass), name)) o.stays = true;
        bind(o.go, kNodeRef, int(i));
        if (m.nodes[i].parent >= 0) objs[m.nodes[i].parent].kids.push_back(int(i));
        if (o.prefab) m.nodes[i].flags &= ~ui::kActive;
    }
    for (size_t i = 0; i < n; ++i) if (objs[i].rect) derive(int(i));
    for (uint32_t i = 0; i < tables[kAsset].rows; ++i) {
        Row r = tables[kAsset][i];
        bind(r[0], r[1] == 1 ? kSpriteRef : r[1] == 2 ? kClipRef : kPrefabRef, int(r[2]));
    }
    for (uint32_t i = 0; i < tables[kOption].rows; ++i) if (look(tables[kOption][i][0]).type == kCompRef) comp_of(tables[kOption][i][0]).options.push_back(text(tables[kOption][i][1]));
    for (uint32_t i = 0; i < tables[kOrder].rows; ++i) if (look(tables[kOrder][i][0]).type == kCompRef) order.push_back(look(tables[kOrder][i][0]).index);
    for (uint32_t i = 0; i < tables[kInvoke].rows; ++i) { Row r = tables[kInvoke][i]; invokes.push_back({clock_ + r.f(0), r[1], text(r[2]), r.f(3)}); }
    for (uint32_t i = 0; i < tables[kListen].rows; ++i) listeners.push_back({tables[kListen][i][0], tables[kListen][i][1]});
    for (uint32_t i = 0; i < tables[kPref].rows; ++i) { Row r = tables[kPref][i]; if (!find_pref(text(r[0]))) prefs.push_back({text(r[0]), r[1], r[1] == 2 ? 0 : r[2], r[1] == 2 ? text(r[2]) : ""}); }
    for (uint32_t i = 0; i < tables[kTween].rows; ++i) {
        Row r = tables[kTween][i];
        Tween t{};
        t.handle = r[0]; t.node = int(r[1]); t.what = int(r[2]);
        for (int k = 0; k < 3; ++k) t.to[k] = r.f(3 + k);
        t.time = r.f(6); t.delay = r.f(7); t.ease = int(r[8]); t.yoyo = r[9]; t.loop = r[9] ? -1 : 0; t.t0 = clock_ + r.f(10); t.done = r[11];
        tweens.push_back(t);
    }
    root([](void (*mark)(uint32_t)) {
        for (const Object& o : objs) if (!o.dead) { mark(o.go); mark(o.tr); }
        for (const Comp& c : comps) if (c.node >= 0) { mark(c.ptr); for (uint32_t a : c.aux) mark(a); }
        for (const Tween& t : tweens) { mark(t.handle); mark(t.done); }
        for (const Sequence& s : sequences) mark(s.handle);
        for (const Coroutine& r : routines) { mark(r.it); mark(r.owner); }
        for (const Listener& l : listeners) { mark(l.event); mark(l.delegate); }
        for (const auto& e : h::renderer_sprites) mark(e.second);
        for (const Tween& t : tweens) { mark(t.get); mark(t.set); mark(t.kill); }
        for (const Coroutine& r : routines) mark(r.what);
        for (const Load& l : loads) { mark(l.delegate); mark(l.asset); }
        mark(h::walker); mark(h::walker_slots); mark(h::generic_method);
    });
    open_scene(1, true);
    return nullptr;
}

}  // namespace unity

namespace vm {

void bind_imports() {
    handlers.assign(kImportCount, unity::h::unknown);
    delegate_entry = unity::h::delegate_invoke;
    for (uint32_t i = 0; i < kImportCount; ++i) {
        const char* n = kImports[i].name;
        if (!n) continue;
        const char* paren = std::strchr(n, '(');
        size_t stem = paren ? size_t(paren - n) : std::strlen(n);
        bool hit = false, exact = false;
        for (const unity::h::WorldEntry& e : unity::h::kWorldEntries) {
            if (!std::strcmp(e.name, n)) { handlers[i] = e.fn; hit = exact = true; }
            else if (!exact && std::strlen(e.name) == stem && !std::memcmp(e.name, n, stem)) { handlers[i] = e.fn; hit = true; }
            else if (size_t w = std::strlen(e.name); !hit && e.name[w - 1] == '*' && !std::memcmp(e.name, n, std::min(w - 1, stem))) { handlers[i] = e.fn; hit = true; }
        }
        if (hit) continue;
        for (const unity::h::Entry& e : unity::h::kEntries) {
            if (!std::strcmp(e.name, n)) { handlers[i] = e.fn; hit = exact = true; }
            else if (!exact && std::strlen(e.name) == stem && !std::memcmp(e.name, n, stem)) { handlers[i] = e.fn; hit = true; }
            else if (size_t w = std::strlen(e.name); !hit && e.name[w - 1] == '*' && !std::memcmp(e.name, n, std::min(w - 1, stem))) { handlers[i] = e.fn; hit = true; }
        }
        if (hit) continue;
        // delegates share two entry points
        std::string s(n, stem);
        if (paren && !std::strcmp(paren, "(object,IntPtr)")) handlers[i] = unity::h::delegate_ctor;
        else if (s.size() > 7 && s.compare(s.size() - 7, 7, ".Invoke") == 0 && s != "MonoBehaviour.Invoke") handlers[i] = unity::h::delegate_invoke;
    }
}

}  // namespace vm

namespace unity {

// ---------- pointer

namespace {

bool interactable(const Comp& c) { return r8(c.ptr + off.interactable) && c.flags & kEnabled; }

// component that reacts to a press on node n, looking up the hierarchy as ExecuteEvents does
int handler(int n) {
    for (; n >= 0; n = menu->nodes[n].parent)
        for (int i : objs[n].comps) {
            uint32_t k = comps[i].kind;
            if (k == kButton || k == kToggle || k == kDropdown || k == kScrollbar || k == kInput || k == kEventTrigger) return i;
        }
    return -1;
}

bool blocks(int n, void*) {
    for (int i : objs[n].comps) if (comps[i].kind <= kText && comps[i].kind && comps[i].flags & kRaycast && comps[i].flags & kEnabled) return true;
    return false;
}

void click(int i) {
    if (comps[i].node < 0) return;
    uint32_t p = comps[i].ptr;
    trace("CLICK", comps[i].node);
    switch (comps[i].kind) {
        case kButton: {
            if (!interactable(comps[i])) return;
            uint32_t ev = h::click_event(comps[i]);
            if (ev == comps[i].aux[0]) persist(p, 0);
            fire(ev);
            break;
        }
        case kToggle:
            if (interactable(comps[i])) guarded([&] { cpu.x[0] = p; cpu.x[1] = r8(p + off.toggle_on) ? 0u : 1u; h::toggle_set(cpu); });
            break;
        case kDropdown:
            if (interactable(comps[i]) && !comps[i].options.empty())
                set_dropdown(p, int((r32(p + off.dropdown_value) + 1) % comps[i].options.size()));
            break;
    }
}

void trigger(int n, uint32_t what) {
    for (; n >= 0; n = menu->nodes[n].parent)
        for (int i : objs[n].comps) if (comps[i].kind == kEventTrigger) { persist(comps[i].ptr, what); return; }
}

void drag_bar(Comp& c, float x, float y) {
    if (!c.aux[0]) return;
    int area = menu->nodes[node_of(c.aux[0])].parent;
    float u, v;
    if (area < 0 || !inverse(menu->world(area), x, y, u, v)) return;
    const ui::Rect& r = menu->nodes[area].rect;
    int axis = c.aux[2] >= 2;
    float size = asf(c.aux[1]), at = axis ? (v - r.y) / r.h : (u - r.x) / r.w;
    at = (at - size / 2) / std::max(1e-3f, 1 - size);
    if (c.aux[2] == 1 || c.aux[2] == 3) at = 1 - at;
    set_bar(c.ptr, at, true);
}

int pressed = -1, press_node = -1;
float down_x = 0, down_y = 0;
int scroll = -1;
float scroll_x = 0, scroll_y = 0;
bool moved = false;

int scroller(int n) {
    for (; n >= 0; n = menu->nodes[n].parent)
        for (int i : objs[n].comps) if (comps[i].kind == kScrollRect && comps[i].flags & kEnabled) return i;
    return -1;
}


void touch_ui() {
    if (finger.down && !finger.was) {
        int n = menu->hit(finger.x, finger.y, blocks, nullptr);
        press_node = n;
        pressed = handler(n);
        scroll = scroller(n);
        if (scroll < 0) if (const Comp* k = h::collider_at(finger.x, finger.y)) scroll = scroller(k->node);
        down_x = finger.x; down_y = finger.y;
        moved = false;
        if (scroll >= 0 && comps[scroll].aux[0]) { const ui::Node& c = menu->nodes[node_of(comps[scroll].aux[0])]; scroll_x = c.x; scroll_y = c.y; }
        if (pressed >= 0 && comps[pressed].kind == kScrollbar) drag_bar(comps[pressed], finger.x, finger.y);
        trigger(n, 2);
    } else if (finger.down) {
        if (std::fabs(finger.x - down_x) + std::fabs(finger.y - down_y) > 12) moved = true;
        if (pressed >= 0 && comps[pressed].kind == kScrollbar && comps[pressed].node >= 0) drag_bar(comps[pressed], finger.x, finger.y);
        else if (moved && scroll >= 0 && comps[scroll].node >= 0) {
            const Comp c = comps[scroll];
            int content = -1;
            float lo, hi, u0, v0, u1, v1;
            int parent = c.aux[0] ? menu->nodes[node_of(c.aux[0])].parent : -1;
            if (parent >= 0 && inverse(menu->world(parent), down_x, down_y, u0, v0) && inverse(menu->world(parent), finger.x, finger.y, u1, v1)) {
                bool any = false;
                if (c.aux[3] & 2 && scroll_range(c, content, lo, hi, 1)) { set_local(content, menu->nodes[content].x, std::min(lo, std::max(hi, scroll_y + v1 - v0))); any = true; }
                if (c.aux[3] & 1 && scroll_range(c, content, lo, hi, 0)) { set_local(content, std::min(hi, std::max(lo, scroll_x + u1 - u0)), menu->nodes[content].y); any = true; }
                if (any) scroll_changed(scroll);
            }
        }
    } else if (finger.was) {
        trigger(press_node, 3);
        int n = menu->hit(finger.x, finger.y, blocks, nullptr);
        if (pressed >= 0 && comps[pressed].node >= 0 && handler(n) == pressed && !(moved && scroll >= 0)) click(pressed);
        pressed = press_node = scroll = -1;
    }
}

}  // namespace

void pointer(float x, float y, bool down) { finger.x = x; finger.y = y; finger.down = down; }

bool hot(float x, float y, float& cx, float& cy) {
    int n = menu->hit(x, y, blocks, nullptr), i = handler(n);
    int at = i >= 0 ? comps[i].node : -1;
    if (at < 0) if (const Comp* k = h::collider_at(x, y)) at = k->node;
    if (at < 0) return false;
    ui::Affine m = menu->world(at);
    const ui::Rect& r = menu->nodes[at].rect;
    cx = m.px(r.x + r.w / 2, r.y + r.h / 2); cy = m.py(r.x + r.w / 2, r.y + r.h / 2);
    return true;
}

void targets(std::vector<std::pair<float, float>>& out) {
    out.clear();
    for (size_t i = 0; i < comps.size(); ++i) {
        const Comp& c = comps[i];
        if (c.node < 0 || !(c.flags & kEnabled)) continue;
        bool box = c.kind == kCollider;
        if (!box && c.kind != kButton && c.kind != kToggle && c.kind != kDropdown && c.kind != kScrollbar && c.kind != kEventTrigger) continue;
        if (!menu->visible(c.node) || (box && overlay(c.node))) continue;
        if (!box && c.kind != kEventTrigger && !interactable(c)) continue;
        ui::Affine m = menu->world(c.node);
        const ui::Rect& r = menu->nodes[c.node].rect;
        float u = box ? asf(c.aux[0]) : r.x + r.w / 2, v = box ? asf(c.aux[1]) : r.y + r.h / 2;
        if (c.kind == kScrollbar && c.aux[0]) {
            int k = node_of(c.aux[0]);
            m = menu->world(k);
            const ui::Rect& q = menu->nodes[k].rect;
            u = q.x + q.w / 2; v = q.y + q.h / 2;
        }
        float x = m.px(u, v), y = m.py(u, v);
        if (x < 0 || y < 0 || x >= 1280 || y >= 720) continue;
        if (box) { const Comp* k = h::collider_at(x, y); if (!k || k->node != c.node) continue; int n = menu->hit(x, y, blocks, nullptr); if (n >= 0 && handler(n) >= 0 && comps[handler(n)].node != c.node) continue; }
        else { int n = menu->hit(x, y, blocks, nullptr); if (handler(n) != int(i)) continue; }
        out.push_back({x, y});
    }
}

void buttons() {
    for (const Comp& c : comps) if ((c.kind == kButton || c.kind == kCollider) && c.node >= 0 && menu->visible(c.node) && c.flags & kEnabled && (c.kind == kButton || !menu->live)) report(("button " + path(c.node)).c_str());
}

bool press(const char* suffix) {
    std::string want = suffix;
    for (size_t i = 0; i < comps.size(); ++i) {
        const Comp& c = comps[i];
        if ((c.kind != kButton && c.kind != kCollider) || c.node < 0 || !menu->visible(c.node) || !(c.flags & kEnabled)) continue;
        std::string p = "/" + path(c.node);
        if (p.size() <= want.size() || p.compare(p.size() - want.size(), want.size(), want) || p[p.size() - want.size() - 1] != '/') continue;
        if (c.kind == kButton) { int n = c.node; trigger(n, 2); step(1.0f / 30); trigger(n, 3); click(int(i)); return true; }
        ui::Affine m = menu->world(c.node);
        float x = m.px(asf(c.aux[0]), asf(c.aux[1])), y = m.py(asf(c.aux[0]), asf(c.aux[1]));
        trace("TAP", c.node);
        pointer(x, y, true); step(1.0f / 30);
        pointer(x, y, false); step(1.0f / 30);
        return true;
    }
    return false;
}

// ---------- the pad on the joysticks of the screen

namespace {

struct Stick { float x = 0, y = 0; bool held = false; } sticks[4];

// the pads take the joysticks on the screen in the order of the players; a lone human always gets the right one
int joystick(int pad) {
    static uint32_t k[4] = {klass("LeftJoystick"), klass("RightJoystick"), klass("Joystick_3"), klass("Joystick_4")};
    for (uint32_t want : k) for (int i : order) if (comps[i].klass == want && comps[i].node >= 0 && menu->visible(comps[i].node)) { if (!pad--) return i; break; }
    return -1;
}

uint32_t pointer_event(int id, float x, float y) {
    static uint32_t k = klass("UnityEngine.EventSystems.PointerEventData");
    uint32_t p = object(k, 0x200);
    w32(p + 256, uint32_t(id)); w32(p + 260, asu(x)); w32(p + 264, asu(720 - y));
    return p;
}

void run_fingers() {
    fingers.erase(std::remove_if(fingers.begin(), fingers.end(), [](const Finger& f) { return f.phase == 3; }), fingers.end());
    auto at = [](int id) -> Finger* { for (Finger& f : fingers) if (f.id == id) return &f; return nullptr; };
    if (finger.phase >= 0) {
        Finger* f = at(0);
        if (!f) { fingers.push_back({0, 0, 0, 0}); f = &fingers.back(); }
        *f = {0, finger.phase, finger.x, finger.y};
    }
    if (!menu->live) return;
    for (int i = 0; i < 4; ++i) {
        const float x = sticks[i].x, y = sticks[i].y;
        bool want = x * x + y * y > 0.04f;
        int c = want || sticks[i].held ? joystick(i) : -1;
        Finger* f = at(i + 1);
        if (c < 0) { if (f) f->phase = 3; sticks[i].held = false; continue; }
        // the script takes the offset from the centre of its background, in half sizes times its ratio, and is at full
        // strength from a quarter on
        uint32_t p = comps[c].ptr;
        int bg = node_of(r64(p + 64) ? r64(p + 64) : r64(p + 32));
        ui::Affine m = h::on_screen(bg);
        const ui::Rect r = menu->nodes[bg].rect;
        float k = 0.26f / std::max(0.05f, asf(r32(p + 132))), u = r.x + r.w / 2 + x * k * r.w / 2, v = r.y + r.h / 2 + y * k * r.h / 2;
        float px = m.px(u, v), py = m.py(u, v);
        if (want && !sticks[i].held) {
            uint32_t ev = pointer_event(i + 1, px, py);
            static const char* const name = "OnPointerDown";
            send(p, method(r32(p), name, 1), ev);
            fingers.push_back({i + 1, 0, px, py});
        } else if (f) *f = {i + 1, want ? 1 : 3, px, py};
        sticks[i].held = want;
    }
}

// ---------- scenes

void run_doomed() {
    for (size_t i = 0; i < doomed.size();) {
        if (doomed[i].at > clock_) { ++i; continue; }
        Ref r = look(doomed[i].p);
        doomed.erase(doomed.begin() + long(i));
        if (r.type == kNodeRef) destroy_node(r.index);
        else if (r.type == kCompRef) {
            int n = comps[r.index].node;
            if (comps[r.index].kind == kScript && comps[r.index].flags & kEnabled && comps[r.index].flags & kAwoken && menu->visible(n)) send(comps[r.index].ptr, life(r.index).disable);
            if (comps[r.index].node != n) continue;
            auto& list = objs[n].comps;
            list.erase(std::remove(list.begin(), list.end(), r.index), list.end());
            if (comps[r.index].draw >= 0) { menu->draws[comps[r.index].draw].flags &= ~1u; menu->dirty = true; }
            bool rigid = comps[r.index].kind == kRigidbody;
            remove_comp(r.index);
            if (rigid) reattach(n);
        }
    }
}

void open_scene(int which, bool fresh) {
    trace("open", -1, which == 2 ? "fight1" : "men");
    next_scene.clear();
    want_scene = 0;
    for (size_t i = 0; i < objs.size(); ++i) if (!objs[i].dead && !objs[i].prefab && (fresh || !objs[i].stays) && menu->nodes[i].parent < 0) destroy_node(int(i));
    physics_stop();
    listeners.clear(); loads.clear(); held.clear(); doomed.clear(); unchanged.clear(); origins.clear(); tones.clear(); h::renderer_sprites.clear();
    for (Stick& k : sticks) k.held = false;
    fingers.clear();
    std::vector<int> from, to;
    for (size_t i = 0; i < objs.size(); ++i) if (objs[i].scene == which && menu->nodes[i].parent < 0) from.push_back(int(i));
    Pairs map, data;
    for (int i : from) to.push_back(copy_tree(i, -1, map));
    for (int i : to) settle(i, map, data);
    adopt(map);
    main_eye = -1;
    for (int i : to) walk(i, [&](int k) { for (int c : objs[k].comps) if (comps[c].kind == kCamera && !std::strcmp(objs[k].tag, "MainCamera")) main_eye = c; });
    // the loader scene leaves an AdManager behind that stays; here the menu's own takes the place, and its videos are always ready
    static uint32_t ads = klass("AdManager");
    if (fresh) for (int i : to) walk(i, [&](int k) { for (int c : objs[k].comps) if (comps[c].klass == ads) { menu->nodes[k].flags |= ui::kActive; w8(comps[c].ptr + constant("AdManager.CanInteract"), 1); } });
    menu->live = which == 2;
    menu->camera = ui::Camera{};
    menu->meshes.clear();
    menu->dirty = true;
    finger = {};
    pressed = press_node = scroll = -1;
    if (menu->live) for (int i : to) walk(i, [](int k) { if (fight_ad(k)) menu->nodes[k].flags &= ~uint32_t(ui::kActive); });
    if (menu->live) physics_start();
    std::vector<int> on;
    for (int i : to) if (menu->nodes[i].active()) on.push_back(i);
    wake(on);
}

bool hidden_prefab(int n) { while (menu->nodes[n].parent >= 0) n = menu->nodes[n].parent; return objs[n].prefab; }

void run_starts() {
    std::stable_sort(starting.begin(), starting.end(), [](int a, int b) { return life(a).rank < life(b).rank; });
    while (!starting.empty()) {
        int c = starting.front();
        starting.erase(starting.begin());
        if (comps[c].node < 0) continue;
        if (comps[c].flags & kEnabled && menu->visible(comps[c].node)) send(comps[c].ptr, life(c).start);
        else comps[c].flags &= ~kStarted;  // when it is on again
    }
}

bool on_picture(int n) {  // roughly: a sprite within the camera, with the size it has
    ui::Affine m = units(n);
    const ui::Rect& r = menu->nodes[n].rect;
    float x = m.px(r.x + r.w / 2, r.y + r.h / 2), y = m.py(r.x + r.w / 2, r.y + r.h / 2);
    float w = (std::fabs(m.a * r.w) + std::fabs(m.c * r.h)) / 2, t = (std::fabs(m.b * r.w) + std::fabs(m.d * r.h)) / 2;
    const ui::Camera& e = menu->camera;
    return std::fabs(x - e.x) <= e.size * 16 / 9 + w && std::fabs(y - e.y) <= e.size + t;
}

}  // namespace

void stick(int pad, float x, float y) { if (pad >= 0 && pad < 4) { sticks[pad].x = x; sticks[pad].y = y; } }
static uint32_t field(const char* name, uint32_t offset) {
    if (*name == '=') { uint32_t s = klass(name + 1); return s ? r32(s + 0xB8) + offset : 0; }  // statics
    uint32_t k = klass(name);
    for (const Comp& c : comps) if (k && c.klass == k && c.node >= 0 && !objs[c.node].prefab) return c.ptr + offset;
    return 0;
}
bool poke(const char* name, uint32_t offset, uint32_t value) { uint32_t p = field(name, offset); if (p) w32(p, value); return p; }
bool peek(const char* name, uint32_t offset, uint32_t& value) { uint32_t p = field(name, offset); if (p) value = r32(p); return p; }
bool ad() { return ad_wanted; }
void ad_done() {
    uint32_t p = ad_wanted;
    ad_wanted = 0;
    if (p) send(p, constant("AdManager.reward"));
}
bool fighting() { return menu && menu->live; }

// ---------- frame

void step(float dt) {
    if (want_scene) open_scene(want_scene, false);
    if (ad_wanted && menu->live) ad_done();
    run_starts();
    if (!loads.empty()) {
        std::vector<Load> now;
        now.swap(loads);
        for (const Load& l : now) {
            uint32_t p = alloc(24);
            w64(p, l.asset);
            run_delegate(l.delegate, {p});
        }
    }
    if (menu->live) dt = std::min(dt, 0.3333f);
    real_ += dt;
    real_delta = dt;
    clock_ += dt * scale_;
    const float scaled = dt * scale_;
    delta = scaled;
    ++frame;
    finger.phase = finger.down ? (finger.was ? 2 : 0) : finger.was ? 3 : -1;
    run_fingers();
    touch_ui();
    std::vector<int> run = order;
    auto sorted = [&] { if (menu->live) { run = order; std::stable_sort(run.begin(), run.end(), [](int a, int b) { return life(a).rank < life(b).rank; }); } };
    sorted();
    auto each = [&](uint32_t Life::* what) {
        for (int c : run) {
            if (comps[c].node < 0 || !(comps[c].flags & kEnabled) || !(comps[c].flags & kStarted)) continue;
            if (menu->live && !starting.empty()) {  // Start comes before the first update, even within one round of updates
                auto it = std::find(starting.begin(), starting.end(), c);
                if (it != starting.end()) { starting.erase(it); send(comps[c].ptr, life(c).start); if (comps[c].node < 0) continue; }
            }
            uint32_t code = life(c).*what;
            if (code && menu->visible(comps[c].node)) send(comps[c].ptr, code);
        }
    };
    for (fixed_rest += scaled; fixed_rest >= fixed_delta - 1e-7f; fixed_rest -= fixed_delta) {
        delta = fixed_delta;  // what Time.deltaTime reads inside FixedUpdate
        fixed_clock = clock_ - fixed_rest + fixed_delta;
        in_fixed = menu->live;
        if (menu->live && !starting.empty()) { run_starts(); sorted(); }
        each(&Life::fixed);
        physics_step(fixed_delta);
        run_routines([](const Coroutine& r) { return r.until == kFixed; });
        in_fixed = false;
        if (menu->live) sorted();
    }
    delta = scaled;
    if (menu->live && !starting.empty()) { run_starts(); sorted(); }
    each(&Life::update);
    finger.was = finger.down;
    std::vector<Invoke> due;
    for (Invoke& i : invokes)
        if (i.obj && i.at <= clock_) {
            due.push_back(i);
            if (i.repeat > 0) i.at = clock_ + i.repeat; else i.obj = 0;
        }
    std::stable_sort(due.begin(), due.end(), [](const Invoke& a, const Invoke& b) { return a.at < b.at; });
    for (const Invoke& i : due) {
        if (look(i.obj).type != kCompRef) continue;
        uint32_t code = method(r32(i.obj), i.name.c_str());
        if (!code) { note(("no method " + i.name).c_str(), i.obj); continue; }
        send(i.obj, code);
    }
    invokes.erase(std::remove_if(invokes.begin(), invokes.end(), [](const Invoke& i) { return !i.obj; }), invokes.end());
    run_routines(after_update);
    run_tweens();
    each(&Life::late);
    if (menu->live) run_effects(scaled);
    // renderers that entered or left the picture; in the menu being active is all that matters
    if (menu->live) h::refresh_camera();
    for (size_t i = 0; i < run.size(); ++i) {
        const int c = run[i];
        if (comps[c].node < 0 || !(life(c).seen | life(c).unseen)) continue;
        bool drawn = false;
        for (int k : objs[comps[c].node].comps) if (comps[k].kind == kSprite) { drawn = comps[k].flags & kEnabled; break; }
        const bool on = drawn && menu->visible(comps[c].node) && (!menu->live || on_picture(comps[c].node));
        if (on == bool(comps[c].flags & kSeen)) continue;
        comps[c].flags ^= kSeen;
        send(comps[c].ptr, on ? life(c).seen : life(c).unseen);
    }
    run_routines([](const Coroutine& r) { return r.until == kEnd; });
    run_doomed();
    if (menu->live) { h::refresh_camera(); draw_effects(); }
    if (voices.size() > 512) voices.erase(voices.begin(), voices.end() - 256);
    collect_if_needed();
    if (prefs_dirty && save && frame % 30 == 0) {
        prefs_dirty = false;
        std::vector<uint8_t> out = {'X', 'P', 'R', '1'};
        auto word = [&](uint32_t v) { for (int s = 24; s >= 0; s -= 8) out.push_back(uint8_t(v >> s)); };
        auto line = [&](const std::string& s) { word(uint32_t(s.size())); out.insert(out.end(), s.begin(), s.end()); };
        word(uint32_t(prefs.size()));
        for (const Pref& p : prefs) { line(p.key); word(p.type); word(p.value); line(p.text); }
        save(out.data(), out.size());
    }
}

bool restore(const uint8_t* d, size_t size) {
    size_t at = 4;
    auto word = [&]() -> uint32_t { if (size - at < 4) { at = size; return 0; } at += 4; return uint32_t(d[at - 4]) << 24 | uint32_t(d[at - 3]) << 16 | uint32_t(d[at - 2]) << 8 | d[at - 1]; };
    auto line = [&](std::string& s) { uint32_t n = word(); if (n > size - at) return false; s.assign(reinterpret_cast<const char*>(d + at), n); at += n; return true; };
    if (size < 8 || std::memcmp(d, "XPR1", 4)) return false;
    std::vector<Pref> in;
    uint32_t n = word();
    if (n > 10000) return false;
    while (n--) {
        Pref p;
        if (!line(p.key)) return false;
        p.type = word(); p.value = word();
        if (!line(p.text) || p.type > 2) return false;
        in.push_back(p);
    }
    prefs = in;
    return true;
}

void dump() {
    for (size_t i = 0; i < objs.size(); ++i) {
        int top = int(i);
        while (menu->nodes[top].parent >= 0) top = menu->nodes[top].parent;
        if (objs[i].dead || objs[top].prefab) continue;
        const ui::Node& n = menu->nodes[i];
        std::string s = "= " + dec(int64_t(i)) + "|" + path(int(i)) + "|" + (n.active() ? "1|" : "0|") + fixed(n.x, 2) + "|" + fixed(n.y, 2) + "|" + fixed(n.sx, 3) + "|" + fixed(n.sy, 3);
        if (n.draw >= 0) {
            const ui::Draw& d = menu->draws[n.draw];
            s += "|" + dec(d.kind) + "|" + dec(d.flags & 1) + "|" + dec(d.color) + "|" + dec(d.res) + "|" + d.text;
        }
        for (char& c : s) if (c == '\n') c = '~';
        report(s.c_str());
    }
    for (const Pref& p : prefs) report(("pref= " + p.key + "|" + (p.type == 0 ? dec(int32_t(p.value)) : p.type == 1 ? general(asf(p.value)) : p.text)).c_str());
}

std::vector<Voice>& sounds() { return voices; }

int music(float& volume) {
    volume = 1;
    static uint32_t k = klass("musicManagAdress");
    for (const Comp& c : comps) if (c.klass == k && c.node >= 0) { uint64_t s = r64(c.ptr + 40); if (s && look(s).type == kCompRef) volume = asf(comp_of(s).aux[1]); }
    return music_clip;
}

void resume() { open_scene(1, false); }

Fight fight() {
    auto name = [](const char* kind, int index) -> const char* {
        const Table& t = tables[kConst];
        size_t n = std::strlen(kind);
        for (uint32_t i = 0; index > 0 && i < t.rows; ++i)
            if (!std::strncmp(text(t[i][0]), kind, n) && int(t[i][1]) == index) return text(t[i][0]) + n;
        return nullptr;
    };
    Fight f{nullptr, {name("fight.weapon.", pref("weaponB", 0)), name("fight.weapon.", pref("weaponR", 0))}, {true, false}};
    uint32_t k = klass("MapManagerAddress");
    for (const Comp& c : comps)
        if (c.klass == k && c.node >= 0 && !r32(c.ptr + 76)) f.arena = name("fight.arena.", int(r32(c.ptr + 72)));
    // "type" is an int[4] by player: 0 is a person; stored one little-endian word per line after the header
    if (const Pref* p = find_pref("es3:type")) {
        size_t at = p->text.find('\n');
        for (int i = 0; i < 2 && at != std::string::npos && at + 9 <= p->text.size(); ++i, at = p->text.find('\n', at + 1))
            f.human[i] = p->text.compare(at + 1, 8, "00000000") == 0;
    }
    return f;
}

const char* scene() { return next_scene.empty() ? nullptr : next_scene.c_str(); }
int pref(const char* k, int def) { Pref* p = find_pref(k); return p && p->type == 0 ? int(p->value) : def; }

}  // namespace unity
