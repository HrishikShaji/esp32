import sys
import tkinter as tk
import serial
from PIL import Image, ImageTk

W, H = 160, 120
port = serial.Serial(sys.argv[1], 921600, timeout=2)

root = tk.Tk()
root.title("ESP32 camera")
label = tk.Label(root, text="Waiting for frames...")
label.pack()

def update():
    if port.read_until(b"\xaa\x55FRM").endswith(b"\xaa\x55FRM"):
        data = port.read(W * H)
        if len(data) == W * H:
            img = Image.frombytes("L", (W, H), data).resize((W * 4, H * 4))
            label.image = ImageTk.PhotoImage(img)
            label.config(image=label.image)
    root.after(1, update)

update()
root.mainloop()
