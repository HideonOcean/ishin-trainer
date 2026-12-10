# -*- coding: utf-8 -*-
import io, json, re
from opencc import OpenCC

ROOT = r"D:\Codes\ishin_trainer"
RES = ROOT + r"\research"
TXT = ROOT + r"\docs\text"
t2s = OpenCC("t2s")
s2tw = OpenCC("s2twp")

b = open(RES + r"\item.bin", "rb").read()[0xE90:]
names = []
cur = bytearray()
for c in b:
    if c == 0:
        names.append(cur.decode("ascii", "replace"))
        cur = bytearray()
        if len(names) >= 872:
            break
    else:
        cur.append(c)

def load(path):
    m = {}
    with io.open(path, encoding="utf-8") as f:
        next(f)
        for line in f:
            parts = line.rstrip("\n").split("\t", 2)
            if len(parts) == 3:
                m[(parts[0], parts[1])] = parts[2]
    return m

hans = load(TXT + r"\zh-Hans_full.tsv")
hant = load(TXT + r"\zh-Hant_full.tsv")

def quoted(m, internal, lang):
    # explanation / shop text often contains 「名称」 or “名称”
    for ns in ("item_explanation", "shop"):
        for (n, k), v in m.items():
            if n == ns and k.endswith("/" + internal):
                mm = re.search(r"[「“](.+?)[」”]", v)
                if mm:
                    return mm.group(1)
    return ""

rows = []
for i, internal in enumerate(names):
    key = ("item_name", "item/name/" + internal)
    hv = hant.get(key) or quoted(hant, internal, "hant")
    sv = hans.get(key) or quoted(hans, internal, "hans")
    if not hv and sv:
        hv = s2tw.convert(sv)
    if not sv and hv:
        sv = t2s.convert(hv)
    if not hv:
        hv = internal
    if not sv:
        sv = internal
    hv = hv.replace("　", " ")
    sv = sv.replace("　", " ")
    rows.append({"index": i, "internal": internal, "hant": hv, "hans": sv})

json.dump(rows, io.open(RES + r"\item_names_by_index.json", "w", encoding="utf-8"),
          ensure_ascii=False, indent=1)
empty = sum(1 for r in rows if not r["hant"] and not r["hans"])
print("indices", len(rows), "empty", empty)
for i in [2, 3, 0x265, 0x266, 0x267, 0x268, 0x269]:
    print(hex(i), rows[i])
