// enum{
//     WhiteGreen,
//     WhiteRed,
//     WhiteBlue,
//     WhiteOrange,
//     GreenYellow,
//     GreenRed,
//     GreenWhite,
//     GreenOrange,
//     RedYellow,
//     RedBlue,
//     RedWhite,
//     RedGreen,
//     BlueYellow,
//     BlueOrange,
//     BlueWhite,
//     BlueRed,
//     OrangeYellow,
//     OrangeGreen,
//     OrangeWhite,
//     OrangeBlue,
//     YellowBlue,
//     YellowRed,
//     YellowGreen,
//     YellowOrange
// };
#ifndef MOVEMAPPER_H
#define MOVEMAPPER_H

typedef char Orientation;

// typedef enum { ROT_X, ROT_Y, ROT_Y_PRIME } Rotation;
typedef char Rotation;

typedef char Face;

typedef struct {
    Rotation rots[3];
    Orientation newOrient;
} TurnResult;

#endif