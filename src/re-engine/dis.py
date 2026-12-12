# Disassemble an RE Engine game function, labelling call targets with TDB names
# from tdb_dump.txt (written by the tdb_dump REFramework plugin).
#   python3 dis.py <addr|Type::method> [max_bytes]
# Env: EXE=path/to/Game.exe (default PRAGMATA.exe), DUMP=path/to/tdb_dump.txt
import os, re, subprocess, sys
EXE = os.environ.get('EXE', 'PRAGMATA.exe')
DUMP = os.environ.get('DUMP', 'tdb_dump.txt')
names = {}
for line in open(DUMP, encoding='utf-8', errors='replace'):
    m = re.match(r'M (.+?)( \[static\])? @([0-9A-F]+)$', line.rstrip('\n'))
    if m:
        a = int(m.group(3), 16)
        if a: names.setdefault(a, m.group(1))
arg = sys.argv[1]
if '::' in arg:
    start = next(a for a, n in names.items() if n == arg)
else:
    start = int(arg, 16)
size = int(sys.argv[2], 0) if len(sys.argv) > 2 else 0x600
out = subprocess.run(['objdump', '-d', '-M', 'intel', '--no-show-raw-insn',
                      f'--start-address={start:#x}', f'--stop-address={start+size:#x}', EXE],
                     capture_output=True, text=True).stdout
print(f'== {names.get(start, hex(start))} @ {start:#x}')
int3 = 0
for l in out.splitlines():
    m = re.match(r'\s*([0-9a-f]+):\s+(.*)', l)
    if not m: continue
    ins = m.group(2)
    if ins.startswith('int3'):
        int3 += 1
        if int3 >= 2: break
        continue
    int3 = 0
    t = re.search(r'(call|jmp)\s+0x([0-9a-f]+)', ins)
    if t and int(t.group(2), 16) in names:
        ins += '    ; ' + names[int(t.group(2), 16)]
    print(m.group(1), ins)
