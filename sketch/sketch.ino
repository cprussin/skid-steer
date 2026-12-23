// https://lastminuteengineers.com/drv8833-arduino-tutorial/

#include <PS4Controller.h>
#include "esp_bt_main.h"
#include "esp_bt_device.h"
#include "esp_gap_bt_api.h"
#include "esp_err.h"
/* #include <ESP32Servo.h> // by Kevin Harrington */

#define JOYSTICK_DEAD_ZONE 15
#define AUX_LIGHTS_STEP 50
#define PWM_MAX 255

#define LEFT_MOTOR 0
#define RIGHT_MOTOR 1
#define AUX_LIGHTS 2
int pwmValues[3] = {0, 0, 0};
int pins[3][2] = {
  {33, 32},
  {25, 26},
  {18, 5}
};
int batteryValue;

#define DEBOUNCE_DELAY = 50;
#define CIRCLE 0
#define CROSS 1
#define TRIANGLE 1
bool buttonState[3] = { false, false, false };
bool lastButtonState[3] = { false, false, false };
unsigned long lastDebounceTime[3] = { 0, 0, 0 };

/* #define RIGHT_MOTOR_0 25 */
/* #define RIGHT_MOTOR_1 26 */
/* #define LEFT_MOTOR_0 33 */
/* #define LEFT_MOTOR_1 32 */
/* #define armMotor0 21 */
/* #define armMotor1 19 */
/* #define AUX_LIGHTS_0 18 */
/* #define AUX_LIGHTS_1 5 */

/* #define bucketServoPin  23 */
/* #define clawServoPin 22 */

/* Servo bucketServo; */
/* Servo clawServo; */

/* int bucketServoValue = 140; */
/* int clawServoValue = 150; */
/* int servoDelay = 0; */

/* bool moveClawServoUp = false; */
/* bool moveClawServoDown = false; */
/* bool moveBucketServoUp = false; */
/* bool moveBucketServoDown = false; */

  void setup() {
  Serial.begin(115200);

  pinMode(pins[LEFT_MOTOR][0], OUTPUT);
  pinMode(pins[LEFT_MOTOR][1], OUTPUT);
  pinMode(pins[RIGHT_MOTOR][0], OUTPUT);
  pinMode(pins[RIGHT_MOTOR][1], OUTPUT);
  pinMode(pins[AUX_LIGHTS][0], OUTPUT);
  pinMode(pins[AUX_LIGHTS][1], OUTPUT);
  /*   pinMode(armMotor0, OUTPUT); */
  /*   pinMode(armMotor1, OUTPUT); */

  /*   bucketServo.attach(bucketServoPin); */
  /*   clawServo.attach(clawServoPin); */

  resetOutputs();

  PS4.attachOnConnect(handleControllerConnect);
  PS4.attachOnDisconnect(handleControllerDisconnect);
  PS4.attach(handleControllerEvent);
  PS4.begin("e8:9e:b4:a9:95:04");

  Serial.println("Starting up!!!");
}

void loop() {}

void handleControllerConnect() {
  Serial.println("Controller connected");
}

void handleControllerDisconnect() {
  resetOutputs();
}

void handleControllerEvent() {
  handleMovement(PS4.LStickX(), PS4.LStickY());
  handleLights(PS4.Circle(), PS4.Cross(), PS4.Triangle());
  handleBattery(PS4.Battery());
}

void resetOutputs() {
  setTrackMotors(0, 0);
  setAuxLights(0);
  /*   bucketServo.write(bucketServoValue); */
  /*   clawServo.write(clawServoValue); */
}

void handleMovement(int x, int y) {
  if (abs(x) < JOYSTICK_DEAD_ZONE) {
    x = 0;
  }
  if (abs(y) < JOYSTICK_DEAD_ZONE) {
    y = 0;
  }

  int maximum = 2 * max(abs(x), abs(y));
  int sum = 2 * (x + y);
  int difference = 2 * (y - x);

  if (y >= 0) {
    if (x >= 0) {
      setTrackMotors(maximum, difference);
    } else {
      setTrackMotors(sum, maximum);
    }
  } else {
    if (x >= 0) {
      setTrackMotors(sum, -maximum);
    } else {
      setTrackMotors(-maximum, difference);
    }
  }
}

void setTrackMotors(int leftValue, int rightValue) {
  setPWM(LEFT_MOTOR, leftValue);
  setPWM(RIGHT_MOTOR, rightValue);
}

// TODO Debounce the lights!
void handleLights(bool toggle, bool decrease, bool increase) {
  if (toggle) {
    setAuxLights(pwmValues[AUX_LIGHTS] == 0 ? PWM_MAX : 0);
  } else if (increase) {
    setAuxLights(pwmValues[AUX_LIGHTS] + AUX_LIGHTS_STEP);
  } else if (decrease) {
    setAuxLights(pwmValues[AUX_LIGHTS] - AUX_LIGHTS_STEP);
  }
  delay(20);
}

void setAuxLights(int value) {
  if (value > PWM_MAX) {
    value = PWM_MAX;
  }
  if (value < 0) {
    value = 0;
  }
  setPWM(AUX_LIGHTS, value);
}

// TODO Ensure this works
void handleBattery(int battery) {
  if (battery != batteryValue) {
    Serial.print("Battery value is ");
    Serial.println(battery);
    batteryValue = battery;
    PS4.setLed(0, batteryValue, 0);
    PS4.sendToController();
  }
}

