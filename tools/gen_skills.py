# -*- coding: utf-8 -*-
"""Repair the `skills` table in each Language/*.db.

The original generator dropped the placeholder row at skill ID 0 and kept a
duplicate "Kiwami" entry at the end, so every skill name was off by one:
game ID 0x10 (闪射) was displayed as 0x11 (格斗).  Data.cs / data.rs already
use the correct 1-based IDs, so rebuild the table by shifting the old rows
+1, inserting the localized "(none)" row at 0, and dropping the duplicate.
"""
import os
import sqlite3

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LANG = os.path.join(ROOT, "dist_rust", "Language")

NONE = {
    "zh-Hans": "(无)",
    "zh-Hant": "(無)",
    "en": "(None)",
    "ja": "(無)",
}

for code, none in NONE.items():
    path = os.path.join(LANG, code + ".db")
    if not os.path.exists(path):
        continue
    conn = sqlite3.connect(path)
    rows = conn.execute("SELECT id, text FROM skills ORDER BY id").fetchall()
    assert len(rows) == 68, (code, len(rows))
    assert rows[0][0] == 0, (code, rows[0])
    if rows[0][1] == none:
        print(code, "already fixed")
        conn.close()
        continue
    # Old row 67 is a duplicate/garbage tail; drop it and shift 0..66 to 1..67.
    new = [(0, none)]
    new += [(i + 1, text) for i, text in rows if i <= 66]
    assert len(new) == 68 and new[-1][0] == 67
    conn.execute("DELETE FROM skills")
    conn.executemany("INSERT INTO skills(id, text) VALUES (?, ?)", new)
    conn.commit()
    print(code, "skills rebuilt:", conn.execute("SELECT COUNT(*) FROM skills").fetchone()[0],
          "| 0x10 =", conn.execute("SELECT text FROM skills WHERE id=16").fetchone()[0])
    conn.close()
