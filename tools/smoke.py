"""Black-box tests for the packaged CLI. Only disposable homes are written."""
from pathlib import Path
import json
import plistlib
import re
import subprocess
import sys
import tempfile
import tomllib
from xml.etree import ElementTree

exe = Path(sys.argv[1]).resolve()
root = Path(__file__).resolve().parents[1]
palettes = json.loads((root / "themes/palettes.json").read_bytes())


def run(*args, stdin="", fail=False):
    proc = subprocess.run([exe, *args], input=stdin, capture_output=True, encoding="utf8")
    assert (proc.returncode != 0) == fail, (args, proc.stdout, proc.stderr)
    return proc.stdout + proc.stderr


def check_exports(out):
    run("export", out)
    run("export", out, fail=True)
    for name, p in palettes.items():
        d = out / name
        assert len(list(d.iterdir())) == 11
        wt = json.loads((d / "windows-terminal.json").read_bytes())
        vs = json.loads((d / "vscode.json").read_bytes())["workbench.colorCustomizations"]
        wez = tomllib.loads((d / "wezterm.toml").read_text())
        ala = tomllib.loads((d / "alacritty.toml").read_text())["colors"]
        it = plistlib.loads((d / "Moonlit.itermcolors").read_bytes())
        mac = plistlib.loads((d / "Moonlit.terminal").read_bytes())
        jb = ElementTree.parse(d / "Moonlit.icls")
        assert wt["background"] == vs["terminal.background"] == p["background"]
        assert wez["colors"]["ansi"] + wez["colors"]["brights"] == p["ansi"]
        assert list(ala["normal"].values()) + list(ala["bright"].values()) == p["ansi"]
        assert len([k for k in mac if k.startswith("ANSI")]) == 16
        assert len(jb.findall("./attributes/option")) == 19
        for i, color in enumerate(p["ansi"]):
            key = ["black","red","green","yellow","blue","magenta","cyan","white"][i%8]
            if i >= 8:
                key = "bright"+key.title()
            cap = key[0].upper()+key[1:]
            assert wt[key] == vs["terminal.ansi"+cap] == color
            archive = plistlib.loads(mac[f"ANSI{cap}Color"])
            values = archive["$objects"][1]["NSRGB"].rstrip(b"\0").split()
            assert bytes(round(float(v)*255) for v in values) == bytes.fromhex(color[1:])
            assert bytes(round(it[f"Ansi {i} Color"][f"{x} Component"]*255) for x in ("Red","Green","Blue")) == bytes.fromhex(color[1:])
            assert f"color{i} {color}" in (d / "kitty.conf").read_text()
            assert f"palette = {i}={color}" in (d / "ghostty.conf").read_text()
            assert color in (d / "warp.yaml").read_text()
        prompt=tomllib.loads((d/"starship.toml").read_text(encoding="utf8"))
        assert prompt["custom"]["moonlit"]["disabled"]
        assert prompt["custom"]["moonlit"]["shell"][-1]==name


