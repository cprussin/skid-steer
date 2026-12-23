# Shows the ESP32's serial log. Ctrl-A Ctrl-X exits.
exec picocom --baud 115200 "${1:-/dev/ttyUSB0}"
