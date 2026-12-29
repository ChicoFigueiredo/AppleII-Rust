#!/usr/bin/env python3
"""Builds assets/msdos/msdos-base.hdv.gz, the MS-DOS 2.0 base disk of the AD8088.

See LEIAME.md.  The DOS, IO.SYS, the utilities and the 6502 bridge come from the MIT port
(a clone at commit b30e388) with port.patch applied; the loader in carregador/ replaces ProDOS
and BASIC.SYSTEM.  The two disk images are written by this script, with fixed dates, so the same
binaries give the same file.
"""

import argparse
import gzip
import os
import shutil
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
COMMIT = "b30e388e8c0adce8e810c99ad411e0d6e3a7b868"
BLOCK = 512
STAGE2 = 0xB000
BRIDGE_MAX = 0x1800  # $0800-$1FFF

# MSDOS.HDD: a 2 MB FAT12 volume.
SECTORS, SPC, RESERVED, FATS, ROOT_ENTRIES, SPF = 4096, 4, 1, 2, 112, 3
# Fixed date of every file of C: (1 January 1983).
FAT_DATE, FAT_TIME = ((1983 - 1980) << 9) | (1 << 5) | 1, 0

UTILITIES = [
    "MORE.COM", "EDLIN.COM", "DEBUG.COM", "SYS.COM", "CHKDSK.COM", "PRINT.COM", "FIND.EXE",
    "SORT.EXE", "FC.EXE", "RECOVER.EXE", "EXE2BIN.EXE", "FORMAT.COM", "DISKCOPY.COM",
]


def run(cmd, **kwargs):
    subprocess.run(cmd, check=True, **kwargs)


def read(path):
    with open(path, "rb") as f:
        return f.read()


# ------------------------------------------------------------------ FAT12


def dir_entry(name, attr, cluster, size):
    base, _, ext = name.partition(".")
    raw = base.ljust(8).encode() + ext.ljust(3).encode()
    return struct.pack("<11sB10xHHHI", raw, attr, FAT_TIME, FAT_DATE, cluster, size)


