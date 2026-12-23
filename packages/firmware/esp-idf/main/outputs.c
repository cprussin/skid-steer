#include "outputs.h"

#include <driver/ledc.h>
#include <esp_err.h>

#define PWM_FREQUENCY_HZ 1000
#define PWM_MODE LEDC_LOW_SPEED_MODE
#define PWM_TIMER LEDC_TIMER_0

// The lights' second input stays unpowered.
enum channel {
    LEFT_FORWARD,
    LEFT_REVERSE,
    RIGHT_FORWARD,
    RIGHT_REVERSE,
    LIGHTS,
    LIGHTS_RETURN,
    CHANNEL_COUNT,
};

static const int PINS[CHANNEL_COUNT] = {
    [LEFT_FORWARD] = 33,  [LEFT_REVERSE] = 32, [RIGHT_FORWARD] = 25,
    [RIGHT_REVERSE] = 26, [LIGHTS] = 18,       [LIGHTS_RETURN] = 5,
};

static void set_duty(enum channel channel, uint8_t duty) {
    ESP_ERROR_CHECK(ledc_set_duty(PWM_MODE, (ledc_channel_t)channel, duty));
    ESP_ERROR_CHECK(ledc_update_duty(PWM_MODE, (ledc_channel_t)channel));
}

void outputs_init(void) {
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

void outputs_set(const struct Duties* duties) {
    set_duty(LEFT_FORWARD, duties->left_forward);
    set_duty(LEFT_REVERSE, duties->left_reverse);
    set_duty(RIGHT_FORWARD, duties->right_forward);
    set_duty(RIGHT_REVERSE, duties->right_reverse);
    set_duty(LIGHTS, duties->lights);
}
