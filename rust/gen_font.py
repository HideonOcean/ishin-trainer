# -*- coding: utf-8 -*-
"""Subset Noto Sans SC to the characters used by the trainer UI and data."""
import io
import os
import re
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools import subset

ROOT = r"D:\Codes\ishin_trainer"
SRC_FONT = r"C:\Windows\Fonts\NotoSansSC-VF.ttf"
TMP = os.path.join(ROOT, "rust", "assets", "_static.ttf")
OUT = os.path.join(ROOT, "rust", "assets", "NotoSansSC-subset.ttf")

files = [
    os.path.join(ROOT, "tools", "Data.cs"),
    os.path.join(ROOT, "rust", "src", "main.rs"),
    os.path.join(ROOT, "rust", "src", "data.rs"),
    os.path.join(ROOT, "rust", "src", "app.rs"),
    os.path.join(ROOT, "rust", "src", "mem.rs"),
    os.path.join(ROOT, "rust", "src", "i18n.rs"),
]

chars = set(chr(c) for c in range(0x20, 0x7F))
for p in files:
    if not os.path.exists(p):
        continue
    s = io.open(p, encoding="utf-8", errors="ignore").read()
    chars.update(ch for ch in s if ord(ch) >= 0x80)
    # common punctuation used by the UI
chars.update("，。：；！？、（）「」『』【】《》…—－‧·／＼＋－＝％＃＆＊")

# 名称来自 Language/*.db，运行时才加载；必须把实际会显示的文本也纳入字体子集，
# 否则日文物品名里的假名可能显示成方框。
try:
    import sqlite3
    db_dir = os.path.join(ROOT, "dist_rust", "Language")
    for code in ("zh-Hans", "zh-Hant", "en", "ja"):
        db = os.path.join(db_dir, code + ".db")
        if not os.path.exists(db):
            continue
        conn = sqlite3.connect(db)
        for table in ("item_names", "items", "skills", "members", "weapons",
                      "quality", "seal_rank", "ui_text"):
            try:
                for row in conn.execute("SELECT * FROM " + table):
                    for v in row:
                        if isinstance(v, str):
                            chars.update(ch for ch in v if ord(ch) >= 0x80)
            except sqlite3.Error:
                pass
        conn.close()
except ImportError:
    pass

text = "".join(sorted(chars))
print("unique chars:", len(text))

font = TTFont(SRC_FONT)
if "fvar" in font:
    font = instantiateVariableFont(font, {"wght": 400})
font.save(TMP)

opts = subset.Options()
opts.layout_features = ["*"]
opts.name_IDs = ["*"]
opts.name_languages = ["*"]
opts.notdef_outline = True
opts.recommended_glyphs = True
opts.drop_tables += ["DSIG"]

sub = subset.load_font(TMP, opts)
ss = subset.Subsetter(options=opts)
ss.populate(text=text)
ss.subset(sub)
subset.save_font(sub, OUT, opts)
os.remove(TMP)
print("saved", OUT, os.path.getsize(OUT), "bytes")
