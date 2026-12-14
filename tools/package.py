"""Bundle a native release build with standalone themes and documentation."""
from pathlib import Path
import os
import sys
import tomllib
import zipfile

root = Path(__file__).resolve().parents[1]
platform, dest = sys.argv[1:]
version = tomllib.loads((root / "cli/Cargo.toml").read_text())["package"]["version"]
if os.environ.get("GITHUB_REF_TYPE") == "tag" and os.environ["GITHUB_REF_NAME"] != "v" + version:
    sys.exit("Tag must match the CLI version")
binary = root / "cli/target/release" / ("moonlit.exe" if os.name == "nt" else "moonlit")
out = Path(dest) / f"Moonlit-Studio-v{version}-{platform}.zip"
out.parent.mkdir(exist_ok=True, parents=True)
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as archive:
    archive.write(binary, binary.name)
    for path in ["LICENSE", "README.md", "VALIDATION.md", "cli/rules.example.toml",
                 "assets/v4.png", "starship.toml", "terminals", "adaptive"]:
        src = root / path
        for item in sorted(src.rglob("*")) if src.is_dir() else [src]:
            if item.is_file() and "__pycache__" not in item.parts:
                archive.write(item, item.relative_to(root))
print(out)
