#pragma once
#include <pthread.h>

#include <algorithm>
#include <cstdint>
#include <cstring>
#include <vector>

#include "vm/unity.h"

// The game's sounds, mixed at 48 kHz. Those of the menu are in memory; the fight's come from sound.xpk when something
// first plays them and stay in a fixed arena until others need the room. Three threads meet here: the game posts, the
// audio thread mixes and a thread for the disk pumps.
class Mixer {
public:
    using Read = bool (*)(uint64_t at, uint8_t* out, size_t size);

    bool start(Read read, size_t arena) {
        read_ = read;
        size_ = arena;
        arena_ = static_cast<uint8_t*>(::operator new(arena));
        const vm::Table& t = vm::tables[vm::kAudio];
        clips_.resize(t.rows);
        for (uint32_t i = 0; i < t.rows; ++i) {
            Clip& c = clips_[i];
            c.frames = t[i][1];
            if (t[i][0] >> 31) c.far = uint64_t(t[i][0] & 0x7FFFFFFFu) * 32;
            else { c.pcm = vm::pcm + t[i][0]; c.ready = c.frames; c.near = true; }
        }
        return pthread_mutex_init(&lock_, nullptr) == 0;
    }

    // The game's thread, once a frame.
    void post(std::vector<unity::Voice>& list, int music, float volume, bool quiet) {
        pthread_mutex_lock(&lock_);
        for (const unity::Voice& v : list) take(v);
        if (music != music_) {
            music_ = music;
            silence(kMusic);
            if (music >= 0) { unity::Voice v{music, volume}; v.loop = true; v.source = kMusic; take(v); }
        }
        for (Voice& v : voices_) if (v.clip >= 0 && v.source == kMusic) v.gain = volume;
        quiet_ = quiet;
        pthread_mutex_unlock(&lock_);
        list.clear();
    }

    // The sound of a film replaces the game's: samples go in as they are read, and seen() is where the listener is.
    void film(bool on) {
        pthread_mutex_lock(&lock_);
        film_ = on;
        film_in_ = film_out_ = 0;
        if (on && reel_.empty()) reel_.resize(kReel * 4);
        pthread_mutex_unlock(&lock_);
    }
    bool film_room(uint32_t frames) const { return film_in_ - film_out_ + frames <= kReel; }
    void film_push(const uint8_t* pcm, uint32_t frames) {
        pthread_mutex_lock(&lock_);
        for (uint32_t i = 0; i < frames; ++i) std::memcpy(&reel_[size_t((film_in_ + i) % kReel) * 4], pcm + size_t(i) * 4, 4);
        film_in_ += frames;
        pthread_mutex_unlock(&lock_);
    }
    uint32_t film_seen() const { return film_out_; }

    // One block; left and right are apart. The audio thread.
    void mix(float* left, float* right, uint32_t frames) {
        std::fill(left, left + frames, 0.0f);
        std::fill(right, right + frames, 0.0f);
        pthread_mutex_lock(&lock_);
        ++clock_;
        if (film_) {
            for (uint32_t i = 0; i < frames && film_out_ != film_in_; ++i, film_out_ = film_out_ + 1) {
                const uint8_t* p = &reel_[size_t(film_out_ % kReel) * 4];
                left[i] = sample(p) * (1.0f / 32768.0f);
                right[i] = sample(p + 2) * (1.0f / 32768.0f);
            }
        } else if (!quiet_)
            for (Voice& v : voices_)
                if (v.clip >= 0 && !run(v, left, right, frames)) end(v);
        pthread_mutex_unlock(&lock_);
        for (uint32_t i = 0; i < frames; ++i) {
            left[i] = std::min(1.0f, std::max(-1.0f, left[i]));
            right[i] = std::min(1.0f, std::max(-1.0f, right[i]));
        }
    }

    // Reads one piece of a sound that is wanted; false when there is nothing to read. The disk's thread.
    bool pump() {
        pthread_mutex_lock(&lock_);
        int pick = -1;
        for (size_t k = 1; k <= clips_.size() && pick < 0; ++k) {  // in turns, so that a tune does not hold back a punch
            const size_t i = (last_ + k) % clips_.size();
            Clip& c = clips_[i];
            if (!c.wanted || c.ready == c.frames) continue;
            if (!c.pcm && !place(c)) continue;
            pick = int(i);
        }
        if (pick < 0) { pthread_mutex_unlock(&lock_); return false; }
        last_ = size_t(pick);
        Clip& c = clips_[size_t(pick)];
        c.reading = true;
        const uint32_t from = c.ready, n = std::min(kPiece, c.frames - from);
        pthread_mutex_unlock(&lock_);
        const bool good = read_(c.far + uint64_t(from) * 4, const_cast<uint8_t*>(c.pcm) + size_t(from) * 4, size_t(n) * 4);
        pthread_mutex_lock(&lock_);
        c.reading = false;
        if (good) c.ready = from + n;
        else { c.wanted = false; c.broken = true; }
        pthread_mutex_unlock(&lock_);
        return true;
    }

