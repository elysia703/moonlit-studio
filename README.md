# Moonlit Studio v3.3

A two-line [Starship](https://starship.rs/) prompt for PowerShell, Bash and Zsh.
The left side shows your shell, path and Git state. Language versions, elapsed
time and the clock align to the right. The input arrow turns coral on failure and green on success.

![SwiftUI, NestJS and a user-defined Studio UI badge](assets/v3.3.png)

Rendered from Starship at 92 columns with JetBrains Mono Nerd Font Mono.
The demo uses the optional [project badge](#7-optional-project-badge).
Studio UI is a [custom rule](#custom-rules), not a built-in framework.

## Features

- The original `╭─` / `╰─` layout, with no background color blocks.
- Language icons, names, and available toolchain versions.
- Multiple languages in the same directory, with conservative detection rules.
  **All matching languages can display; there is no three-language cap or `+N` counter.**
- Git branch and status, abbreviated paths, local time, and durations from two seconds.
- SSH shows `user@host` on the remote machine when it runs this theme. Starship
  highlights root or an elevated Windows identity in coral. Local sessions
  normally hide identity; switching users can also reveal the username.
- The standalone TOML keeps the full layout. Optional shell hooks adapt it to split panes.
- The optional Rust CLI adds one framework or build tool next to the languages.

## Requirements

- A recent Starship release (Windows tested with **1.28.0**).
- A true-color terminal using PowerShell 7, Git Bash, Bash or Zsh.

- A patched Nerd Font installed **and selected in the terminal**; Nerd Fonts **3.5.1**
  is the tested baseline for the matching JS/TS Devicons.
- The relevant compiler or runtime on `PATH` when you want its version displayed.

Oh My Zsh is optional. The theme itself does not require Python or Node.js as a
configuration engine. Language modules query their own installed tools; JS and TS
version displays use Node.js. No toolchains are installed by this theme.

## Install

Download and extract the project, then open a shell in the `moonlit-studio` folder.
If Starship already works, skip steps 1 and 3.

### 1. Install Starship

On macOS with Homebrew:

```sh
brew install starship
```

For other platforms, follow the [official installation guide](https://starship.rs/guide/#installation).

### 2. Select a Nerd Font

Install [JetBrains Mono Nerd Font](https://www.nerdfonts.com/font-downloads).
In Terminal.app, open **Settings → Profiles → Text → Font → Change** and select
**JetBrainsMono Nerd Font** or **JetBrainsMono Nerd Font Mono**. The exact family
label can vary by font release.

The **Mono** variant is recommended because its icons occupy one character cell.
Avoid the **Propo** variant for a terminal prompt. Plain JetBrains Mono is not
patched and does not provide these icons.

All 15 language glyphs and their single-cell advances were checked in both
JetBrains Mono Nerd Font and its Mono variant, version **3.5.1**. Other fonts and older Nerd Fonts releases may render
icons differently; update the font if a glyph is missing. The terminal background
belongs to your terminal profile, not this TOML. Keep your existing dark-blue
profile; the preview uses `#1A1B26` as an illustrative background.

### 3. Initialize your shell

**PowerShell 7:** add this once to your PowerShell 7 `$PROFILE`:

```powershell
Invoke-Expression (&starship init powershell)
```

**Git Bash / Bash:** add this once to `~/.bashrc`. In a login shell, make
sure your login profile sources that file.

```bash
eval "$(starship init bash)"
```

**Zsh:**

If using Oh My Zsh, put this after the line that loads Oh My Zsh in `~/.zshrc`:

```sh
eval "$(starship init zsh)"
```

Use one Starship initialization line, at the end of your prompt setup. Avoid loading
another prompt manager after it. If Starship already initializes correctly, keep
your existing setup.

### 4. Try the theme before replacing anything

In PowerShell, from the project directory, run this in a fresh tab.
Close the tab to discard the override.

```powershell
$env:STARSHIP_CONFIG = (Resolve-Path ./starship.toml).Path
starship prompt
```

In Git Bash with a Windows Starship executable, use
`export STARSHIP_CONFIG="$(cygpath -w "$PWD/starship.toml")"` in a fresh tab.

In Zsh, from the project directory:

```sh
STARSHIP_CONFIG="$PWD/starship.toml" starship prompt
STARSHIP_CONFIG="$PWD/starship.toml" zsh -i
```

The second command opens a temporary shell with the theme. Run `exit` to return to
your previous shell. It does not replace your configuration. A `STARSHIP_CONFIG`
assignment inside your shell startup files can override this temporary selection.

### 5. Back up, then install

These commands target Starship's default configuration location. If you already
use a custom `STARSHIP_CONFIG` path, back up and update that file instead.

PowerShell (stop if the backup fails):

```powershell
$target = "$HOME/.config/starship.toml"
New-Item -ItemType Directory -Force "$HOME/.config" -ErrorAction Stop | Out-Null
if (Test-Path $target) {
    $backup = "$target.backup-$(Get-Date -Format yyyyMMdd-HHmmssfff)"
    Copy-Item $target $backup -ErrorAction Stop
    Write-Host "Backup: $backup"
}
Copy-Item ./starship.toml $target -ErrorAction Stop
```

Bash / Zsh:

```sh
mkdir -p "$HOME/.config"
moonlit_backup="$HOME/.config/starship.toml.backup-$(date +%Y%m%d-%H%M%S)"
if [ -f "$HOME/.config/starship.toml" ]; then
    cp -p "$HOME/.config/starship.toml" "$moonlit_backup" &&
    echo "Backup saved to: $moonlit_backup" &&
    cp ./starship.toml "$HOME/.config/starship.toml"
else
    cp ./starship.toml "$HOME/.config/starship.toml"
fi
```

Keep the printed backup filename. Start a new terminal session after installation.
If you set `STARSHIP_CONFIG` elsewhere, ensure it points to the installed file.

### 6. Optional: adapt to terminal width

![One TypeScript project at 92, 68 and 46 columns without the CLI](assets/v3.1.png)

| Columns | Path | Right side |
| --- | --- | --- |
| 90+ | Up to 3 components | Project if enabled, languages, duration and clock |
| 64–89 | Up to 2 | Languages; enabling project badges replaces Node version detail with space for a badge |
| Below 64 | Last component | Hidden; skips version lookups |

Shell, identity, Git status and the input arrow remain in all three layouts.
The layout updates on the next prompt after a resize, not while typing.

After step 5, run `python3 adaptive/build.py` (Windows: `python adaptive/build.py`)
from the repository. Python 3.8+ is only needed to build the two variants.
The command reads `~/.config/starship.toml` and writes the layouts and hooks
under `~/.config/moonlit/`. Re-run it after editing the main TOML.
For another config directory, pass it as the only argument and adjust the paths below.

Add the relevant line **after** Starship initialization and open a new tab:

| Shell | Startup file | Line |
| --- | --- | --- |
| PowerShell 7 | `$PROFILE` | `. "$HOME/.config/moonlit/width.ps1"` |
| Bash / Git Bash | `~/.bashrc` | `. "$HOME/.config/moonlit/width.sh"` |
| Zsh | `~/.zshrc` | `. "$HOME/.config/moonlit/width.sh"` |

The hook selects a file via `STARSHIP_CONFIG` without starting a process per
prompt. An unrelated config override or an existing PowerShell/Bash Starship
pre-command hook takes precedence. Without a usable width the full layout wins.

### 7. Optional: project badge

The base theme works without Rust. To enable project detection, build with
stable Rust 1.88+ from the repository root:

```sh
cargo install --path cli --locked
moonlit --version
```

In the installed `starship.toml`, edit **only** the existing `[custom.moonlit]`
section. Set `disabled = false` and replace the first item in `shell` with the
absolute executable path. Keep the other lines. Use `(Get-Command moonlit).Source`
in PowerShell or `command -v moonlit` on Unix to find the path.

```toml
shell = ["C:/Users/you/.cargo/bin/moonlit.exe", "prompt", "--color"]
# macOS example: shell = ["/Users/you/.cargo/bin/moonlit", "prompt", "--color"]
```

Re-run step 6's build command if using adaptive layouts. Do not add another
startup line. To turn badges off, set `disabled = true` and rebuild those layouts.

Run `moonlit detect --verbose` in a project root to see the label and cache
state. A blank label means no match. The CLI uses static evidence and never
executes project scripts. One badge wins: for example, Expo beats React Native,
Next.js beats React, NestJS beats Express, and Spring Boot beats MyBatis-Plus
and Maven.

| Ecosystem | Built-in badges |
| --- | --- |
| Web & Node | React, Vue, Next.js, Nuxt, Angular, Svelte, SvelteKit, Astro, Remix, SolidJS, Qwik, Express, NestJS, Fastify, Hono |
| Mobile & desktop | SwiftUI, Flutter, Electron, Tauri, Expo, React Native, uni-app, Taro, WeChat Mini Program, ArkUI, Qt |
| JVM | Spring Boot, Quarkus, Micronaut, Ktor, Jetpack Compose, MyBatis-Plus, Maven, Gradle |
| Python | Django, FastAPI, Flask, Streamlit, Gradio, PyTorch, TensorFlow |
| Rust & games | Axum, Actix Web, Rocket, Bevy, Cargo, Unity, Unreal Engine, Godot |
| Other servers | ASP.NET Core, Rails, Laravel, Symfony, Gin, Echo, Fiber, Vapor |

Framework numbers come from **declared** versions, not installed packages.
For example, `^19.3.1` shows React 19. Dynamic Gradle configuration, inherited
properties and aliases may yield only a name or a build tool. Flutter and
Gradle detection use static text markers. Symlinks and files over 1 MiB are skipped.

Starship starts the CLI in wide or medium mode for configured filenames,
extensions or folders. It checks the rules, filenames, sizes and modification
times before reusing a
cached label, including an empty match. Cache files live under
`%LOCALAPPDATA%/moonlit` on Windows and `$XDG_CACHE_HOME/moonlit` or
`~/.cache/moonlit` on Unix. A same-size edit that preserves the timestamp
may require touching the manifest. An unwritable cache does not block detection.

### SwiftUI and Xcode

A Swift file needs an import such as `import SwiftUI`. UIKit alone, comments,
and the filename do not qualify. This is a source heuristic, not a compiler:
conditional compilation is not evaluated. The language badge still comes
from Starship's Swift module.

The CLI checks the current directory, `App`, `Views`, `Sources`, direct
Swift package target directories, and the matching sibling of an Xcode
bundle (e.g. `Aurora/` beside `Aurora.xcodeproj`). Discovery is bounded to
2,048 directory entries per listing, 16 source targets, 24 Swift subdirectories
and 64 extra files. Unity also checks `ProjectSettings/ProjectVersion.txt`.
There is no arbitrary recursive walk.

Starship cannot trigger on a variable *directory* suffix such as
`*.xcodeproj`. If the root contains only the bundle and its matching source
folder, enter the source folder or create an empty `.moonlit` file in the
root (`touch .moonlit` on macOS). The marker triggers detection, not a
specific badge. Alternatively add the exact directory to
`custom.moonlit.detect_folders` and rebuild adaptive layouts.

### Custom rules

Create `~/.config/moonlit/rules.toml` (UTF-8), or point `MOONLIT_RULES`
at a different file. See [examples](cli/rules.example.toml). For example,
to replace the usual React badge in a project using a particular UI library:

```toml
[[rule]]
name = "Studio UI"
file = "package.json"
dependency = "@demo/ui"
icon = ""
priority = 100
```

Run `moonlit check` to validate the file and `moonlit detect --verbose`
in the project to test it. Changes apply at the next prompt. On invalid rules
the prompt quietly keeps built-ins; the check command reports the problem.

- Required: a short `name` (letters, digits, spaces or `. _ + # -`) and
  an exact local `file` name, not a path or glob. A file alone tests existence.
  If the file is not a Starship trigger, add a `.moonlit` marker or add the
  filename to `custom.moonlit.detect_files` and rebuild the adaptive layouts.
- Optional: literal case-sensitive `contains`, exact `dependency` (npm, Composer
  or Cargo dependencies), and a single non-ASCII `icon` supported by your font.
  All conditions must match. There are no shell commands.
- Priority is 1–255 (default 100). Tools score 10, auxiliary libraries 30,
  standard frameworks 60 and selected app targets such as SwiftUI 80.
  Higher wins; ties keep the built-in, then the earliest matching rule.
- Up to 64 rules, 64 KiB total. Comment out a rule to disable it.

### Icon accents

The [built-in palette](cli/src/visual.rs) colors the icon, keeps names in
`#C0CAF5` and dims versions to `#8B99BD`. Override individual badges in the
same `rules.toml` using the exact display name without its version:

```toml
[style."React Native"]
color = "#7DCFFF"
icon = ""

[style."Spring Boot"]
color = "#A6E3A1"

[style.Cargo]
icon = ""
```

An empty icon removes it and its space. A matching `[[rule]]` can also set
`color` and `icon` directly; those fields take precedence. Use six-digit
`#RRGGBB` colors. Check changes with `moonlit check` and `moonlit prompt --color`.
`moonlit detect` remains plain text. Setting `NO_COLOR` suppresses CLI colors.
When updating an earlier 3.3 preview, rebuild the CLI and use the new
`[custom.moonlit]` format and shell arguments together.

## Supported languages

Every language format references `$symbol`; defining an icon alone is not enough.
Version displays usually use `major.minor`, while Java keeps v1's major-only format.

| Language | Icon / Nerd Fonts identifier | Color | Version shown |
| --- | --- | --- | --- |
| Swift | `` · `nf-dev-swift` · U+E755 | `#FF9E64` | Swift compiler |
| Rust | `` · `nf-dev-rust` · U+E7A8 | `#E0AF68` | Rust compiler |
| Java | `` · `nf-dev-java` · U+E738 | `#F7768E` | Java runtime |
| Kotlin | `` · `nf-custom-kotlin` · U+E634 | `#BB9AF7` | Kotlin command-line tool |
| C | `` · `nf-custom-c` · U+E61E | `#A9B9EF` | C compiler |
| C++ | `` · `nf-dev-cplusplus` · U+E7A3 | `#7AA2F7` | C++ compiler |
| Python | `` · `nf-dev-python` · U+E73C | `#E9D78E` | Python interpreter |
| JavaScript | `` · `nf-dev-javascript` · U+E781 | `#E0AF68` | Node.js runtime, labeled `JS · Node` |
| TypeScript | `` · `nf-dev-typescript` · U+E8CA | `#7DCFFF` | Node.js runtime, labeled `TS · Node` |
| Go | `` · `nf-seti-go` · U+E627 | `#7DD3CF` | Go toolchain |
| Ruby | `` · `nf-dev-ruby` · U+E739 | `#E87991` | Ruby interpreter |
| Zig | `` · `nf-seti-zig` · U+E6A9 | `#FFB86C` | Zig compiler |
| C# | `` · `nf-dev-csharp` · U+E7B2 | `#B79DF2` | .NET SDK, labeled `C# · .NET` |
| PHP | `` · `nf-dev-php` · U+E73D | `#9DA9F6` | PHP interpreter |
| Dart | `` · `nf-dev-dart` · U+E798 | `#66C7E6` | Dart SDK |

JS and TS do **not** show ECMAScript or TypeScript compiler versions. C# shows the
.NET SDK version, not a C# language specification version. Both Node labels use `major.minor`.

## How detection works

Language modules use files in the **current directory**. The optional project badge also checks the bounded locations above.
Known project files can identify a language even when its sources are in a subfolder.

| Language | Configured triggers |
| --- | --- |
| Swift | `.swift`, `Package.swift` |
| Rust | `.rs`, `Cargo.toml` |
| Java | `.java`, `.class`, `.jar`, `.gradle`, `pom.xml`, `.java-version` |
| Kotlin | `.kt`, `.kts`, including `build.gradle.kts` |
| C | `.c` |
| C++ | `.cpp`, `.cc`, `.cxx`, `.c++`, `.hpp`, `.hh`, `.hxx`, `.h++`, `.tcc` |
| Python | `.py`, `.pyi`, `.ipynb`, `.python-version`, `Pipfile`, `__init__.py`, `pyproject.toml`, `requirements.txt`, `setup.py`, `tox.ini` |
| JavaScript | `.js`, `.jsx`, `.mjs`, `.cjs`, `package.json`, `.node-version`, `.nvmrc`; subject to the exclusions below |
| TypeScript | `.ts`, `.tsx`, `.mts`, `.cts`, or `tsconfig.json`, `tsconfig.build.json`, `tsconfig.app.json`, `tsconfig.node.json` |
| Go | `.go`, `go.mod`, `go.sum`, `go.work`, `.go-version` |
| Ruby | `.rb`, `Gemfile`, `.ruby-version` |
| Zig | `.zig`, `build.zig`, `build.zig.zon` |
| C# | `.cs`, `.csx`, `.csproj` |
| PHP | `.php`, `composer.json`, `.php-version` |
| Dart | `.dart`, `pubspec.yaml`, `pubspec.yml`, `pubspec.lock` |

### Keep overlapping signals quiet

- TS source files or one of the four listed TS config files suppress the JS module.
  A directory containing both JS and TS therefore shows **TS only**, by design.
- A lone `.h` file identifies neither C nor C++; `.cpp` plus `.h` shows C++ only.
  Actual `.c` and `.cpp` files together show both languages.
- Kotlin Gradle scripts do not trigger Java. A Groovy `.gradle` file still triggers
  Java, preserving v1's JVM-project behavior; this is a project hint, not proof of
  Java source code.
- Python virtualenv and Ruby version-manager environment variables alone do not
  trigger a language in an unrelated directory. A `node_modules` folder alone
  does not trigger JS.
- Bun and Deno markers suppress the native JS/Node module. The TS custom module
  does not distinguish those runtimes: it displays an available Node version, or
  just the TS icon/name when Node is unavailable.

### Native modules and the TypeScript exception

Starship has a native `nodejs` module, but no separate native JS or TS language
module. Moonlit Studio uses `nodejs` for JavaScript and one small
`custom.typescript` block for TypeScript. That block uses Starship's directory
matching and sends a fixed expression to `node -` over stdin to read the runtime
version. No intermediate shell, project script, package manager or compiler is
needed. With no Node on PATH, the TS label can still appear without a version.

### Multiple languages

One, two, and three detected languages display naturally. **There is no strict
three-language cap, dynamic relevance ranking, or `+N` counter.** More than three
can appear when the current directory has enough distinct signals. Starship's
native configuration cannot implement those aggregate rules.

The order is fixed in the top-level `format`: Swift, Rust, Java, Kotlin, C, C++,
Python, JS/TS, Go, Ruby, Zig, C#, PHP, Dart. It is a display order, not a relevance
score. Narrow windows or unusually mixed directories can wrap the first line.

## Performance and missing tools

The original **3000 ms** `command_timeout` is retained for Swift/Xcode startup.
The directory scan uses Starship's default **30 ms** budget. These are operation
budgets, not a guarantee that the entire prompt finishes within a particular time.

Only detected languages query versions. The .NET module keeps its native fast
heuristic. There is no added theme-wide process or language-counting script.
When version lookup is unavailable, the formats can retain the icon and language
name without a version. Native module behavior may vary by toolchain.

See [validation details](VALIDATION.md) for the local before/after comparison.
Run `starship timings` inside a project to measure your environment.

## Customize

Edit language icon colors in the relevant module's `style`. For example:

```toml
[kotlin]
style = "fg:#BB9AF7"
```

Change the existing value rather than adding a second `[kotlin]` table. Use
`version_format = "${major}.${minor}.${patch}"` in a native language module for
patch-level detail. The TypeScript custom module uses `$output` instead.

To hide a language, set `disabled = true` in its module. To change ordering,
move its reference in the top-level `format`. TypeScript's reference must remain
`${custom.typescript}`, with braces around the dotted name.

If an unfamiliar `tsconfig.*.json` filename should count as TS, add its exact
name to `custom.typescript.detect_files` and the same name prefixed with `!` to
`nodejs.detect_files`. Wildcard filenames are not used by these rules.

For Swift timeout diagnosis, run:

```sh
starship timings
starship module swift
```

For native modules only, leave the badge disabled, remove `${custom.typescript}` from `format` and
the `[custom.typescript]` block. Then add `ts`, `tsx`, `mts`, and `cts` to
`nodejs.detect_extensions`, remove the TS exclusions, and give that one module a
combined `JS/TS · Node` label. This trades separate TS presentation for simplicity.

## Restore your previous configuration

If you enabled adaptive layouts, remove the line from step 6 first.

In PowerShell, use `Copy-Item $backup $target` in the same session. In Bash or Zsh, use the backup filename printed during installation. Substitute its timestamp:

```sh
cp "$HOME/.config/starship.toml.backup-YYYYMMDD-HHMMSS" "$HOME/.config/starship.toml"
```

Start a new terminal session. If you only tried the temporary shell, `exit` is
enough. If you installed to a custom path, restore that path instead. If there
was no previous config, remove the newly installed TOML to return to Starship's
defaults. Restore any `STARSHIP_CONFIG` change in your shell setup as well.

## Tested environment and known limits

See [VALIDATION.md](VALIDATION.md) for Windows v3.3 checks and historical Mac v2 results.

- Breakpoints use column count, not the final text width. Very long names,
  Git states or mixed-language directories can still wrap.

- The Swift language module still needs a local Swift file or package manifest.
  See [SwiftUI and Xcode](#swiftui-and-xcode) for the separate framework badge.
- A TS package with only `package.json` at the root, and no configured TS marker,
  falls back to JS/Node. The theme does not inspect dependencies inside the JSON.
- `.ts` is also used by some media files; extensions are hints, not content analysis.
- A bare C# source directory can show the icon/name without an SDK version under
  .NET's heuristic. SDK selection may inspect parent/repository `global.json`
  files; this is native version resolution, not recursive language detection.
- The three-language cap and overflow counter are deliberately unimplemented.
- Fonts, terminal cell widths, cold compiler startup, very large directories,
  network filesystems, and unusually structured projects can change behavior.
- A user reported slower prompt rendering in OneDrive project folders; the cause
  was not isolated with an identical local copy. Local JS/TS fixtures rendered
  in roughly 16/18 ms. Sync-folder performance has not been validated.

## Historical changes from v1 to v2

- Preserved all non-language modules, their colors, spacing, and settings.
- Preserved Swift/Rust/Java colors and version precision; added their missing icons.
- Added Kotlin, C, C++, Python, JS, TS, Go, Ruby, Zig, C#, PHP, and Dart.
- Added explicit detection rules and optional version groups for graceful failures.
- Enabled the native C++ module, which Starship disables by default.
- Added one documented TypeScript exception and publishable documentation/previews.

## License and references

MIT; see [LICENSE](LICENSE). Copyright © 2026 Goji.

- [Starship configuration reference](https://starship.rs/config/)
- [Starship custom commands](https://starship.rs/config/#custom-commands)
- [Nerd Fonts glyph mapping used for icon selection](https://github.com/ryanoasis/nerd-fonts/blob/ba7ffaccb5cd89f6933451a03b6c37fe86411b07/glyphnames.json)
- [Terminal.app font settings](https://support.apple.com/guide/terminal/change-profiles-text-settings-trmltxt/mac)
