# -*- coding: utf-8 -*-
import re, io, json
from opencc import OpenCC

ROOT = r"D:\Codes\ishin_trainer"
RES = ROOT + r"\research"
t2s = OpenCC("t2s")
s2tw = OpenCC("s2twp")

d = io.open(ROOT + r"\src\Data.cs", encoding="utf-8-sig").read()
items = []
for a, b in re.findall(r'new ItemDef\(0x([0-9A-Fa-f]+)u, "((?:[^"\\]|\\.)*)"\)', d):
    name = b.replace('\\"', '"').replace('\\\\', '\\')
    items.append((int(a, 16), name))

# NAME column strings from item.bin, in row order
b = open(RES + r"\gamefiles\item.bin", "rb").read()[0xE90:]
names = []
cur = bytearray()
for c in b:
    if c == 0:
        names.append(cur.decode("ascii", "replace"))
        cur = bytearray()
        if len(names) >= 900:
            break
    else:
        cur.append(c)

h = json.load(open(RES + r"\zh_hant_items.json", encoding="utf-8"))
s = json.load(open(RES + r"\zh_hans_items.json", encoding="utf-8"))
he, se = {}, {}
for fn, dst in [(RES + r"\zh_hant.json", he), (RES + r"\zh_hans.json", se)]:
    d2 = json.load(open(fn, encoding="utf-8"))
    for ns, key, text in d2:
        if ns.startswith("item_explanation"):
            nm = key.split("/")[-1]
            m = re.search(r"[「“](.+?)[」”]", text)
            if m:
                dst.setdefault(nm, m.group(1))

def clean(x):
    return x.replace("\u3000", " ").strip()

rows = []
for iid, label in items:
    internal = names[iid] if iid < len(names) else ""
    k = "item/name/" + internal
    hv = h.get(k) or he.get(internal)
    sv = s.get(k) or se.get(internal)
    if hv:
        hv = clean(hv)
    if sv:
        sv = clean(sv)
    if not hv and sv:
        hv = clean(s2tw.convert(sv))
    if not sv and hv:
        sv = clean(t2s.convert(hv))
    if not hv:
        hv = label
    if not sv:
        sv = t2s.convert(hv)
    rows.append({"id": iid, "internal": internal, "label": label, "hant": hv, "hans": sv})

json.dump(rows, io.open(RES + r"\items_bilingual.json", "w", encoding="utf-8"),
          ensure_ascii=False, indent=1)

with io.open(RES + r"\items_bilingual.tsv", "w", encoding="utf-8") as f:
    f.write("id\tinternal\tct_label\thant\thans\n")
    for r in rows:
        f.write("%d\t%s\t%s\t%s\t%s\n" % (r["id"], r["internal"], r["label"], r["hant"], r["hans"]))

# members and skills: convert CT Traditional to Simplified
members = []
for a, n, c in re.findall(r'new MemberDef\(0x([0-9A-Fa-f]+)u, "((?:[^"\\]|\\.)*)", "((?:[^"\\]|\\.)*)"\)', d):
    n = n.replace('\\"', '"').replace('\\\\', '\\')
    c = c.replace('\\"', '"').replace('\\\\', '\\')
    members.append({"id": int(a, 16), "name_hant": n, "name_hans": t2s.convert(n),
                    "cat_hant": c, "cat_hans": t2s.convert(c)})
json.dump(members, io.open(RES + r"\members_bilingual.json", "w", encoding="utf-8"),
          ensure_ascii=False, indent=1)

skills = {}
for idx, name in re.findall(r'Skills\[0x([0-9A-Fa-f]+)\] = "((?:[^"\\]|\\.)*)";', d):
    name = name.replace('\\"', '"').replace('\\\\', '\\')
    skills[int(idx, 16)] = name
skill_rows = []
for i in range(0x44):
    hant = skills.get(i, "")
    if i == 0:
        hant = "(無)"
    hans = t2s.convert(hant)
    skill_rows.append({"id": i, "hant": hant, "hans": hans})
json.dump(skill_rows, io.open(RES + r"\skills_bilingual.json", "w", encoding="utf-8"),
          ensure_ascii=False, indent=1)

print("items", len(rows), "members", len(members), "skills", len(skill_rows))
print("sample:", rows[2], rows[15], rows[16])
