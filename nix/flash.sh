# Flashes the firmware in $FIRMWARE to an ESP32 over USB. Extra arguments go to
# esptool, such as `--port /dev/ttyUSB1`. esptool finds the port otherwise.
cd "$FIRMWARE" || exit
exec esptool --chip esp32 --baud 460800 "$@" write-flash @flash_args
