#!/usr/bin/env python3
"""A virtual Steam Controller (2026 model, wired) through /dev/uhid, for unattended tests.

Steam sees a real Valve HID device (28de:1302) with gyro, trackpads and grip buttons,
so Steam Input layouts for the Steam Controller (gyro, paddles, pads) can be tested
without a person. Report layouts follow SDL's HIDAPI Triton driver
(src/joystick/hidapi/SDL_hidapi_steam_triton.c, steam/controller_structs.h).

    vsc.py STEP...        run steps, then remove the device
    vsc.py --stdin        read steps from stdin, one or more per line
    vsc.py --log ...      print every feature/output report Steam sends

Steps:
    wait SECS
    press BUTTON          tap (0.1 s)
    hold BUTTON SECS
    down BUTTON / up BUTTON
    axis NAME VALUE       LX LY RX RY (-1..1, +Y = up), LT RT (0..1), LPX LPY RPX RPY
                          (pad touch position, +Y = up; hold *PAD_TOUCH too. Check it
                          in Steam Settings > Controller > Test Device Inputs), LPP RPP
                          (pad pressure 0..1; LPAD/RPAD send full pressure)
    gyro YAW PITCH        angular velocity in deg/s (+yaw = turn left), held until changed
    turn YAW PITCH SECS   gyro for SECS, then still
Buttons: A B X Y L R (bumpers) L3 R3 MENU VIEW STEAM QAM DUP DDOWN DLEFT DRIGHT
         L4 L5 R4 R5 (grips) LPAD RPAD (pad clicks) LT_CLICK RT_CLICK
         Steam maps VIEW to Start (button_escape) and MENU to Back/View (button_menu);
         L4/R4 are the upper grips, L5/R5 the lower ones. [seen]
         LGRIP RGRIP (grip touch: on by default, as if held)
         LSTICK_TOUCH RSTICK_TOUCH LPAD_TOUCH RPAD_TOUCH (touch without click)
Needs read/write access to /dev/uhid.
"""
import os
import struct
import sys
import threading
import time

VID, PID = 0x28DE, 0x1302

# HID report descriptor of the Steam Controller (one controller interface of the
# 2026 puck, which is the same device seen over the dongle): mouse 0x40, keyboard
# 0x41, vendor input 0x42 state / 0x43 battery / 0x44 / 0x45 BLE state / 0x79 / 0x7b,
# vendor outputs 0x80-0x89 (haptics), features 0x01 / 0x02 (64-byte command channel).
DESCRIPTOR = bytes.fromhex(
    "05010902a10185400901a100050919012902150025017501950281027506950181010501093009311581"
    "257f750895028106950109388106050c0a380295018106c0c005010906a1018541050719e029e7150025"
    "0175019508810281011900296515002565750895068100c00600ff0901a1018542150026ff0075089535"
    "094281028544150026ff0075089505094481028579150026ff0075089501097981028543150026ff0075"
    "08950e09438102857b150026ff007508950c097b81028545150026ff007508952d094581028580150026"
    "ff0075089509098091028581150026ff0075089507098191028582150026ff0075089503098291028583"
    "150026ff0075089509098391028584150026ff0075089508098491028585150026ff0075089503098591"
    "028586150026ff0075089503098691028587150026ff007508953f098791028589150026ff007508953f"
    "098991028588150026ff007508953f098891028501953f0901b1028502953f0901b102c0"
)

BUTTONS = {
    "A": 0x00000001, "B": 0x00000002, "X": 0x00000004, "Y": 0x00000008,
    "QAM": 0x00000010, "R3": 0x00000020, "VIEW": 0x00000040, "R4": 0x00000080,
    "R5": 0x00000100, "R": 0x00000200, "DDOWN": 0x00000400, "DRIGHT": 0x00000800,
    "DLEFT": 0x00001000, "DUP": 0x00002000, "MENU": 0x00004000, "L3": 0x00008000,
    "STEAM": 0x00010000, "L4": 0x00020000, "L5": 0x00040000, "L": 0x00080000,
    "RPAD": 0x00400000, "RT_CLICK": 0x00800000, "LPAD": 0x04000000, "LT_CLICK": 0x08000000,
    "RGRIP": 0x10000000, "LGRIP": 0x20000000,  # capacitive grip touch (hands on the controller)
    "RSTICK_TOUCH": 0x00100000, "RPAD_TOUCH": 0x00200000,   # capacitive touch
    "LSTICK_TOUCH": 0x01000000, "LPAD_TOUCH": 0x02000000,
}
HELD = BUTTONS["RGRIP"] | BUTTONS["LGRIP"]

