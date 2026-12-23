#include "gamepad.h"

#include <esp_timer.h>
#include <freertos/FreeRTOS.h>

// Bluepad32's and BTstack's headers convert integers implicitly.
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wconversion"
#pragma GCC diagnostic ignored "-Wsign-conversion"
#include <btstack_port_esp32.h>
#include <btstack_run_loop.h>
#include <uni.h>
#pragma GCC diagnostic pop

// Written by the Bluetooth task and read by the control task.
static portMUX_TYPE latest_lock = portMUX_INITIALIZER_UNLOCKED;
static struct Input latest;

static int shown_battery = -1;

static uint32_t now_ms(void) { return (uint32_t)(esp_timer_get_time() / 1000); }

static void set_latest(struct Input input) {
    portENTER_CRITICAL(&latest_lock);
    input.received_ms = now_ms();
    latest = input;
    portEXIT_CRITICAL(&latest_lock);
}

void gamepad_read(struct Input* input) {
    portENTER_CRITICAL(&latest_lock);
    *input = latest;
    // Read inside the lock, so it is never earlier than `received_ms`.
    input->now_ms = now_ms();
    portEXIT_CRITICAL(&latest_lock);
}

static void on_init(int argc, const char** argv) {
    ARG_UNUSED(argc);
    ARG_UNUSED(argv);
}

static void on_init_complete(void) {
    uni_bt_start_scanning_and_autoconnect_unsafe();
    uni_bt_allow_incoming_connections(true);
}

static uni_error_t on_device_discovered(bd_addr_t address, const char* name,
                                        uint16_t class_of_device,
                                        uint8_t rssi) {
    ARG_UNUSED(address);
    ARG_UNUSED(name);
    ARG_UNUSED(class_of_device);
    ARG_UNUSED(rssi);
    return UNI_ERROR_SUCCESS;
}

static void on_device_connected(uni_hid_device_t* device) {
    ARG_UNUSED(device);
}

static void on_device_disconnected(uni_hid_device_t* device) {
    ARG_UNUSED(device);
    set_latest((struct Input){.connected = false});
    uni_bt_start_scanning_and_autoconnect_unsafe();
}

// Accepts only a DualShock 4. The control loop stops when reports stop, and
// other controllers may report only when something changes.
static uni_error_t on_device_ready(uni_hid_device_t* device) {
    if (device->controller_type != CONTROLLER_TYPE_PS4Controller) {
        loge("Only a DualShock 4 is supported\n");
        return UNI_ERROR_IGNORE_DEVICE;
    }
    uni_bt_stop_scanning_unsafe();
    shown_battery = -1;
    return UNI_ERROR_SUCCESS;
}

static void show_battery(uni_hid_device_t* device, uint8_t level) {
    if (level != shown_battery) {
        struct Color color;
        battery_color(level, &color);
        device->report_parser.set_lightbar_color(device, color.red, color.green,
                                                 color.blue);
        shown_battery = level;
    }
}

static void on_controller_data(uni_hid_device_t* device,
                               uni_controller_t* controller) {
    if (controller->klass != UNI_CONTROLLER_CLASS_GAMEPAD) {
        return;
    }
    const uni_gamepad_t* gamepad = &controller->gamepad;
    set_latest((struct Input){
        .connected = true,
        .axis_x = gamepad->axis_x,
        .axis_y = gamepad->axis_y,
        .axis_ry = gamepad->axis_ry,
        .toggle_lights = (gamepad->buttons & BUTTON_B) != 0,         // Circle
        .brighten_lights = (gamepad->buttons & BUTTON_Y) != 0,       // Triangle
        .dim_lights = (gamepad->buttons & BUTTON_A) != 0,            // Cross
        .raise_bucket = (gamepad->buttons & BUTTON_TRIGGER_R) != 0,  // R2
        .lower_bucket = (gamepad->buttons & BUTTON_TRIGGER_L) != 0,  // L2
        .raise_claw = (gamepad->buttons & BUTTON_SHOULDER_L) != 0,   // L1
        .lower_claw = (gamepad->buttons & BUTTON_SHOULDER_R) != 0,   // R1
    });
    show_battery(device, controller->battery);
}

static const uni_property_t* get_property(uni_property_idx_t index) {
    ARG_UNUSED(index);
    return NULL;
}

static void on_oob_event(uni_platform_oob_event_t event, void* data) {
    ARG_UNUSED(event);
    ARG_UNUSED(data);
}

void gamepad_run(void) {
    static struct uni_platform platform = {
        .name = "skid steer",
        .init = on_init,
        .on_init_complete = on_init_complete,
        .on_device_discovered = on_device_discovered,
        .on_device_connected = on_device_connected,
        .on_device_disconnected = on_device_disconnected,
        .on_device_ready = on_device_ready,
        .on_controller_data = on_controller_data,
        .get_property = get_property,
        .on_oob_event = on_oob_event,
    };

    btstack_init();
    uni_platform_set_custom(&platform);
    uni_init(0, NULL);
    btstack_run_loop_execute();
}
