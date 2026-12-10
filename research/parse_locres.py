# -*- coding: utf-8 -*-
import struct, json, io, sys

def read_fstring(f):
    b = f.read(4)
    if len(b) < 4:
        raise EOFError
    n = struct.unpack('<i', b)[0]
    if n == 0:
        return ""
    if n > 0:
        d = f.read(n)
        return d[:-1].decode('latin-1')
    else:
        d = f.read((-n) * 2)
        return d[:-2].decode('utf-16-le', errors='replace')

def parse(path):
    f = open(path, 'rb')
    magic = f.read(16)
    ver = f.read(1)[0]
    strings = []
    if ver >= 1:
        off = struct.unpack('<q', f.read(8))[0]
        cur = f.tell()
        if off != -1:
            f.seek(off)
            count = struct.unpack('<I', f.read(4))[0]
            for _ in range(count):
                s = read_fstring(f)
                ref = struct.unpack('<i', f.read(4))[0]
                strings.append(s)
            f.seek(cur)
    if ver >= 2:
        f.read(4)  # entry count
    ns_count = struct.unpack('<I', f.read(4))[0]
    entries = []
    for _ in range(ns_count):
        if ver >= 2:
            f.read(4)
        ns = read_fstring(f)
        key_count = struct.unpack('<I', f.read(4))[0]
        for _ in range(key_count):
            if ver >= 2:
                f.read(4)
            key = read_fstring(f)
            src = struct.unpack('<I', f.read(4))[0]
            idx = struct.unpack('<i', f.read(4))[0]
            text = strings[idx] if (ver >= 1 and 0 <= idx < len(strings)) else ""
            entries.append((ns, key, text))
    return ver, entries, strings

if __name__ == '__main__':
    for path, out in [(r'locres/Game-zh-Hant.locres', 'zh_hant.json'), (r'locres/Game-zh-Hans.locres', 'zh_hans.json')]:
        ver, entries, strings = parse(path)
        print(path, 'ver', ver, 'namespaces/keys', len(entries), 'strings', len(strings))
        io.open(out, 'w', encoding='utf-8').write(json.dumps(entries, ensure_ascii=False))
        # sample search
        for ns, key, text in entries:
            if text in ('活力丹', '活力丹高級'):
                print('FOUND', ns, key, repr(text))