# uhid event types and the kernel's struct uhid_event size
UHID_DESTROY, UHID_START, UHID_STOP, UHID_OPEN, UHID_CLOSE, UHID_OUTPUT = 1, 2, 3, 4, 5, 6
UHID_GET_REPORT, UHID_GET_REPORT_REPLY, UHID_CREATE2, UHID_INPUT2 = 9, 10, 11, 12
UHID_SET_REPORT, UHID_SET_REPORT_REPLY = 13, 14
EVENT_SIZE = 4380
BUS_USB = 3

# Command channel (feature report 1): first byte of the payload is the command id.
ID_GET_ATTRIBUTES_VALUES, ID_GET_STRING_ATTRIBUTE = 0x83, 0xAE
SERIAL = b"VIRTUAL00001"


def event(kind: int, body: bytes) -> bytes:
    data = struct.pack("<I", kind) + body
    return data + bytes(EVENT_SIZE - len(data))


def create2() -> bytes:
    body = (b"Valve Software Steam Controller".ljust(128, b"\0") + b"virtual-steam-controller".ljust(64, b"\0")
            + SERIAL.ljust(64, b"\0")
            + struct.pack("<HHIIII", len(DESCRIPTOR), BUS_USB, VID, PID, 0x0100, 0) + DESCRIPTOR)
    return event(UHID_CREATE2, body)


def attributes() -> bytes:
    """Reply to ID_GET_ATTRIBUTES_VALUES: (tag u8, value u32) pairs."""
    attrs = [(1, PID), (2, 0), (4, 0x6AE90BC5), (9, 73), (11, 4032)]  # HWID 73: the 2026 Steam Controller
    payload = b"".join(struct.pack("<BI", t, v) for t, v in attrs)
    return bytes([ID_GET_ATTRIBUTES_VALUES, len(payload)]) + payload


