# -*- coding: utf-8 -*-
import struct, io, json, os, collections

RAW = r"D:\Codes\ishin_trainer\research\text\raw"
OUT = r"D:\Codes\ishin_trainer\docs\text"
os.makedirs(OUT, exist_ok=True)

def read_fstring(f):
    b = f.read(4)
    if len(b) < 4: raise EOFError
    n = struct.unpack('<i', b)[0]
    if n == 0: return ""
    if n > 0:
        return f.read(n)[:-1].decode('latin-1')
    return f.read((-n) * 2)[:-2].decode('utf-16-le', errors='replace')

def parse(path):
    f = open(path, 'rb')
    f.read(16)
    ver = f.read(1)[0]
    strings = []
    off = struct.unpack('<q', f.read(8))[0]
    cur = f.tell()
    if off != -1:
        f.seek(off)
        count = struct.unpack('<I', f.read(4))[0]
        for _ in range(count):
            s = read_fstring(f)
            f.read(4)
            strings.append(s)
        f.seek(cur)
    f.read(4)
    ns_count = struct.unpack('<I', f.read(4))[0]
    out = []
    for _ in range(ns_count):
        f.read(4)
        ns = read_fstring(f)
        kc = struct.unpack('<I', f.read(4))[0]
        for _ in range(kc):
            f.read(4)
            key = read_fstring(f)
            f.read(4)
            idx = struct.unpack('<i', f.read(4))[0]
            text = strings[idx] if 0 <= idx < len(strings) else ""
            out.append((ns, key, text))
    return ver, out

result = {}
for lang in ['zh-Hans', 'zh-Hant']:
    ver, entries = parse(os.path.join(RAW, f'Game-{lang}.locres'))
    result[lang] = entries
    print(lang, 'ver', ver, 'entries', len(entries))
    with io.open(os.path.join(OUT, f'{lang}_full.tsv'), 'w', encoding='utf-8') as f:
        f.write("namespace\tkey\ttext\n")
        for ns, key, text in entries:
            f.write("%s\t%s\t%s\n" % (ns, key, text.replace('\n', '\\n')))
    # namespace counts
    cnt = collections.Counter(ns for ns, _, _ in entries)
    with io.open(os.path.join(OUT, f'{lang}_namespaces.txt'), 'w', encoding='utf-8') as f:
        for ns, n in cnt.most_common():
            f.write("%d\t%s\n" % (n, ns))

# item-related: item_name, item_explanation, shop item? keep item_* namespaces
for lang in ['zh-Hans', 'zh-Hant']:
    entries = result[lang]
    with io.open(os.path.join(OUT, f'{lang}_items.txt'), 'w', encoding='utf-8') as f:
        for ns, key, text in entries:
            if ns.startswith('item'):
                f.write("[%s]\t%s\t%s\n" % (ns, key, text.replace('\n', '\\n')))

# equipment-related namespaces (discover by keyword)
kw = ['weapon', 'arms', 'equip', 'skill', 'seal', 'weapon_name', 'arms_name']
for lang in ['zh-Hans', 'zh-Hant']:
    with io.open(os.path.join(OUT, f'{lang}_equipment.txt'), 'w', encoding='utf-8') as f:
        for ns, key, text in result[lang]:
            k = (ns + '/' + key).lower()
            if any(w in k for w in kw):
                f.write("[%s]\t%s\t%s\n" % (ns, key, text.replace('\n', '\\n')))

print('done')
