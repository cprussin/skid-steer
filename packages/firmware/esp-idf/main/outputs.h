// The motor driver's inputs.
#pragma once

#include <control.h>

// Configures every output, unpowered.
void outputs_init(void);

void outputs_set(const struct Duties* duties);
