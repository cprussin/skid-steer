idf_component_register(
  SRCS "main.c" "gamepad.c" "outputs.c"
  REQUIRES bluepad32 btstack esp_driver_ledc esp_timer)

target_compile_options(${COMPONENT_LIB} PRIVATE
  -Wall -Wextra -Werror -Wshadow -Wconversion -Wstrict-prototypes
  -Wmissing-prototypes -fanalyzer)
target_include_directories(${COMPONENT_LIB} SYSTEM PRIVATE $ENV{CONTROL_ROOT}/include)

add_prebuilt_library(control $ENV{CONTROL_ROOT}/lib/libfirmware.a)
target_link_libraries(${COMPONENT_LIB} PRIVATE control)
