"""Generate portable terminal imports with Python 3.11+. No installation side effects."""
import json
from pathlib import Path
import plistlib
import re
import sys
import tomllib
from xml.etree import ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
COLORS = "black red green yellow blue magenta cyan white".split()
NAMES = COLORS + ["bright" + x.title() for x in COLORS]
CHECK = "--check" in sys.argv


def write(path, text):
    path = ROOT / path
    if CHECK:
        if path.read_text(encoding="utf8") != text:
            raise SystemExit(f"Stale asset: {path}")
    else:
        path.parent.mkdir(exist_ok=True, parents=True)
        path.write_text(text, encoding="utf8", newline="\n")


def rgb(color):
    return [c / 255 for c in bytes.fromhex(color[1:])]


def archived(color):
    # Apple's Terminal stores each NSColor as a binary keyed archive inside the profile.
    components = " ".join(f"{v:.9f}" for v in rgb(color))
    return plistlib.dumps({
        "$archiver": "NSKeyedArchiver", "$version": 100000,
        "$top": {"root": plistlib.UID(1)},
        "$objects": ["$null",
                     {"$class": plistlib.UID(2), "NSColorSpace": 1,
                      "NSRGB": components.encode() + b"\0"},
                     {"$classname": "NSColor", "$classes": ["NSColor", "NSObject"]}]
    }, fmt=plistlib.FMT_BINARY)


def mac_profiles(title, p):
    keys = ["Background", "Foreground", "Cursor", "Selection"] + [f"Ansi {i}" for i in range(16)]
    values = [p[k] for k in ["background", "foreground", "cursor", "selection"]] + p["ansi"]
    iterm = {k + " Color": {"Color Space": "sRGB", "Alpha Component": 1.0,
                            **dict(zip(["Red Component", "Green Component", "Blue Component"], rgb(v)))}
             for k, v in zip(keys, values)}
    iterm["Cursor Text Color"] = iterm["Background Color"]
    iterm["Selected Text Color"] = iterm["Foreground Color"]
    iterm["Bold Color"] = iterm["Foreground Color"]
    keys = ["Background", "Text", "Cursor", "Selection"] + ["ANSI" + n[0].upper() + n[1:] for n in NAMES]
    profile = {k + "Color": archived(v) for k, v in zip(keys, values)}
    profile.update(name=title, type="Window Settings", ProfileCurrentVersion=2.07,
                   TextBoldColor=profile["TextColor"])
    return plistlib.dumps(iterm).decode(), plistlib.dumps(profile).decode()


def jetbrains(title, p, light):
    scheme = ET.Element("scheme", name=title, version="142", parent_scheme="Default" if light else "Darcula")
    colors = ET.SubElement(scheme, "colors")
    ET.SubElement(colors, "option", name="CONSOLE_BACKGROUND_KEY", value=p["background"][1:])
    attrs = ET.SubElement(scheme, "attributes")
    names = [s.upper() for s in COLORS]
    names = names[:-1] + ["GRAY", "DARKGRAY"] + [s+"_BRIGHT" for s in names[1:7]] + ["WHITE"]
    for key, color in zip(names + ["NORMAL", "ERROR", "USER_INPUT"], p["ansi"] + [p["foreground"], p["red"], p["foreground"]]):
        option = ET.SubElement(attrs, "option", name=f"CONSOLE_{key}_OUTPUT")
        if key == "USER_INPUT":
            option.set("name", "CONSOLE_USER_INPUT")
        ET.SubElement(ET.SubElement(option, "value"), "option", name="FOREGROUND", value=color[1:])
    ET.indent(scheme)
    return ET.tostring(scheme, encoding="unicode") + "\n"


def generate(key, data):
    title = "Moonlit " + key.title()
    folder = Path("terminals") / key
    ansi = data["ansi"]
    assert len(ansi) == 16
    p = {**data, **dict(zip(NAMES, ansi))}
    assert all(re.fullmatch("#[A-F0-9]{6}", v) for n, v in p.items() if n != "ansi")
    bg, fg, cur, sel = [p[k] for k in ("background","foreground","cursor","selection")]
    def dump(name, value):
        write(folder / name, json.dumps(value, indent=2) + "\n")

    template = (ROOT/"themes/prompt.toml.in").read_text(encoding="utf8")
    args = {**p, "id": key, "title": title}
    prompt = re.sub(r"@(\w+)@", lambda m: args[m[1]], template)
    tomllib.loads(prompt)
    write(folder/"starship.toml", prompt)
    if key == "night":
        write("starship.toml", prompt)

    dump("windows-terminal.json", dict(name=title, background=bg, foreground=fg,
        cursorColor=cur, selectionBackground=sel, **dict(zip(NAMES, ansi))))
    vs = {"terminal.background":bg, "terminal.foreground":fg, "terminalCursor.foreground":cur,
          "terminalCursor.background":bg, "terminal.selectionBackground":sel}
    vs.update({"terminal.ansi"+n[0].upper()+n[1:]:v for n,v in zip(NAMES,ansi)})
    dump("vscode.json", {"workbench.colorCustomizations":vs})
    iterm, profile = mac_profiles(title, p)
    write(folder/(title+".itermcolors"), iterm)
    write(folder/(title+".terminal"), profile)
    write(folder/(title+".icls"), jetbrains(title,p,key=="dawn"))
    write(folder/"kitty.conf", f"background {bg}\nforeground {fg}\ncursor {cur}\ncursor_text_color {bg}\nselection_background {sel}\nselection_foreground {fg}\n"+
          "".join(f"color{i} {v}\n" for i,v in enumerate(ansi)))
    write(folder/"ghostty.conf", f"background = {bg}\nforeground = {fg}\ncursor-color = {cur}\ncursor-text = {bg}\nselection-background = {sel}\nselection-foreground = {fg}\n"+
          "".join(f"palette = {i}={v}\n" for i,v in enumerate(ansi)))
    write(folder/"wezterm.toml", f"""[colors]
foreground = "{fg}"
background = "{bg}"
cursor_bg = "{cur}"
cursor_border = "{cur}"
cursor_fg = "{bg}"
selection_bg = "{sel}"
selection_fg = "{fg}"
ansi = {json.dumps(ansi[:8])}
brights = {json.dumps(ansi[8:])}

[metadata]
name = "{title}"
""")
    alacritty = f"""[colors.primary]
background = "{bg}"
foreground = "{fg}"
[colors.cursor]
text = "{bg}"
cursor = "{cur}"
[colors.selection]
text = "{fg}"
background = "{sel}"
"""
    warp = f'accent: "{cur}"\nbackground: "{bg}"\nforeground: "{fg}"\ndetails: {"lighter" if key=="dawn" else "darker"}\nterminal_colors:\n'
    for section, colors in [("normal",ansi[:8]), ("bright",ansi[8:])]:
        alacritty += f"[colors.{section}]\n"
        warp += f"  {section}:\n"
        for n,c in zip(COLORS,colors):
            alacritty += f'{n} = "{c}"\n'
            warp += f'    {n}: "{c}"\n'
    tomllib.loads(alacritty)
    write(folder/"alacritty.toml",alacritty)
    write(folder/"warp.yaml",warp)


if __name__ == "__main__":
    for name, values in json.loads((ROOT/"themes/palettes.json").read_text()).items():
        generate(name, values)
    print("Verified" if CHECK else "Generated", "three palettes and 30 terminal imports.")
