// Xbox 360 title front end, on xSDK and Vulkan4Xenon: the game's own code (src/vm) with the console's pads, screen,
// sound and disk. Everything it reads lies next to the XEX: menu.xpk, code.xpk, art.xpk, sound.xpk and ads/*.sdv.
#include <algorithm>
#include <cstring>
#include <string>

#include <dirent.h>
#include <fcntl.h>
#include <pthread.h>
#include <unistd.h>

#include "film.h"
#include "gpu/gpu.h"
#include "mixer.h"
#include "pilot.h"
#include "vm/unity.h"
#include "xbox/platform.h"
#include "xbox/video.h"
#include "xsdk/audio.h"
#include "xsdk/kernel.h"
#include "xsdk/log.h"
#include "xsdk/thread.h"

namespace {

using platform::sleep_ms;

// --- sound and disk, each on a thread of its own ---------------------------------------------------------------------

constexpr size_t kSoundRoom = 40u << 20;
Mixer mixer;
int art, sound;

uint32_t audio_main(void*) {
    float* out;
    while (NT_SUCCESS(xsdk_audio_next_frame(1000, &out))) {
        std::fill(out, out + XSDK_AUDIO_FRAME_FLOATS, 0.0f);
        mixer.mix(out, out + XSDK_AUDIO_FRAME_SAMPLES, XSDK_AUDIO_FRAME_SAMPLES);
        xsdk_audio_queue_frame();
    }
    return 0;
}

struct {
    pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
    std::vector<uint8_t> data;
    bool waiting = false, writing = false;
} progress;

bool keep(const uint8_t* data, size_t size) {
    pthread_mutex_lock(&progress.lock);
    progress.data.assign(data, data + size);
    progress.waiting = true;
    pthread_mutex_unlock(&progress.lock);
    return true;
}

uint32_t disk_main(void*) {
    std::vector<uint8_t> data;
    for (;;) {
        bool some = false;
        pthread_mutex_lock(&progress.lock);
        if (progress.waiting) { data.swap(progress.data); progress.waiting = false; progress.writing = some = true; }
        pthread_mutex_unlock(&progress.lock);
        if (some) {
            static bool told;
            if (!platform::store_save(data) && !told) { told = true; xsdk_log_write("the progress cannot be saved here"); }
            pthread_mutex_lock(&progress.lock);
            progress.writing = false;
            pthread_mutex_unlock(&progress.lock);
        }
        if (!mixer.pump() && !some) sleep_ms(2);
    }
}

void start_threads() {
    HANDLE thread;
    if (!NT_SUCCESS(xsdk_thread_create_on(&thread, 0, disk_main, nullptr, 2))) xsdk_log_write("no disk thread");
    if (!NT_SUCCESS(xsdk_audio_open(0)) || !NT_SUCCESS(xsdk_thread_create_on(&thread, 0, audio_main, nullptr, 4))) xsdk_log_write("no audio");
}

[[noreturn]] void leave() {
    for (int i = 0; i < 300; ++i) {  // let the last save reach the disk
        pthread_mutex_lock(&progress.lock);
        const bool busy = progress.waiting || progress.writing;
        pthread_mutex_unlock(&progress.lock);
        if (!busy) break;
        sleep_ms(10);
    }
    (void)xsdk_audio_close();
    _exit(0);  // the other threads still use what static destructors would take away
}

// --- pads ------------------------------------------------------------------------------------------------------------

void read_pads(Pad (&pads)[4]) {
    for (int i = 0; i < 4; ++i) {
        INPUT_STATE st{};
        Pad& p = pads[i];
        p = {};
        if (XamInputGetState(uint32_t(i), 0, &st) != ERROR_SUCCESS) continue;
        const INPUT_GAMEPAD& g = st.gamepad;
        p.lx = float(g.thumb_lx) / 32767; p.ly = float(g.thumb_ly) / 32767;
        p.rx = float(g.thumb_rx) / 32767; p.ry = float(g.thumb_ry) / 32767;
        static const struct { uint16_t from; uint32_t to; } map[] = {
            {INPUT_GAMEPAD_DPAD_UP, Pad::kUp}, {INPUT_GAMEPAD_DPAD_DOWN, Pad::kDown}, {INPUT_GAMEPAD_DPAD_LEFT, Pad::kLeft}, {INPUT_GAMEPAD_DPAD_RIGHT, Pad::kRight},
            {INPUT_GAMEPAD_START, Pad::kStart}, {INPUT_GAMEPAD_BACK, Pad::kBack}, {INPUT_GAMEPAD_A, Pad::kA}, {INPUT_GAMEPAD_B, Pad::kB}};
        for (const auto& m : map) if (g.buttons & m.from) p.buttons |= m.to;
    }
    if ((pads[0].buttons & Pad::kStart) && (pads[0].buttons & Pad::kBack)) leave();
}

// --- messages --------------------------------------------------------------------------------------------------------

// 5x7 capitals, digits and the punctuation of file names, one byte per row.
struct Glyph { char c; uint8_t row[7]; };
constexpr Glyph kFont[] = {
    {'A', {14, 17, 17, 31, 17, 17, 17}}, {'B', {30, 17, 17, 30, 17, 17, 30}}, {'C', {14, 17, 16, 16, 16, 17, 14}},
    {'D', {30, 17, 17, 17, 17, 17, 30}}, {'E', {31, 16, 16, 30, 16, 16, 31}}, {'F', {31, 16, 16, 30, 16, 16, 16}},
    {'G', {14, 17, 16, 23, 17, 17, 15}}, {'H', {17, 17, 17, 31, 17, 17, 17}}, {'I', {14, 4, 4, 4, 4, 4, 14}},
    {'J', {7, 2, 2, 2, 2, 18, 12}},      {'K', {17, 18, 20, 24, 20, 18, 17}}, {'L', {16, 16, 16, 16, 16, 16, 31}},
    {'M', {17, 27, 21, 21, 17, 17, 17}}, {'N', {17, 25, 21, 19, 17, 17, 17}}, {'O', {14, 17, 17, 17, 17, 17, 14}},
    {'P', {30, 17, 17, 30, 16, 16, 16}}, {'Q', {14, 17, 17, 17, 21, 18, 13}}, {'R', {30, 17, 17, 30, 20, 18, 17}},
    {'S', {15, 16, 16, 14, 1, 1, 30}},   {'T', {31, 4, 4, 4, 4, 4, 4}},       {'U', {17, 17, 17, 17, 17, 17, 14}},
    {'V', {17, 17, 17, 17, 17, 10, 4}},  {'W', {17, 17, 17, 21, 21, 27, 17}}, {'X', {17, 17, 10, 4, 10, 17, 17}},
    {'Y', {17, 17, 10, 4, 4, 4, 4}},     {'Z', {31, 1, 2, 4, 8, 16, 31}},     {'0', {14, 17, 19, 21, 25, 17, 14}},
    {'1', {4, 12, 4, 4, 4, 4, 14}},      {'2', {14, 17, 1, 2, 4, 8, 31}},     {'3', {30, 1, 1, 14, 1, 1, 30}},
    {'4', {2, 6, 10, 18, 31, 2, 2}},     {'5', {31, 16, 30, 1, 1, 17, 14}},   {'6', {14, 16, 16, 30, 17, 17, 14}},
    {'7', {31, 1, 2, 4, 8, 8, 8}},       {'8', {14, 17, 17, 14, 17, 17, 14}}, {'9', {14, 17, 17, 15, 1, 1, 14}},
    {'/', {1, 2, 2, 4, 8, 8, 16}}, {'.', {0, 0, 0, 0, 0, 12, 12}},      {':', {0, 12, 12, 0, 12, 12, 0}},    {'\\', {16, 16, 8, 4, 2, 1, 1}},
    {'-', {0, 0, 0, 31, 0, 0, 0}},
};


void write(ui::Stream& s, float x, float y, const char* text) {
    constexpr float kSize = 4;
    for (; *text; ++text, x += 6 * kSize) {
        const char c = *text >= 'a' && *text <= 'z' ? char(*text - 32) : *text;
        for (const Glyph& g : kFont) {
            if (g.c != c) continue;
            for (int py = 0; py < 7; ++py)
                for (int px = 0; px < 5; ++px) {
                    if (!(g.row[py] >> (4 - px) & 1)) continue;
                    static const uint8_t order[6] = {0, 1, 2, 1, 3, 2};
                    for (int k : order)
                        s.corners.push_back({(x + float(px + (k & 1)) * kSize) / 640 - 1, (y + float(py + (k >> 1)) * kSize) / 360 - 1, 0, 0, {255, 255, 255, 255}});
                }
        }
    }
}

constexpr float kBlue[4] = {0, 0.125f, 0.376f, 1}, kBlack[4] = {0, 0, 0, 1};

void message(const char* title, const char* what, const char* detail) {
    static ui::Stream s;
    s.corners.clear(); s.batches.clear();
    write(s, 80, 260, title);
    write(s, 80, 330, what);
    write(s, 80, 380, detail);
    s.batches.push_back({-1, -1, -1, {0, 0, 1280, 720}, 0, uint32_t(s.corners.size())});
    const ui::Stream* one = &s;
    video::present(nullptr, &one, 1, kBlue);
}

void show_error(const char* what, const char* detail) {
    for (int i = 0; i < 200; ++i) { message("stickmin cannot start", what, detail); sleep_ms(50); }
}

// --- the game --------------------------------------------------------------------------------------------------------

uint32_t dice() { return uint32_t(platform::now_ns() / 1000) * 2654435761u >> 8; }

// One of the films in ads/, to its end. Without films the reward comes at once.
void play_film() {
    std::vector<std::string> films;
    if (DIR* dir = opendir("game:/ads")) {
        while (const dirent* e = readdir(dir)) {
            const std::string n = e->d_name;
            if (n.size() > 4 && n.compare(n.size() - 4, 4, ".sdv") == 0) films.push_back("game:/ads/" + n);
        }
        closedir(dir);
    }
    if (films.empty()) { xsdk_log_write("no films in ads/"); return; }
    const std::string& path = films[dice() % films.size()];
    const int file = open(path.c_str(), O_RDONLY);
    static Film film;
    if (file < 0 || !film.open(platform::read_at, file, mixer)) xsdk_log_write("cannot play %s", path.c_str());
    else {
        static ui::Stream s;
        film.draw(s);
        const ui::Stream* one = &s;
        Pad pads[4];
        while (const uint8_t* picture = film.step()) {
            read_pads(pads);
            gpu::film(picture, film.width(), film.height());
            video::present(nullptr, &one, 1, kBlack);
        }
        film.close();
    }
    if (file >= 0) close(file);
}

struct Load {  // milliseconds spent, told in the log now and then
    double game = 0, record = 0, show = 0, worst = 0;
    uint32_t frames = 0;
} load;

void run(ui::Menu& menu) {
    static Pilot pilot;
    static ui::Stream scene, arrow;
    const ui::Stream* const layers[2] = {&scene, &arrow};
    uint64_t last = platform::now_ns();
    for (;;) {
        Pad pads[4];
        read_pads(pads);
        const uint64_t start = platform::now_ns();
        const float dt = std::min(0.1f, float(start - last) * 1e-9f);
        last = start;
        pilot.update(pads, dt);
        unity::step(dt);
        float volume;
        const int track = unity::music(volume);
        mixer.post(unity::sounds(), track, volume, false);
        if (unity::ad()) { play_film(); unity::ad_done(); last = platform::now_ns(); }
        const uint64_t stepped = platform::now_ns();
        menu.record(scene);
        pilot.draw(arrow);
        const uint64_t recorded = platform::now_ns();
        float back[4];
        menu.background(back);
        video::present(&menu, layers, 2, back);  // waits for the display
        const uint64_t shown = platform::now_ns();
        const double game = double(stepped - start) * 1e-6;
        load.game += game; load.record += double(recorded - stepped) * 1e-6; load.show += double(shown - recorded) * 1e-6;
        load.worst = std::max(load.worst, game);
        if (++load.frames == 600) {
            const gpu::Stats g = gpu::stats();
            const auto tenths = [](double ms) { return int(ms / 600 * 10); };
            xsdk_log_write("%s: tenths of a ms a frame: game %d (worst %d), record %d, show %d; %u triangles, %u draws, %u textures, %u KB, %u loads, %d voices",
                           unity::fighting() ? "fight" : "menu", tenths(load.game), int(load.worst * 10), tenths(load.record), tenths(load.show), unsigned(g.corners / 3),
                           unsigned(g.draws), unsigned(g.textures), unsigned(g.bytes >> 10), unsigned(g.loads), mixer.playing());
            load = {};
        }
    }
}

#ifdef STICK_SELFTEST
// Same walk as tools/check_xex.sh asks of the host build: hashes of the frames the software renderer paints.
void selftest(ui::Menu& menu) {
    unity::fixed_random = true;
    draw::Target t{};
    static const char* const walk[] = {nullptr, "Canvas/CloseBtn", "1Player", "Centre Go/Go", "."};
    for (const char* press : walk) {
        if (press && *press != '.' && !unity::press(press)) platform::fatal(press);
        for (int i = 0; i < 30; ++i) unity::step(1.0f / 30);
        menu.render(t);
        uint32_t h = 2166136261u;
        for (uint32_t v : t.px) h = (h ^ v) * 16777619u;
        xsdk_log_write("menu=%s hash=%08x", press ? press : "start", unsigned(h));
    }
}
#endif

}  // namespace

