# SPDX-License-Identifier: GPL-3.0-only
cmake_minimum_required(VERSION 3.22)
project(openplayer_lsfg LANGUAGES CXX)
set(CMAKE_MSVC_RUNTIME_LIBRARY MultiThreaded)
include(FetchContent)
FetchContent_Declare(ff4 GIT_REPOSITORY https://github.com/AreChen/LSFG4-VK.git
  GIT_TAG a99dd2faa08751df7bf56b4657cbdeedb8dfc9ef)
find_package(Vulkan REQUIRED)
FetchContent_MakeAvailable(ff4)
add_library(op_bridge STATIC bridge.cpp)
target_link_libraries(op_bridge PRIVATE LSFG4::Vulkan)
target_compile_options(op_bridge PRIVATE /permissive- /EHsc)
configure_file("${Vulkan_LIBRARY}" "${CMAKE_BINARY_DIR}/loader/vulkan-1.lib" COPYONLY)
