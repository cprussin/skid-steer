cmake_minimum_required(VERSION 3.16)

# Set by the Nix build (nix/firmware.nix):
#   BLUEPAD32_ROOT  Bluepad32's source, with its BTstack submodule.
#   CONTROL_ROOT    The Rust static library and its generated header.
foreach(variable BLUEPAD32_ROOT CONTROL_ROOT)
  if(NOT DEFINED ENV{${variable}})
    message(FATAL_ERROR "${variable} is not set")
  endif()
endforeach()

set(ENV{BTSTACK_ROOT} $ENV{BLUEPAD32_ROOT}/external/btstack)
set(EXTRA_COMPONENT_DIRS $ENV{BLUEPAD32_ROOT}/src/components)
set(PROJECT_VER "0.0.1")

include($ENV{IDF_PATH}/tools/cmake/project.cmake)
include($ENV{BTSTACK_ROOT}/port/esp32/components/btstack/cmake/BTstack_project.cmake)

project(skid_steer)
