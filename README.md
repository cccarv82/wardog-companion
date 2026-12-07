<div align="center">
  <img src="assets/wardog.svg" width="112" alt="WARDOGS Companion shield" />
  <h1>WARDOGS Companion</h1>
  <p><strong>Your next setup. Less guesswork.</strong></p>
  <p>A focused Windows companion for WARDOGS, built with Rust.<br />Find eligible weapon setups, compare your options and spend smarter.</p>
  <p>
    <a href="https://github.com/cccarv82/wardog-companion/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/cccarv82/wardog-companion/actions/workflows/ci.yml/badge.svg" /></a>
    <a href="https://github.com/cccarv82/wardog-companion/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/cccarv82/wardog-companion?color=ff6e30" /></a>
    <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-ff6e30" /></a>
    <img alt="Platform: Windows x64" src="https://img.shields.io/badge/platform-Windows_x64-34434b" />
  </p>
  <p><a href="https://github.com/cccarv82/wardog-companion/releases/latest"><strong>Download for Windows</strong></a> · <a href="#get-started">Get started</a> · <a href="CONTRIBUTING.md">Contribute</a> · <a href="https://github.com/cccarv82/wardog-companion/issues">Report an issue</a></p>
</div>

---

## Make the choice. Get back to playing.

Your levels decide what is eligible. Your budget decides what is practical. Your goal decides what to prioritize.

WARDOGS Companion brings those decisions into a compact panel you can keep above the game or hide with a shortcut. Set your progression once, choose a weapon, and get a supported setup for **Control**, **Balanced** or **Agility**. Open the details when you want the reasoning; keep them out of the way when you play.

**Native Rust + Iced. Offline recommendations. No account. English interface.**

<p align="center">
  <img src="docs/images/companion.png" width="330" alt="The WARDOGS Companion panel showing a role-aware AMR 50 setup" />
  <img src="docs/images/spending.png" width="330" alt="Spend smarter screen showing Economy and Sweet spot attachment setups with prices and handling trade-offs" />
  <br /><sub>A real app screenshot. Spending gain is a model score, not measured combat performance.</sub>
</p>

## Features

| Question | What the companion does |
| --- | --- |
| **What can I use right now?** | Filters suggestions by your overall and infantry-role levels, explicit compatibility, budget and supported effects. |
| **What fits my playstyle?** | Adapts Control, Balanced or Agility to the weapon role and range, with appropriate sight bands and protected magazine capacity. |
| **Which weapon should I pick?** | Compares supported weapons within a class for ideal kill time and stability; offers Close, Medium and Long range suggestions. |
| **Is spending more worth it?** | Shows distinct Economy, Sweet spot and Maximum alternatives, actual part lists and modeled handling trade-offs. Duplicate tiers collapse. |
| **What do I still need to buy?** | Separates remaining purchases from assumed unpaid unlock fees. Track owned parts and already-paid unlocks. |
| **What should I unlock next?** | Highlights a useful future attachment when the model finds one under your constraints. |
| **Did the patch affect me?** | Compares your selected weapon, parts and calculated suggestion across datasets without silently replacing your setup. |
| **Can I trust this dataset?** | Shows its build, source revision and coverage; validates updates before offering installation and retains a previous dataset for rollback. |
| **Can it stay out of my way?** | Provides a pinned panel, compact play view and a global hide/show shortcut. |
| **How do I keep the app current?** | Checks the official GitHub release on demand, downloads and verifies its installer, then lets you choose when to install. |

The pinned 1.0 catalogue contains **40 weapon records and 298 attachment records**. Two test/vehicle weapons are excluded from rankings. Complete catalogue coverage does **not** mean every attachment combination has a supported recommendation model.

### Restored in 1.2.3: Muzzle recommendations

