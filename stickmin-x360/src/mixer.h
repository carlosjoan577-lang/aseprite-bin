#pragma once
#include <algorithm>
#include <cstdint>

#include "pack.h"

// One looping track plus one-shot effects, mixed to the format the Xenon DAC takes (s16 LE stereo).
class Mixer {
public:
    explicit Mixer(const pack::Pack& p) : p_(p), track_(p.music) {}

    void music(int id, int gain) {  // gain: 256 is full scale
        if (id != track_) { track_ = id; music_at_ = 0; }
        music_gain_ = gain;
    }

    void play(int id, int gain = 256) {
        if (id < 0) return;
        Voice& v = voices_[next_++ % kVoices];
        v.s = &p_.sounds[id];
        v.at = 0;
        v.gain = gain;
    }

    void mix(uint8_t* out, uint32_t frames) {
        const pack::Sound* m = track_ >= 0 && track_ < int(p_.sounds.size()) ? &p_.sounds[track_] : nullptr;
        for (uint32_t i = 0; i < frames; ++i) {
            for (int ch = 0; ch < 2; ++ch) {
                int acc = m ? sample(*m, music_at_, ch) * music_gain_ / 256 : 0;
                for (const Voice& v : voices_)
                    if (v.s) acc += sample(*v.s, v.at, ch) * v.gain / 256;
                acc = std::min(32767, std::max(-32768, acc));
                *out++ = uint8_t(acc);
                *out++ = uint8_t(acc >> 8);
            }
            if (m && ++music_at_ >= m->frames) music_at_ = 0;
            for (Voice& v : voices_)
                if (v.s && ++v.at == v.s->frames) v.s = nullptr;
        }
    }

private:
    static constexpr int kVoices = 4;
    struct Voice { const pack::Sound* s = nullptr; uint32_t at = 0; int gain = 256; };

    static int sample(const pack::Sound& s, uint32_t at, int ch) {
        const uint8_t* b = s.pcm + size_t(at) * 4 + ch * 2;
        return int16_t(uint16_t(b[0] << 8 | b[1]));
    }

    const pack::Pack& p_;
    Voice voices_[kVoices];
    unsigned next_ = 0;
    uint32_t music_at_ = 0;
    int track_, music_gain_ = 102;
};
