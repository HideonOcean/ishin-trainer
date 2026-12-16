# -*- coding: utf-8 -*-
"""Maintain the language-slot databases.

Canonical registry: Language/UI.db::ui_ids(id, key, en)
  - id is a stable ui_XXXX identifier used directly by the Rust source.
  - key is the simplified Chinese source text (reference only).
  - en is the English default.

Each Language/<code>.db holds:
  meta(key,value)                  code / name / order / schema_version
  ui_text(id, text)                localized UI text keyed by ui_id
  ui_strings(key, text)            legacy compatibility
  item_<category>(id, text)        per-category item names
  item_all                         union view of all categories

Translation text is preserved from the existing language DBs. Missing IDs are
filled with the English default (en DB) or the Chinese key (other languages).
"""
import json
import os
import sqlite3

ROOT = r"D:\Codes\ishin_trainer"
LANG_DIR = os.path.join(ROOT, "dist_rust", "Language")
UI_DB = os.path.join(LANG_DIR, "UI.db")

# Seed keys used when creating a fresh UI.db. Existing IDs are never renumbered.
SEED = {
    "如龙维新！极 修改器": "Like a Dragon: Ishin! Trainer",
    "金钱": "Money", "德": "Virtue", "木牌": "Wood tag",
    "将棋点数": "Shogi pts", "斗玉": "Fighting orb", "抽奖券": "Lottery ticket",
    "热血值": "Heat", "热血值（MAX）": "Heat (MAX)",
    "体力": "HP", "体力（MAX）": "HP (MAX)",
    "持有物品": "Held items", "仓库": "Storage", "农作物": "Crops",
    "鱼类": "Fish", "装备材料": "Materials",
    "一刀": "Swordsman", "短枪": "Gunman", "乱舞": "Wild Dancer",
    "格斗": "Brawler", "修炼": "Training",
    "未附加": "Not attached", "无": "None", "(未知)": "(unknown)",
    "(空)": "(empty)", "确定": "OK", "取消": "Cancel", "删除": "Delete",
    "刷新数据": "Refresh", "保存修改 ({})": "Save ({})",
    "金卡": "Gold card", "紫卡": "Purple card", "师傅": "Master",
    "「{}」中检测到 {} 个分类不符的条目。": "\"{}\" contains {} entries from other categories.",
    "特殊弹：等级固定为粗钝，无印槽位，数量可为 0。": "Special ammo: level is fixed to Blunt, no seal slots, quantity may be 0.",
    "（已存在）": "(exists)",
    "搜索队士：": "Search crew:",
    "已发现": "Discovered",
    "未发现": "Undiscovered",
    "该物品已在第 {} 格存在，不能重复添加。": "This item already exists in slot {}; duplicates are not allowed.",
}
LANG_META = {
    "zh-Hans": ("简体", 1),
    "zh-Hant": ("繁體", 2),
    "en": ("English", 3),
    "ja": ("日本語", 4),
}
CAT_SLUGS = ["consumable", "crop", "fish", "katana", "special", "gun",
             "gauntlet", "chest", "head", "ammo", "tool", "order",
             "material", "other"]

CATEGORIES = json.load(open(
    os.path.join(ROOT, "research", "item_categories.json"), encoding="utf-8"))

# ---- UI ID registry ----
registry = {}
if os.path.exists(UI_DB):
    c = sqlite3.connect(UI_DB)
    try:
        registry = {key: uid for uid, key in c.execute("SELECT id, key FROM ui_ids")}
    except sqlite3.Error:
        registry = {}
    c.close()

for key in SEED:
    registry.setdefault(key, None)

import re
used_ids = {v for v in registry.values() if v}


def slug(s):
    s = re.sub(r"\{\}", " ", s.lower())
    s = re.sub(r"[^a-z0-9]+", "-", s).strip("-")
    return s or "msg"