def fat12(files, dos_files):
    """C: with `files` in the root and `dos_files` in \\DOS, lists of (name, bytes)."""
    cluster_size = SPC * BLOCK
    root_sectors = ROOT_ENTRIES * 32 // BLOCK
    data_start = RESERVED + FATS * SPF + root_sectors
    clusters = (SECTORS - data_start) // SPC
    fat = [0] * (clusters + 2)
    fat[0], fat[1] = 0xFF8, 0xFFF
    image = bytearray(SECTORS * BLOCK)
    next_free = 2

    def store(data):
        nonlocal next_free
        count = max(1, (len(data) + cluster_size - 1) // cluster_size)
        first = next_free
        next_free += count
        assert next_free <= clusters + 2, "C: is full"
        for i in range(count):
            fat[first + i] = first + i + 1 if i + 1 < count else 0xFFF
        at = (data_start + (first - 2) * SPC) * BLOCK
        image[at : at + len(data)] = data
        return first

    root = [struct.pack("<11sB10xHHHI", b"MSDOS      ", 8, FAT_TIME, FAT_DATE, 0, 0)]
    for name, data in files:
        root.append(dir_entry(name, 0x20, store(data), len(data)))
    entries = [(n, store(d), len(d)) for n, d in dos_files]
    # \DOS: its own clusters, allocated after the files.
    size = (len(entries) + 2) * 32
    here = next_free
    sub = dir_entry(".", 0x10, here, 0) + dir_entry("..", 0x10, 0, 0)
    # "." and ".." are stored padded, without the extension split.
    sub = b".          " + sub[11:32] + b"..         " + sub[43:64]
    sub += b"".join(dir_entry(n, 0x20, c, s) for n, c, s in entries)
    assert store(sub.ljust(size, b"\0")) == here
    root.append(dir_entry("DOS", 0x10, here, 0))

    assert len(root) <= ROOT_ENTRIES
    boot = bytearray(BLOCK)
    boot[0:3] = b"\xeb\x3c\x90"
    boot[3:11] = b"REBOOT83"
    struct.pack_into(
        "<HBHBHHBHHH", boot, 11,
        BLOCK, SPC, RESERVED, FATS, ROOT_ENTRIES, SECTORS, 0xF8, SPF, 16, 4,
    )
    boot[510:512] = b"\x55\xaa"
    image[0:BLOCK] = boot

    packed = bytearray(SPF * BLOCK)
    for i, value in enumerate(fat):
        at = i * 3 // 2
        if i & 1:
            packed[at] |= (value & 0x0F) << 4
            packed[at + 1] = value >> 4
        else:
            packed[at] = value & 0xFF
            packed[at + 1] |= value >> 8
    for n in range(FATS):
        at = (RESERVED + n * SPF) * BLOCK
        image[at : at + len(packed)] = packed
    at = (RESERVED + FATS * SPF) * BLOCK
    image[at : at + 32 * len(root)] = b"".join(root)
    return bytes(image)


# ------------------------------------------------------------------ ProDOS volume


def prodos(volume, total, boot, files):
    """A ProDOS volume of `total` blocks; `files` is a list of (name, type, aux, bytes).
    Each file is allocated in one run, so its data blocks are contiguous."""
    image = bytearray(total * BLOCK)
    bitmap_blocks = (total + 4095) // 4096
    used = 6 + bitmap_blocks
    firsts = {}

    def put(block, data):
        image[block * BLOCK : block * BLOCK + len(data)] = data

    def allocate(n):
        nonlocal used
        first = used
        used += n
        assert used <= total, "the volume is full"
        return first

    def index_block(block, pointers):
        data = bytearray(BLOCK)
        for i, p in enumerate(pointers):
            data[i], data[256 + i] = p & 0xFF, p >> 8
        put(block, data)

    assert len(files) <= 4 * 13 - 1
    entries = []
    for name, ftype, aux, data in files:
        start = used
        count = max(1, (len(data) + BLOCK - 1) // BLOCK)
        if count == 1:
            storage, key = 1, allocate(1)
            first = key
        elif count <= 256:
            storage, key = 2, allocate(1)
            first = allocate(count)
            index_block(key, range(first, first + count))
        else:
            storage, key = 3, allocate(1)
            indexes = allocate((count + 255) // 256)
            first = allocate(count)
            index_block(key, range(indexes, indexes + (count + 255) // 256))
            for i in range(0, count, 256):
                index_block(indexes + i // 256, range(first + i, first + min(i + 256, count)))
        put(first, data)
        firsts[name] = (first, count)
        e = bytearray(0x27)
        e[0] = (storage << 4) | len(name)
        e[1 : 1 + len(name)] = name.encode()
        e[0x10] = ftype
        struct.pack_into("<HH", e, 0x11, key, used - start)
        e[0x15:0x18] = len(data).to_bytes(3, "little")
        e[0x1E] = 0xC3
        struct.pack_into("<H", e, 0x1F, aux)
        struct.pack_into("<H", e, 0x25, 2)
        entries.append(bytes(e))

    header = bytearray(0x27)
    header[0] = 0xF0 | len(volume)
    header[1 : 1 + len(volume)] = volume.encode()
    header[0x1E] = 0xC3
    struct.pack_into("<BBHHH", header, 0x1F, 0x27, 0x0D, len(files), 6, total)
    slots = [bytes(header)] + entries
    for i, block in enumerate(range(2, 6)):
        data = bytearray(BLOCK)
        struct.pack_into("<HH", data, 0, block - 1 if block > 2 else 0, block + 1 if block < 5 else 0)
        chunk = b"".join(slots[i * 13 : (i + 1) * 13])
        data[4 : 4 + len(chunk)] = chunk
        put(block, data)

    bitmap = bytearray(bitmap_blocks * BLOCK)
    for b in range(used, total):
        bitmap[b // 8] |= 0x80 >> (b % 8)
    put(6, bitmap)

    first, count = firsts[files[0][0]]
    block0 = bytearray(boot)
    struct.pack_into("<HB", block0, 0x1FD, first, count)
    put(0, block0)
    return bytes(image)


# ------------------------------------------------------------------ build


def licenses(port):
    """The notices that go inside the disk, as DOS text."""
    text = read(os.path.join(port, "LICENSE")).decode("utf-8", "replace").replace("\r\n", "\n")
    parts = text.split("\n---\n")
    assert "Seth Kushniryk" in parts[0] and "Microsoft Corporation" in parts[1]
    mit = parts[0].split("\n", 3)[3]
    mine = "MIT License\n\nCopyright (c) 2026 AppleII-Rust contributors (disk loader and printer driver)\n\n"
    out = "\n---\n".join(
        [
            "Reboot Camp '83 (BIOS, 6502 bridge, QUIT, HGRCUBE, TESTGFX)\n\n" + parts[0].strip(),
            parts[1].strip(),
            mine + mit.strip(),
        ]
    )
    return (out + "\n").replace("\n", "\r\n").encode("ascii", "replace")


def build_port(port, work):
    head = subprocess.run(
        ["git", "-C", port, "rev-parse", "HEAD"], check=True, capture_output=True, text=True
    ).stdout.strip()
    assert head == COMMIT, f"the port must be at {COMMIT}, not {head}"
    shutil.rmtree(work, ignore_errors=True)
    run(["git", "clone", "--quiet", port, work])
    run(["git", "-C", work, "apply", os.path.join(HERE, "port.patch")])
    run([sys.executable, "build.py"], cwd=work)


def assemble(work, name):
    obj, out = os.path.join(work, "out", name + ".o"), os.path.join(work, "out", name + ".bin")
    run(["ca65", "-o", obj, os.path.join(HERE, "carregador", name + ".s")])
    run(["ld65", "-C", os.path.join(HERE, "carregador", "flat.cfg"), "-o", out, obj])
    return read(out)


def main():
    cache = os.path.join(ROOT, "target/conformance-cache/cpu-cards/msdos")
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--porta", default=os.path.join(cache, "src"), help="clone of the port")
    args.add_argument("--trabalho", default=os.path.join(cache, "base"), help="work directory (erased)")
    args.add_argument("--sem-dos", action="store_true", help="reuse the DOS already built in --trabalho")
    args.add_argument("--saida", default=os.path.join(ROOT, "assets/msdos/msdos-base.hdv.gz"))
    a = args.parse_args()
    work = os.path.abspath(a.trabalho)
    if not a.sem_dos:
        build_port(os.path.abspath(a.porta), work)
    out = os.path.join(work, "out")

    testgfx = os.path.join(out, "testgfx.com")
    run(["nasm", "-f", "bin", "-o", testgfx, os.path.join(work, "progs/src/cube.src/test_gfx.asm")])
    bridge = read(os.path.join(out, "bridge.bin"))
    assert len(bridge) <= BRIDGE_MAX, f"the bridge has {len(bridge)} bytes, at most {BRIDGE_MAX}"
    boot, stage2 = assemble(work, "boot"), assemble(work, "mli")
    assert len(boot) == BLOCK

    notice = licenses(work)
    fat = fat12(
        [
            ("COMMAND.COM", read(os.path.join(out, "command.com"))),
            ("AUTOEXEC.BAT", b"PATH C:\\DOS\r\n"),
            ("QUIT.COM", read(os.path.join(out, "quit.com"))),
            ("HGRCUBE.COM", read(os.path.join(work, "progs/HGRCUBE.COM"))),
            ("TESTGFX.COM", read(testgfx)),
            ("LICENSE.TXT", notice),
        ],
        [(n, read(os.path.join(out, n.lower()))) for n in UTILITIES],
    )
    image = prodos(
        "MSDOS",
        4608,
        boot,
        [
            ("BOOT.LOADER", 0x06, STAGE2, stage2),  # first: the boot block loads it
            ("MSDOS.BRIDGE", 0x06, 0x0800, bridge),
            ("IO.SYS", 0x06, 0, read(os.path.join(out, "io.sys"))),
            ("MSDOS.SYS", 0x06, 0, read(os.path.join(out, "msdos.sys"))),
            ("MSDOS.HDD", 0x06, 0, fat),
            ("LICENSE.TXT", 0x04, 0, notice.replace(b"\r\n", b"\r")),
        ],
    )
    os.makedirs(os.path.dirname(a.saida), exist_ok=True)
    with open(a.saida, "wb") as f, gzip.GzipFile("", "wb", 9, f, mtime=0) as z:
        z.write(image)
    print(f"bridge {len(bridge)} bytes, second stage {len(stage2)} bytes")
    print(f"{a.saida}: {len(image)} bytes, {os.path.getsize(a.saida)} compressed")


if __name__ == "__main__":
    main()
