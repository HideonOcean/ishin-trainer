# -*- coding: utf-8 -*-
import re, io, json

d = io.open(r"D:\Codes\ishin_trainer\src\Data.cs", encoding="utf-8-sig").read()
pat = r'new ItemDef\(0x([0-9A-Fa-f]+)u, "((?:[^"\\]|\\.)*)"\)'
items = []
for a, b in re.findall(pat, d):
    name = b.replace('\\"', '"').replace('\\\\', '\\')
    items.append((int(a, 16), name))

h = json.load(open(r"D:\Codes\ishin_trainer\research\zh_hant_items.json", encoding="utf-8"))
s = json.load(open(r"D:\Codes\ishin_trainer\research\zh_hans_items.json", encoding="utf-8"))

def norm(x):
    x = re.sub(r'[\s\u3000·・:：,，.。()（）\[\]「」『』【】]', '', x)
    return x.lower()

h_by = {}
for k, v in h.items():
    h_by.setdefault(norm(v), []).append((k, v))

exact = fuzzy = 0
miss = []
out = []
for iid, name in items:
    n = norm(name)
    cand = h_by.get(n)
    if cand:
        k, v = cand[0]
        exact += 1
        out.append((iid, name, k, s.get(k, ""), "exact"))
        continue
    cands = [(k, v) for k, v in h.items() if n and (n in norm(v) or norm(v) in n)]
    if cands:
        k, v = cands[0]
        fuzzy += 1
        out.append((iid, name, k, s.get(k, ""), "fuzzy=" + v))
    else:
        miss.append((iid, name))

print("items", len(items), "exact", exact, "fuzzy", fuzzy, "miss", len(miss))
with io.open(r"D:\Codes\ishin_trainer\research\item_match.txt", "w", encoding="utf-8") as f:
    for i, n, k, hn, tag in out:
        f.write("%d\t%s\t%s\t%s\t%s\n" % (i, n, k, hn, tag))
    f.write("\nMISS:\n")
    for i, n in miss:
        f.write("%d\t%s\n" % (i, n))
