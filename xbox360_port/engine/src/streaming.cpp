#include "streaming.h"

#include <algorithm>

namespace hs {
// ---------------------------------------------------------------- shapes
void ShapeLoader::Want(ShapePack* pack, uint16_t id) {
  std::lock_guard<std::mutex> l(m_); if (known_.emplace(Key(pack, id), false).second) queue_.push_back({pack, id});
}
void ShapeLoader::Take() {
  std::vector<Done> d; { std::lock_guard<std::mutex> l(m_); d.swap(done_); for (auto& b : d) for (auto& s : b.shapes) known_.erase({b.pack, s.id}); }
  for (auto& b : d) for (auto& s : b.shapes) b.pack->Adopt(std::move(s));
}
void ShapeLoader::Finish(ShapePack* pack, uint16_t id) {
  bool reading = false;
  { std::lock_guard<std::mutex> l(m_); auto it = known_.find({pack, id}); if (it != known_.end()) { reading = it->second; if (!reading) { known_.erase(it); queue_.erase(std::find(queue_.begin(), queue_.end(), Key(pack, id))); } } }
  if (reading) { urgent_ = true; { std::lock_guard<std::mutex> l(batch_); } urgent_ = false; }  // the worker lets go of batch_ when the read is over
  Take();
}
size_t ShapeLoader::Waiting() { std::lock_guard<std::mutex> l(m_); return known_.size(); }

bool ShapeLoader::Step() {
  if (urgent_) return false;
  std::lock_guard<std::mutex> b(batch_); std::vector<uint16_t> ids; ShapePack* pack = nullptr;
  {
    std::lock_guard<std::mutex> l(m_); if (queue_.empty()) return false;
    pack = queue_.front().first; std::vector<uint16_t> all; for (const Key& k : queue_) if (k.first == pack) all.push_back(k.second);
    ids = pack->NextBatch(queue_.front().second, std::move(all));  // the oldest request and what lies next to it in the file
    const std::unordered_set<uint16_t> take(ids.begin(), ids.end());
    queue_.erase(std::remove_if(queue_.begin(), queue_.end(), [&](const Key& k) { return k.first == pack && take.count(k.second); }), queue_.end());
    for (uint16_t i : ids) known_[{pack, i}] = true;
  }
  Done d; d.pack = pack; pack->ReadBatch(ids, &d.shapes);
  std::lock_guard<std::mutex> l(m_); std::unordered_set<uint16_t> got; for (auto& s : d.shapes) got.insert(s.id);
  for (uint16_t i : ids) if (!got.count(i)) known_.erase({pack, i});  // unreadable: Get() will try again and report null
  done_.push_back(std::move(d)); return true;
}

// ---------------------------------------------------------------- saves
bool SaveBehindFs::ReadAll(const std::string& path, std::vector<uint8_t>* out) {
  { std::lock_guard<std::mutex> l(m_); auto it = jobs_.find(path); if (it != jobs_.end()) { if (it->second.remove) return false; *out = it->second.data; return true; } }
  return fs_.ReadAll(path, out);
}
bool SaveBehindFs::Exists(const std::string& path) {
  { std::lock_guard<std::mutex> l(m_); auto it = jobs_.find(path); if (it != jobs_.end()) return !it->second.remove; }
  return fs_.Exists(path);
}
bool SaveBehindFs::WriteAtomic(const std::string& path, const std::vector<uint8_t>& data) {
  std::lock_guard<std::mutex> l(m_); auto r = jobs_.emplace(path, Job()); if (r.second) order_.push_back(path);
  Job& j = r.first->second; j.data = data; j.remove = false; j.version = ++version_; return true;
}
bool SaveBehindFs::Remove(const std::string& path) {
  if (!Exists(path)) return false;
  std::lock_guard<std::mutex> l(m_); auto r = jobs_.emplace(path, Job()); if (r.second) order_.push_back(path);
  Job& j = r.first->second; j.data.clear(); j.remove = true; j.version = ++version_; return true;
}
bool SaveBehindFs::Step() {
  std::lock_guard<std::mutex> s(step_); std::string path; Job j;
  { std::lock_guard<std::mutex> l(m_); if (order_.empty()) return false; path = order_.front(); order_.pop_front(); j = jobs_[path]; }
  bool ok = true; if (!j.remove) ok = fs_.WriteAtomic(path, j.data); else if (fs_.Exists(path)) ok = fs_.Remove(path);  // "x.temp" moved to "x" at once was never written
  if (!ok && log_) log_("could not " + std::string(j.remove ? "delete " : "write ") + path);
  std::lock_guard<std::mutex> l(m_); auto it = jobs_.find(path);
  if (it != jobs_.end()) { if (it->second.version == j.version) jobs_.erase(it); else order_.push_back(path); }  // changed meanwhile: once more
  return true;
}
void SaveBehindFs::Flush() { while (Step()) {} }
}  // namespace hs
