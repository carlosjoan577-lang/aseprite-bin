// byteorder.h - explicit byte-order helpers. Xenon (PowerPC) is big-endian; the .hsp pack and
// AS3 writeUTF records are big-endian on disk, WAV payloads are little-endian.
#pragma once
#include <bit>
#include <cstddef>
#include <cstdint>

namespace hs {

inline constexpr bool kHostBigEndian = (std::endian::native == std::endian::big);

constexpr uint16_t Swap16(uint16_t v) { return static_cast<uint16_t>((v >> 8) | (v << 8)); }
constexpr uint32_t Swap32(uint32_t v) {
  return (v >> 24) | ((v >> 8) & 0x0000FF00u) | ((v << 8) & 0x00FF0000u) | (v << 24);
}

// Byte-wise reads: independent of host order and of alignment (PowerPC traps on some unaligned loads).
constexpr uint16_t ReadBE16(const uint8_t* p) { return static_cast<uint16_t>((p[0] << 8) | p[1]); }
constexpr uint32_t ReadBE32(const uint8_t* p) {
  return (uint32_t(p[0]) << 24) | (uint32_t(p[1]) << 16) | (uint32_t(p[2]) << 8) | p[3];
}
constexpr uint16_t ReadLE16(const uint8_t* p) { return static_cast<uint16_t>(p[0] | (p[1] << 8)); }
constexpr uint32_t ReadLE32(const uint8_t* p) {
  return uint32_t(p[0]) | (uint32_t(p[1]) << 8) | (uint32_t(p[2]) << 16) | (uint32_t(p[3]) << 24);
}
inline void WriteBE16(uint8_t* p, uint16_t v) { p[0] = uint8_t(v >> 8); p[1] = uint8_t(v); }
inline void WriteBE32(uint8_t* p, uint32_t v) {
  p[0] = uint8_t(v >> 24); p[1] = uint8_t(v >> 16); p[2] = uint8_t(v >> 8); p[3] = uint8_t(v);
}

// 16-bit little-endian PCM (WAV) -> host order, in place. No-op on little-endian hosts.
inline void PcmLe16ToHost(uint8_t* data, size_t bytes) {
  if constexpr (kHostBigEndian) {
    for (size_t i = 0; i + 1 < bytes; i += 2) { uint8_t t = data[i]; data[i] = data[i + 1]; data[i + 1] = t; }
  } else { (void)data; (void)bytes; }
}

}  // namespace hs
