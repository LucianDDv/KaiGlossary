"""Build copyright-clean GitHub Open Edition standalone executable without touching personal assets.zip."""
from pathlib import Path
import gzip, json, os, re, shutil, subprocess, zipfile

ROOT = Path(__file__).resolve().parent
RUST = ROOT / "kai_rust"
MINGW_BIN = Path(r"C:\Users\Admin\.gemini\antigravity\brain\7e7365b6-fa7c-45a9-b8ab-fcb573e657dc\scratch\w64devkit\bin")
USERPROFILE = Path(os.environ.get("USERPROFILE", r"C:\Users\Admin"))
SELF_CONTAINED = USERPROFILE / r".rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\lib\self-contained"


def build_env():
    env = os.environ.copy()
    cargo_bin = str(USERPROFILE / ".cargo" / "bin")
    env["PATH"] = f"{cargo_bin};{MINGW_BIN};{env.get('PATH', '')}"
    env["LIBRARY_PATH"] = str(SELF_CONTAINED)
    return env


def clean_stages(raw_stages: list) -> list:
    """Keep factual game checklists (chapters, chests, enemies, fish, exchange, items, quest titles)
    while stripping copyrighted walkthrough prose (steps/choices) and scraped Neoseeker map images."""
    cleaned = []
    for st in raw_stages:
        s = dict(st)
        s["maps"] = []
        quests = []
        for q in s.get("quests", []):
            qc = dict(q)
            qc["steps"] = []
            qc["choices"] = []
            quests.append(qc)
        s["quests"] = quests
        cleaned.append(s)
    return cleaned


def clean_atlas(raw_atlas: dict) -> dict:
    """Keep official trophy names/descriptions/flags and in-game achievement record names
    while stripping Neoseeker guide tips and map pin coordinates."""
    trophies = []
    for t in raw_atlas.get("trophies", []):
        tc = dict(t)
        tc["tip"] = ""
        trophies.append(tc)
    return {
        "trophies": trophies,
        "pins": {},
        "records": raw_atlas.get("records", {}),
        "enemies": raw_atlas.get("enemies", {}),
        "hints": {},
    }


def build_open_assets(dest: Path):
    stages_src = ROOT / "glossary_stages.json"
    if not stages_src.is_file():
        stages_src = ROOT / "glossary_stages_open.json"
    stages = clean_stages(json.loads(stages_src.read_text("utf-8")))
    clean_stages_bytes = json.dumps(stages, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    (ROOT / "glossary_stages_open.json").write_bytes(clean_stages_bytes)

    atlas_src = ROOT / "atlas.json"
    if not atlas_src.is_file():
        atlas_src = ROOT / "atlas_open.json"
    atlas = clean_atlas(json.loads(atlas_src.read_text("utf-8")))
    clean_atlas_bytes = json.dumps(atlas, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    (ROOT / "atlas_open.json").write_bytes(clean_atlas_bytes)

    open_html = (ROOT / "KaiGlossary_Open.html").read_bytes()
    with zipfile.ZipFile(dest, "w", compression=zipfile.ZIP_STORED) as z:
        z.writestr("KaiGlossary.html.gz", gzip.compress(open_html, compresslevel=9, mtime=0))
        z.writestr("glossary_stages.json", clean_stages_bytes)
        z.writestr("atlas.json", clean_atlas_bytes)
        z.write(ROOT / "kai_save_db.json", "kai_save_db.json")
        z.write(ROOT / "hub.js", "hub.js")
        z.write(ROOT / "hub.css", "hub.css")
    print(f"[open-pack] {dest} ({dest.stat().st_size / 1024:.1f} KB, 0 copyrighted walkthrough assets)")


def main():
    m = re.search(r'^version\s*=\s*"(\d+\.\d+\.\d+)"', (RUST / "Cargo.toml").read_text("utf8"), re.MULTILINE)
    version = m.group(1)
    assets_zip = RUST / "assets.zip"
    backup_zip = RUST / "assets.personal.bak"

    if assets_zip.exists():
        shutil.copyfile(assets_zip, backup_zip)

    try:
        build_open_assets(assets_zip)
        env = build_env()
        arch = "x86_64-pc-windows-msvc"
        subprocess.run(["cargo", "test", "--offline", "--release", "--target", arch], cwd=RUST, env=env, check=True)
        subprocess.run(["cargo", "build", "--offline", "--release", "--target", arch], cwd=RUST, env=env, check=True)

        target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
        exe = RUST / target / arch / "release/kai_glossary.exe"
        dist = ROOT / "dist"
        dist.mkdir(exist_ok=True)
        output = dist / f"KaiGlossary_v{version}_GitHub_Standalone.exe"
        stage = output.with_suffix(".new")
        shutil.copyfile(exe, stage)
        stage.replace(output)

        if b"webview2loader.dll" in output.read_bytes().lower():
            raise RuntimeError("Unexpected dynamic WebView2 loader dependency")

        subprocess.run([str(output), "--self-test"], cwd=dist, timeout=40, check=True)
        print(f"[done] {output} ({output.stat().st_size / 1024 / 1024:.2f} MB)")
    finally:
        if backup_zip.exists():
            backup_zip.replace(assets_zip)
            print("[restore] Restored personal assets.zip")


if __name__ == "__main__":
    main()
