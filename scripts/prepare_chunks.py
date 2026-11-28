"""Prepares prioritized, deduplicated translation chunks from ham_metinler/dump_banks_en.tsv."""
import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
DUMP = ROOT / "ham_metinler" / "dump_banks_en.tsv"
CHUNKS_DIR = ROOT / "ham_metinler" / "chunks"
INDEX_FILE = ROOT / "ham_metinler" / "hash_index.json"

TAG_RE = re.compile(r"~[^~]{1,48}~")


def strip_tags(s: str) -> str:
    return TAG_RE.sub("", s)


def priority_of(s: str) -> tuple[int, int, str]:
    clean = strip_tags(s).strip()
    words = len(clean.split())
    has_input = "~INPUT_" in s or "~BLIP_" in s
    # Tier 0: Controls/HUD prompts & core short UI labels
    if has_input and len(s) <= 220:
        return (0, len(s), s)
    if words <= 4 and len(s) <= 45:
        return (1, len(s), s)
    # Tier 2: Gameplay tips, mission objectives, short phone messages & descriptions
    if len(s) <= 220:
        return (2, len(s), s)
    # Tier 3: Long lore, news articles, websites, multi-paragraph texts
    return (3, len(s), s)


def main() -> None:
    lines = DUMP.read_text(encoding="utf-8").splitlines()
    unique_map: dict[str, list[str]] = {}
    for line in lines:
        parts = line.split("\t")
        if len(parts) < 2:
            continue
        h, en = parts[0].strip(), parts[1]
        if not h or not en:
            continue
        unique_map.setdefault(en, []).append(h)

    items = []
    skipped = 0
    for en, hashes in unique_map.items():
        clean = strip_tags(en).strip()
        if not any(c.isalpha() for c in clean) or len(clean) <= 1:
            skipped += 1
            continue
        items.append((en, hashes))

    items.sort(key=lambda pair: priority_of(pair[0]))

    CHUNKS_DIR.mkdir(parents=True, exist_ok=True)
    for old in CHUNKS_DIR.glob("chunk_*.json"):
        old.unlink()

    MAX_CHARS = 9500
    MAX_ITEMS = 140

    hash_index: dict[str, list[str]] = {}
    chunks: list[list[dict]] = []
    cur: list[dict] = []
    cur_chars = 0

    for uid, (en, hashes) in enumerate(items):
        tier = priority_of(en)[0]
        hash_index[str(uid)] = hashes
        entry = {"id": uid, "tier": tier, "en": en}
        entry_len = len(en) + 16
        if cur and (cur_chars + entry_len > MAX_CHARS or len(cur) >= MAX_ITEMS):
            chunks.append(cur)
            cur = []
            cur_chars = 0
        cur.append(entry)
        cur_chars += entry_len
    if cur:
        chunks.append(cur)

    for idx, ch in enumerate(chunks):
        (CHUNKS_DIR / f"chunk_{idx:04d}.json").write_text(
            json.dumps(ch, ensure_ascii=False, indent=1),
            encoding="utf-8",
        )

    INDEX_FILE.write_text(json.dumps(hash_index, ensure_ascii=False), encoding="utf-8")
    tier_counts = [0, 0, 0, 0]
    for en, _ in items:
        tier_counts[priority_of(en)[0]] += 1
    print(
        f"Prepared {len(chunks)} chunks for {len(items)} unique strings "
        f"(covering {sum(len(v) for v in hash_index.values())} hashes; skipped {skipped} non-alpha)."
    )
    print(f"Tier breakdown: T0(prompts)={tier_counts[0]}, T1(UI/short)={tier_counts[1]}, T2(gameplay/msg)={tier_counts[2]}, T3(articles/long)={tier_counts[3]}")


if __name__ == "__main__":
    main()
