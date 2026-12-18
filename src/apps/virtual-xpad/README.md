# virtual-xpad

A scriptable virtual Xbox 360 pad on Linux (uinput), for testing controller paths
(Steam Input, bridges, game input) with no one holding a controller.

```
xpad.py wait 3 press A wait 1 hold A 4 axis LX 30000 wait 1 axis LX 0
xpad.py --hold 30          # just exist for 30 s
xpad.py --stdin            # one long-lived pad; steps read line by line from stdin
```

Steam sees it as an "Xbox 360 Controller" (045e:028e) and applies Steam Input to it if Steam Input
is on for Xbox pads, globally or per game. Needs write access to `/dev/uinput` (a uaccess ACL on
most desktop distros). Python stdlib only.
