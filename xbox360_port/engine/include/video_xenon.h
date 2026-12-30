// video_xenon.h - what main_xenon.cpp needs from the video back-end.
#pragma once
#include <memory>
#include <vector>

#include "vkdraw.h"

namespace hs {
class IVideo {
 public:
  virtual ~IVideo() = default;
  virtual bool Present(const std::vector<DrawCmd>& cmds) = 0;
  virtual const VkDrawStats& stats() const = 0;
};
std::unique_ptr<IVideo> CreateXenonVideo();
}  // namespace hs
