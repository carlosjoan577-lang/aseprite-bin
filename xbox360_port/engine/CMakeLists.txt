cmake_minimum_required(VERSION 3.20)
project(HenryPort CXX)
set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# Portable core: no platform headers, no exceptions/RTTI required, endian-explicit I/O.
add_library(hsengine STATIC
  src/hsp_pack.cpp src/game_state.cpp src/scene_vm.cpp src/input.cpp src/assets.cpp src/game.cpp src/vector.cpp src/vector_frames.cpp)
target_include_directories(hsengine PUBLIC include third_party)
if(MSVC)
  target_compile_options(hsengine PRIVATE /W4)
else()
  target_compile_options(hsengine PRIVATE -Wall -Wextra -Wpedantic)
endif()

# Host back-end (Linux/Windows): software renderer, null audio, std::filesystem. Used for dev + golden frames.
add_library(hshost STATIC src/platform_host.cpp)
target_link_libraries(hshost PUBLIC hsengine)

add_executable(hsdemo src/main_host.cpp)
target_link_libraries(hsdemo PRIVATE hshost)

enable_testing()
add_executable(hstests tests/test_core.cpp)
target_link_libraries(hstests PRIVATE hshost)
add_test(NAME core COMMAND hstests)

# Xenon: built with the XSDK toolchain, not with this CMake file. Create a static-library project with
# src/{hsp_pack,game_state,scene_vm,input,assets,game,vector,vector_frames}.cpp + src/platform_xenon.cpp, include/ and third_party/.
# See PORT_ARCHITECTURE.md section "Xenon build" for the settings that must be filled from the SDK.
