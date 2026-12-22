#include <Arduino_OV767X.h>

//QVGA = 320, 240
const int W = 160, H = 120;
//2 bytes per pixel
uin8_t frame[W * H * 2];

// X,Y center coords for each patch
const int PATCH = 8;
const int X_coords[3] = {22, 69, 119};
const int Y_coords[3] = {22, 72, 108};


void get_rgb(int x, int y, int &r, int &g, int &b) {
  //pixel data begins one bit later than expected??
  int i = (y * W + x) * 2 + 1;

  //last pixel in frame
  if (i + 1 >= (int)sizeof(frame)){
    i = sizeof(frame) - 2;
  }

  //little-endian seemed to result in a clearer image after testing
  uint16_t p = (frame[i + 1] << 8) | frame[i];

  //RGB565 - pixel represented as RRRRRGGGGGGBBBBB
  r = ((p >> 11) & 0x1F);
  g = ((p >> 5)  & 0x3F);
  b = (p & 0x1F);

  //rescale to 0-255
  r *= 255;
  g *= 255;
  b *= 255;

  //r = 11111, g = 111111, b = 11111
  r /= 31;
  g /= 63;
  b /= 31;
}

const char* classify(int r, int g, int b, float &hue, float &sat, float &val) {
  //HSV floats 0-1
  float rf = r / 255.0, gf = g / 255.0, bf = b / 255.0;

  //brightest and dimmest channel overall
  float max = max(rf, max(gf, bf));
  float min = min(rf, min(gf, bf));
  float diff = max - min;

  //VAL = BRIGJTNESS
  val = max;
  sat = (max == 0) ? 0 : diff / max;
  //too dark to read consistently
  if (val < 0.08) { 
    hue = 0; 
    return "?"; 
  }
  //hue: red =0, yellow = 60, green = 120, cyan = 180, blue = 240, magenta = 300  
  if (diff == 0){
    hue = 0;
  //strongest channel = hue
  } else if (mx == rf){
    hue = 60 * fmod((gf-bf) / diff, 6);
  } else if (mx == gf){
    hue = 60 * ((bf-rf) / diff+2);
  } else {
    hue = 60 * ((rf-gf) / diff+4);
  }
  //make positive
  if (hue < 0){
    hue += 360;
  }

  //TeSTING for VALUES
  if (hue >= 25 && hue < 125){
    return (sat >= 0.15) ? "YELLOW" : "WHITE";
  }

  if (hue >= 125 && hue < 300) {
    if (sat < 0.45) return "WHITE";
    if (hue < 185)  return "GREEN";
    if (hue < 290)  return "BLUE";
    return "?";
  }

  if (sat < 0.25){
    return "WHITE";
  }
  float q = (float)g / (float)r;
  return (q < 0.56) ? "RED" : "ORANGE";
}

//Helps stabilize the camera so it's less blurry and exposed (get nth reading)
void grab_settled(int n) {
  for (int i = 0; i < n; i++){
    Camera.readFrame(frame);
  }
}

void send_frame() {
  grab_settled(10);
  //send row by row values
  for (int y = 0; y < H; y++) {
    Serial.print("R"); 
    Serial.print(y); 
    Serial.print(":");

    for (int x = 0; x < W * 2; x++) {
      uint8_t b = frame[y * W * 2 + x];

      //send hex values
      if (b < 16){
        Serial.print('0');
      }
      Serial.print(b, HEX);
    }

    //allow processing time
    Serial.println();
    delay(2);
  }

  //END MARKER!
  Serial.println("END");
}

void scan_face() {
  grab_settled(10);
  for (int row = 0; row < 3; row++) {
    for (int col = 0; col < 3; col++) {
      int cx = X_coords[col];
      int cy = Y_coords[row];

      long sum_r = 0, sum_g = 0, ssum_b = 0;

      //Sum of each channel in patch
      for (int dy = -PATCH / 2; dy < PATCH / 2; dy++)
        for (int dx = -PATCH / 2; dx < PATCH / 2; dx++) {
          int r, g, b;
          get_rgb(cx + dx, cy + dy, r, g, b);
          sum_r += r; sum_g += g; sum_b += b;
        }
      //num pixels - average
      int n = PATCH * PATCH;
      int r = sum_r / n, g = sum_g / n, b = sum_b / n;
      float hue, sat, val;

      //classify color, send hue and sat for classification
      const char* color = classify(r, g, b, hue, sat, val);
      Serial.print(color);
      Serial.print(" (R"); Serial.print(r);
      Serial.print(" G"); Serial.print(g);
      Serial.print(" B"); Serial.print(b);
      Serial.print(" H"); Serial.print((int)h);
      Serial.print(" S"); Serial.print((int)(s * 100));
      Serial.print(")  ");
    }

    Serial.println();
  }
  //average brightness of entire frame
  long total = 0;
  for (int i = 0; i < W * H; i++) {
    int r, g, b; 
    get_rgb(i % W, i / W, r, g, b);
    total += (r+g+b) / 3;
  }
  Serial.print("mean brightness: "); Serial.println(total / (W*H));
  //END
  Serial.println("---");
}

void setup() {
  Serial.begin(115200);
  while (!Serial && millis() < 5000);
  if (!Camera.begin(QQVGA, RGB565, 1)) {
    Serial.println("Camera init failed");
    while (1);
  }
  grab_settled(30);
}

void loop() {
  if (!Serial.available()) return;
  //wait for connection from Python
  char c = Serial.read();

  while (Serial.available()){
    Serial.read();
  }
  if (c == 'f') {
    send_frame();
  } else if (c == 's'){
    scan_face();
  }
  //all other commands implemented in python
}