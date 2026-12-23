// The motors, lights and servos.
#pragma once

#include <control.h>

// Configures every output, unpowered. The servos move once `outputs_set` runs.
void outputs_init(void);

void outputs_set(const struct Duties* duties);
