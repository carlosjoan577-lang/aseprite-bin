#pragma once
#include <algorithm>
#include <cstdint>

#include "pack.h"

// One looping track plus one-shot effects, mixed to the format the Xenon DAC takes (s16 LE stereo).
class Mixer {
public:
    explicit Mixer(const pack::Pack& p) : p_(p) {}

    void play(int id) {
        if (id < 0) return;
        Voice& v = voices_[next_++ % kVoices];
        v.s = &p_.sounds[id];
        v.at = 0;
    }

    void mix(uint8_t* out, uint32_t frames) {
        const pack::Sound* m = p_.music >= 0 ? &p_.sounds[p_.music] : nullptr;
        for (uint32_t i = 0; i < frames; ++i) {
            for (int ch = 0; ch < 2; ++ch) {
                int acc = m ? sample(*m, music_at_, ch) * 2 / 5 : 0;
                for (const Voice& v : voices_)
                    if (v.s) acc += sample(*v.s, v.at, ch);
                acc = std::min(32767, std::max(-32768, acc));
                *out++ = uint8_t(acc);
                *out++ = uint8_t(acc >> 8);
            }
            if (m && ++music_at_ == m->frames) music_at_ = 0;
            for (Voice& v : voices_)
                if (v.s && ++v.at == v.s->frames) v.s = nullptr;
        }
    }

private:
    static constexpr int kVoices = 4;
    struct Voice { const pack::Sound* s = nullptr; uint32_t at = 0; };

    static int sample(const pack::Sound& s, uint32_t at, int ch) {
        const uint8_t* b = s.pcm + size_t(at) * 4 + ch * 2;
        return int16_t(uint16_t(b[0] << 8 | b[1]));
    }

    const pack::Pack& p_;
    Voice voices_[kVoices];
    unsigned next_ = 0;
    uint32_t music_at_ = 0;
};
