#!/usr/bin/env python3
"""Checks that each plug-in module carries its manifest section and the exports VectorCraft needs."""
import json
import sys

NEEDED = {"memory", "vc_alloc", "vc_run", "vc_manifest", "vc_abi_version"}


def leb(b, i):
    r = s = 0
    while True:
        x = b[i]
        i += 1
        r |= (x & 0x7F) << s
        s += 7
        if x < 0x80:
            return r, i


def check(path):
    b = open(path, "rb").read()
    if b[:4] != b"\0asm":
        return "not a wasm module"
    i, manifest, exports = 8, None, set()
    while i < len(b):
        sid = b[i]
        n, i = leb(b, i + 1)
        body = b[i : i + n]
        if sid == 0:
            l, j = leb(body, 0)
            if body[j : j + l] == b"vc_manifest":
                manifest = json.loads(body[j + l :])
        elif sid == 7:
            count, j = leb(body, 0)
            for _ in range(count):
                l, j = leb(body, j)
                exports.add(body[j : j + l].decode())
                _, j = leb(body, j + l + 1)
        i += n
    if manifest is None:
        return "no vc_manifest section"
    if manifest.get("abi") != 1 or manifest.get("kind") != "exporter":
        return f"unexpected manifest: abi {manifest.get('abi')}, kind {manifest.get('kind')}"
    missing = NEEDED - exports
    if missing:
        return f"missing exports: {', '.join(sorted(missing))}"
    print(f"{path}: {manifest['id']} {manifest['version']}, .{manifest['extensions'][0]}")
    return None


failed = False
for p in sys.argv[1:]:
    err = check(p)
    if err:
        print(f"{p}: {err}")
        failed = True
sys.exit(1 if failed else 0)
