#pragma once
#include <cstddef>
#include <cstdint>
#include <string>
#include <vector>

namespace draw {
struct Target {  // linear, in Xenos framebuffer word order (B<<24 | G<<16 | R<<8)
    int w, h;
    std::vector<uint32_t> px;
};
}  // namespace draw

// Scene graph of the original menu (XPM1, written by tools/xmenu.py) and its software renderer.
namespace ui {

enum NodeFlags : uint32_t { kActive = 1, kClip = 2, kOverlay = 4, kCanvas = 8 };
enum DrawKind : uint32_t { kImage = 1, kTmp, kText, kSprite, kMesh };

struct Affine {
    float a = 1, b = 0, c = 0, d = 1, x = 0, y = 0;  // X = a*x + c*y + x ; Y = b*x + d*y + y
    float px(float u, float v) const { return a * u + c * v + x; }
    float py(float u, float v) const { return b * u + d * v + y; }
    Affine operator*(const Affine& n) const {
        return {a * n.a + c * n.b, b * n.a + d * n.b, a * n.c + c * n.d, b * n.c + d * n.d, px(n.x, n.y), py(n.x, n.y)};
    }
};

struct Rect { float x, y, w, h; };
struct Tint { uint32_t r, g, b, a; };  // premultiplied factors
struct Clip { int x0 = 0, y0 = 0, x1 = 0, y1 = 0; };

// Decoded text: one entry per character, style tags already applied.
struct Char { uint32_t code, color; float size; bool bold; };
struct Line { size_t from, to; float width; };

// What a frame is made of when a GPU draws it: triangles in clip space, in order, cut where the state changes.
// Everything blends with source + destination * (1 - source alpha); additive triangles have no alpha.
struct Corner { float x, y, u, v; uint8_t color[4]; };  // colour: R, G, B, A, premultiplied
struct TextStyle { float face[4], line[4], under[4], scale, bias, outline, soft, outline_alpha, uscale, ubias, has_under, ux, uy, alpha, zero; };
struct Batch { int image, font, style; Clip clip; uint32_t first, count; };  // image -1 and font -1: plain colour
constexpr int kFilm = -2;  // Batch::image: the picture given to gpu::film
struct Stream {
    std::vector<Corner> corners;
    std::vector<Batch> batches;
    std::vector<TextStyle> styles;  // of the text batches
};

struct Surface {  // where a thread paints, and its scratch space
    Stream* out = nullptr;  // records instead of painting
    uint32_t* px = nullptr;
    int w = 0;
    Clip box{};
    std::vector<Char> chars;
    std::vector<Line> lines;
    struct Span { float at, size, from; };  // a piece of a tiled sprite: in the renderer, and where it starts in the sprite (left or bottom)
    std::vector<Span> across, up;
};

struct Bitmap { int w = 0, h = 0; const uint32_t* px = nullptr; };

struct Image {
    int w, h;
    Bitmap mip[6];  // premultiplied; level 0 lives in the pack, the rest is built on first use
    std::vector<uint32_t> store;
    float border[4];  // left, bottom, right, top in pixels
    float ppu, pivot_x, pivot_y;
    uint32_t far = 0;         // place in the art file when the pixels are not in memory, see tools/vm/art.py
    std::vector<uint32_t> base;  // level 0 of those, once read
    uint32_t used = 0;        // frame that last drew it
};

struct Vertex { float x, y, u, v; uint32_t color; };  // screen reference space, texture 0..1, R<<24 | G<<16 | B<<8 | A
struct Mesh {  // particles, trails and lines: three vertices to a triangle
    int layer, order;
    float z;
    int res;  // image, -1: plain
    bool add;
    std::vector<Vertex> v;
};
struct Camera { float x = 0, y = 0, size = 5; uint32_t back = 0x31304DFF; };  // world units

struct Glyph { uint32_t code; float u, v, w, h, bx, by, advance; };

struct Font {
    int w, h;
    const uint8_t* px;
    float point, line, ascent, descent, grad;
    std::vector<Glyph> glyphs;  // sorted by code
    const Glyph* find(uint32_t code) const;
};

struct Material {
    uint32_t face, outline, underlay;
    bool has_underlay;
    float outline_width, outline_soft, dilate, under_x, under_y, under_dilate, under_soft, ratio_a, ratio_c;
    float weight_normal, weight_bold, sharpness;
};

struct Draw {
    uint32_t kind;
    int res;         // image or font
    uint32_t color;  // R<<24 | G<<16 | B<<8 | A
    uint32_t flags;  // bit 0: enabled, others per kind
    int order;
    std::string text;
    uint32_t w[18];
    float f(int i) const;
    uint32_t effect, effect_color;
    float effect_x, effect_y;
    mutable float fit = 0;  // font size chosen by auto sizing
    mutable uint32_t fit_of = 0;  // the text and box it was chosen for
};

struct Node {
    const char* name;
    int parent, draw, order;
    uint32_t flags, id;  // id: object id in the original scene
    float x, y;          // pivot position in the parent's space
    float m[4];          // projected rotation, row major
    float sx, sy;
    Rect rect;           // around the pivot
    float z = 0, sz = 1; // depth, only used to order world space renderers
    uint32_t tint = 0xFFFFFFFF;
    int first = -1, next = -1;
    bool active() const { return flags & kActive; }
};

class Menu {
public:
    // Same contract as pack::parse. The buffer must outlive the menu.
    const char* parse(uint8_t* data, size_t size);

