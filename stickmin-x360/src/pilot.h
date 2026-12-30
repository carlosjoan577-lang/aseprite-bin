#pragma once
#include <algorithm>
#include <cmath>
#include <utility>
#include <vector>

#include "vm/unity.h"

// The original is played with fingers. In a fight each pad moves the joystick of its player. Everywhere else the left
// stick of the first pad moves an arrow, the d-pad jumps between the things that can be pressed, A is the finger, and
// the right stick drags whatever is under the arrow.
struct Pad {
    enum Button : uint32_t { kUp = 1, kDown = 2, kLeft = 4, kRight = 8, kStart = 16, kBack = 32, kA = 64, kB = 128 };
    float lx = 0, ly = 0, rx = 0, ry = 0;  // -1..1, y up
    uint32_t buttons = 0;
};

class Pilot {
public:
    void update(const Pad (&pads)[4], float dt) {
        const Pad& p = pads[0];
        const uint32_t down = p.buttons & ~old_;
        old_ = p.buttons;
        const bool fight = unity::playing();
        for (int i = 0; i < 4; ++i) {
            float x = 0, y = 0;
            if (fight) aim(pads[i], x, y);
            unity::stick(i, x, y);
        }
        if (fight) {
            unity::pointer(x_, y_, false);
            if (down & Pad::kStart) unity::pause();
            fighting_ = true;
            return;
        }
        if (fighting_) {  // a panel opened over the fight: the arrow starts on what is closest to the middle of the screen
            fighting_ = false;
            unity::targets(all_);
            float best = 1e9f;
            for (const auto& q : all_) {
                const float d = std::hypot(q.first - 640, q.second - 360);
                if (d < best) { best = d; x_ = q.first; y_ = q.second; }
            }
            armed_ = !(p.buttons & Pad::kA);
        }
        if (down & (Pad::kStart | Pad::kB) && unity::unpause()) return;
        const float dx = zone(p.lx), dy = zone(p.ly);
        x_ = std::min(1279.0f, std::max(0.0f, x_ + dx * std::fabs(dx) * 1100 * dt));
        y_ = std::min(719.0f, std::max(0.0f, y_ - dy * std::fabs(dy) * 1100 * dt));
        if (down & Pad::kUp) jump(0, -1);
        if (down & Pad::kDown) jump(0, 1);
        if (down & Pad::kLeft) jump(-1, 0);
        if (down & Pad::kRight) jump(1, 0);
        const float rx = zone(p.rx), ry = zone(p.ry);
        if (!(p.buttons & Pad::kA)) armed_ = true;
        const bool a = armed_ && p.buttons & Pad::kA, drag = !a && (rx != 0 || ry != 0);
        if (drag) { drag_x_ -= rx * 900 * dt; drag_y_ += ry * 900 * dt; }
        else drag_x_ = drag_y_ = 0;
        unity::pointer(x_ + drag_x_, y_ + drag_y_, drag || a);
    }

    // The arrow, as triangles over everything else; empty in a fight.
    void draw(ui::Stream& s) const {
        s.corners.clear(); s.batches.clear(); s.styles.clear();
        if (fighting_) return;
        static const float shape[7][2] = {{0, 0}, {0, 26}, {6, 20.5f}, {10, 29}, {14.5f, 27}, {10.5f, 18.5f}, {18.5f, 18.5f}};
        static const uint8_t faces[5][3] = {{0, 1, 2}, {0, 2, 5}, {0, 5, 6}, {2, 3, 4}, {2, 4, 5}};
        for (int pass = 0; pass < 5; ++pass) {  // the black edge is the arrow moved each way, the white one goes on top
            static const float move[5][2] = {{-2, -1}, {2, 1}, {-1, 2}, {1, -2}, {0, 0}};
            for (const auto& f : faces)
                for (int k : f) {
                    const uint8_t v = pass == 4 ? 255 : 0;
                    s.corners.push_back({(x_ + shape[k][0] + move[pass][0]) / 640 - 1, (y_ + shape[k][1] + move[pass][1]) / 360 - 1, 0, 0, {v, v, v, 255}});
                }
        }
        s.batches.push_back({-1, -1, -1, {0, 0, 1280, 720}, 0, uint32_t(s.corners.size())});
    }

private:
    static float zone(float v) { return v > -0.25f && v < 0.25f ? 0.0f : v; }

    // Either stick or the d-pad: the original has one joystick to walk, jump and strike.
    static void aim(const Pad& p, float& x, float& y) {
        const float l = std::hypot(p.lx, p.ly), r = std::hypot(p.rx, p.ry);
        if (p.buttons & 15) { x = float(!!(p.buttons & Pad::kRight)) - float(!!(p.buttons & Pad::kLeft)); y = float(!!(p.buttons & Pad::kUp)) - float(!!(p.buttons & Pad::kDown)); }
        else if (l >= r) { x = p.lx; y = p.ly; }
        else { x = p.rx; y = p.ry; }
        const float n = std::hypot(x, y);
        if (n < 0.25f) x = y = 0;
        else if (n > 1) { x /= n; y /= n; }
    }

    void jump(int dx, int dy) {
        unity::targets(all_);
        float best = 1e9f, bx = x_, by = y_;
        for (const auto& q : all_) {
            float cx, cy;
            if (!unity::hot(q.first, q.second, cx, cy) || std::fabs(cx - q.first) + std::fabs(cy - q.second) > 2) continue;  // covered
            const float u = (q.first - x_) * float(dx) + (q.second - y_) * float(dy);
            const float v = std::fabs((q.first - x_) * float(dy)) + std::fabs((q.second - y_) * float(dx));
            if (u > 4 && u + 1.5f * v < best) { best = u + 1.5f * v; bx = q.first; by = q.second; }
        }
        x_ = bx; y_ = by;
    }

    float x_ = 640, y_ = 360, drag_x_ = 0, drag_y_ = 0;
    uint32_t old_ = 0;
    bool fighting_ = false, armed_ = true;
    std::vector<std::pair<float, float>> all_;
};
