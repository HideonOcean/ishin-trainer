# -*- coding: utf-8 -*-
"""Regenerate item_categories.json / item_carry.json from item.bin.

item.bin layout (verified against the 1.06 Steam table):
  +0x00  magic
  +0x04  column count (big-endian)
  +0x08  row count (big-endian)
  +0x10  column descriptors, 0x40 bytes each
  ...    string heaps
  0x3B37 KIND byte array (780 rows), immediately after the internal-name heap

The old extraction started at 0x3B38, one byte late.  That made every
category's first item inherit the previous category's KIND, which produced
the false "classification mismatch" warnings for sword/head/chest/gauntlet.

CARRY_ITEM_COLLECTIBLE_NUM is a 780-byte array located by matching the
expected category pattern: 0 for equipment/weapons/tools, 1/2 for carryable
items.  It is used to hide shop/dine-in variants (e.g. 0x00C3) that share a
display name with the real takeout item (0x00C9).
"""
import io
import json
import os
from collections import Counter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ITEM_BIN = os.path.join(ROOT, "research", "gamedata", "item.bin")
CATEGORIES = os.path.join(ROOT, "research", "item_categories.json")
CARRY = os.path.join(ROOT, "research", "item_carry.json")

KIND_SLUG = {
    0: "consumable", 1: "crop", 2: "fish", 3: "katana", 4: "special",
    5: "gun", 6: "gauntlet", 7: "chest", 8: "head", 9: "ammo",
    10: "tool", 11: "order", 12: "material", 13: "other",
}

raw = io.open(ITEM_BIN, "rb").read()
rows = int.from_bytes(raw[0x08:0x0C], "big")
assert rows == 780, rows

# The KIND array starts one byte before the first crop entry.  Its first 78
# entries are consumables (0); verify the run boundary against the names.
KIND_OFF = 0x3B37
kinds = list(raw[KIND_OFF:KIND_OFF + rows])
assert max(kinds) <= 13 and len(kinds) == rows

# Locate CARRY_ITEM_COLLECTIBLE_NUM.  It is 0 for every weapon/equipment row
# and 2 for every crop/fish/material/ammo row; consumables are 0 or 1.
equipment = [i for i, k in enumerate(kinds) if k in (3, 4, 5, 6, 7, 8, 10, 11)]
resources = [i for i, k in enumerate(kinds) if k in (1, 2, 9, 12)]

candidates = []
for st in range(KIND_OFF, len(raw) - rows):
    window = raw[st:st + rows]
    if max(window) > 2:
        continue
    if any(window[i] != 0 for i in equipment):
        continue
    if any(window[i] != 2 for i in resources):
        continue
    candidates.append(st)

assert len(candidates) == 1, [hex(x) for x in candidates]
CARRY_OFF = candidates[0]
carry = list(raw[CARRY_OFF:CARRY_OFF + rows])
assert len(carry) == rows

print("rows:", rows)
print("KIND_OFF:", hex(KIND_OFF), "CARRY_OFF:", hex(CARRY_OFF))
print("kind counts:", dict(sorted(Counter(kinds).items())))
print("carry counts:", dict(sorted(Counter(carry).items())))

# Keep the 92 high-index DLC/other entries, which are not in the 780-row table.
rows_total = max(e["id"] for e in json.load(io.open(CATEGORIES, encoding="utf-8"))) + 1
out = []
for i in range(rows_total):
    kind = kinds[i] if i < rows else 13
    out.append({"id": i, "kind": kind, "category": KIND_SLUG[kind]})

with io.open(CATEGORIES, "w", encoding="utf-8", newline="\n") as f:
    f.write("[\n")
    for n, e in enumerate(out):
        f.write('{\n"id": %d,\n"kind": %d,\n"category": "%s"\n}' % (
            e["id"], e["kind"], e["category"]))
        f.write(",\n" if n + 1 < len(out) else "\n")
    f.write("]\n")

with io.open(CARRY, "w", encoding="utf-8", newline="\n") as f:
    json.dump(
        [{"id": i, "carry": carry[i]} for i in range(rows) if carry[i] > 0],
        f, ensure_ascii=False, separators=(",", ":"))

print("wrote", CATEGORIES)
print("wrote", CARRY, "carryable:", sum(1 for v in carry if v > 0))
