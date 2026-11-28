"""Merges translated chunks into categorized 2-column tr_yama/*.tsv files (for GitHub/release)
and a full 3-column ham_metinler/bilingual_full.tsv reference (local .gitignored),
then copies the release TSVs into the local GTA6/tr_yama folder."""
import argparse
import json
import pathlib
import re
from collections import Counter

ROOT = pathlib.Path(__file__).resolve().parent.parent
CHUNKS_DIR = ROOT / "ham_metinler" / "chunks"
TRANS_DIR = ROOT / "ham_metinler" / "translated"
INDEX_FILE = ROOT / "ham_metinler" / "hash_index.json"
TR_DIR = ROOT / "tr_yama"

TAG_RE = re.compile(r"~[^~]{1,160}~")


def escape_tsv(s: str) -> str:
    return s.replace("\\", "\\\\").replace("\t", "\\t").replace("\r", "").replace("\n", "\\n")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--game-tr-dir", type=pathlib.Path, default=None, help="Optional GTA6/tr_yama path to sync into")
    args = parser.parse_args()
    game_tr_dir = args.game_tr_dir

    hash_index: dict[str, list[str]] = json.loads(INDEX_FILE.read_text(encoding="utf-8"))
    orig_by_id: dict[int, tuple[int, str]] = {}
    for p in sorted(CHUNKS_DIR.glob("chunk_*.json")):
        for item in json.loads(p.read_text(encoding="utf-8")):
            orig_by_id[item["id"]] = (item["tier"], item["en"])

    tr_by_id: dict[int, str] = {}
    chunks_done = 0
    for p in sorted(TRANS_DIR.glob("chunk_*.json")):
        chunks_done += 1
        data = json.loads(p.read_text(encoding="utf-8"))
        for item in data:
            uid = int(item["id"])
            tr = str(item["tr"]).strip()
            if tr:
                tr_by_id[uid] = tr

    buckets: dict[str, list[str]] = {
        "01_ui_prompts.tsv": [
            "# GTA VI Türkçe Yama — Menü, HUD, Kontroller ve Sistem Metinleri (v1.0.2.1)",
            "# Format: HASH_HEX <TAB> TÜRKÇE",
            "",
        ],
        "02_gameplay_messages.tsv": [
            "# GTA VI Türkçe Yama — Oynanış, Görev Özetleri, İpuçları ve Mesajlar (v1.0.2.1)",
            "# Format: HASH_HEX <TAB> TÜRKÇE",
            "",
        ],
        "03_world_articles.tsv": [
            "# GTA VI Türkçe Yama — Haberler, İnternet Siteleri, Broşürler ve Uzun Metinler (v1.0.2.1)",
            "# Format: HASH_HEX <TAB> TÜRKÇE",
            "",
        ],
    }
    bilingual_lines = [
        "# GTA VI Türkçe Yama — Tam İki Dilli Referans (Yerel Düzenleme Dosyası)",
        "# Format: HASH_HEX <TAB> İNGİLİZCE <TAB> TÜRKÇE",
        "",
    ]

    total_hashes = 0
    tag_mismatch = 0
    for uid, tr in sorted(tr_by_id.items()):
        if uid not in orig_by_id:
            continue
        tier, en = orig_by_id[uid]
        if Counter(TAG_RE.findall(en)) != Counter(TAG_RE.findall(tr)):
            tag_mismatch += 1
        target = (
            "01_ui_prompts.tsv"
            if tier in (0, 1)
            else "02_gameplay_messages.tsv"
            if tier == 2
            else "03_world_articles.tsv"
        )
        en_esc = escape_tsv(en)
        tr_esc = escape_tsv(tr)
        for h in hash_index.get(str(uid), []):
            buckets[target].append(f"{h}\t{tr_esc}")
            bilingual_lines.append(f"{h}\t{en_esc}\t{tr_esc}")
            total_hashes += 1

    if game_tr_dir:
        game_tr_dir.mkdir(parents=True, exist_ok=True)
        old_game_ui = game_tr_dir / "ui.tsv"
        if old_game_ui.exists():
            old_game_ui.unlink()
    if (TR_DIR / "ui.tsv").exists():
        (TR_DIR / "ui.tsv").unlink()

    for fname, lines in buckets.items():
        content = "\n".join(lines) + "\n"
        (TR_DIR / fname).write_text(content, encoding="utf-8")
        if game_tr_dir:
            (game_tr_dir / fname).write_text(content, encoding="utf-8")

    (ROOT / "ham_metinler" / "bilingual_full.tsv").write_text(
        "\n".join(bilingual_lines) + "\n", encoding="utf-8"
    )

    print(
        f"Merged {chunks_done} chunks -> {len(tr_by_id)}/{len(orig_by_id)} unique strings "
        f"/ {total_hashes} hashes (tag mismatches: {tag_mismatch})."
    )
    for fname, lines in buckets.items():
        sz = (TR_DIR / fname).stat().st_size
        print(f"  {fname}: {len(lines) - 3} hashes ({sz:,} bytes)")


if __name__ == "__main__":
    main()
