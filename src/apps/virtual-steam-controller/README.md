# virtual-steam-controller

A virtual **Steam Controller (2026 model)** for unattended tests: Steam sees a real Valve
HID device, so layouts that use gyro, trackpads, grip buttons and capacitive touch can be
tested without a person. ([virtual-xpad](../virtual-xpad/) is an Xbox 360 pad: no gyro.)

```
python3 vsc.py press A wait 2 hold RT 1
python3 vsc.py down RSTICK_TOUCH turn 120 0 1.5 up RSTICK_TOUCH   # gyro aim
python3 vsc.py --stdin      # steps from stdin; keep the device connected between tests
python3 vsc.py --log ...    # print the commands Steam sends to the controller
```

Steps and button names are in `vsc.py`'s docstring.

## Setup (once, root)

`/dev/uhid` is root-only by default:

```
echo 'KERNEL=="uhid", GROUP="plugdev", MODE="0660"' | sudo tee /etc/udev/rules.d/70-uhid.rules
echo uhid | sudo tee /etc/modules-load.d/uhid.conf
sudo modprobe uhid
```

## How it works

- `/dev/uhid` creates a USB HID device `28de:1302` (the Steam Controller, wired) with the
  real controller's report descriptor. The kernel's `hid-steam` binds to it and Steam
  opens it as "Controller uses V1 HID protocol via USB". [verified]
- Steam reads attributes (`0x83`) and the serial (`0xAE`) over feature report 1; the
  reply claims HWID 73 (what the real controller reports). Steam then shows it as type 10,
  product 4866, like the real one. Other commands (settings `0x87`, haptics) are
  acknowledged and ignored. Steam rejects the fake serial and assigns its own. [verified]
- Input: report `0x42` every 4 ms, layout `TritonMTUFull_t` from SDL
  (`src/joystick/hidapi/steam/controller_structs.h`): buttons, triggers, sticks, pads,
  IMU (gyro ±2000 °/s, accel ±2 g; yaw is gyro Z). The grips report "held" by default.
  [verified: buttons, sticks and gyro reach a game through Steam Input]
- Trackpads: position (±1, +Y = up) needs the `*PAD_TOUCH` bit held; a pad click also
  sends full pressure. Steam Settings > Controller > (controller) > Test Device Inputs
  shows both pads' position and click pressure, no game needed. [verified there]
  In a game layout, touch and position work (a touch menu shows and highlights the
  button under the finger; gyro gated on pad touch turns on), but **pad clicks do not**:
  no click-gated binding fires, with the click bit, with full pressure, or with a
  pressure ramp. Steam sets both pads' hardware click pressure to 0xFFFF (feature
  `0x87`, settings 0x34/0x35) and seems to detect clicks itself in a way the fake
  does not satisfy yet. [verified: MW5 touch menu and 4-way pad, requires_click]
- Steam keeps listing a stopped fake controller as connected; a restarted one comes
  second. [seen]

## Notes

- Steam turns the IMU on (`IMU_MODE 0x18`) only while the active layout uses gyro, and
  Steam's default gyro → mouse is live only while the right stick or right pad is
  **touched**: use `down RSTICK_TOUCH` around gyro steps. [verified]
- With a Steam Controller puck plugged in, Steam may offer to pair the "wired" controller
  to it ("Pair Steam Controller"). Answer **No**: pairing a fake device to a real puck
  makes no sense.