    int playing() const { int n = 0; for (const Voice& v : voices_) n += v.clip >= 0; return n; }

private:
    static constexpr int kVoices = 32;  // as many as Unity plays at once
    static constexpr uint32_t kMusic = 1, kPiece = 32768, kReel = 65536;
    struct Clip {
        const uint8_t* pcm = nullptr;
        uint64_t far = 0;
        uint32_t frames = 0, ready = 0, used = 0;
        int users = 0;
        bool near = false, wanted = false, reading = false, broken = false;
    };
    struct Voice {
        int clip = -1;
        uint32_t source = 0, wait = 0, born = 0;
        uint64_t at = 0, step = 0;  // 32.32
        float gain = 0;
        bool loop = false;
    };

    void end(Voice& v) { --clips_[size_t(v.clip)].users; v.clip = -1; }
    void silence(uint32_t source) { for (Voice& v : voices_) if (v.clip >= 0 && v.source == source) end(v); }

    void take(const unity::Voice& v) {
        if (v.clip < 0) {
            if (v.stop) silence(v.source);
            else for (Voice& o : voices_) if (o.clip >= 0 && o.source == v.source && o.loop) o.gain = v.volume;
            return;
        }
        if (size_t(v.clip) >= clips_.size() || !(v.pitch > 0)) return;
        Clip& c = clips_[size_t(v.clip)];
        if (!c.frames || c.broken) return;
        if (v.restart) silence(v.source);
        Voice* to = nullptr;
        for (Voice& o : voices_) if (o.clip < 0) { to = &o; break; }
        if (!to) {
            for (Voice& o : voices_) if (!o.loop && (!to || o.born < to->born)) to = &o;
            if (!to) return;
            end(*to);
        }
        ++c.users;
        c.wanted = true;
        *to = {v.clip, v.source, uint32_t(std::max(0.0f, v.delay) * 48000), ++births_, 0, uint64_t(double(std::min(v.pitch, 8.0f)) * 4294967296.0), v.volume, v.loop};
    }

    // Adds the voice; false once it is over.
    bool run(Voice& v, float* left, float* right, uint32_t frames) {
        Clip& c = clips_[size_t(v.clip)];
        c.used = clock_;
        if (c.broken) return false;
        uint32_t i = 0;
        if (v.wait) { i = std::min(v.wait, frames); v.wait -= i; }
        if (c.ready < std::min(c.frames, 4096u)) return true;
        const float gain = v.gain * (1.0f / 32768.0f);
        for (; i < frames; ++i) {
            uint32_t at = uint32_t(v.at >> 32);
            if (at >= c.frames) {
                if (!v.loop) return false;
                v.at -= uint64_t(c.frames) << 32;
                at = uint32_t(v.at >> 32);
                if (at >= c.frames) { v.at = 0; at = 0; }
            }
            if (at >= c.ready) return true;  // the disk is behind
            const uint8_t* p = c.pcm + size_t(at) * 4;
            float l = sample(p), r = sample(p + 2);
            if (const uint32_t f = uint32_t(v.at); f && at + 1 < c.ready) {
                const float k = float(f) * (1.0f / 4294967296.0f);
                l += (sample(p + 4) - l) * k;
                r += (sample(p + 6) - r) * k;
            }
            left[i] += l * gain;
            right[i] += r * gain;
            v.at += v.step;
        }
        return true;
    }

    static float sample(const uint8_t* b) { return float(int16_t(uint16_t(b[0] << 8 | b[1]))); }

    // Finds room in the arena, taking it from what has been silent for longest.
    bool place(Clip& c) {
        const size_t need = (size_t(c.frames) * 4 + 31) & ~size_t(31);
        if (need > size_) { c.broken = true; return false; }
        for (;;) {
            std::sort(here_.begin(), here_.end(), [&](int a, int b) { return clips_[size_t(a)].pcm < clips_[size_t(b)].pcm; });
            size_t at = 0;
            for (int k : here_) {
                const Clip& o = clips_[size_t(k)];
                const size_t from = size_t(o.pcm - arena_);
                if (from - at >= need) break;
                at = from + ((size_t(o.frames) * 4 + 31) & ~size_t(31));
            }
            if (size_ - at >= need) {
                c.pcm = arena_ + at;
                here_.push_back(int(&c - clips_.data()));
                return true;
            }
            size_t oldest = here_.size();
            for (size_t k = 0; k < here_.size(); ++k) {
                const Clip& o = clips_[size_t(here_[k])];
                if (o.users || o.reading) continue;
                if (oldest == here_.size() || o.used < clips_[size_t(here_[oldest])].used) oldest = k;
            }
            if (oldest == here_.size()) return false;
            Clip& o = clips_[size_t(here_[oldest])];
            o.pcm = nullptr;
            o.ready = 0;
            o.wanted = false;
            here_.erase(here_.begin() + long(oldest));
        }
    }

    Read read_ = nullptr;
    uint8_t* arena_ = nullptr;
    size_t size_ = 0, last_ = 0;
    std::vector<Clip> clips_;
    std::vector<int> here_;
    Voice voices_[kVoices];
    pthread_mutex_t lock_;
    uint32_t clock_ = 0, births_ = 0;
    int music_ = -1;
    bool quiet_ = false, film_ = false;
    volatile uint32_t film_in_ = 0, film_out_ = 0;  // in frames, since the film began
    std::vector<uint8_t> reel_;
};
