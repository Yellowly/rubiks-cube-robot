import sys
import re, time
import numpy as np
import serial, serial.tools.list_ports
from PIL import Image, ImageDraw
import subprocess

# same vars as arduino
W, H = 160, 120
PATCH = 8
XS = [22, 69, 119]
YS = [22, 72, 108]
#scale patch up so it visible
SCALE = 4

DEBUG = False

CAMERA_PORT = "COM5"
MOTOR_PORT = "COM6"

# map words (arduino output) to lettera
LETTERS = {"RED": "R", "ORANGE": "O", "YELLOW": "Y", "GREEN": "G", "BLUE": "B", "WHITE": "W"}
# read RGB, HS line from arduino
CELL = re.compile(r"([A-Z?]+) \(R(\d+) G(\d+) B(\d+) H(\d+)(?: S(\d+))?\)")

"""
# while testing
def find_port():
    for p in serial.tools.list_ports.comports():
        if p.vid == 0x2341:
            return p.device
    raise RuntimeError("Arduino not found")

ser = serial.Serial(find_port(), 115200, timeout=1)"""
if not DEBUG:
    ser2 = serial.Serial(MOTOR_PORT, 115200, timeout=1)
    if True:
        ser = serial.Serial(CAMERA_PORT, 115200, timeout=1)
        ser.dtr = True
        time.sleep(3)
        ser.reset_input_buffer()

# ---------- frame preview (f) ----------
#grab 
def grab():
    ser.reset_input_buffer()
    ser.write(b"f")
    rows, t0 = {}, time.time()
    while time.time() - t0 < 30:
        line = ser.readline().decode(errors="ignore").strip()
        if line == "END":
            break
        if line.startswith("R") and ":" in line:
            head, hexs = line[1:].split(":", 1)
            if head.isdigit() and len(hexs) == W * 4:
                try:
                    rows[int(head)] = bytes.fromhex(hexs)
                except ValueError:
                    pass
    print(f"good rows: {len(rows)}/{H}")
    out, last = bytearray(), bytes(W * 2)
    for y in range(H):
        last = rows.get(y, last)
        out += last
    return bytes(out)

