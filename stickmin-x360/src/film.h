#pragma once
#include <cstdint>
#include <deque>
#include <vector>

#include "mixer.h"
#include "ui.h"

// A film for the buttons that offer a reward (written by tools/film.py). Big-endian words: SDV1, width, height, sound
// frames to a picture, pictures; then for each picture its BC1 blocks and its 48 kHz stereo s16 sound, padded to 32 bytes.
class Film {
public:
    using Read = bool (*)(int file, uint64_t at, uint8_t* out, size_t size);

    bool open(Read read, int file, Mixer& mixer) {
        uint8_t h[20];
        read_ = read; file_ = file; mixer_ = &mixer;
        queue_.clear();
        next_ = shown_ = 0;
        if (!read_(file_, 0, h, sizeof h) || word(h) != 0x53445631) return false;
        w_ = word(h + 4); h_ = word(h + 8); sound_ = word(h + 12); count_ = word(h + 16);
        if (w_ < 16 || h_ < 16 || w_ > 1280 || h_ > 720 || w_ % 4 || h_ % 4 || sound_ < 800 || sound_ > 8000 || !count_) return false;
        blocks_ = size_t(w_) * h_ / 2;
        record_ = (blocks_ + size_t(sound_) * 4 + 31) & ~size_t(31);
        mixer_->film(true);
        return true;
    }

    // Once a frame: the picture to show, null when the film is over.
    const uint8_t* step() {
        for (int i = 0; i < 3 && next_ < count_ && queue_.size() < 8 && mixer_->film_room(sound_); ++i) {
            queue_.emplace_back(record_);
            if (!read_(file_, 32 + uint64_t(next_) * record_, queue_.back().data(), record_)) { queue_.pop_back(); next_ = count_; break; }
            mixer_->film_push(queue_.back().data() + blocks_, sound_);
            ++next_;
        }
        const uint32_t now = mixer_->film_seen() / sound_;
        while (queue_.size() > 1 && shown_ < now) { queue_.pop_front(); ++shown_; }
        if (queue_.empty() || (next_ >= count_ && now >= next_)) return nullptr;
        return queue_.front().data();
    }

    void close() { mixer_->film(false); queue_.clear(); }
    uint32_t width() const { return w_; }
    uint32_t height() const { return h_; }

    // The whole picture in the middle of the screen.
    void draw(ui::Stream& s) const {
        s.corners.clear(); s.batches.clear(); s.styles.clear();
        const float k = std::min(1280.0f / float(w_), 720.0f / float(h_)), x = float(w_) * k / 1280, y = float(h_) * k / 720;
        static const uint8_t order[6] = {0, 1, 2, 1, 3, 2};
        for (int i : order) s.corners.push_back({i & 1 ? x : -x, i & 2 ? y : -y, float(i & 1), float(i >> 1), {255, 255, 255, 255}});
        s.batches.push_back({ui::kFilm, -1, -1, {0, 0, 1280, 720}, 0, 6});
    }

private:
    static uint32_t word(const uint8_t* p) { return uint32_t(p[0]) << 24 | uint32_t(p[1]) << 16 | uint32_t(p[2]) << 8 | p[3]; }
    Read read_ = nullptr;
    int file_ = -1;
    Mixer* mixer_ = nullptr;
    uint32_t w_ = 0, h_ = 0, sound_ = 0, count_ = 0, next_ = 0, shown_ = 0;
    size_t blocks_ = 0, record_ = 0;
    std::deque<std::vector<uint8_t>> queue_;
};