void setPWM(int pinSet, int value) {
  if (pwmValues[pinSet] != value) {
    if (value < 0) {
      analogWrite(pins[pinSet][0], 0);
      analogWrite(pins[pinSet][1], -value);
    } else {
      analogWrite(pins[pinSet][0], value);
      analogWrite(pins[pinSet][1], 0);
    }
    pwmValues[pinSet] = value;
  }
}

/*   /\* if (abs(PS4.data.analog.stick.rx) + abs(PS4.data.analog.stick.ry) > 20) { *\/ */
/*   /\*   int RYValue = (PS4.data.analog.stick.ry); *\/ */
/*   /\*   if (RYValue > 115) { *\/ */
/*   /\*     digitalWrite(armMotor0, LOW); *\/ */
/*   /\*     digitalWrite(armMotor1, HIGH); *\/ */
/*   /\*     delay(10); *\/ */
/*   /\*   } *\/ */
/*   /\*   if (RYValue < -115) { *\/ */
/*   /\*     digitalWrite(armMotor0, HIGH); *\/ */
/*   /\*     digitalWrite(armMotor1, LOW); *\/ */
/*   /\*     delay(10); *\/ */
/*   /\*   } *\/ */
/*   /\*   if (RYValue > -30 && RYValue < 30) { *\/ */
/*   /\*     digitalWrite(armMotor0, LOW); *\/ */
/*   /\*     digitalWrite(armMotor1, LOW); *\/ */
/*   /\*   } *\/ */
/*   /\* } *\/ */

/*   /\* if (PS4.event.button_down.l1) { *\/ */
/*   /\*   moveClawServoUp = true; *\/ */
/*   /\*   delay(10); *\/ */
/*   /\* } *\/ */
/*   /\* if (PS4.event.button_up.l1) { *\/ */
/*   /\*   moveClawServoUp = false; *\/ */
/*   /\*   delay(10); *\/ */
/*   /\* } *\/ */
/*   /\* if (PS4.event.button_down.r1) { *\/ */
/*   /\*   moveClawServoDown = true; *\/ */
/*   /\*   delay(10); *\/ */
/*   /\* } *\/ */
/*   /\* if (PS4.event.button_up.r1) { *\/ */
/*   /\*   moveClawServoDown  = false; *\/ */
/*   /\*   delay(10); *\/ */
/*   /\* } *\/ */

/*   /\* if (PS4.event.button_down.l2) { *\/ */
/*   /\*   moveBucketServoDown = true; *\/ */
/*   /\*   delay(10); *\/ */
/*   /\* } *\/ */
/*   /\* if (PS4.event.button_up.l2) { *\/ */
/*   /\*   moveBucketServoDown = false; *\/ */
/*   /\*   delay(10); *\/ */
/*   /\* } *\/ */
/*   /\* if (PS4.event.button_down.r2) { *\/ */
/*   /\*   moveBucketServoUp = true; *\/ */
/*   /\*   delay(10); *\/ */
/*   /\* } *\/ */
/*   /\* if (PS4.event.button_up.r2) { *\/ */
/*   /\*   moveBucketServoUp = false; *\/ */
/*   /\*   delay(10); *\/ */
/*   /\* } *\/ */

/*   /\* if (moveClawServoUp) { *\/ */
/*   /\*   if (servoDelay == 2) { *\/ */
/*   /\*     if (clawServoValue >= 10 && clawServoValue < 170) { *\/ */
/*   /\*       clawServoValue = clawServoValue + 1; *\/ */
/*   /\*       clawServo.write(clawServoValue); *\/ */
/*   /\*     } *\/ */
/*   /\*     servoDelay = 0; *\/ */
/*   /\*   } *\/ */
/*   /\*   servoDelay++; *\/ */
/*   /\* } *\/ */

/*   /\* if (moveClawServoDown) { *\/ */
/*   /\*   if (servoDelay == 2) { *\/ */
/*   /\*     if (clawServoValue <= 170 && clawServoValue > 10) { *\/ */
/*   /\*       clawServoValue = clawServoValue - 1; *\/ */
/*   /\*       clawServo.write(clawServoValue); *\/ */
/*   /\*     } *\/ */
/*   /\*     servoDelay = 0; *\/ */
/*   /\*   } *\/ */
/*   /\*   servoDelay++; *\/ */
/*   /\* } *\/ */

/*   /\* if (moveBucketServoUp) { *\/ */
/*   /\*   if (servoDelay == 2) { *\/ */
/*   /\*     if (bucketServoValue >= 10 && bucketServoValue < 170) { *\/ */
/*   /\*       bucketServoValue = bucketServoValue + 1; *\/ */
/*   /\*       bucketServo.write(bucketServoValue); *\/ */
/*   /\*     } *\/ */
/*   /\*     servoDelay = 0; *\/ */
/*   /\*   } *\/ */
/*   /\*   servoDelay++; *\/ */
/*   /\* } *\/ */

/*   /\* if (moveBucketServoDown) { *\/ */
/*   /\*   if (servoDelay == 2) { *\/ */
/*   /\*     if (bucketServoValue <= 170 && bucketServoValue > 10) { *\/ */
/*   /\*       bucketServoValue = bucketServoValue - 1; *\/ */
/*   /\*       bucketServo.write(bucketServoValue); *\/ */
/*   /\*     } *\/ */
/*   /\*     servoDelay = 0; *\/ */
/*   /\*   } *\/ */
/*   /\*   servoDelay++; *\/ */
/*   /\* } *\/ */
/* } */
