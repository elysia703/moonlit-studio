# Moonlit Studio 4.0

A two-line [Starship](https://starship.rs/) prompt with matching terminal colors.
Night keeps the original blue accents. Midnight pairs a deeper background with mint.
Dawn uses dark ink on warm paper.

![Night, Midnight and Dawn on the same React and TypeScript project](assets/v4.png)

The prompts above were rendered from Starship with JetBrains Mono Nerd Font Mono.
The swatches and sample input illustrate the palette. Shell icons, path and Git stay
on the left. The right side shows project, language, duration and time as space allows.

## Get started

1. Install [Starship](https://starship.rs/guide/#installation) and select a
   [Nerd Font Mono](https://www.nerdfonts.com/) in your terminal. Use a true-color profile.
2. Extract the archive for your platform. Put `moonlit.exe` (Windows) or `moonlit`
   (macOS/Linux) in a permanent directory on PATH, such as `~/.cargo/bin` or
   `~/.local/bin`. On Unix use `chmod +x moonlit` if needed. To build from a
   source checkout instead, run `cargo install --path cli --locked` with stable Rust.
3. Run the following commands. The wizard lists changes before writing. Open a
   **new tab** to load profile changes. Bash login profiles must source `~/.bashrc`.

```sh
moonlit preview
moonlit doctor
moonlit install
```

**PowerShell 7 + Git Bash in Windows Terminal:** preview the exact files first.
Remove `--dry-run` to apply. For a nonstandard PowerShell profile use
`--shell pwsh --profile "$PROFILE"` instead of the shell list.

```powershell
moonlit install --theme night --shell pwsh,bash --terminal wt --highlight --dry-run
```

With flags, omitted shell and terminal lists mean **none**. Install always manages
`~/.config/starship.toml`. Re-running install replaces the selection, so list all
the targets to keep. Use `--no-projects` or `--no-adaptive` to start without them.
For **colors only**, use `moonlit export my-themes` to write all palettes into a
new directory without changing any settings.

## Everyday commands

| Command | Effect |
| --- | --- |
| `moonlit preview dawn` | Preview without installing. Add `--color` for redirected ANSI output. |
| `moonlit theme midnight` | Switch the prompt, selected terminal colors and enabled syntax colors together. |
| `moonlit config` | Show managed paths and choices. |
| `moonlit config projects off` | Hide the project badge. Also accepts `adaptive` or `highlight` and `on` or `off`. |
| `moonlit doctor` | Check PATH, default rules and managed files. |
| `moonlit update` | Refresh from the current binary **offline**. To upgrade, replace the binary first, then run this command. |
| `moonlit restore` | Step back one managed change. Restoring the first installation returns to the original files. |
| `moonlit uninstall` | Restore all pre-install files. The CLI and backup history stay on disk. |

**Recovery:** Moonlit stores full, private copies of managed files under
`~/.config/moonlit/v4/`. Keep this directory out of shared dotfiles. It can contain
sensitive settings. Before changing anything Moonlit compares each file with its
last applied copy. If another app edited a file, save your new version separately,
compare it with the corresponding `active` value in `state.json`, and restore that
last applied text before retrying. Uninstall before making permanent manual changes,
then reapply your edits and install again. The CLI never edits `rules.toml`.
Use `--dry-run` to inspect changes, or `--yes` to skip confirmation in scripts.

## Terminal colors

Select targets by ID, for example `--terminal wt,vscode`. Only the first two
edit live settings. Both require an existing settings file; pass `--settings`
with an absolute path for a single custom target. JSONC comments and unrelated
properties are preserved.

| Target | How to activate |
| --- | --- |
| [Windows Terminal](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/color-schemes) · `wt` | Sets the default profile scheme. Explicit per-profile overrides still win. |
| [VS Code](https://code.visualstudio.com/api/references/theme-color#integrated-terminal-colors) · `vscode` | Updates only terminal colors in `workbench.colorCustomizations`. |
| iTerm2 · `iterm2` | Import the `.itermcolors` file in Profiles → Colors → Color Presets and select it. |
| Terminal.app · `terminal-app` | Import the `.terminal` profile, choose your font and make it the default if desired. |
| JetBrains · `jetbrains` | Import the `.icls` file under Editor → Color Scheme. It defines console colors and inherits other editor colors from Default or Darcula. |
| [WezTerm](https://wezterm.org/config/appearance.html) · `wezterm` | Copy `wezterm.toml` into the colors directory next to your config as `Moonlit Night.toml` and set `config.color_scheme = 'Moonlit Night'` (adjust the name for other palettes). |
| [Ghostty](https://ghostty.org/docs/config/reference) · `ghostty` | Add `config-file = /absolute/path/to/ghostty.conf` to your config. |
| [kitty](https://sw.kovidgoyal.net/kitty/conf/) · `kitty` | Add `include /absolute/path/to/kitty.conf` to your kitty config. |
| [Alacritty](https://alacritty.org/config-alacritty.html) · `alacritty` | Add the absolute path to `alacritty.toml` to the `import` array under `[general]`. |
| [Warp](https://docs.warp.dev/terminal/appearance/custom-themes) · `warp` | Put `warp.yaml` in Warp's custom themes folder and select it in Appearance. |

For the eight manual targets, install writes files under `~/.config/moonlit/active/`.
Reload linked files after a switch. Reimport or recopy detached presets; uninstall
cannot remove copies inside an application. Remove any manual includes before uninstalling.

## Shell behavior

- **90+ columns:** full prompt. **64–89:** shorter paths, no duration or clock;
  with project badges enabled, JS/TS also drops the Node version. **Below 64:**
  path, shell, Git and input status stay visible without the right side.
- The input arrow changes color on failure. SSH and elevated sessions can
  show identity information.
- `--highlight` uses loaded PSReadLine in PowerShell 7 or native Fish colors.
  In Bash and Zsh, load ble.sh or zsh-syntax-highlighting respectively before the
  Moonlit block. Missing plugins are skipped; Moonlit installs no plugins.
- Keep one Starship initialization. A custom `STARSHIP_CONFIG` outside the
  managed layouts can override this setup. Existing custom pre-command hooks
  may need manual integration.

## Standalone Starship (no Moonlit binary)

Back up your current `~/.config/starship.toml` and copy the root `starship.toml`
(Night) or one from `terminals/<palette>/` in its place. The 15 language modules
work without Moonlit. The CLI project badge is disabled in standalone files.

### Initialize your shell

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

**Fish:** add `starship init fish | source` to `~/.config/fish/config.fish`.

Optional manual layouts: run `python adaptive/build.py` after editing the wide file.
After Starship initialization, source `~/.config/moonlit/width.sh` (Bash/Zsh),
dot-source `"$HOME/.config/moonlit/width.ps1"` (PowerShell) or source
`~/.config/moonlit/width.fish` (Fish). Do not run this over a managed installation.

## Project detection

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

The built-in palette colors the icon, uses the foreground for names and a
muted tone for versions. Override individual badges in the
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

## Supported languages

Every language format references `$symbol`; defining an icon alone is not enough.
Version displays usually use `major.minor`, while Java keeps v1's major-only format.

| Language | Icon / Nerd Fonts identifier | Version shown |
| --- | --- | --- |
| Swift | `` · `nf-dev-swift` · U+E755 | Swift compiler |
| Rust | `` · `nf-dev-rust` · U+E7A8 | Rust compiler |
| Java | `` · `nf-dev-java` · U+E738 | Java runtime |
| Kotlin | `` · `nf-custom-kotlin` · U+E634 | Kotlin command-line tool |
| C | `` · `nf-custom-c` · U+E61E | C compiler |
| C++ | `` · `nf-dev-cplusplus` · U+E7A3 | C++ compiler |
| Python | `` · `nf-dev-python` · U+E73C | Python interpreter |
| JavaScript | `` · `nf-dev-javascript` · U+E781 | Node.js runtime, labeled `JS · Node` |
| TypeScript | `` · `nf-dev-typescript` · U+E8CA | Node.js runtime, labeled `TS · Node` |
| Go | `` · `nf-seti-go` · U+E627 | Go toolchain |
| Ruby | `` · `nf-dev-ruby` · U+E739 | Ruby interpreter |
| Zig | `` · `nf-seti-zig` · U+E6A9 | Zig compiler |
| C# | `` · `nf-dev-csharp` · U+E7B2 | .NET SDK, labeled `C# · .NET` |
| PHP | `` · `nf-dev-php` · U+E73D | PHP interpreter |
| Dart | `` · `nf-dev-dart` · U+E798 | Dart SDK |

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

## Building from source

Edit `themes/palettes.json` and `themes/prompt.toml.in`, then run
`python tools/generate.py` with Python 3.11+. Commit generated files with the
source. The CLI embeds them at build time; no runtime Python or network is needed.

```sh
python tools/generate.py --check
cargo test --manifest-path cli/Cargo.toml --locked
cargo build --manifest-path cli/Cargo.toml --release --locked
python tools/smoke.py cli/target/release/moonlit
```

On Windows append `.exe` to the last path. The release workflow builds Windows
and Linux x64 and macOS x64/arm64 archives. Only pushing a matching version tag
publishes a release. See [validation notes](VALIDATION.md) for platform coverage.

## License and references

MIT; see [LICENSE](LICENSE). Copyright © 2026 Goji.

- [Starship configuration reference](https://starship.rs/config/)
- [Starship custom commands](https://starship.rs/config/#custom-commands)
- [Nerd Fonts glyph mapping used for icon selection](https://github.com/ryanoasis/nerd-fonts/blob/ba7ffaccb5cd89f6933451a03b6c37fe86411b07/glyphnames.json)
- [Terminal.app font settings](https://support.apple.com/guide/terminal/change-profiles-text-settings-trmltxt/mac)