def lifecycle(home):
    def cli(*args, **kw):
        return run(*args, "--home", home, **kw)

    cfg=home/".config"
    cfg.mkdir(parents=True)
    star=cfg/"starship.toml"
    star.write_bytes(b"# original\r\n")
    bash=home/".bashrc"
    bash.write_bytes(b'export EXAMPLE=ok\n')
    wt=home/"settings.json"
    wt.write_bytes(b'\xef\xbb\xbf{\n// keep this\n"profiles":{"list":[{"colorScheme":"User"}]}, "schemes":[{"name":"User"}],\n}')
    initial={f:f.read_bytes() for f in [star,bash,wt]}
    cmd=["install","--shell","pwsh,bash,zsh,fish","--terminal","wt","--settings",wt,"--highlight"]
    cli(*cmd,"--dry-run")
    assert not (cfg/"moonlit").exists()
    cli(*cmd,stdin="n\n")
    assert all(f.read_bytes()==b for f,b in initial.items())
    cli(*cmd,"--yes")
    assert bash.read_text().count("starship init bash")==1
    assert "Already up to date" in cli(*cmd,"--yes")
    assert "Already up to date" in cli("update","--yes")
    assert "Moonlit Night" in cli("config")
    cli("install","--shell","bash","--terminal","kitty","--yes")
    cli("restore","--yes")
    kitty=cfg/"moonlit/active/kitty.conf"
    assert not kitty.exists()
    kitty.write_text("user-owned")
    assert "Already up to date" in cli("update","--yes")
    for theme in ("midnight","dawn"):
        cli("theme",theme,"--yes")
        text=wt.read_text(encoding="utf8")
        assert text.startswith("\ufeff") and "// keep this" in text and '"User"' in text
        assert text.count("Moonlit "+theme.title())==2
        assert palettes[theme]["background"] in text
        for f in (star,cfg/"moonlit/medium.toml",cfg/"moonlit/compact.toml"):
            prompt=tomllib.loads(f.read_text(encoding="utf8"))
            m=prompt["custom"]["moonlit"]
            assert not m["disabled"] and m["shell"][-1]==theme
            assert Path(m["shell"][0]).samefile(exe)
            assert ("$fill" in prompt["format"]) == (f.name!="compact.toml")
            assert ("$time" in prompt["format"]) == (f==star)
            assert ("Node $" in prompt["nodejs"]["format"]) == (f!=cfg/"moonlit/medium.toml")
    cli("restore","--yes")
    assert "Moonlit Midnight" in cli("config")
    cli("config","projects","off","--yes")
    assert tomllib.loads(star.read_text(encoding="utf8"))["custom"]["moonlit"]["disabled"]
    cli("config","adaptive","off","--yes")
    assert not (cfg/"moonlit/compact.toml").exists()
    assert "width.sh" not in bash.read_text()
    saved=bash.read_bytes()
    bash.write_bytes(saved+b"# later")
    before=star.read_bytes()
    assert "changed outside" in cli("theme","night","--yes",fail=True)
    assert star.read_bytes()==before and bash.read_bytes().endswith(b"# later")
    bash.write_bytes(saved)
    cli("uninstall","--yes")
    assert all(f.read_bytes()==b for f,b in initial.items())
    assert not (home/".zshrc").exists() and not (cfg/"fish/config.fish").exists()
    assert not (cfg/"moonlit/v4/state.json").exists()
    vs=home/"vs.json"
    vs.write_text('{"workbench.colorCustomizations":{"editor.background":"#123456"}, // kept\n}')
    cli("install","--settings",vs,"--terminal","vscode","--yes")
    assert "editor.background" in vs.read_text() and "// kept" in vs.read_text() and "terminal.ansiBrightBlue" in vs.read_text()
    cli("restore","--yes")
    assert "terminal.ansiBrightBlue" not in vs.read_text()
    assert star.read_bytes()==initial[star]
    vs.write_text('{"workbench.colorCustomizations":[]}')
    cli("install","--settings",vs,"--terminal","vscode","--yes",fail=True)
    assert star.read_bytes()==initial[star]
    cli("install","--interactive",stdin="night\nbash\nkitty\n\n\nn\ny\n")
    assert "color15 " in (cfg/"moonlit/active/kitty.conf").read_text()
    cli("uninstall","--yes")
    assert bash.read_bytes()==initial[bash]


def upgrade(home):
    """Adopt the documented v3 hooks once; preserve rules and original bytes."""
    cfg = home / ".config/moonlit"
    cfg.mkdir(parents=True)
    profile = home / "profile.ps1"
    bash = home / ".bashrc"
    rules = cfg / "rules.toml"
    originals = {
        profile: b'Invoke-Expression (&starship init powershell)\r\n. "$HOME/.config/moonlit/width.ps1"\r\n',
        bash: b'eval "$(starship init bash)"\n. "$HOME/.config/moonlit/width.sh"\n',
        rules: b'# user rules\n',
        cfg / 'medium.toml': b'# previous layout\n',
    }
    for path, data in originals.items():
        path.write_bytes(data)
    for shell, path in [('pwsh', profile), ('bash', bash)]:
        run('install', '--shell', shell, '--profile', path, '--home', home, '--highlight', '--yes')
        assert path.read_bytes().count(b'starship init') == path.read_bytes().count(b'moonlit/width.') == 1
        run('config', 'adaptive', 'off', '--home', home, '--yes')
        assert b'moonlit/width.' not in path.read_bytes()
        run('restore', '--home', home, '--yes')
        assert path.read_bytes().count(b'moonlit/width.') == 1
        run('uninstall', '--home', home, '--yes')
        assert all(p.read_bytes() == data for p, data in originals.items())


with tempfile.TemporaryDirectory(prefix="moonlit smoke ") as tmp:
    output=Path(tmp)
    check_exports(output/"bundle")
    lifecycle(output/"isolated")
    upgrade(output/"upgrade")
    preview=run("preview","--color")
    for name in palettes:
        assert "Moonlit "+name.title() in preview
    lengths=[len(re.sub(r"\x1b\[[\d;]*m","",line)) for line in preview.splitlines() if "\x1b" in line]
    assert len(lengths)==9 and len(set(lengths))==1, lengths
print("All 30 imports, three layouts, wizard, conflict handling, restore and uninstall passed.")