def preview():
    a = np.frombuffer(grab(), dtype=np.uint8)
    s = np.concatenate([a[1:], np.zeros(1, np.uint8)]).reshape(H, W, 2)
    #little endian, shift by 1
    v = (s[:, :, 1].astype(np.uint16) << 8) | s[:, :, 0]    
    r = ((v >> 11) & 0x1F).astype(np.uint16) * 255 // 31
    g = ((v >> 5) & 0x3F).astype(np.uint16) * 255 // 63
    b = (v & 0x1F).astype(np.uint16) * 255 // 31
    img = Image.fromarray(np.dstack([r, g, b]).astype(np.uint8))
    big = img.resize((W * SCALE, H * SCALE), Image.NEAREST)
    d = ImageDraw.Draw(big)
    for cy in YS:
        for cx in XS:
            d.rectangle([(cx - PATCH // 2) * SCALE, (cy - PATCH // 2) * SCALE,
                         (cx + PATCH // 2) * SCALE, (cy + PATCH // 2) * SCALE],
                        outline=(0, 255, 255))
    big.save("test.png")
    print("Saved test.png")

# ---------- face scan (s) ----------
def scan_face():
    ser.reset_input_buffer()
    ser.write(b"s")
    lines, t0 = [], time.time()
    while time.time() - t0 < 25:
        line = ser.readline().decode(errors="ignore").strip()
        if line == "---":
            break
        if line:
            lines.append(line)

    grid, brightness = [], None
    for line in lines:
        cells = CELL.findall(line)
        if cells:
            grid.append(cells)
        elif line.startswith("mean brightness"):
            brightness = line.split(":")[1].strip()

    if len(grid) != 3 or any(len(row) != 3 for row in grid):
        print("Incomplete scan, raw output:")
        print("\n".join(lines))
        return None

    print(f"mean brightness: {brightness}")
    for row in grid:
        print("  ".join(f"{c[0]:7s}" for c in row))
    print()
    for row in grid:
        for name, r, g, b, h, s in row:
            print(f"{name:7s} R{r:>3} G{g:>3} B{b:>3} H{h:>3} S{s or '-':>3}")

    names = [c[0] for row in grid for c in row]
    if any(n not in LETTERS for n in names):
        print("Color could not be read (DARK or ?), rescan.")
        return None
    return "".join(LETTERS[n] for n in names)


# ---------- main loop ----------
moveorder = ["X1\n", "X1\n", "Y3\n", "X1\n", "Y1\n", "X1\n", "X1\n"]
mo_idx = 0

# ---------- main loop ----------
faces = []
print("Commands: f = framing preview, s = scan a face, l = list scanned faces, u = undo last face, n = move to next face, o = manually input colors, q = quit")
while True:
    cmd = input("> ").strip().lower()
    if cmd == "q":
        break
    elif cmd == "f":
        preview()
    elif cmd == "s":
        g = scan_face()
        if g:
            faces.append(g)
            print(f"Stored face {len(faces)}.")
    elif cmd == "l":
        for i, g in enumerate(faces):
            print(i + 1, g)
    elif cmd == "u":
        if faces:
            faces.pop()
            print(f"Removed last face, {len(faces)} left.")
    elif cmd == "n":
        ser2.reset_input_buffer()
        if mo_idx == 2:
            ser2.write(moveorder[mo_idx].encode())
            mo_idx += 1
            time.sleep(2)
            ser2.write(moveorder[mo_idx].encode())
            mo_idx  += 1
            time.sleep(2)
            ser2.write(moveorder[mo_idx].encode())
            mo_idx += 1; 
        else:
            ser2.write(moveorder[mo_idx].encode())
            mo_idx  += 1
    elif cmd == "o":
        faces.append(input("Manually insert face: ").strip().upper()) 
    elif cmd == "rr":
        ser2.write('RR\n'.encode())
    elif cmd=='manual':
        cubestate = input('Cube State: ').strip().upper()
        # cubestate = "RYWRWWRWWBBOGGRBYGGOBYRRWGROOGGBOWBYYWYGOWORYOBRBYYGOB"
        # tester = "WYWYWYWYWGBGBGBGBGRORORORORBGBGBGBGBOROROROROYWYWYWYWY"
        # cube2 = "WOYRWBOOGWWRYGGRWOWWBYRRGOGRBBYBBRBYOGGYOOBGBWRYWYGORY"
        p = subprocess.run([r"rubiks-solver\target\release\rubiks-solver.exe", cubestate], capture_output=True, text=True)

        def write_move(move):
            if move[-1] == "P":
                move = move[0] + "3"
            elif move[-1] == "2":
                move = move[0] + "2"
            else:
                move += "1"
            move += "\n"
            ser2.write(move[0:3].encode())
        
        if p.returncode != 0:
            print("Solver error:", p.stderr)
        
        for line in p.stdout.splitlines():
            move = line.strip()
            if not move:
                continue
            print(move)
            write_move(move)
            time.sleep(1)
    elif cmd == "repeat":
        num = int(input("count?: "))
        for i in range(num):
            p = subprocess.run([r"rubiks-solver\target\release\rubiks-solver.exe", "WYWYWYWYWGBGBGBGBGRORORORORBGBGBGBGBOROROROROYWYWYWYWY"], capture_output=True, text=True)

            def write_move(move):
                if move[-1] == "P":
                    move = move[0] + "3"
                elif move[-1] == "2":
                    move = move[0] + "2"
                else:
                    move += "1"
                move += "\n"
                ser2.write(move[0:3].encode())
            
            if p.returncode != 0:
                print("Solver error:", p.stderr)
            
            for line in p.stdout.splitlines():
                move = line.strip()
                if not move:
                    continue
                print(move)
                write_move(move)
                time.sleep(1)
    elif cmd == "weird":
        num = int(input("count?: "))
        for i in range(num):
            p = subprocess.run([r"rubiks-solver\target\release\rubiks-solver.exe", "BWOBWGYOBRWWRGGRWYRRWWRRGGGBRYBBYWRROOGOOGBBGWBRYYYYYR"], capture_output=True, text=True)

            def write_move(move):
                if move[-1] == "P":
                    move = move[0] + "3"
                elif move[-1] == "2":
                    move = move[0] + "2"
                else:
                    move += "1"
                move += "\n"
                ser2.write(move[0:3].encode())
            
            if p.returncode != 0:
                print("Solver error:", p.stderr)
            
            for line in p.stdout.splitlines():
                move = line.strip()
                if not move:
                    continue
                print(move)
                write_move(move)
                time.sleep(1)

# BWOBWGYOBRWWRGGRWYRRWWRRGGGBRYBBYWRROOGOOGBBGWBRYYYYYR

# ---------- NORMALIZATION ---------
print(faces)
if len(faces) != 6:
    print(f"Not enough faces scanned! {faces}")
    sys.exit(1)


cube = "".join(faces)
print(f"Cube state: {cube}")
if any(cube.count(c) != 9 for c in "ROYGBW"):
    print(f"Incorrect color combination (check white vs yellow and red vs orange)\n Faces: {faces}")
    sys.exit(1)


order_sides = faces[0][4] + faces[1][4] + faces[2][4] + faces[3][4] + faces[4][4] + faces[5][4]

mappings = {"R": 0, "O": 1, "Y": 2, "G": 3, "B": 4, "W": 5}
top_face = faces[0][4]
front_face = faces[1][4]

                        # FRONT FACE
                  #R          #O          #Y          #G          #B          #W        
orientations = [["XXXXXX", "XXXXXX", "RYOGWB", "RGOWBY", "RBOYGW", "RWOBYG"], #R
                ["XXXXXX", "XXXXXX", "OYRBWG", "OGRYBW", "OBRWGY", "OWRGYB"], #O
                ["YRWBOG", "YOWGRB", "XXXXXX", "YGWRBO", "YBWOGR", "XXXXXX"], #Y          TOP FACE
                ["GRBYOW", "GOBWRY", "GYBOWR", "XXXXXX", "XXXXXX", "GWBRYO"], #G
                ["BOGYRW", "BRGWOY", "BYGRWO", "XXXXXX", "XXXXXX", "BWGOYR"], #B
                ["WRYGOB", "WOYBRG", "XXXXXX", "WGYOBR", "WBYRGO", "XXXXXX"]] #W

orientation = orientations[mappings[top_face]][mappings[front_face]]

def flip(row):
    return row[::-1]

def rotate_cw(row):
    return row[2::3] + row[1::3] + row[0::3]

def rotate_ccw(row):
    return row[6::-3] + row[7::-3] + row[8::-3]

face0 = faces[0]
face1 = faces[1]
face2 = faces[2]
face3 = faces[3]
face4 = faces[4]
face5 = faces[5]
cubestate = ""

match orientation:
    case "RYOGWB":
        #RED OK, GREEN LEFT - YELLOW - BLUE RIGHT, FLIP ORANGE, FLIP GREEN, FLIP WHITE, BLUE OK
        cubestate = face0 + rotate_ccw(face1) + flip(face2) + flip(face3) + flip(face4) + face5
    case "RGOWBY":
        #WHITE LEFT - RED - YELLOW RIGHT, WHITE LEFT - GREEN - YELLOW RIGHT, WHITE LEFT - ORANGE - YELLOW RIGHT, FLIP WHITE, BLUE OK, YELLOW FLIP
        cubestate = rotate_ccw(face0) + rotate_ccw(face1) + rotate_ccw(face2) + flip(face3) + face4 + flip(face5)
    case "RBOYGW":
        #WHITE RIGHT - RED - YELLOW LEFT, WHITE RIGHT - BLUE - YELLOW LEFT, WHITE RIGHT - ORANGE - YELLOW LEFT, FLIP YELLOW, FLIP GREEN, FLIP WHITE
        cubestate = rotate_cw(face0) + rotate_cw(face1) + rotate_cw(face2) + flip(face3) + flip(face4) + flip(face5)
    case "RWOBYG":
        #FLIP RED, BLUE LEFT - WHITE - GREEN RIGHT, ORANGE OK, BLUE OK, FLIP YELLOW, FLIP GREEN
        cubestate = flip(face0) + rotate_ccw(face1) + face2 + face3 + flip(face4) + flip(face5)
    case "OYRBWG":
        #ORANGE OK, BLUE LEFT - YELLOW - GREEN RIGHT, FLIP RED, FLIP BLUE, WHITE OK, GREEN OK
        cubestate = face0 + rotate_cw(face1) + flip(face2) + flip(face3) + face4 + face5
    case "OGRYBW":
        #YELLOW LEFT - ORANGE - WHITE RIGHT, YELLOW LEFT - GREEN - WHITE RIGHT, YELLOW LEFT - RED - WHITE OK, YELLOW OK, FLIP BLUE, WHITE OK
        cubestate = rotate_cw(face0) + rotate_cw(face1) + rotate_cw(face2) + face3 + flip(face4) + face5
    case "OBRWGY":
        #WHITE LEFT - ORANGE - YELLOW RIGHT, WHITE LEFT - BLUE - YELLOW RIGHT, WHITE LEFT - RED - YELLOW RIGHT, WHITE OK, GREEN OK, YELLOW OK
        cubestate = rotate_ccw(face0) + rotate_ccw(face1) + rotate_ccw(face2) + face3 + face4 + face5
    case "OWRGYB":
        #FLIP ORANGE, GREEN LEFT - WHITE - BLUE RIGHT, RED OK, GREEN OK, YELLOW OK, BLUE FLIP
        cubestate = flip(face0) + rotate_cw(face1) + face2 + face3 + face4 + flip(face5)
    case "YRWBOG":
        #BLUE LEFT - YELLOW - GREEN RIGHT, FLIP RED, BLUE LEFT - WHITE - GREEN RIGHT, YELLOW LEFT - BLUE - WHITE RIGHT, YELLOW LEFT - ORANGE - WHITE RIGHT, YELLOW LEFT - GREEN - WHITE RIGHT
        cubestate = rotate_cw(face0) + flip(face1) + rotate_ccw(face2) + rotate_cw(face3) + rotate_cw(face4) + rotate_cw(face5) 
    case "YOWGRB":
        #GREEN LEFT - YELLOW - BLUE RIGHT, FLIP ORANGE, GREEN LEFT - WHITE - BLUE RIGHT, YELLOW LEFT - GREEN - WHITE RIGHT, YELLOW LEFT - RED - WHITE RIGHT, YELLOW LEFT - BLUE - WHITE RIGHT
        cubestate = rotate_ccw(face0) + flip(face1) + rotate_cw(face2) + rotate_cw(face3) + rotate_cw(face4) + rotate_cw(face5)
    case "YGWRBO":
        #FLIP YELLOW, FLIP GREEN, FLIP WHITE, YELLOW LEFT - RED - WHITE RIGHT, YELLOW LEFT - BLUE - WHITE RIGHT, YELLOW LEFT - ORANGE - WHITE RIGHT
        cubestate = flip(face0) + flip(face1) + flip(face2) + rotate_cw(face3) + rotate_cw(face4) + rotate_cw(face5)
    case "YBWOGR":
        #YELLOW OK, FLIP BLUE, WHITE OK, YELLOW LEFT - ORANGE - WHITE RIGHT, YELLOW LEFT - GREEN - WHITE RIGHT, YELLOW LEFT - RED - WHITE RIGHT
        cubestate = face0 + flip(face1) + face2 + rotate_cw(face3) + rotate_cw(face4) + rotate_cw(face5) 
    case "GRBYOW":
        #YELLOW LEFT - GREEN - WHITE RIGHT, YELLOW LEFT - RED - WHITE RIGHT, YELLOW LEFT - BLUE - WHITE RIGHT, GREEN LEFT - YELLOW - BLUE RIGHT, FLIP ORANGE, GREEN LEFT - WHITE - BLUE RIGHT
        cubestate = rotate_cw(face0) + rotate_cw(face1) + rotate_cw(face2) + rotate_ccw(face3) + flip(face4) + rotate_cw(face5)
    case "GOBWRY":
        #WHITE LEFT - GREEN - YELLOW RIGHT, WHITE LEFT - ORANGE - YELLOW RIGHT, WHITE LEFT - BLUE - YELLOW RIGHT, GREEN LEFT - WHITE - BLUE RIGHT, RED OK, GREEN LEFT - YELLOW - BLUE RIGHT
        cubestate = rotate_ccw(face0) + rotate_ccw(face1) + rotate_ccw(face2) + rotate_cw(face3) + face4 + rotate_ccw(face5)
    case "GYBOWR":
        #GREEN OK, YELLOW OK, FLIP BLUE, FLIP ORANGE, GREEN LEFT - WHITE - BLUE RIGHT, RED OK
        cubestate = face0 + face1 + flip(face2) + flip(face3) + rotate_cw(face4) + face5
    case "GWBRYO":
        #FLIP GREEN, FLIP WHITE, BLUE OK, RED OK, GREEN LEFT - YELLOW - BLUE RIGHT, FLIP ORANGE
        cubestate = flip(face0) + flip(face1) + face2 + face3 + rotate_ccw(face4) + flip(face5)
    case "BOGYRW":
        #WHITE RIGHT - BLUE - YELLOW LEFT, YELLOW LEFT - ORANGE - WHITE RIGHT, YELLOW LEFT - GREEN - WHITE RIGHT, BLUE LEFT - YELLOW - GREEN RIGHT, FLIP RED, BLUE LEFT - WHITE - GREEN RIGHT
        cubestate = rotate_cw(face0) + rotate_cw(face1) + rotate_cw(face2) + rotate_cw(face3) + flip(face4) + rotate_ccw(face5)
    case "BRGWOY":
        #WHITE LEFT - BLUE - YELLOW RIGHT, WHITE LEFT - RED - YELLOW RIGHT, WHITE LEFT - GREEN - YELLOW RIGHT, BLUE LEFT - WHITE - GREEN RIGHT, ORANGE OK, BLUE LEFT - YELLOW - GREEN RIGHT
        cubestate = rotate_ccw(face0) + rotate_ccw(face1) + rotate_ccw(face2) + rotate_ccw(face3) + face4 + rotate_cw(face5)
    case "BYGRWO":
        #BLUE OK, FLIP YELLOW, FLIP GREEN, FLIP RED, BLUE LEFT - WHITE - GREEN RIGHT, ORANGE OK
        cubestate = face0 + flip(face1) + flip(face2) + flip(face3) + rotate_ccw(face4) + face5
    case "BWGOYR":
        #FLIP BLUE, WHITE OK, GREEN OK, ORANGE OK, BLUE LEFT - YELLOW - GREEN RIGHT, FLIP RED
        cubestate = flip(face0) + face1 + face2 + face3 + rotate_cw(face4) + flip(face5)
    case "WRYGOB":
        #GREEN LEFT - WHITE - BLUE RIGHT, RED OK, GREEN LEFT - YELLOW - BLUE RIGHT, WHITE LEFT - GREEN - YELLOW RIGHT, WHITE LEFT - ORANGE - YELLOW RIGHT, WHITE LEFT - BLUE - YELLOW RIGHT
        cubestate = rotate_cw(face0) + face1 + rotate_ccw(face2) + rotate_ccw(face3) + rotate_ccw(face4) + rotate_ccw(face5)
    case "WOYBRG":
        #BLUE LEFT - WHITE - GREEN RIGHT, ORANGE OK, BLUE LEFT - YELLOW - GREEN RIGHT, WHITE LEFT - BLUE - YELLOW RIGHT, WHITE LEFT - RED - YELLOW RIGHT, WHITE LEFT - GREEN - YELLOW RIGHT
        cubestate = rotate_ccw(face0) + face1 + rotate_cw(face2) + rotate_ccw(face3) + rotate_ccw(face4) + rotate_ccw(face5)
    case "WGYOBR":
        #WHITE OK, GREEN OK, YELLOW OK, WHITE LEFT - ORANGE - YELLOW RIGHT, WHITE LEFT - BLUE - YELLOW RIGHT, WHITE LEFT - RED - YELLOW RIGHT
        cubestate = face0 + face1 + face2 + rotate_ccw(face3) + rotate_ccw(face4) + rotate_ccw(face5)
    case "WBYRGO":
        #FLIP WHITE, BLUE OK, FLIP YELLOW, WHITE LEFT - RED - YELLOW RIGHT, WHITE LEFT - GREEN - YELLOW RIGHT, WHITE LEFT - ORANGE - YELLOW RIGHT
        cubestate = flip(face0) + face1 + flip(face2) + rotate_ccw(face3) + rotate_ccw(face4) + rotate_ccw(face5)
    case "XXXXXX":
        print(f"Impossible combination detected, rescan. Current saved faces: {faces}")

print(f"Normalized {cubestate}")


p = subprocess.run([r"rubiks-solver\target\release\rubiks-solver.exe", cubestate], capture_output=True, text=True)

ser2.write("Y3\nX1\nY1\n".encode())

def write_move(move):
    if move[-1] == "P":
        move = move[0] + "3"
    elif move[-1] == "2":
        move = move[0] + "2"
    else:
        move += "1"
    move += "\n"
    ser2.write(move[0:3].encode())

if p.returncode != 0:
    print("Solver error:", p.stderr)

for line in p.stdout.splitlines():
    move = line.strip()
    if not move:
        continue
    print(move)
    write_move(move)
    time.sleep(1)

ser2.write("RR\n")

input("done?")
    
