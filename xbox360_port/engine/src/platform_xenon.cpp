// platform_xenon.cpp - Xbox 360 (Xenon, PowerPC big-endian) back-end.
//
// What is real here: the file/IO plumbing (stdio) and the XInput polling, both written against APIs that are
// identical in every Xbox 360 toolchain (XInputGetState/XINPUT_STATE are the same struct as on Windows).
// What is NOT here and cannot be written from the material at hand: anything specific to Vulkan4Xenon or to the
// XSDK audio/video entry points.  Those are the // FILL: blocks below - each one states the exact job and how to
// find the symbol.  Nothing in this file has been compiled against the XSDK; HS_XENON_SDK is undefined on host.
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

#include "platform.h"

#if defined(HS_XENON_SDK)
#include <xtl.h>  // FILL: confirm umbrella header name for your SDK drop (XDK: <xtl.h>, libxenon: <xenon_soc/xenon_power.h> etc.)
#include <xinput.h>
#endif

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

// ---- input ---------------------------------------------------------------------------------------------------
// Polls pad 0.  Returns false when no controller is connected.
bool XenonPollPad(PadState* out) {
#if defined(HS_XENON_SDK)
  XINPUT_STATE st;
  std::memset(&st, 0, sizeof st);
  if (XInputGetState(0, &st) != ERROR_SUCCESS) return false;
  out->buttons = st.Gamepad.wButtons;       // bit layout == hs::pad::*
  out->lx = st.Gamepad.sThumbLX;
  out->ly = st.Gamepad.sThumbLY;
  return true;
#else
  (void)out;
  return false;
#endif
}

// ---- video ---------------------------------------------------------------------------------------------------
// Vulkan4Xenon renderer.  Implements IRenderer (see platform.h).  Everything below is FILL: no Vulkan4Xenon
// header or documentation was available when this was written, so no entry point is named here.
//   FILL: instance/device/swapchain creation, 1280x720 back buffer, present path.
//   FILL: one textured-quad pipeline: vertex = dst rect corners + src uv, fragment = tex * tint (straight alpha blend).
//   FILL: CreateTexture(img): allocate NextPow2(w) x NextPow2(h) RGBA8, upload top-left aligned, return handle.
//         If the driver wants big-endian texel order or tiled layout, convert here, never in the game code.
//   FILL: FillRect via the same pipeline bound to a 1x1 white texture.
//   FILL: texture memory must stay inside GameConfig::textureBudget (TextureCache enforces it by POT bytes).
// How to find the symbols: open the Vulkan4Xenon sample that clears the screen and presents; copy its init sequence
// into XenonVkRenderer::XenonVkRenderer(), its per-frame record/submit into Begin()/End().

// ---- audio ---------------------------------------------------------------------------------------------------
// IAudio over the SDK's streaming voice API.  Data source: baked WAV (little-endian PCM16) read through
// hs::WavStream, which already swaps to host order, so the voice receives big-endian samples on Xenon.
//   FILL: voice/stream creation, buffer ring (2-3 x 32 KB), refill from WavStream::Read on the audio callback or game tick.

}  // namespace hs