int main() {
    xsdk_log_write("started");
#ifndef STICK_SELFTEST
    if (const char* err = video::init()) platform::fatal("no display:", err);
    platform::show_error = show_error;
    message("loading", "", "");
#endif
    static ui::Menu menu;
    size_t size = 0;
    uint8_t* file = platform::load_file("game:/menu.xpk", size);
    if (const char* err = menu.parse(file, size)) platform::fatal(err);
    file = platform::load_file("game:/code.xpk", size);
    if (const char* err = vm::load(file, size)) platform::fatal(err);
    art = platform::open_file("game:/art.xpk");
    menu.fetch = [](uint32_t at, uint8_t* out, size_t n) { return platform::read_at(art, at, out, n); };
#ifdef STICK_SELFTEST
    if (const char* err = unity::start(menu)) platform::fatal(err);
    vm::report = [](const char* line) { if (!std::strncmp(line, "bad access", 10) || !std::strncmp(line, "exception", 9)) xsdk_log_write("%s", line); };
    selftest(menu);
#else
    sound = platform::open_file("game:/sound.xpk");
    if (!mixer.start([](uint64_t at, uint8_t* out, size_t n) { return platform::read_at(sound, at, out, n); }, kSoundRoom)) platform::fatal("no memory for sounds");
    uint64_t clock;
    KeQuerySystemTime(&clock);
    unity::now_ticks = clock + 504911232000000000ull;  // from 1601 to the year 1
    unity::shuffle(dice());
    const std::vector<uint8_t> saved = platform::load_save();
    if (saved.empty()) xsdk_log_write("no progress saved yet");
    else if (!unity::restore(saved.data(), saved.size())) xsdk_log_write("the saved progress is unreadable");
    unity::save = keep;
    if (const char* err = unity::start(menu)) platform::fatal(err);
    vm::report = [](const char* line) {  // what a fault in the game's code leaves behind, but not forever
        static int told;
        if (told < 200 && (!std::strncmp(line, "bad access", 10) || !std::strncmp(line, "exception", 9))) { ++told; xsdk_log_write("%s", line); }
    };
    start_threads();
    xsdk_log_write("ready");
    run(menu);
#endif
    return 0;
}
