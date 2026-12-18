# Linux pull requests worth reviewing

[Arch Linux setup](arch-linux.md) · [Search the PR index](linux-pulls.csv) · [Live upstream list](https://github.com/walidboulanouar/freefall/pulls)

**Start with capture and privacy.** For KDE Plasma, compare [#1705](https://github.com/walidboulanouar/freefall/pull/1705) with [#1676](https://github.com/walidboulanouar/freefall/pull/1676) before changing PipeWire. For Hyprland, check [#1358](https://github.com/walidboulanouar/freefall/pull/1358) for stop-shortcut support. For X11, check [#1120](https://github.com/walidboulanouar/freefall/pull/1120) before testing with sensitive windows. These are proposed changes. This review adds documentation only.

## What was tested on Arch

Five PR descriptions explicitly report Arch Linux testing. These are the authors’ results. The [index](linux-pulls.csv) labels CachyOS reports separately.

| PR | Reported setup | What the evidence supports |
|---|---|---|
| [#1705](https://github.com/walidboulanouar/freefall/pull/1705) | Plasma 6.8.4, Wayland, PipeWire 1.6.12 | The author tested buffer negotiation, frame consistency and disconnects on a private PipeWire server. The interactive KDE AppImage test preceded the rebase. Repeat it on the final build. |
| [#1143](https://github.com/walidboulanouar/freefall/pull/1143) | GTK 3, AT-SPI, translated locale | The localized button test needed an isolated X display and a manually started registry. This fork already calls `GetName` in [atspi_dbus.rs](../clients/linux/src/atspi_dbus.rs). Compare [#1334](https://github.com/walidboulanouar/freefall/pull/1334) before porting anything. |
| [#842](https://github.com/walidboulanouar/freefall/pull/842) | Python 3.12 | Corrects the platform fallback for a client that omits its OS. The author reports one unrelated Codex discovery test failure. [#1984](https://github.com/walidboulanouar/freefall/pull/1984) isolates that test. |
| [#558](https://github.com/walidboulanouar/freefall/pull/558) | Distribution Rust toolchain | The shared voice pipeline ran against a fake microphone. Check [#559](https://github.com/walidboulanouar/freefall/pull/559) for physical input. |
| [#559](https://github.com/walidboulanouar/freefall/pull/559) | Hyprland host, PipeWire microphone, Xvfb | A real microphone supplied audio. The author did not test concurrent Wayland capture or physical Escape presses. |

The last two PRs are stacked. Review [#558](https://github.com/walidboulanouar/freefall/pull/558) first, then the Linux recorder in [#559](https://github.com/walidboulanouar/freefall/pull/559). The current Linux CLI takes typed requests. The GTK desktop prompt in [#1204](https://github.com/walidboulanouar/freefall/pull/1204) mentions Arch packages, but that package hint is separate from the five test reports.

## Capture and privacy

| Symptom or risk | Where to look in this fork | Upstream options and a useful test |
|---|---|---|
| First frame never arrives | [pw.rs](../clients/linux/src/pw.rs) · [portal.rs](../clients/linux/src/portal.rs) | The fork already waits five seconds and supports stream serials ([#1024](https://github.com/walidboulanouar/freefall/pull/1024), [#1222](https://github.com/walidboulanouar/freefall/pull/1222)). For a fixed 60 fps COSMIC source compare [#1999](https://github.com/walidboulanouar/freefall/pull/1999) and [#1003](https://github.com/walidboulanouar/freefall/pull/1003). For niri compare [#2005](https://github.com/walidboulanouar/freefall/pull/2005) with [#1857](https://github.com/walidboulanouar/freefall/pull/1857). The [#2005](https://github.com/walidboulanouar/freefall/pull/2005) author reports the original timeout and a successful patched dry run on CachyOS. |
| Stale image after resize or disconnect | [portal_dbus.rs](../clients/linux/src/portal_dbus.rs) · [pw.rs](../clients/linux/src/pw.rs) | [#1676](https://github.com/walidboulanouar/freefall/pull/1676) and [#1705](https://github.com/walidboulanouar/freefall/pull/1705) overlap. Resize the shared window and close the producer. Confirm the next capture cannot reuse the old image. |
| Picker repeats or shares the wrong window | [portal.rs](../clients/linux/src/portal.rs) | Compare [#2062](https://github.com/walidboulanouar/freefall/pull/2062) and [#1486](https://github.com/walidboulanouar/freefall/pull/1486) for cancellation. Wayland does not prove ownership of the selected window. [#431](https://github.com/walidboulanouar/freefall/pull/431) compares sizes, which can match two windows. [#991](https://github.com/walidboulanouar/freefall/pull/991) refuses unverified capture. Test with two equally sized, non-sensitive windows. |
| Background cannot bind a stop key | [monitor.rs](../clients/linux/src/monitor.rs) | For GNOME registration, [#1640](https://github.com/walidboulanouar/freefall/pull/1640) and [#1666](https://github.com/walidboulanouar/freefall/pull/1666) propose different desktop ID fixes. For Hyprland, [#1358](https://github.com/walidboulanouar/freefall/pull/1358) proposes a confirming key press. [#1684](https://github.com/walidboulanouar/freefall/pull/1684) handles loss of the binding. Verify that loss stops the run. |
| X11 Private capture leaks pixels or misses the target | [x11.rs](../clients/linux/src/x11.rs) · [windows.rs](../clients/linux/src/windows.rs) | Test partial repaint after resize ([#1120](https://github.com/walidboulanouar/freefall/pull/1120)), overlapping windows ([#1986](https://github.com/walidboulanouar/freefall/pull/1986), [#1422](https://github.com/walidboulanouar/freefall/pull/1422)) and a target on display two ([#1404](https://github.com/walidboulanouar/freefall/pull/1404), [#1417](https://github.com/walidboulanouar/freefall/pull/1417)). Use a distinct color in the unrelated window. |

## Input, planning and packaging

- **Typing into GTK and Qt.** [AT-SPI insertion](../clients/linux/src/atspi_dbus.rs) counts Unicode characters. [#953](https://github.com/walidboulanouar/freefall/pull/953) proposes byte lengths. [#2004](https://github.com/walidboulanouar/freefall/pull/2004) reports that Qt needs UTF-16 units and handles both toolkits. Read back `café 李🙂` in each. Also test missing edit support ([#1980](https://github.com/walidboulanouar/freefall/pull/1980)), ambiguous controls ([#1985](https://github.com/walidboulanouar/freefall/pull/1985)) and selected text ([#2036](https://github.com/walidboulanouar/freefall/pull/2036)).
- **Linux shortcuts.** The [Rust client](../clients/README.md#linux-client) sends its platform, but [local_platform()](../src/freefall/platforms.py) still defaults to macOS on Linux. Compare [#842](https://github.com/walidboulanouar/freefall/pull/842), [#405](https://github.com/walidboulanouar/freefall/pull/405), [#1596](https://github.com/walidboulanouar/freefall/pull/1596), [#1599](https://github.com/walidboulanouar/freefall/pull/1599) and [#1689](https://github.com/walidboulanouar/freefall/pull/1689) using one explicit Linux session and one with no platform. Check Ctrl shortcuts and confirmation rules in both.
- **Background commands.** [#1992](https://github.com/walidboulanouar/freefall/pull/1992) routes requests to the planner so it can use numbered controls. [#2017](https://github.com/walidboulanouar/freefall/pull/2017) depends on that change. The [current runner](../clients/core/src/runner.rs) requires a private target for Background and rejects Drive. [#787](https://github.com/walidboulanouar/freefall/pull/787) and [#1940](https://github.com/walidboulanouar/freefall/pull/1940) propose consent changes.
- **Packaging.** [AppRun](../clients/linux/packaging/AppRun) starts the local brain. [#1918](https://github.com/walidboulanouar/freefall/pull/1918) and [#1920](https://github.com/walidboulanouar/freefall/pull/1920) target a glibc 2.35 ceiling. [#1919](https://github.com/walidboulanouar/freefall/pull/1919) builds with a 2.34 baseline and checks Ubuntu 22.04. Compare the same AppImage on Arch and an older distribution before choosing a recipe. No reviewed PR adds a `PKGBUILD`.
- **Desktop alternatives.** [#1204](https://github.com/walidboulanouar/freefall/pull/1204) offers a small GTK prompt. [#1294](https://github.com/walidboulanouar/freefall/pull/1294) and [#1762](https://github.com/walidboulanouar/freefall/pull/1762) target X11. [#1916](https://github.com/walidboulanouar/freefall/pull/1916) targets KDE, [#2102](https://github.com/walidboulanouar/freefall/pull/2102) uses a separate GNOME desktop and [#1706](https://github.com/walidboulanouar/freefall/pull/1706) proposes a Tauri shell. [#1958](https://github.com/walidboulanouar/freefall/pull/1958) is a separate Live voice proposal. These features require their own builds and tests.

## How to use the index

The **18 December 2026, 10:34 UTC** snapshot covers **1,448 open upstream PRs**, including drafts. The review compared titles, descriptions and changed paths from each head’s merge base with [upstream main](https://github.com/walidboulanouar/freefall/commit/67d375713405aab12cea4bc5eadab121d822af71). The local comparison used [this fork](https://github.com/aryansondharva/freefall/commit/f4c69872f839748644ac91de5f406e61d801d56b). Closed PRs and issue discussions fall outside the snapshot.

Search [linux-pulls.csv](linux-pulls.csv) for a filename such as `pw.rs`, a desktop name or `Arch Linux`. Each row has a proposal summary, selected changed paths, draft status, an upstream link and the head revision at review time.

| Scope | Rows | How to use it |
|---|---:|---|
| Linux | 132 | Start here for Linux features, fixes, tests and distribution work. |
| Related | 52 | Check shared client behavior, platform-specific tests and Python changes that can affect Linux. |
| Overlap | 55 | Check for conflicts. These are mostly other platforms’ PRs that touch Linux files or shared code. |

The 239 rows include all 107 PRs changing `clients/linux/`, every PR with a changed path containing `linux`, and every change under `clients/core/src/`. The categories count each PR once. For work outside those paths, inclusion reflects a review of Linux relevance. Merely running a test on a Linux CI machine does not qualify a PR. New paths in the index may exist only in a contributor’s branch.
