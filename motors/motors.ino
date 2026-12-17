#include "motor_controller.h"

const int RICKROLL_MELODY[56] = {208, 233, 277, 233, 349, 349, 311, 208, 233, 277, 233, 311, 311, 277, 262, 233, 208, 233, 277, 233, 277, 311, 262, 233, 208, 208, 311, 277, 208, 233, 277, 233, 349, 349, 311, 208, 233, 277, 233, 415, 262, 277, 262, 233, 208, 233, 277, 233, 277, 311, 262, 233, 208, 208, 311, 277};
const int RICKROLL_DURATIONS[56] = {133, 133, 133, 133, 399, 399, 798, 133, 133, 133, 133, 399, 399, 399, 133, 266, 133, 133, 133, 133, 532, 266, 399, 133, 532, 266, 532, 1064, 133, 133, 133, 133, 399, 399, 798, 133, 133, 133, 133, 532, 266, 399, 133, 798, 133, 133, 133, 133, 532, 266, 399, 133, 532, 266, 532, 1064};

Motor baseMotor;
Motor tiltMotor;

void setup() {
  pinMode(2, OUTPUT);
  Serial.begin(115200);
  delay(1000);
  Serial.println("aaaa");
  // Initialize motors and pins
  baseMotor = newMotor(22, 21, 23, 32);
  tiltMotor = newMotor(17, 16, 18, 19);

  for (int i = 0; i < 8; i++){
    pinMode((int[]){22, 21, 23, 32, 17, 16, 18, 19}[i], OUTPUT);
  }

  rotateSteps(baseMotor, 50, 2000);

  // rotateSteps(baseMotor, -50, 2000);

  delay(1000);
  rotateSteps(tiltMotor, -36, 10000);
  rotateSteps(tiltMotor, 20, 6000);

}

void loop() {
  // Melody notes and durations (in milliseconds)
  // int melody[] = RICKROLL_MELODY;
  // int durations[] = RICKROLL_DURATIONS;

  // stepMotor(baseMotor, 1);
  if (Serial.available() > 0) {
    char numsign = Serial.read(); // Reads one byte from the serial buffer
    char cmd = Serial.read(); // Reads one byte from the serial buffer
    char cmd2 = Serial.read(); // Reads one byte from the serial buffer
    char cmd3 = Serial.read(); // Reads one byte from the serial buffer

    int num = (cmd - 0x30) * 10 + (cmd2-0x30);
    if (numsign == '-') num *= -1;

    Serial.println(num);

    rotateSteps(numsign == 'D' ? baseMotor : tiltMotor, -num, numsign == 'D' ? 4000 : 19000);
    // delay(200);
    // rotateSteps(tiltMotor, num, 8000);
  }
}
