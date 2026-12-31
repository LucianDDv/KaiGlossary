"""Build a standardized `guide_pack.zip` for KaiGlossary Open Edition.

Placing the resulting `guide_pack.zip` in `%LOCALAPPDATA%\\KaiGlossary\\guide_pack.zip`
(or beside `KaiGlossary_*_GitHub_Standalone.exe`) makes the Open Edition behave 1:1
with a full offline embedded build — including full HTML walkthrough, quest steps,
trophy tips, interactive map pins, and `glossary_assets/*` media.

Usage:
    python build_guide_pack.py --source . --output guide_pack.zip
    python build_guide_pack.py --source . --install
    python build_guide_pack.py --from-assets kai_rust/assets.zip --source . --output guide_pack.zip
"""
from __future__ import annotations

import argparse
import gzip
import json
import os
import zipfile
from pathlib import Path

REQUIRED_JSON = ("glossary_stages.json", "atlas.json")
OPTIONAL_ASSETS_DIR = "glossary_assets"


def collect_corpus(source_dir: Path) -> str:
    parts = []
    for name in ("KaiGlossary.html", "glossary_stages.json", "atlas.json"):
        p = source_dir / name
        if p.is_file():
            parts.append(p.read_text("utf-8", errors="ignore"))
    return "\n".join(parts)


def build_pack(source_dir: Path, output: Path, from_assets: Path | None = None, prune_unused: bool = True) -> None:
    html_path = source_dir / "KaiGlossary.html"
    if not html_path.is_file():
        raise FileNotFoundError(f"Missing {html_path} — place your local KaiGlossary.html in --source")
    for req in REQUIRED_JSON:
        if not (source_dir / req).is_file():
            raise FileNotFoundError(f"Missing {source_dir / req}")

    # Validate JSON structure before packing
    stages = json.loads((source_dir / "glossary_stages.json").read_text("utf-8"))
    if not isinstance(stages, list) or len(stages) != 21:
        raise ValueError(f"Expected 21 stages in glossary_stages.json, found {len(stages) if isinstance(stages, list) else type(stages)}")
    atlas = json.loads((source_dir / "atlas.json").read_text("utf-8"))
    if not isinstance(atlas, dict) or "trophies" not in atlas or "records" not in atlas:
        raise ValueError("atlas.json must be an object containing 'trophies' and 'records'")

    corpus = collect_corpus(source_dir) if prune_unused else ""
    tmp = output.with_suffix(".zip.tmp")
    output.parent.mkdir(parents=True, exist_ok=True)

    written_assets = 0
    pruned_assets = 0

    with zipfile.ZipFile(tmp, "w", compression=zipfile.ZIP_STORED) as z:
        # 1. Gzip-9 compressed HTML (matches AssetStore lookup for "KaiGlossary.html.gz")
        html_bytes = html_path.read_bytes()
        z.writestr("KaiGlossary.html.gz", gzip.compress(html_bytes, compresslevel=9, mtime=0))

        # 2. Full stages & atlas JSON overrides
        for name in REQUIRED_JSON:
            z.write(source_dir / name, name)

        # 3. Media assets (prefer pre-compressed --from-assets archive if provided, else local glossary_assets/)
        if from_assets and from_assets.is_file():
            with zipfile.ZipFile(from_assets, "r") as src_zip:
                for info in src_zip.infolist():
                    if info.is_dir() or not info.filename.startswith(f"{OPTIONAL_ASSETS_DIR}/"):
                        continue
                    fname = Path(info.filename).name
                    if prune_unused and fname not in corpus:
                        pruned_assets += 1
                        continue
                    z.writestr(info.filename, src_zip.read(info.filename))
                    written_assets += 1
        else:
            assets_dir = source_dir / OPTIONAL_ASSETS_DIR
            if assets_dir.is_dir():
                for p in sorted(assets_dir.rglob("*")):
                    if not p.is_file():
                        continue
                    rel = f"{OPTIONAL_ASSETS_DIR}/{p.relative_to(assets_dir).as_posix()}"
                    if prune_unused and p.name not in corpus:
                        pruned_assets += 1
                        continue
                    z.write(p, rel)
                    written_assets += 1

    # Integrity verification
    with zipfile.ZipFile(tmp, "r") as z:
        bad = z.testzip()
        if bad is not None:
            raise RuntimeError(f"Corrupted ZIP entry: {bad}")
        assert gzip.decompress(z.read("KaiGlossary.html.gz")) == html_bytes
        assert len(json.loads(z.read("glossary_stages.json"))) == 21
        assert len(json.loads(z.read("atlas.json")).get("trophies", [])) == 53

    tmp.replace(output)
    size_mb = output.stat().st_size / (1024 * 1024)
    print(f"[guide_pack] Created {output} ({size_mb:.2f} MB | {written_assets} assets packed, {pruned_assets} unreferenced pruned)")


def main() -> None:
    ap = argparse.ArgumentParser(description="Build a standardized guide_pack.zip for KaiGlossary Open Edition.")
    ap.add_argument("--source", type=Path, default=Path("."), help="Folder containing KaiGlossary.html, glossary_stages.json, atlas.json, and optional glossary_assets/")
    ap.add_argument("--from-assets", type=Path, default=None, help="Optional existing assets.zip to copy already-compressed glossary_assets/* from")
    ap.add_argument("--output", type=Path, default=Path("guide_pack.zip"), help="Output path for guide_pack.zip")
    ap.add_argument("--install", action="store_true", help="Write directly to %%LOCALAPPDATA%%\\KaiGlossary\\guide_pack.zip")
    ap.add_argument("--no-prune", action="store_true", help="Keep all files in glossary_assets/ even if unreferenced")
    args = ap.parse_args()

    out = args.output
    if args.install:
        local_app = Path(os.environ.get("LOCALAPPDATA", Path.home() / "AppData/Local"))
        out = local_app / "KaiGlossary" / "guide_pack.zip"

    build_pack(args.source.resolve(), out.resolve(), args.from_assets.resolve() if args.from_assets else None, prune_unused=not args.no_prune)


if __name__ == "__main__":
    main()
