// The Bluetooth controller.
#pragma once

#include <control.h>

// Connects to a DualShock 4 and handles its reports. Never returns.
void gamepad_run(void);

// Reads the latest state. Callable from any task.
void gamepad_read(struct Input* input);
