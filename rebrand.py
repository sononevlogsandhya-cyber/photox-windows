"""Rebrands a checkout of storytold/photocraft as Photo X (Windows build).

usage: python rebrand.py <path-to-photocraft-checkout>
Expects logo.png next to this script.
"""
import base64
import io
import pathlib
import re
import shutil
import sys

from PIL import Image

root = pathlib.Path(sys.argv[1]).resolve()
here = pathlib.Path(__file__).resolve().parent

# 1. Visible name: "PhotoCraft" -> "Photo X" in Rust and Cargo text, but not in paths,
#    ".app" / ".exe" names or identifiers (PhotoCraftSomething).
pat = re.compile(r"(?<![/\\])PhotoCraft(?![A-Za-z]|\.(?:app|exe)|[/\\])")
changed = 0
for sub in ("apps", "crates", "xtask"):
    for p in (root / sub).rglob("*"):
        if p.suffix not in (".rs", ".toml") or not p.is_file() or "target" in p.parts:
            continue
        try:
            s = p.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        n = pat.sub("Photo X", s)
        if n != s:
            p.write_text(n, encoding="utf-8", newline="")
            changed += 1
print("text files changed:", changed)

# 2. About tab blurb: credits.
credits = root / "crates/ui-egui/src/dialogs/credits.rs"
s = credits.read_text(encoding="utf-8")
old = "Photo X \u2014 an open-source, native image editor written in Rust."
new = ("Photo X \u2014 Create. Edit. Inspire. \u00a9 2026 Photo X. Developed by KS Technologies.")
assert old in s, "about blurb not found"
credits.write_text(s.replace(old, new), encoding="utf-8", newline="")

# 3. This fork must not phone home to the original project's releases.
prefs = root / "crates/engine-core/src/prefs.rs"
s = prefs.read_text(encoding="utf-8")
assert "automatically_check_updates: true," in s
prefs.write_text(s.replace("automatically_check_updates: true,", "automatically_check_updates: false,"),
                 encoding="utf-8", newline="")

# 4. Icons from logo.png.
logo = Image.open(here / "logo.png").convert("RGBA")
icons = root / "assets/app-icon"
for n in (16, 24, 32, 48, 64, 128, 256, 512):
    logo.resize((n, n), Image.LANCZOS).save(icons / f"hicolor/{n}x{n}/apps/ai.storyteller.photocraft.png")
logo.save(icons / "photocraft-1024.png")
logo.save(icons / "photocraft-nightly-1024.png")
logo.resize((512, 512), Image.LANCZOS).save(icons / "photocraft-nightly.png")
sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
for name in ("photocraft.ico", "photocraft-nightly.ico"):
    logo.save(icons / name, format="ICO", sizes=sizes)
buf = io.BytesIO()
logo.resize((512, 512), Image.LANCZOS).save(buf, "PNG")
svg = ('<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
       'width="512" height="512" viewBox="0 0 512 512"><image width="512" height="512" '
       'xlink:href="data:image/png;base64,' + base64.b64encode(buf.getvalue()).decode() + '"/></svg>')
for rel in ("photocraft.svg", "photocraft-small.svg", "hicolor/scalable/apps/ai.storyteller.photocraft.svg"):
    (icons / rel).write_text(svg, encoding="utf-8")

# 5. The ArtCraft marks may not ship in a modified version (docs/brand/LICENSE-brand.txt).
for p in (root / "docs/brand").glob("artcraft-*"):
    p.unlink()

# 6. Startup splash (splash.rs + card.jpg) hooked into the app's frame.
shutil.copy(here / "splash.rs", root / "crates/ui-egui/src/splash.rs")
(root / "assets/brand").mkdir(parents=True, exist_ok=True)
shutil.copy(here / "card.jpg", root / "assets/brand/photox-card.jpg")
lib = root / "crates/ui-egui/src/lib.rs"
s = lib.read_text(encoding="utf-8")
anchor = "mod brush_mode_menu;\n"
assert anchor in s, "lib.rs anchor not found"
lib.write_text(s.replace(anchor, '#[cfg(all(not(test), not(target_arch = "wasm32")))]\nmod splash;\n' + anchor, 1),
               encoding="utf-8", newline="")
