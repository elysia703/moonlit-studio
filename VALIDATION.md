# Validation record

## v4.0.0 · Windows x64 · Starship 1.28.0

- Built the locked release binary locally. All 13 Rust tests passed.
- Verified generated assets against the source palettes. The packaged CLI smoke
  suite exports 30 terminal imports and three Starship files, checks palette
  data and layout structure, and exercises the wizard, repeated installs,
  target changes, v3 hook migration, toggles, conflict refusal, restore and
  uninstall in disposable homes. Windows Terminal and VS Code tests use
  JSONC fixtures with comments, profile overrides and unrelated properties.
- Ran Starship in PowerShell 7 and Git Bash on a React/TypeScript fixture
  using 100, 64 and 50 columns. The hooks selected wide, medium and compact
  layouts. The README comparison is rendered from Starship ANSI output, not
  a screenshot of a terminal application.
- Native application imports, Zsh/Fish sessions, Linux/macOS builds and the
  hosted Actions workflow have not been tested on this Windows machine.
  File checks alone do not verify a terminal's font metrics or color management.

## v3.3 · Windows x64 · Starship 1.28.0

- Thirteen Rust tests passed with `cargo test --manifest-path cli/Cargo.toml --locked`.
  Fixtures cover all badge families, dependency priority, rule validation,
  edits, nested Xcode source discovery and SwiftUI false positives.