class Pad:
    def __init__(self, log: bool):
        self.log = log
        self.lock = threading.Lock()
        self.buttons = HELD  # held in both hands; "up LGRIP" / "up RGRIP" to let go
        self.axes = {"LX": 0.0, "LY": 0.0, "RX": 0.0, "RY": 0.0, "LT": 0.0, "RT": 0.0,
                     "LPX": 0.0, "LPY": 0.0, "RPX": 0.0, "RPY": 0.0,  # trackpad touch position
                     "LPP": 0.0, "RPP": 0.0}  # trackpad pressure (0..1) besides a click
        self.gyro = (0.0, 0.0)  # yaw, pitch in deg/s
        self.reply = b""        # pending answer on the command channel
        self.seq = 0
        self.fd = os.open("/dev/uhid", os.O_RDWR)
        os.write(self.fd, create2())
        self.alive = True
        threading.Thread(target=self.events, daemon=True).start()
        threading.Thread(target=self.stream, daemon=True).start()

    def say(self, msg: str) -> None:
        if self.log:
            print(msg, flush=True)

    # --- kernel -> us: Steam's feature/output reports ------------------------------
    def events(self) -> None:
        while self.alive:
            try:
                ev = os.read(self.fd, EVENT_SIZE)
            except OSError:
                return
            kind = struct.unpack_from("<I", ev)[0]
            if kind == UHID_SET_REPORT:
                rid, rnum, rtype, size = struct.unpack_from("<IBBH", ev, 4)
                data = ev[12:12 + size]
                self.command(rnum, data)
                os.write(self.fd, event(UHID_SET_REPORT_REPLY, struct.pack("<IH", rid, 0)))
            elif kind == UHID_GET_REPORT:
                rid, rnum, rtype = struct.unpack_from("<IBB", ev, 4)
                with self.lock:
                    data = bytes([rnum]) + self.reply.ljust(63, b"\0")[:63]
                self.say(f"get feature {rnum:#x} -> {data[1:12].hex()}")
                os.write(self.fd, event(UHID_GET_REPORT_REPLY, struct.pack("<IHH", rid, 0, len(data)) + data))
            elif kind == UHID_OUTPUT:
                size, rtype = struct.unpack_from("<HB", ev, 4 + 4096)
                self.say(f"output {ev[4:4 + min(size, 12)].hex()}")
            elif kind in (UHID_START, UHID_STOP, UHID_OPEN, UHID_CLOSE):
                self.say({UHID_START: "start", UHID_STOP: "stop", UHID_OPEN: "open", UHID_CLOSE: "close"}[kind])

    def command(self, rnum: int, data: bytes) -> None:
        body = data[1:] if data and data[0] == rnum else data
        cmd = body[0] if body else 0
        self.say(f"set feature {rnum:#x}: {body[:12].hex()}")
        if cmd == ID_GET_ATTRIBUTES_VALUES:
            reply = attributes()
        elif cmd == ID_GET_STRING_ATTRIBUTE:
            reply = bytes([cmd, len(SERIAL) + 1, body[2] if len(body) > 2 else 1]) + SERIAL
        else:
            reply = bytes([cmd, 0])
        with self.lock:
            self.reply = reply

    # --- us -> Steam: state report 0x42 every 4 ms --------------------------------------
    def stream(self) -> None:
        t0 = time.monotonic()
        while self.alive:
            with self.lock:
                b, ax, (yaw, pitch) = self.buttons, dict(self.axes), self.gyro
            self.seq = (self.seq + 1) & 0xFF
            s16 = lambda v: max(-32768, min(32767, int(v * 32767)))
            trig = lambda v: max(0, min(32767, int(v * 32767)))
            press = lambda bit, v: 32767 if b & bit else trig(v)  # a click is full pressure
            dps = lambda v: max(-32768, min(32767, int(v / 2000 * 32768)))
            ts = int((time.monotonic() - t0) * 1e6) & 0xFFFFFFFF
            imu = struct.pack("<I3h3h4h", ts, 0, 0, 16384, dps(pitch), 0, dps(yaw), 32767, 0, 0, 0)
            report = (struct.pack("<BBIhh4h", 0x42, self.seq, b, trig(ax["LT"]), trig(ax["RT"]),
                                  s16(ax["LX"]), s16(ax["LY"]), s16(ax["RX"]), s16(ax["RY"]))
                      + struct.pack("<hhHhhH", s16(ax["LPX"]), s16(ax["LPY"]), press(BUTTONS["LPAD"], ax["LPP"]),
                                    s16(ax["RPX"]), s16(ax["RPY"]), press(BUTTONS["RPAD"], ax["RPP"]))
                      + imu)
            try:
                os.write(self.fd, event(UHID_INPUT2, struct.pack("<H", len(report)) + report))
            except OSError:
                return
            time.sleep(0.004)

    def set(self, **kw) -> None:
        with self.lock:
            for k, v in kw.items():
                setattr(self, k, v)

    def close(self) -> None:
        self.alive = False
        os.write(self.fd, event(UHID_DESTROY, b""))
        os.close(self.fd)


def run(pad: Pad, steps: list[str]) -> None:
    i = 0
    while i < len(steps):
        op = steps[i].lower()
        arg = steps[i + 1:i + 4]
        if op == "wait":
            time.sleep(float(arg[0])); i += 2
        elif op in ("press", "hold", "down", "up"):
            bit = BUTTONS[arg[0].upper()]
            if op in ("press", "hold", "down"):
                with pad.lock:
                    pad.buttons |= bit
            if op in ("press", "hold"):
                time.sleep(0.1 if op == "press" else float(arg[1]))
            if op in ("press", "hold", "up"):
                with pad.lock:
                    pad.buttons &= ~bit
            i += 3 if op == "hold" else 2
        elif op == "axis":
            with pad.lock:
                pad.axes[arg[0].upper()] = float(arg[1])
            i += 3
        elif op == "gyro":
            pad.set(gyro=(float(arg[0]), float(arg[1]))); i += 3
        elif op == "turn":
            pad.set(gyro=(float(arg[0]), float(arg[1])))
            time.sleep(float(arg[2]))
            pad.set(gyro=(0.0, 0.0)); i += 4
        else:
            raise SystemExit(f"unknown step: {steps[i]}")


def main() -> None:
    args = sys.argv[1:]
    log = "--log" in args
    args = [a for a in args if a != "--log"]
    pad = Pad(log)
    try:
        time.sleep(1.0)  # let Steam find and set up the device
        if args and args[0] == "--stdin":
            for line in sys.stdin:
                run(pad, line.split())
        else:
            run(pad, args)
    finally:
        pad.close()


if __name__ == "__main__":
    main()
