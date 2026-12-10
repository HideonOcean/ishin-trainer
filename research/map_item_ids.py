# -*- coding: utf-8 -*-
import re, io, json

ROOT = r"D:\Codes\ishin_trainer"
RES = ROOT + r"\research"

d = io.open(ROOT + r"\src\Data.cs", encoding="utf-8-sig").read()
pat = r'new ItemDef\(0x([0-9A-Fa-f]+)u, "((?:[^"\\]|\\.)*)"\)'
items = []
for a, b in re.findall(pat, d):
    name = b.replace('\\"', '"').replace('\\\\', '\\')
    items.append((int(a, 16), name))

b = open(RES + r"\gamefiles\item.bin", "rb").read()[0xE90:]
names = []
cur = bytearray()
for c in b:
    if c == 0:
        s = cur.decode("ascii", "replace")
        names.append(s)
        cur = bytearray()
        if len(names) >= 900:
            break
    else:
        cur.append(c)

h = json.load(open(RES + r"\zh_hant_items.json", encoding="utf-8"))
s = json.load(open(RES + r"\zh_hans_items.json", encoding="utf-8"))
# explanation namespaces contain quoted display names
he = {}
se = {}
for fn, dst in [(RES + r"\zh_hant.json", he), (RES + r"\zh_hans.json", se)]:
    d2 = json.load(open(fn, encoding="utf-8"))
    for ns, key, text in d2:
        if ns.startswith("item_explanation"):
            nm = key.split("/")[-1]
            # extract text inside 「」 or “”
            m = re.search(r"[「“](.+?)[」”]", text)
            if m:
                dst.setdefault(nm, m.group(1))

def norm(x):
    return re.sub(r"[\s\u3000·・:：,，.。()（）\[\]「」『』【】]", "", x).lower()

rows = []
missing = []
for iid, label in items:
    internal = names[iid] if iid < len(names) else ""
    k = "item/name/" + internal
    hv = h.get(k)
    sv = s.get(k)
    src = "item_name"
    if hv is None and internal in he:
        hv = he[internal]
        src += "+explanation_hant"
    if sv is None and internal in se:
        sv = se[internal]
        src += "+explanation_hans"
    if hv is None and sv is None:
        missing.append((iid, label, internal))
    rows.append((iid, internal, label, hv or "", sv or "", src))

print("items", len(items), "missing both", len(missing))
with io.open(RES + r"\item_map2.txt", "w", encoding="utf-8") as f:
    for iid, internal, label, hv, sv, src in rows:
        f.write("%d\t%s\t%s\t%s\t%s\t%s\n" % (iid, internal, label, hv, sv, src))
    f.write("\nMISSING:\n")
    for iid, label, internal in missing:
        f.write("%d\t%s\t%s\n" % (iid, label, internal))
