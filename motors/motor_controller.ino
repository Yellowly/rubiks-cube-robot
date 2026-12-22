#include "motor_controller.h"

Motor newMotor(int ain1, int ain2, int bin1, int bin2){
  return { (bin2 << 20) | (bin1 << 14) | (ain2 << 8) | (ain1 << 2) };
}

int getPin(Motor &m, int pinId){
  return (m.data >> (2 + 6 * pinId)) & 0b111111;
}

unsigned int getStep(Motor &m){
  return m.data & 0b11;
}

unsigned int setStep(Motor &m, unsigned int step){
  m.data = (m.data & ~0b11) | (step & 0b11);
  return m.data & 0b11;
}

// 4 phase step sequence
const int STEP_SEQUENCE[4][4] = {
  {HIGH, LOW,  HIGH, LOW},
  {LOW,  HIGH, HIGH, LOW},
  {LOW,  HIGH, LOW,  HIGH},
  {HIGH, LOW,  LOW,  HIGH}
};

// advances the motor by one step
void stepMotor(Motor &m, int direction) {
  // & 0b11 is the same as % 4
  int currStep = setStep(m, getStep(m) + ((direction >= 0) * 2 - 1) + 4);
  // (currentStep + !!direction + 4) % 4;

  for (int i = 0; i < 4; i++){
    digitalWrite(getPin(m, i), STEP_SEQUENCE[currStep][i]);
  }
}

// cuts power to coils during rests so the motor doesn't hum or overheat
void releaseCoils(Motor &m) {
  for (int i = 0; i < 4; i++){
    digitalWrite(getPin(m, i), LOW);
  }
}

// ramp motor speed to prevent skipping steps due to initial torque of turning the cube
const int START_DELAY = 8000; 
const int RAMP_STEPS     = 10;   

// # steps, minimum delay between steps (in micro seconds)
void rotateSteps(Motor &m, int steps, int minDelay, int startDelay, int rampSteps, int holdTime) {
  // NEMA 17 rotates 1.8 degrees per step
  int numSteps = abs(steps);
  int direction = (steps > 0) * 2 - 1;

  int ramp = min(numSteps / 2, rampSteps);

  for (int i = 0; i < numSteps; i++) {
    stepMotor(m, direction);
    
    int stepDelay = minDelay;
    if (ramp > 0 && i < ramp) {
      stepDelay = map(i, 0, ramp, startDelay, minDelay);
    } else if (ramp > 0 && i >= numSteps - ramp) {
      stepDelay = map(i, numSteps - ramp, numSteps, minDelay, startDelay);
    }

    int finalDelay = max(stepDelay, minDelay);
    if (finalDelay >= 16000) {
      delay(finalDelay / 1000);
      delayMicroseconds(finalDelay % 1000);
    } else {
      delayMicroseconds(finalDelay);
    }
  }

  delay(holdTime);
  releaseCoils(m);
}

void rotateSteps(Motor &m, int steps, int delay){
  rotateSteps(m, steps, delay, 8000, 10, 50);
}

void rotateSteps(Motor &m, int steps, int delay, int holdTime){
  rotateSteps(m, steps, delay, 8000, 10, holdTime);
}


// plays a specific frequency (Hz) for a given duration (ms)
int playNote(Motor &m, int frequency, int durationMs) {
  int steps = 0;
  if (frequency == 0) {
    releaseCoils(m);
    delay(durationMs);
    return steps;
  }

  // calculate microseconds between steps for the target frequency
  unsigned long stepIntervalMicros = 1000000UL / frequency;
  unsigned long durationMicros = (unsigned long)durationMs * 1000UL;
  
  unsigned long startTime = micros();
  unsigned long lastStepTime = startTime;

  while (micros() - startTime < durationMicros) {
    unsigned long now = micros();
    if (now - lastStepTime >= stepIntervalMicros) {
      stepMotor(m, 1);
      steps += 1;
      lastStepTime = now;
    }
  }

  return steps;
}