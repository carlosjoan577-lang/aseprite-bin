// streaming.h - keeps the drive away from the game thread. One worker thread calls Step() of both classes; without a worker
// (desktop tools, tests) Get() reads directly and Flush() writes, so results never depend on timing.
#pragma once
#include <atomic>
#include <deque>
#include <functional>
#include <map>
#include <memory>
#include <mutex>
#include <string>
#include <unordered_set>
#include <utility>
#include <vector>

#include "platform.h"
#include "vector.h"

namespace hs {

// Reads and decodes shapes ahead of their use.
class ShapeLoader {
 public:
  void Want(ShapePack* pack, uint16_t id);          // game thread: have it ready soon
  void Take();                                      // game thread: moves finished shapes into their packs
  void Finish(ShapePack* pack, uint16_t id);        // game thread needs it now: waits if it is being read, else forgets the request
  bool Step();                                      // worker thread: one read; false if there was nothing to do
  size_t Waiting();
 private:
  using Key = std::pair<ShapePack*, uint16_t>;
  struct Done { ShapePack* pack; std::vector<ShapePack::Loaded> shapes; };
  std::mutex batch_, m_;                            // batch_ is held for the length of a read; taken before m_
  std::deque<Key> queue_;
  std::map<Key, bool> known_;                       // queued (false) or being read / finished but not taken (true)
  std::vector<Done> done_;
  std::atomic<bool> urgent_{false};
};

// Files of the wrapped system, with saves written later by the worker. Reads see the new contents at once.
class SaveBehindFs final : public IFileSystem {
 public:
  explicit SaveBehindFs(IFileSystem& fs, std::function<void(const std::string&)> log = {}) : fs_(fs), log_(std::move(log)) {}
  ~SaveBehindFs() override { Flush(); }
  bool ReadAll(const std::string& path, std::vector<uint8_t>* out) override;
  bool ReadRange(const std::string& path, uint64_t off, size_t len, std::vector<uint8_t>* out) override { return fs_.ReadRange(path, off, len, out); }  // packs and sounds only
  bool WriteAtomic(const std::string& path, const std::vector<uint8_t>& data) override;
  bool Exists(const std::string& path) override;
  bool Remove(const std::string& path) override;
  std::vector<std::string> List(const std::string& dir) override { return fs_.List(dir); }
  std::string Join(const std::string& a, const std::string& b) override { return fs_.Join(a, b); }
  bool Step();   // worker thread: one write or delete
  void Flush();  // returns once everything is on the drive
 private:
  struct Job { std::vector<uint8_t> data; bool remove = false; uint32_t version = 0; };
  IFileSystem& fs_; std::function<void(const std::string&)> log_;
  std::mutex step_, m_;                             // step_ keeps two callers of Step() from reordering writes; taken before m_
  std::map<std::string, Job> jobs_;                 // latest state of every file not yet on the drive
  std::deque<std::string> order_;
  uint32_t version_ = 0;
};

}  // namespace hs