The app restores 120 reviewed Muzzle compatibility links across 24 weapons when loading the affected build 26615518 catalogue. Choose **Update setup** to recalculate an existing saved setup. The review is bound to the exact source revision and all nine input hashes. Compatibility comes from fresh community-list checks against the source attachment effects. In-game fit validation remains pending. See [source notes](SOURCES.md#muzzle-revalidation-for-build-26615518).

### New in 1.1: context before stats

A sniper setup should not choose a reflex just because it improves aim time. Automatic recommendations now constrain sights by role/range, protect magazine capacity, and balance six handling dimensions using weapon role and source recoil-axis information. Explicit kept parts and sight preferences remain yours.

After updating from 1.0, choose **Update setup** or change the goal/range to apply the improved model. Saved parts are preserved until you do. See [the recommendation policy](docs/RECOMMENDATIONS.md) for the precise bands, capacity fallbacks and limitations.

### Experimental: read the arsenal

With the WARDOGS arsenal in the foreground, **Ctrl + Shift + R** can read a visible weapon name using local Windows OCR. You confirm the match before switching weapons. A supported Windows OCR language is required; resolution, overlapping windows and fullscreen capture can affect recognition. Manual selection is always available.

## Get started

### Complete-kit planner

Open **Loadout planner**, set your budget, choose Balanced / Mobile / Protected / Support, then press **Build shopping list**. The recommended kit opens immediately; switch between up to three alternatives with one click. Your saved weapon setup and the game are unchanged.

**Buy & pack** groups every purchase by weapon, protective gear, ammunition and supplies. Each row shows quantity, item name, total price and unit price where applicable. Loaded magazines include their ammunition. Tick a row once its full quantity is ready, then enable **Only missing** to see what remains. Checkmarks last for this session and reset when the kit changes; they do not change attachment ownership or subtract from the full-kit budget.

**Customize kit & advanced settings** exposes the detailed editor, precise priorities, weight limit, gear pins and item evidence. **C4 example** reconstructs the reviewed $11,990 Galil/AP receipt with displayed 22.1 kg.

**Medic example** reconstructs the second supplied kit, distinguishes $12,060 inventory value from $11,910 checkout, and includes its mounted battery. An explicit, editable checkout credit records that observed $150 difference without assuming its cause or applying it to unrelated kits.

Reviewed official-patch and community supplements are enabled by default and clearly labeled as mixed-build estimates; they can be disabled. Recommendations require known replacement prices, saved progression eligibility and a verified rectangular backpack fit. Unknown inventory mass remains explicit and prevents strict weight-limit guarantees. The planner uses relative preference scores, not measured survivability or healing speed. See [the source notes](docs/LOADOUT_PLANNER.md).

### Tier list

Open **Tier list** from the home panel. Choose Close (25 m), Medium (100 m) or Long (300 m), then compare all classes or one class. Toggle **Best accessories** to compare maximum-progression setups. **Method & weights** adjusts ideal TTK, ten-shot recoil and purchase-cost weights, target HP and labeled reference prices. Select a weapon for the chosen parts and a revision-scoped manual weapon price. Preferences persist locally. Loadout calculations run in the background and are cached by distance until the dataset changes.

The release also includes an offline **TierList.html** browser artifact with matching filters, weights and local preferences. It contains a fixed, labeled data snapshot; it does not synchronize with the app or download updates. Unknown accessory prices remain variables and may produce tier intervals. ND means insufficient comparable data. These are relative analytical tiers, not in-game tactical validation.

1. Download **`WARDOG-Companion-1.4.1-Setup.exe`** from [Releases](https://github.com/cccarv82/wardog-companion/releases/latest). Install for your Windows user; administrator rights are not required. A portable ZIP is also available.
2. Set your **Overall, Assault, Medic, Recon and Support** levels and your attachment budget. Choose **Done**.
3. Pick a weapon and a goal. Leave Range on Auto for role-aware recommendations, or choose Close / Medium / Long. Use **Find my weapon** for a class/range recommendation or **Customize** to keep particular parts.
4. Choose **Hide & play**. Bring the panel back when you need it.

| Shortcut | Action |
| --- | --- |
| **Ctrl + Shift + Space** | Hide or show the companion |
| **Ctrl + Shift + R** | Read the foreground arsenal; experimental, confirmation required |

Only one interactive companion can run per Windows session. If it is already open, use Ctrl + Shift + Space to bring it back. Close older companion instances, including hidden ones, before opening this release. If another application owns a shortcut, the app reports it and Minimize remains available.

**Portable users:** extract the entire ZIP into a writable folder and open `wardog-companion.exe`. Keep `Data/` and `About/` with it. No installer, Python runtime or account is required to run the portable app.

### Installation and updates

- **Installer:** per-user installation, Start menu shortcut, optional desktop shortcut and standard Windows uninstallation. Uninstall requires the companion to be closed. Upgrades preserve the existing profile and external dataset.
- **App updates:** open **Settings → App updates**. Check, review the release notes, download, then choose **Install & close app**. Setup guides the installation. No startup polling or silent self-replacement.
- **Game-data updates:** open **Settings → Data & updates**. Review before installing. **Restore previous data** validates and restores the previous snapshot. This is separate from app updates.
- **Integrity:** the app accepts the expected installer asset from this repository, verifies its length and GitHub-provided SHA-256 digest, and checks it again before execution. Release downloads also include `SHA256SUMS.txt`.

**Version 1.0 is not digitally code-signed.** Windows may show an unknown-publisher or SmartScreen notice. Checksums verify file integrity; they do not replace publisher signing. If you prefer, inspect the source and build locally. Never disable Windows security to run the app.

Uninstalling leaves your local profile and retained external dataset in place. A portable copy is independent of an installed copy; close it before using the installed app.

<details>
<summary>Preview the Windows installer</summary>

![Branded dark Windows Setup wizard](docs/images/installer.png)

</details>

## Understand the recommendations

The companion is a decision aid built from a **pinned community snapshot of game-file data**, not live player or server data. Missing values stay unknown. Compatibility is explicit; it is never inferred from caliber alone.

- **Ideal TTK** uses hypothetical target HP, ideal hits, published fire rate and supported distance falloff. The first hit is at time zero. Armor, body multipliers, misses, reloads, trigger/burst gaps and projectile flight time are outside the calculation.
- **Stability and handling** use supported attachment effects and source recoil statistics. They are not measured overall controllability.
- **Spending gain** is a weighted handling score relative to the cheapest feasible setup. The 70% and 95% thresholds are app policies, not percentages of accuracy or combat power.
- **Attachment budget** counts selected-part prices, including owned-part value. It excludes the weapon, unlock fees, ammunition and unchanged slots; remaining purchase cost answers a separate question.
- **Progression** is entered manually. Skills, armor, carried-weight modeling, Driver/Pilot progression and a full equipment optimizer are outside 1.0. The level input cap is 100.

See [modeling limits](MODELING_LIMITS.md), [source provenance](SOURCES.md) and [release validation](VALIDATION.md) for the precise boundaries. The model audit checks invariants; it is not an in-game accuracy certification.

## Your profile stays on your PC

Settings are stored at `%LOCALAPPDATA%\WardogCompanion\profile.json`. Installing a new version does not replace that file. There is one active setup; switching weapons clears weapon-specific selections while keeping shared progression and ownership.

Recommendations work offline. Network requests occur only when you explicitly check or download updates from GitHub. There are no accounts, analytics or image uploads. Experimental OCR processes a single image locally and cleans up temporary captures.

The app does not read game memory, inject code or modify game files. Optional Click assist sends ordinary Windows mouse input while the WARDOGS client is in the foreground; it reads foreground process metadata to identify that client. It does not detect team availability or acceptance. This does not imply official anti-cheat approval.

## Build from source

**Supported target:** Windows x64. Install [Rust with the MSVC toolchain](https://www.rust-lang.org/tools/install), Visual Studio C++ build tools and a Windows SDK containing `rc.exe`. Python 3 is needed only for importer development/tests; [Inno Setup 7](https://jrsoftware.org/isinfo.php) is needed only to build the installer.

```powershell
git clone https://github.com/cccarv82/wardog-companion.git
cd wardog-companion
cargo build --release --locked
.\target\release\wardog-companion.exe
```

The pinned catalogue, required source fixtures and icon resources are included. Building does not require downloading a fresh game-data snapshot. The build script embeds the executable icon and Windows version information. Set `RC` to the resource compiler path if your SDK is installed in a custom location.

### Validate a change

```powershell
New-Item -ItemType Directory -Force .local | Out-Null
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --release --locked
python tools/test_update_data.py
```

The native app can export a bundled-data model audit without opening the UI:

```powershell
.\target\release\wardog-companion.exe --audit-output .local\ranking-audit.json
```

[CONTRIBUTING.md](CONTRIBUTING.md) covers the PR workflow, project structure, UI principles and data changes. [Release engineering](docs/RELEASING.md) covers portable packaging and the installer.

## Contribute

Bug reports, clearer explanations, source-backed corrections and focused PRs are welcome. Start with [the contribution guide](CONTRIBUTING.md), check [open issues](https://github.com/cccarv82/wardog-companion/issues), and discuss larger changes before implementing them.

Our product rule is simple: **powerful decisions, minimal interruption.** New capabilities should earn their place on screen. Keep the main panel small; put supporting detail one step away.

Please follow our [Code of Conduct](CODE_OF_CONDUCT.md). Report security problems using [the security policy](SECURITY.md).

## Credits and license

Created by [Carlos Carvalho](https://github.com/cccarv82), with contributions welcome from the community.

- **App code and original artwork:** [MIT](LICENSE).
- **Primary game-data source:** [warpuppies/wardogs-data](https://github.com/warpuppies/wardogs-data), pinned to `e4ca3e9f1c48d980ba531202642884c358208304`, declared build `25937608`. Its [Unlicense](data/WARDOGS-DATA-LICENSE.txt) is included separately.
- **Supplemental compatibility research:** publicly observable WARDOGS WEAPONS comparisons, reviewed for this snapshot. Scope, unresolved joins and limitations are documented in [SOURCES.md](SOURCES.md).
- **Built with:** [Rust](https://www.rust-lang.org/), [Iced](https://iced.rs/) and [Inno Setup](https://jrsoftware.org/isinfo.php).

Game names, trademarks and underlying game content belong to their respective owners. This independent community project is not affiliated with BULKHEAD, Team17 or WARDOGS WEAPONS. Bundled data is not relicensed under the app's MIT license. No game binaries, icons or textures are distributed.

### Optional Click assist (Windows)

A soft orange ring expands and fades around the cursor while completed clicks are being sent. Fast clicks are grouped into approximately four visible pulses per second. The transparent Windows overlay follows the cursor without taking focus or receiving mouse input. It may be hidden in exclusive fullscreen mode. `wardog-companion.exe --preview-click-feedback` previews the animation for three seconds without sending mouse input.

In Settings, enable **Click assist** for the current session. Put the cursor on the team-selection button in WARDOGS and press **F8** to start or stop repeated left clicks. **Esc**, moving the cursor more than four pixels, switching foreground windows, or disabling the feature also stops. There is **no automatic time limit**. Press F8 again to start a new attempt. Stop when accepted; the app cannot detect team entry.

The requested start-to-start interval is adjustable from **2 to 100 ms**, defaulting to 2 ms. Each press lasts at least a requested 1 ms, with a release before the next press. Windows scheduling and the game's input handling determine actual timing and accepted clicks; there is no guarantee of 500 accepted clicks per second or improved queue priority. The feature uses a high-resolution waitable timer when available, without busy-spinning. It is off at every launch and does not register itself to start with Windows.

The main panel and compact Play view show **Auto click: Off / Ready / Clicking** with a live **clicks sent** counter. This counts completed mouse-button pairs sent through Windows, not game-accepted clicks. Each attempt starts at zero; the last total stays visible after stopping until a new attempt or app restart.