for key in sorted(registry):
    if registry[key] is None:
        base = "ui.msg." + slug(SEED.get(key, key))
        nid = base
        n = 2
        while nid in used_ids:
            nid = base + "-" + str(n)
            n += 1
        registry[key] = nid
        used_ids.add(nid)

c = sqlite3.connect(UI_DB)
c.execute("CREATE TABLE IF NOT EXISTS ui_ids (id TEXT PRIMARY KEY, key TEXT UNIQUE NOT NULL, en TEXT NOT NULL)")
for key, uid in registry.items():
    c.execute(
        "INSERT OR IGNORE INTO ui_ids(id, key, en) VALUES (?, ?, ?)",
        (uid, key, SEED.get(key, key)),
    )
c.execute("CREATE TABLE IF NOT EXISTS item_catalog (id INTEGER PRIMARY KEY, kind INTEGER NOT NULL, category TEXT NOT NULL)")
c.execute("DELETE FROM item_catalog")
c.executemany(
    "INSERT INTO item_catalog(id, kind, category) VALUES (?, ?, ?)",
    [(r["id"], r["kind"], r["category"]) for r in CATEGORIES],
)
c.commit()
c.close()

ids = {}
c = sqlite3.connect(UI_DB)
for uid, key, en in c.execute("SELECT id, key, en FROM ui_ids"):
    ids[uid] = (key, en)
c.close()
print("ui_ids:", len(ids))

# ---- per-language text ----
for code in ("zh-Hans", "zh-Hant", "en", "ja"):
    path = os.path.join(LANG_DIR, code + ".db")
    conn = sqlite3.connect(path)
    conn.execute("CREATE TABLE IF NOT EXISTS ui_strings (key TEXT PRIMARY KEY, text TEXT NOT NULL)")
    conn.execute("CREATE TABLE IF NOT EXISTS ui_text (id TEXT PRIMARY KEY, text TEXT NOT NULL)")
    existing = dict(conn.execute("SELECT id, text FROM ui_text"))
    legacy = dict(conn.execute("SELECT key, text FROM ui_strings"))
    ui_rows = []
    legacy_rows = []
    for uid, (key, en) in ids.items():
        text = existing.get(uid)
        if text is None:
            text = legacy.get(key)
        if text is None:
            text = en if code == "en" else key
        ui_rows.append((uid, text))
        legacy_rows.append((key, text))
    conn.executemany("INSERT OR REPLACE INTO ui_text(id, text) VALUES (?, ?)", ui_rows)
    conn.executemany("INSERT OR REPLACE INTO ui_strings(key, text) VALUES (?, ?)", legacy_rows)

    conn.execute("CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL)")
    nm, order = LANG_META.get(code, (code, 99))
    for k, v in (("code", code), ("name", nm), ("order", str(order)),
                 ("schema_version", "2")):
        conn.execute("INSERT OR REPLACE INTO meta(key, value) VALUES (?, ?)", (k, v))

    names = {i: t for i, t in conn.execute("SELECT idx, text FROM item_names")}
    by_cat = {slug: [] for slug in CAT_SLUGS}
    for r in CATEGORIES:
        text = names.get(r["id"])
        if text:
            by_cat[r["category"]].append((r["id"], text))
    for slug in CAT_SLUGS:
        table = "item_" + slug
        conn.execute(
            "CREATE TABLE IF NOT EXISTS %s (id INTEGER PRIMARY KEY, text TEXT NOT NULL)" % table)
        conn.execute("DELETE FROM %s" % table)
        conn.executemany("INSERT INTO %s(id, text) VALUES (?, ?)" % table, by_cat[slug])

    conn.execute("DROP VIEW IF EXISTS item_all")
    conn.execute("CREATE VIEW item_all AS " + " UNION ALL ".join(
        "SELECT id, text, '%s' AS category FROM item_%s" % (slug, slug)
        for slug in CAT_SLUGS))
    conn.commit()
    n = conn.execute("SELECT COUNT(*) FROM ui_text").fetchone()[0]
    conn.close()
    print(code, "ui_text:", n)
