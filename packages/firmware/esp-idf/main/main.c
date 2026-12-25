#include <control.h>
#include <esp_err.h>
#include <esp_system.h>
#include <esp_task_wdt.h>
#include <freertos/FreeRTOS.h>
#include <freertos/task.h>
#include <stdlib.h>

#include "gamepad.h"
#include "outputs.h"

#define STEP_MS 20
#define CONTROL_STACK_BYTES 4096
#define CONTROL_PRIORITY 10
// Bluetooth runs on core 0.
#define CONTROL_CORE 1

static void wait_for_next_step(void) {
    ESP_ERROR_CHECK(esp_task_wdt_reset());
    vTaskDelay(pdMS_TO_TICKS(STEP_MS));
}

static void control_task(void* argument) {
    (void)argument;
    ESP_ERROR_CHECK(esp_task_wdt_add(NULL));
    const struct Hardware hardware = {
        .wait_for_next_step = wait_for_next_step,
        .read_input = gamepad_read,
        .set_duties = outputs_set,
    };
    // A crash must not move the arm, or a crash loop would keep lifting it.
    run_control_loop(&hardware, esp_reset_reason() == ESP_RST_POWERON);
}

// ESP-IDF calls this but declares it in no header.
void app_main(void);

void app_main(void) {
    outputs_init();
    if (xTaskCreatePinnedToCore(control_task, "control", CONTROL_STACK_BYTES,
                                NULL, CONTROL_PRIORITY, NULL,
                                CONTROL_CORE) != pdPASS) {
        abort();
    }
    gamepad_run();
}
