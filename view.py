import sys
import serial
from PIL import Image

W, H = 320, 240

with serial.Serial(sys.argv[1], 115200, timeout=30) as port:
    def read():
        line = port.readline()
        if not line:
            sys.exit("Timed out. Press the EN/reset button and retry.")
        return line.decode(errors="ignore").strip()

    print("Waiting for frame (press EN/reset if nothing happens)...")
    while not read().startswith("FRAME_START"):
        pass

    print("Receiving...")
    data = bytearray()
    while (line := read()) != "FRAME_END":
        try:
            data += bytes.fromhex(line)
        except ValueError:
            pass  # skip log messages

if len(data) != W * H:
    sys.exit(f"Got {len(data)} bytes, expected {W * H}")

img = Image.frombytes("L", (W, H), bytes(data))
img.save("frame.png")
img.resize((W * 2, H * 2)).show()