app = root / "crates/ui-egui/src/app.rs"
s = app.read_text(encoding="utf-8")
hook = "        self.ui_frame(ui, frame);\n    }\n}\n\n/// The boxed app"
assert hook in s, "app.rs hook not found"
app.write_text(s.replace(hook, '        self.ui_frame(ui, frame);\n        #[cfg(all(not(test), not(target_arch = "wasm32")))]\n        crate::splash::show(ui.ctx());\n    }\n}\n\n/// The boxed app', 1),
               encoding="utf-8", newline="")

# 7. The task bar's one-click background remover is called "Remove X".
bar = root / "crates/ui-egui/src/tools/place_action_bar.rs"
s = bar.read_text(encoding="utf-8")
assert 'tl!("Remove background")' in s, "remove background button not found"
bar.write_text(s.replace('tl!("Remove background")', 'tl!("Remove X")'), encoding="utf-8", newline="")

# 8. No ArtCraft / PhotoCraft links or credits anywhere in the UI.
ui = root / "crates/ui-egui/src"

def edit(path, fn):
    t = path.read_text(encoding="utf-8")
    n = fn(t)
    assert n != t, f"nothing changed in {path.name}"
    path.write_text(n, encoding="utf-8", newline="")

# 8a. Home screen: no Learn, Website, Discord or GitHub links.
def start(t):
    t = t.replace("fn links() -> [StartLink; 2] {", "fn links() -> [StartLink; 1] {")
    t = re.sub(r'\n[^\n]*StartLink::url\(tl!\("Learn"\)[^\n]*', "", t, count=1)
    t, n = re.subn(r'fn footer_links\(\) -> \[StartLink; 3\] \{.*?\n\}\n', "fn footer_links() -> [StartLink; 0] {\n    []\n}\n", t, count=1, flags=re.S)
    assert n == 1, "footer_links not found"
    return t
edit(ui / "canvas/start_screen.rs", start)

# 8b. Help menu: no website, Discord, GitHub or issue-report entries.
def links(t):
    t, n = re.subn(r'pub const COMMANDS: &\[\(&str, &str\)\] =\s*&\[.*?\];', "pub const COMMANDS: &[(&str, &str)] = &[];", t, count=1, flags=re.S)
    assert n == 1, "links COMMANDS not found"
    return t
edit(ui / "links.rs", links)
def shell(t):
    for cid in ("help.discord", "help.website", "help.artcraftWebsite", "help.github", "help.reportIssue"):
        t, n = re.subn(r'\n\s*\("' + re.escape(cid) + r'",[^\n]*', "", t, count=1)
        assert n == 1, cid
    return t
edit(root / "crates/engine-core/src/shell_commands.rs", shell)

# 8c. About: no links, no Discord button, no contributor or model credits.
def about(t):
    t, n = re.subn(r'let mut links = vec!\[.*?\n    \}\n', "let links: Vec<AboutLink> = Vec::new();\n", t, count=1, flags=re.S)
    assert n == 1, "about links not found"
    t = re.sub(r'\n\s*\.community\(AboutLink::new\(tl!\("Join us on Discord"\)[^\n]*', "", t, count=1)
    t = t.replace('.built_with("egui \u00b7 wgpu \u00b7 photocraft-engine")', '.built_with("egui \u00b7 wgpu")')
    t = re.sub(r'CONTRIBUTORS(\s*)\.iter\(\)', r'CONTRIBUTORS\1.iter().take(0)', t, count=1)
    t = t.replace("MODELS.iter()", "MODELS.iter().take(0)", 1)
    t = t.replace("Credits::new(people, models, TOTAL_COMMITS)", "Credits::new(people, models, 0)", 1)
    return t
edit(ui / "dialogs/credits.rs", about)

# 8d. No ArtCraft name left in the update message.
edit(ui / "updates_ui.rs", lambda t: t.replace("Nightly updates are managed by ArtCraft Launcher", "Updates are not available in this build"))

print("rebrand done")
