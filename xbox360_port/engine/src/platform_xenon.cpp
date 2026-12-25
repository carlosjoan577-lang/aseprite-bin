// platform_xenon.cpp - Xbox 360 back-end pieces that are not video: stdio filesystem, pad polling, audio.
// Target: the xsdk homebrew SDK (xenosworks) + vulkan4xenon. Video lives in platform_xenon_vk.cpp (real API, from
// vulkan4xenon's headers and docs). The xsdk repository itself is not reachable from this container (it answers 403
// to anonymous clones), so every xsdk entry point other than xsdk_log_write / xsdk_splash_show (seen in vulkan4xenon's
// own sources) is a // FILL: with the exact job. Nothing here was compiled against xsdk or run on a console.
#include <cstdio>
#include <cstring>
#include <memory>
#include <string>
#include <vector>

#include "platform.h"

namespace hs {

// ---- storage -------------------------------------------------------------------------------------------------
// Device roots for saves.  Task statement names hdd1:\ and usb0:\ .
// FILL: kSaveRootHdd / kSaveRootUsb path separator and mount names - run the SDK's directory listing sample on the
//       console and copy the exact device prefix it prints (some toolchains want "hdd1:/", others "hdd1:\\").
static const char* const kSaveRootHdd = "hdd1:/HenryStickmin";
static const char* const kSaveRootUsb = "usb0:/HenryStickmin";

class XenonFs : public IFileSystem {
 public:
  bool ReadAll(const std::string& path, std::vector<uint8_t>* out) override {
    std::FILE* f = std::fopen(path.c_str(), "rb");
    if (!f) return false;
    std::fseek(f, 0, SEEK_END);
    long n = std::ftell(f);
    std::fseek(f, 0, SEEK_SET);
    bool ok = n >= 0;
    if (ok) {
      out->resize(size_t(n));
      ok = n == 0 || std::fread(out->data(), 1, size_t(n), f) == size_t(n);
    }
    std::fclose(f);
    return ok;
  }
  bool WriteAtomic(const std::string& path, const std::vector<uint8_t>& data) override {
    std::string tmp = path + ".temp";
    std::FILE* f = std::fopen(tmp.c_str(), "wb");
    if (!f) return false;
    bool ok = data.empty() || std::fwrite(data.data(), 1, data.size(), f) == data.size();
    ok = (std::fflush(f) == 0) && ok;
    std::fclose(f);
    if (!ok) { std::remove(tmp.c_str()); return false; }
    std::remove(path.c_str());  // FILL: some Xenon filesystems refuse rename() over an existing file; if yours does not, drop this
    return std::rename(tmp.c_str(), path.c_str()) == 0;
  }
  bool Exists(const std::string& path) override {
    std::FILE* f = std::fopen(path.c_str(), "rb");
    if (f) std::fclose(f);
    return f != nullptr;
  }
  std::vector<std::string> List(const std::string& dir) override {
    (void)dir;
    // FILL: enumerate directory.  FrameIndex::Scan needs it once at boot.  Preferred: replace with a baked
    //       frames/index.bin written by pack tooling so no directory API is needed at runtime.
    return {};
  }
  std::string Join(const std::string& a, const std::string& b) override {
    if (a.empty()) return b;
    char last = a.back();
    return (last == '/' || last == '\\' || last == ':') ? a + b : a + "/" + b;
  }
};

std::unique_ptr<IFileSystem> CreateXenonFs() { return std::make_unique<XenonFs>(); }

// ---- input ---------------------------------------------------------------------------------------------------
// Polls pad 0 into hs::PadState (bit layout == hs::pad::*, i.e. XInput's wButtons; lx/ly signed 16-bit, +y up).
// Returns false when no controller is connected.
bool XenonPollPad(PadState* out) {
  (void)out;
  // FILL: xsdk's controller read. Find it with: grep -rn "pad\|input\|controller\|xinput" -i <xsdk>/include/xsdk/*.h
  //       Copy the buttons into out->buttons using hs::pad::* (map by name, do not assume XInput bit values),
  //       and the left stick into out->lx/ly (convert to int16, +y up).
  return false;
}

// ---- audio ---------------------------------------------------------------------------------------------------
// IAudio over xsdk's audio output. Data: baked WAV (LE PCM16, 32 kHz stereo) via hs::WavStream, which returns host-order
// samples (big-endian on Xenon).
//   FILL: xsdk audio output (grep -rn "audio\|sound\|xma\|voice" -i <xsdk>/include/xsdk/*.h): open a PCM16 stream,
//         ring of 2-3 x 32 KB buffers refilled from WavStream::Read on the game tick, loop flag, volume, StopAll.
//   Until then main_xenon.cpp runs with NullAudio (silent).

}  // namespace hs
