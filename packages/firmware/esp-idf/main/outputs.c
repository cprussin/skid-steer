#include "outputs.h"

#include <driver/ledc.h>
#include <esp_err.h>

#define PWM_FREQUENCY_HZ 1000
#define PWM_MODE LEDC_LOW_SPEED_MODE
#define PWM_TIMER LEDC_TIMER_0

// The motors and lights use all eight low-speed channels, so the servos use
// high-speed ones.
#define SERVO_FREQUENCY_HZ 50
#define SERVO_PERIOD_US 20000
#define SERVO_MODE LEDC_HIGH_SPEED_MODE
#define SERVO_TIMER LEDC_TIMER_0
#define SERVO_RESOLUTION LEDC_TIMER_14_BIT

// The lights' second input stays unpowered.
enum channel {
    LEFT_FORWARD,
    LEFT_REVERSE,
    RIGHT_FORWARD,
    RIGHT_REVERSE,
    ARM_RAISE,
    ARM_LOWER,
    LIGHTS,
    LIGHTS_RETURN,
    CHANNEL_COUNT,
};

static const int PINS[CHANNEL_COUNT] = {
    [LEFT_FORWARD] = 33,  [LEFT_REVERSE] = 32, [RIGHT_FORWARD] = 25,
    [RIGHT_REVERSE] = 26, [ARM_RAISE] = 19,    [ARM_LOWER] = 21,
    [LIGHTS] = 18,        [LIGHTS_RETURN] = 5,
};

enum servo {
    BUCKET,
    CLAW,
    SERVO_COUNT,
};

static const int SERVO_PINS[SERVO_COUNT] = {
    [BUCKET] = 23,
    [CLAW] = 22,
};

static void set_duty(enum channel channel, uint8_t duty) {
    ESP_ERROR_CHECK(ledc_set_duty(PWM_MODE, (ledc_channel_t)channel, duty));
    ESP_ERROR_CHECK(ledc_update_duty(PWM_MODE, (ledc_channel_t)channel));
}

static void set_pulse(enum servo servo, uint32_t pulse_us) {
    const uint32_t duty = (pulse_us << SERVO_RESOLUTION) / SERVO_PERIOD_US;
    ESP_ERROR_CHECK(ledc_set_duty(SERVO_MODE, (ledc_channel_t)servo, duty));
    ESP_ERROR_CHECK(ledc_update_duty(SERVO_MODE, (ledc_channel_t)servo));
}

static void motors_init(void) {
    const ledc_timer_config_t timer = {
        .speed_mode = PWM_MODE,
        .duty_resolution = LEDC_TIMER_8_BIT,
        .timer_num = PWM_TIMER,
        .freq_hz = PWM_FREQUENCY_HZ,
        .clk_cfg = LEDC_AUTO_CLK,
    };
    ESP_ERROR_CHECK(ledc_timer_config(&timer));

    for (int channel = 0; channel < CHANNEL_COUNT; channel++) {
        const ledc_channel_config_t config = {
            .gpio_num = PINS[channel],
            .speed_mode = PWM_MODE,
            .channel = (ledc_channel_t)channel,
            .timer_sel = PWM_TIMER,
            .duty = 0,
        };
        ESP_ERROR_CHECK(ledc_channel_config(&config));
    }
}

static void servos_init(void) {
    const ledc_timer_config_t timer = {
        .speed_mode = SERVO_MODE,
        .duty_resolution = SERVO_RESOLUTION,
        .timer_num = SERVO_TIMER,
        .freq_hz = SERVO_FREQUENCY_HZ,
        .clk_cfg = LEDC_AUTO_CLK,
    };
    ESP_ERROR_CHECK(ledc_timer_config(&timer));

    for (int servo = 0; servo < SERVO_COUNT; servo++) {
        const ledc_channel_config_t config = {
            .gpio_num = SERVO_PINS[servo],
            .speed_mode = SERVO_MODE,
            .channel = (ledc_channel_t)servo,
            .timer_sel = SERVO_TIMER,
            .duty = 0,
        };
        ESP_ERROR_CHECK(ledc_channel_config(&config));
    }
}

void outputs_init(void) {
    motors_init();
    servos_init();
}

void outputs_set(const struct Duties* duties) {
    set_duty(LEFT_FORWARD, duties->left_forward);
    set_duty(LEFT_REVERSE, duties->left_reverse);
    set_duty(RIGHT_FORWARD, duties->right_forward);
    set_duty(RIGHT_REVERSE, duties->right_reverse);
    set_duty(ARM_RAISE, duties->arm_raise);
    set_duty(ARM_LOWER, duties->arm_lower);
    set_duty(LIGHTS, duties->lights);
    set_pulse(BUCKET, duties->bucket_us);
    set_pulse(CLAW, duties->claw_us);
}