    int find(uint32_t id) const;                       // node index by original object id, -1 when absent
    int find(const char* path) const;                  // "Canvas/SafeAreaFitter/Titre"
    bool visible(int n) const;                         // active along the whole chain
    Affine world(int n) const;                         // local space to screen pixels
    void show(int n, bool on);
    Affine eye() const;                                // reference pixels to screen pixels under the camera
    // Pixels of far images: called with the unit offset and size, returns false when they cannot be read.
    bool (*fetch)(uint32_t offset, uint8_t* out, size_t size) = nullptr;
    Camera camera;
    bool live = false;                                 // everything moves: no partial redraws
    std::vector<Mesh> meshes;
    // A frame is begin() on one thread, then run() for every job on any number of threads.
    int begin(draw::Target& t);
    void run(draw::Target& t, int job, Surface& s);
    int pixels(int job) const { return (jobs_[job].x1 - jobs_[job].x0) * (jobs_[job].y1 - jobs_[job].y0); }
    void render(draw::Target& t);  // the whole frame on this thread
    bool record(Stream& s);        // the frame for a GPU instead; false when nothing changed since the last one
    bool pixels(int image, std::vector<Bitmap>& levels);  // of an image that lives in the pack, all its levels
    void background(float rgba[4]) const;
    void forget(int image);        // drops what pixels() built
    // topmost drawable under a screen pixel that ok() accepts, -1 when there is none
    int hit(float x, float y, bool (*ok)(int node, void* arg), void* arg);

    std::vector<Node> nodes;
    std::vector<Draw> draws;
    std::vector<Image> images;
    std::vector<Font> fonts;
    std::vector<Material> materials;
    bool dirty = true;

private:
    struct Item { int64_t key; int node; Affine m; Clip clip; float z; };  // node < 0: mesh ~node
    void gather();
    void collect(int n, const Affine& parent, bool overlay, int order, Clip clip, float z, float sz);
    Affine local(const Node& n, bool root, bool world_space) const;
    void paint(Surface& t, const Item& it);
    bool load(Image& img);
    void image(Surface& t, const Item& it, const Node& n, const Draw& d);
    void slice(Surface& t, const Item& it, Image& img, const Affine& m, const Rect& r, float ppu, bool centre, Tint c);
    void tmp(Surface& t, const Item& it, const Node& n, const Draw& d);
    void legacy(Surface& t, const Item& it, const Node& n, const Draw& d);
    const Bitmap& level(Image& img, float scale);
    const Bitmap* level(const Surface& t, Image& img, float scale) { return t.out ? nullptr : &level(img, scale); }
    void measure(const Item& it);

    uint32_t state_of(const Item& it) const;

    struct Seen { uint32_t frame = 0, rank = 0, state = 0; Clip box; };
    std::vector<Item> items_;
    std::vector<Seen> seen_;  // by node, what the last frame showed
    std::vector<int> last_;
    std::vector<Clip> jobs_;
    uint32_t frame_ = 1;
    Affine eye_;
    Surface pen_;
};

}  // namespace ui