- Checked all 57 project and 15 language glyphs against the Regular Mono
  fonts for JetBrainsMono, CaskaydiaCove, FiraCode and MesloLGS. All were
  mapped and matched the advance of M in their font. The last three were
  from the [Nerd Fonts 3.5.1 release](https://github.com/ryanoasis/nerd-fonts/releases/tag/v3.5.1).
  These are font metrics and rendered samples, not four terminal installations.
- Checked the colored prompts on Windows with PowerShell 7 (100, 64, 50
  columns) and Git Bash. The 92-column examples retained the same visible
  widths before and after color splitting in pwsh, bash and zsh output modes.
- Actual PowerShell 7 renders at 100/64/50 columns showed SwiftUI in wide and
  medium only. A UIKit fixture displayed Swift without SwiftUI. A bare Xcode
  root matched via CLI, and via Starship after adding a .moonlit marker.
- Git Bash displayed a custom Studio UI rule over React. The Windows CLI
  retained React 19 and Spring Boot 4.1 on the original projects. Warm
  React custom.moonlit module samples: 14, 20, 9, 7, 9 ms (median 9 ms).
- Preview uses test projects and Zsh output mode for row three. No macOS,
  Swift compiler, actual Xcode build or interactive Zsh session was tested.

## v3.2 · Windows x64 · Starship 1.28.0

- Run `cargo test --manifest-path cli/Cargo.toml --locked`. Five tests cover
  framework priority, static declarations, cache transitions, and parity
  between Starship triggers and CLI inputs.
- Built the release binary with Rust 1.97.1 (Windows GNU). Verified React 19
  and TypeScript in PowerShell 7, Spring Boot 4.1 and Java 25 in Git Bash.
  A plain folder did not show the project module; an empty package manifest
  produced no label. The screenshot uses a separate demo repository.
- At 100/64/50 columns, the same React project showed the full badge with
  Node, the badge and TS without Node, then no project or language module.
- Five warm `starship timings` samples for `custom.moonlit` in a React project:
  6, 8, 7, 7, 7 ms (median 7 ms). This includes CLI startup, not the whole prompt.
- Zsh output mode was rendered on Windows. Native Unix builds, macOS and
  interactive Zsh were not tested for this version.

## v3.1 · Windows · Starship 1.28.0

- Checked startup with the installed PowerShell 7 and Git Bash profiles. Tested
  90 → 89 → 64 → 63 → 90 columns using the PowerShell hook's width parameter
  and Bash's `COLUMNS`. Verified restoration of the full layout. These are
  injected widths, not a graphical window resize test.
- Rendered a dirty TypeScript project at 92, 68 and 46 columns. Compact mode
  kept Git and omitted the TS module from `starship timings`.
- Simulated SSH using `SSH_CONNECTION` in all layouts. Checked local identity
  suppression and the error arrow. No live SSH connection, elevated process,
  Unix root session or macOS Zsh startup was tested.

## v3 · Windows · Starship 1.28.0

- Initialized PowerShell 7 and Git Bash using Starship and rendered a TS fixture
  in each. Zsh was checked in Starship output mode only, not on macOS.
- Rendered 64- and 80-column samples with JetBrains Mono Nerd Font Mono.
  The fixtures fit in two rows; arbitrary mixed projects may wrap.
- Checked JS, TS with package.json (no duplicate JS), TS without Node on PATH,
  green and coral arrows without numeric exit codes, duration and a real merge conflict in a disposable repo.
- Five alternating `starship timings` samples in the same TS directory, Node 24.16:
  Windows v2 (local variant without forced sh) 566/523/536/510/517 ms;
  v3 53/53/41/50/57 ms. Medians: 523 vs 53 ms for custom.typescript alone.
  These are not whole-prompt timings or macOS measurements.

## Historical v2 checks

Validated on 2026-10-14. This record distinguishes actual toolchain checks,
simulated version output, and behavior that has not been verified.

## Environment

| Component | Observed environment |
| --- | --- |
| OS | macOS 27.2, Apple Silicon (`arm64`) |
| Starship | 1.26.0 |
| Shell | Zsh 5.9 |
| Git | 2.54.0, Apple Git |
| Font | JetBrains Mono Nerd Font / Mono, Nerd Fonts 3.5.1 |
| Rendering | CLI output with `TERM=xterm-256color`, true-color escapes |

Each Starship invocation selected the candidate using `STARSHIP_CONFIG` and used
a separate cache directory. Fixtures and disposable Git repositories were
isolated from the active terminal configuration. The uploaded v1 file remains
unchanged and its full text was retained
before editing the candidate.

## Configuration and rendering checks

The initial local validation run evaluated **139 checks**, all passing after correcting
the fixture command outputs and expectations. This total includes static checks,
fixture rendering, font checks, and actual toolchain checks; it is not a count of
139 distinct projects or platforms.

After the TypeScript icon-only update, follow-up checks confirmed that the parsed
configuration changed only `custom.typescript.symbol`. The new U+E8CA glyph exists
and has a single-cell advance in both checked fonts. Real Node version rendering
and JS/TS suppression were rechecked in JS, TS, mixed JS/TS, and TS-config fixtures.
The full initial suite and unrelated timing cases were not rerun for that cosmetic change.

| Area | Result |
| --- | --- |
| TOML syntax | Parsed successfully with Python 3.11 `tomllib` |
| Native module options | Candidate keys checked against Starship 1.26.0 default module options |
| Format parsing | Candidate prompts rendered without configuration/format warnings in normal cases |
| Non-language modules | `os`, `directory`, `git_branch`, `git_status`, `cmd_duration`, `time`, and `character` are structurally equal to v1 |
| Existing language style | Swift/Rust/Java colors and version precision match v1 |
| Prompt layout | Original two-line scaffold retained; only language references added |
| Language symbols | `$symbol` is referenced by every configured language format |
| Optional versions | Native versions use conditional groups; TypeScript uses conditional `$output` |
| Zsh setup | Generated `starship init zsh` script passed `zsh -n` |
| Glyph mapping | Selected icons matched the official Nerd Fonts glyph-name mapping |
| Glyph coverage | All 15 language glyphs present in the installed regular and Mono fonts |
| Glyph advance | Each selected glyph has the same 600-unit advance as `M` in both checked fonts |

The schema URL is included for editor support. A separate remote JSON Schema
validation was not executed; configuration checks used the installed Starship
module options and actual rendering instead.

## Language detection fixtures

These checks used real Starship with temporary, minimal executable stubs on
`PATH`. The stubs emitted fixed toolchain output and exercised Starship's parsers;
they did not install or run the corresponding SDKs.

| Scenario | Observed result |
| --- | --- |
| Each of the 15 supported languages | Correct language icon/name and a parsed stub version |
| Empty directory | No language modules |
| Two languages | Both displayed |
| Three languages | All three displayed |
| Four languages | All four displayed; no claimed upper limit |
| Large mixed fixture | All matching configured languages displayed, with JS suppressed by TS |
| JS plus TS sources | TS only |
| JS plus `tsconfig.json` | TS only |
| `tsconfig.app.json` / `tsconfig.node.json` | TS only |
| `.tsx`, `.mts`, `.cts` | TS detected |
| `.jsx` | JS detected |
| `.cpp` plus `.h` | C++ only |
| `.c` plus `.cpp` plus shared `.h` | C and C++ |
| Only `.h` | Neither C nor C++ |
| Only `.hpp` | C++ |
| `build.gradle.kts` | Kotlin only |
| `build.gradle` | Java project/runtime hint |
| Java and Kotlin sources together | Both displayed |
| Sources only inside `src/` | No recursive language detection |
| Only `node_modules/` | No JS module |
| Only an F# `.fsproj` | No C# label |
| Supported manifest-only fixtures | Swift, Rust, Python, Go, PHP, Dart, Zig, Ruby, Java detected |
| Virtualenv / Ruby version variables in an empty directory | No language modules |
| TS with an unavailable Node command | TS icon/name without a fake version or `Node` version label |

## Real installed toolchains

These versions were obtained by the configured modules from installed tools in
separate source fixtures. They are the values displayed by the theme, not a list
of SDK versions promised on other machines.

| Language | Actual displayed version |
| --- | --- |
| Swift | 6.4 |
| Rust | 1.99 |
| Java | 25 |
| C / C++ | 21.0 / 21.0 (Clang) |
| Python | 3.11 |
| JavaScript | Node 24.14 |
| TypeScript presentation | Node v24.14.0; not a TS compiler version |
| Ruby | 2.6 |

Kotlin, Go, Zig, .NET, PHP, and Dart were **not tested against real installed
toolchains**. Their detection and format/parser checks used simulated output.

## Existing prompt behavior

A user-supplied Terminal.app screenshot also confirmed basic interactive rendering
before the TS icon update: C, C++, Java, Rust, Python, and JS/TS icons and version
labels were visible; Go displayed its icon/name without a version. Removing the
TS test file changed the displayed module back to JS. This is evidence of basic
Terminal.app operation, not a comprehensive Oh My Zsh integration test. The screenshot
contains personal terminal information and is not included in the public assets.

| Scenario | Verified behavior |
| --- | --- |
| Git clean repository | Branch shown; no dirty status markers |
| Modified and untracked files | `!1` and `?1` shown |
| Staged modification | `+1` shown |
| Local branch ahead of an upstream ref | `⇡1` shown |
| Deep directory | Three path components retained with `…/` truncation |
| Successful command | Arrow uses v1's `#9ECE6A` |
| Failed command | Arrow uses v1's `#F7768E` |
| 1000 ms / 2400 ms duration input | Duration hidden / `2s` displayed |
| Local clock and layout | Clock present; both prompt lines present |

Other Git state combinations, interactive cursor editing, terminal resize/wrap
behavior, and Oh My Zsh plugin interactions were not exercised. Git status
configuration itself is unchanged from v1.

## Swift timeout and performance

A fixture `swift` executable deliberately exceeded the global 3000 ms timeout.
The Starship invocation returned after **3010.78 ms**. Its language icon/name
remained, the unavailable version was omitted, and the second prompt line still
rendered. Timeout messages can be handled by Starship's logging rather than
appearing on stderr; the check used elapsed time and rendered behavior.

Performance was measured using actual installed tools, not stubs. Each case had
one warm-up followed by 12 interleaved v1/v2 subprocess invocations. Measurements
include Starship process startup and rendering; they do not measure Terminal.app
startup or Oh My Zsh initialization.

| Directory | v1 median | v2 median | v1 sample p95 | v2 sample p95 |
| --- | ---: | ---: | ---: | ---: |
| Plain | 5.43 ms | 5.68 ms | 6.91 ms | 6.65 ms |
| Swift | 93.49 ms | 94.12 ms | 95.23 ms | 95.13 ms |
| Rust | 22.24 ms | 22.29 ms | 22.92 ms | 22.53 ms |
| Swift + Rust + Java | 98.42 ms | 98.88 ms | 104.48 ms | 141.34 ms |

With 12 samples, nearest-rank p95 is the largest sample. The mixed-directory
outlier is retained in the table. The small median differences suggest little
added overhead in these local cases, but this does not establish a universal
latency bound. Cold toolchain startup, missing tools, version-manager downloads,
large directories, and network filesystems were not benchmarked.

## Preview provenance and remaining limits

`assets/preview.png`, `swift.png`, `rust.png`, and `mixed.png` were rendered from
real candidate Starship output with a Nerd Font. Paths are anonymous demo paths;
Git status comes from disposable repositories. Exit status and duration were
supplied as illustrative CLI inputs. The images were visually inspected for
clipping, icon rendering, and preservation of the original color/layout choices.

`assets/web.png` shows actual JS and TS fixture prompts after both icons were
aligned to the Devicons family. The displayed numbers are real Node.js runtime
versions. The new TS glyph was verified in the font and the rendered preview.

A user reported slowness in OneDrive project directories. Local small JS/TS
fixtures had warm medians of about 16/18 ms over six samples. No identical-project
OneDrive-versus-local comparison was performed, so the reported cause remains
unconfirmed and no synchronization-related fix is claimed.

The following remain explicitly unverified or unimplemented:

- Comprehensive Oh My Zsh end-to-end operation, including plugin interactions.
- Windows, Linux, other shells, and older Starship/font versions.
- Real SDK behavior for Kotlin, Go, Zig, .NET, PHP, and Dart.
- A strict three-language cap, aggregate relevance ranking, and a `+N` counter.
- Automatic identification of an Xcode-only project root or arbitrary TS config filenames.
- TypeScript compiler version discovery and Bun/Deno-aware TS runtime selection.

For installation, backup, restore, and customization, see [README.md](README.md).
