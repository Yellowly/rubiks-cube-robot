#include "motor_controller.h"
#include "move_mapper.h"

const int RICKROLL_MELODY[56] = {208, 233, 277, 233, 349, 349, 311, 208, 233, 277, 233, 311, 311, 277, 262, 233, 208, 233, 277, 233, 277, 311, 262, 233, 208, 208, 311, 277, 208, 233, 277, 233, 349, 349, 311, 208, 233, 277, 233, 415, 262, 277, 262, 233, 208, 233, 277, 233, 277, 311, 262, 233, 208, 208, 311, 277};
const int RICKROLL_DURATIONS[56] = {133, 133, 133, 133, 399, 399, 798, 133, 133, 133, 133, 399, 399, 399, 133, 266, 133, 133, 133, 133, 532, 266, 399, 133, 532, 266, 532, 1064, 133, 133, 133, 133, 399, 399, 798, 133, 133, 133, 133, 532, 266, 399, 133, 798, 133, 133, 133, 133, 532, 266, 399, 133, 532, 266, 532, 1064};

Motor baseMotor;
Motor tiltMotor;

Orientation currOrientation = 0;

typedef char Move;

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

  // rotateSteps(baseMotor, 50, 2000);

  // rotateSteps(baseMotor, -50, 2000);

  delay(1000);
  // rotateSteps(tiltMotor, -37, 18000);
  // rotateSteps(tiltMotor, 20, 6000);

  // rotateSteps(tiltMotor, -21, 8000, 1000);
  // delay(2000);

}

void loop() {
  // Melody notes and durations (in milliseconds)
  // int melody[] = RICKROLL_MELODY;
  // int durations[] = RICKROLL_DURATIONS;

  // stepMotor(baseMotor, 1);
  if (Serial.available() > 0) {
    // char numsign = Serial.read(); // Reads one byte from the serial buffer
    char b1 = Serial.read(); // Reads move
    char b2 = Serial.read(); // Reads num
    char b3 = Serial.read(); // Reads new line
    char cmd[3] = {b1, b2, b3};
    // char cmd3 = Serial.read(); // Reads one byte from the serial buffer

    if (cmd[0] == 'X' || cmd[0] == 'Y'){
      int r = cmd[0] - 'X';
      if (cmd[0] == 'Y' && cmd[1] == '3'){
        r += 1;
      }
      performRot(r);
    } else if (cmd[0] == 'R' && cmd[1] == 'R'){
      int numNotes = sizeof(RICKROLL_MELODY) / sizeof(RICKROLL_MELODY[0]);
      for (int i = 0; i < numNotes; i++) {
        playNote(baseMotor, RICKROLL_MELODY[i], RICKROLL_DURATIONS[i]);
        // Brief staccato gap between repeated notes
        releaseCoils(baseMotor);
        delay(25);
      }
    } else {
      Move move;
      switch (cmd[0]) {
        case 'R':
          move = 0;
          break;
        case 'L':
          move = 3;
          break;
        case 'U':
          move = 6;
          break;
        case 'D':
          move = 9;
          break;
        case 'F':
          move = 12;
          break;
        case 'B':
          move = 15;
          break;
        default: 
          move = 100;
          break;
      }

      if (move < 18) {
        move += (cmd[1] == '1') ? 0 : ((cmd[1] == '2') ? 2 : 1);
        performMove(move);
      }
    }
    // int num = (cmd - 0x30) * 10 + (cmd2-0x30);
    // if (numsign == '-') num *= -1;

    // Serial.println(num);

    // rotateSteps(numsign == 'D' ? baseMotor : tiltMotor, -num, numsign == 'D' ? 4000 : 19000);
    // delay(200);
    // rotateSteps(tiltMotor, num, 8000);

  }
}

// Reference positions:
// Hold position          =  0 steps
// Lowered (hard stop)    = +20 steps (command +22 to ensure full contact with stop)
// Tilt (pushed)          = -17 steps
void performRot(Rotation rot, Rotation nextRot){
  int dir = 1;
  switch (rot){
    case 0: // X-axis tilt (starts at Hold = 0)
      // Back off +3 steps for a clean running start into the cube
      // Push through tilt (-3 back to hold, -17 to tilt = -20 total)
      // rotateSteps(tiltMotor, 1, 24000);
      // rotateSteps(tiltMotor, 20, 8000, 12000, 5, 0);
      // delay(700);

      rotateSteps(tiltMotor, -21, 8000, 500);

      rotateSteps(tiltMotor, -15, 25000, 35000, 8, 400);
      delay(100);
      // Return to Hold (0) with zero net drift (+3 - 20 + 17 = 0)
      rotateSteps(tiltMotor, 17, 10000, 15000, 5, 50);
      rotateSteps(tiltMotor, 15, 15000, 20000, 5, 0);
      delay(800);
      break;

    case 1: // Y' whole-cube rotation
      dir = -1;
    case 2: // Y whole-cube rotation (starts at Hold = 0)
      // Drop +22 steps onto the hard stop to guarantee full clearance and re-zero
      // rotateSteps(tiltMotor, 17, 8000, 12000, 5, 0);
      // delay(100);
      if (nextRot == rot){
        rotateSteps(baseMotor, 100 * ((currOrientation & 0b1) * 2 - 1), 2500);
      } else {
        rotateSteps(baseMotor, 50 * dir, 2500);
      }
      // Lift from hard stop (+20) back to Hold (0) slowly enough not to skip
      // rotateSteps(tiltMotor, -21, 8000, 500);
      break;

    default:
      break;
  }
}

void performRot(Rotation rot){
  performRot(rot, 3);
}

void performMove(Move move){
  Face target = (int[]){2, 4, 0, 5, 1, 3}[move / 3];
  TurnResult t = turnToFace(currOrientation, target);
  currOrientation = t.newOrient;

  Rotation prev = 3;
  for (int i = 0; i < 3; i++){
    if (t.rots[i] == 3) break;
    if (!(t.rots[i] > 0 && prev > 0 || prev == 3)){
      delay(500);
    }

    Rotation next = i < 2 ? t.rots[i + 1] : 3;
    performRot(t.rots[i], next);
    if (t.rots[i] != 0 && t.rots[i] == next) i += 1;
    
    prev = t.rots[i];
  }

  delay(200);

  int dir = 1;
  switch (move % 3){
    case 0:  dir = -1; break;
    case 1:  dir = 1; break;
    case 2:  dir = ((currOrientation & 0b1) * 2 - 1) * 2; break;
    default: break;
  }

  // Optional: nudge -2 steps into cube during layer turn, then back off +2 steps after
  // rotateSteps(tiltMotor, -5, 8000, 10000, 2, 100);
  rotateSteps(tiltMotor, -20, 8000, 500);
  rotateSteps(baseMotor, 51 * dir, 2800, 8000, 12, 200);
  rotateSteps(tiltMotor, 19, 8000, 0);
  delay(500);
  // rotateSteps(tiltMotor, 10, 8000, 10000, 6, 0);
  // delay(1000);
  // rotateSteps(tiltMotor, -21, 8000, 500);
}

