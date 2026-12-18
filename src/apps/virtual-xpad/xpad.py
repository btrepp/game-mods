#!/usr/bin/env python3
"""virtual-xpad: a scriptable virtual Xbox 360 pad (Linux uinput), so controller paths can be
tested without hands on a real controller.

  xpad.py [--hold SECONDS | --stdin] [press BUTTON|hold BUTTON SECONDS|wait SECONDS|axis AXIS VALUE ...]

Buttons: A B X Y LB RB BACK START GUIDE L3 R3. Axes: LX LY RX RY (-32768..32767), LT RT
(0..255), HX HY (-1..1). With no steps it just exists for --hold seconds (default 10).
Needs write access to /dev/uinput (a uaccess ACL on most desktop distros).
"""
import fcntl, os, struct, sys, time

EV_SYN, EV_KEY, EV_ABS = 0, 1, 3
UI_SET_EVBIT, UI_SET_KEYBIT, UI_SET_ABSBIT = 0x40045564, 0x40045565, 0x40045567
UI_DEV_CREATE, UI_DEV_DESTROY = 0x5501, 0x5502
BUTTONS = {"A": 0x130, "B": 0x131, "X": 0x133, "Y": 0x134, "LB": 0x136, "RB": 0x137,
           "BACK": 0x13a, "START": 0x13b, "GUIDE": 0x13c, "L3": 0x13d, "R3": 0x13e}
AXES = {"LX": (0, -32768, 32767), "LY": (1, -32768, 32767), "LT": (2, 0, 255),
        "RX": (3, -32768, 32767), "RY": (4, -32768, 32767), "RT": (5, 0, 255),
        "HX": (0x10, -1, 1), "HY": (0x11, -1, 1)}


def create():
    fd = os.open("/dev/uinput", os.O_WRONLY | os.O_NONBLOCK)
    for ev in (EV_KEY, EV_ABS, EV_SYN):
        fcntl.ioctl(fd, UI_SET_EVBIT, ev)
    for code in BUTTONS.values():
        fcntl.ioctl(fd, UI_SET_KEYBIT, code)
    absmax, absmin = [0] * 64, [0] * 64
    for code, lo, hi in AXES.values():
        fcntl.ioctl(fd, UI_SET_ABSBIT, code)
        absmin[code], absmax[code] = lo, hi
    name = b"Microsoft X-Box 360 pad".ljust(80, b"\0")
    dev = name + struct.pack("<HHHHI", 0x03, 0x045E, 0x028E, 0x0110, 0)
    dev += struct.pack("<64i", *absmax) + struct.pack("<64i", *absmin) + bytes(4 * 128)
    os.write(fd, dev)
    fcntl.ioctl(fd, UI_DEV_CREATE)
    return fd


def emit(fd, kind, code, value):
    t = time.time()
    os.write(fd, struct.pack("<qqHHi", int(t), int(t % 1 * 1e6), kind, code, value))
    os.write(fd, struct.pack("<qqHHi", int(t), int(t % 1 * 1e6), EV_SYN, 0, 0))


def run(fd, steps):
    i = 0
    while i < len(steps):
        op = steps[i]
        if op == "press":
            code = BUTTONS[steps[i + 1]]
            emit(fd, EV_KEY, code, 1); time.sleep(0.15); emit(fd, EV_KEY, code, 0)
            print(f"{time.strftime('%T')} press {steps[i + 1]}", flush=True)
            i += 2
        elif op == "hold":
            code = BUTTONS[steps[i + 1]]
            emit(fd, EV_KEY, code, 1); time.sleep(float(steps[i + 2])); emit(fd, EV_KEY, code, 0)
            print(f"{time.strftime('%T')} hold {steps[i + 1]} {steps[i + 2]}s", flush=True)
            i += 3
        elif op == "wait":
            time.sleep(float(steps[i + 1])); i += 2
        elif op == "axis":
            emit(fd, EV_ABS, AXES[steps[i + 1]][0], int(steps[i + 2])); i += 3
        else:
            sys.exit(f"unknown step {op}")


def main(argv):
    hold = 10.0
    if argv[:1] == ["--hold"]:
        hold, argv = float(argv[1]), argv[2:]
    if argv[:1] == ["--stdin"]:
        fd = create()
        print(f"{time.strftime('%T')} virtual pad up (stdin)", flush=True)
        try:
            for line in sys.stdin:
                if line.split():
                    run(fd, line.split())
                    print("ok", flush=True)
        finally:
            fcntl.ioctl(fd, UI_DEV_DESTROY)
            os.close(fd)
        return
    fd = create()
    print(f"{time.strftime('%T')} virtual pad up", flush=True)
    try:
        time.sleep(1.0)
        run(fd, argv) if argv else time.sleep(hold)
    finally:
        fcntl.ioctl(fd, UI_DEV_DESTROY)
        os.close(fd)
        print(f"{time.strftime('%T')} virtual pad removed", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
