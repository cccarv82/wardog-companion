# WARDOGS Companion 1.4.1 — shopping list first

- Reorganized the planner around budget, four quick preference profiles and one Build shopping list action. The recommended kit opens automatically; alternatives remain one click away.
- Added grouped purchases with quantities, total and unit prices, loaded-ammunition labels, ready checkmarks and an Only missing filter. Mounted and stored supplies combine into one purchase quantity. Checkmarks are session-only and never alter ownership, discounts or full-kit totals.
- Moved detailed editing, source inspection and precise priorities behind customization. Incomplete prices, unverifiable weights, budget and storage problems remain visible.

# WARDOGS Companion 1.4.0 — complete-kit planner

- Added a native Loadout planner with a separate total budget, Mobility / Protection / Support priorities, optional hard weight limit, gear pins and a persistent kit editor. Background search offers up to three eligible, fully priced, grid-checked kits while keeping chosen weapons, accessories, ammo reserves and specialist equipment.
- Plan primary weapon, sidearm, ammunition, magazines, protective gear, vest, backpack, traversal gear, specialist tools and stored consumables. Itemized evidence and revision-scoped manual values keep unknown prices and carried weights explicit. Irregular/unknown backpack layouts do not enter automatic suggestions.
- Source-bound equipment records support the two reviewed legacy snapshots and both importers now retain equipment data. Official patch 0.31 and labeled community facts supplement selected fields without claiming a fresh extraction of Season 03. Disable supplements to compare the pinned source alone.
- The Galil/AP reference receipt matches $11,990. Published item weights total 22.08 kg, rounding to 22.1 kg; loose-ammo carried mass remains unverified. One mounted C4 plus nine stored charges fills the 15-cell Operator/Medium Backpack correctly.
- Added the medical reference with Defibrillator, mounted/spare batteries and support consumables: $12,060 replacement value, 20.96 kg published mass and 15 storage cells. Its observed $11,910 checkout is represented by an explicit $150 reference credit, without assuming a universal discount. Credits are editable and separate from full replacement cost.
- Home now explains when the owned-only filter has no marked attachments and offers an explicit action to include purchasable parts. Existing ownership settings are never silently disabled.
- Added `--loadout-audit-output` for noninteractive validation and a profile.json.v1.3.0.bak backup before first saving planner preferences.

# WARDOGS Companion 1.3.0 — configurable value tiers

- Added Tier list with Close / Medium / Long range, all-class / within-class comparison, factory / best-accessory setups and persistent preferences.
- Adjust TTK, recoil and purchase-cost weights and target HP. Selected weapons show parts, price provenance and revision-scoped manual weapon prices. Unknown prices generate conservative tier intervals; incomplete comparisons are labeled.
- Build optimization runs in background workers, cached by distance and invalidated on catalogue changes. Profile migration retains saved setups and creates a legacy backup when tier preferences are first saved.
- Added a standalone offline browser artifact, generated from the native engine and checked against Rust rankings during packaging. Browser preferences stay separate from the app.
- Weapon prices are imported from exact vendor IDs. Legacy price receipts require a matching revision, build and items hash. Six optional player-reference prices are explicitly marked as build-unverified.
- The bundled catalogue remains build 25937608. The release browser artifact uses build 26615518 from the installed external catalogue. Neither is represented as a fresh Season 03 extraction.

# WARDOGS Companion 1.2.4 — cursor click feedback

- Click assist displays a soft orange ring around the cursor after completed clicks. Each pulse expands and fades over 240 ms, grouping fast clicks into a readable rhythm.
- Feedback runs on a separate worker and uses a transparent, nonactivating Windows overlay. It stops when click assist stops and stays idle until clicks are sent.
- Added `--preview-click-feedback` for a three-second visual preview without mouse input. Exclusive fullscreen overlay visibility remains unverified.

# WARDOGS Companion 1.2.3 — Muzzle recommendations restored

- Restores 120 reviewed weapon–muzzle links across 24 weapons for game-data build 26615518, revision f9b691066b71d0c378a58d08a181b475e6eaffd8. Existing affected external catalogues recover their links when loaded. Python and Rust importers require the exact reviewed revision, build and all nine source-file hashes.
- Recommendations again consider eligible Muzzles alongside sights, foregrips and magazines. AK-74 and TCX-SPR were checked in the installed app with Control and Medium range.
- Saved parts stay available until you choose **Update setup** or another recommendation action. The main panel explains missing Muzzle compatibility when a dataset has no verified links.
- Revalidation compares current published community compatibility lists and four attachment effects with the pinned source records. The community site does not declare a game build. No in-game fit or live-server balance validation is claimed.
- The bundled catalogue remains build 25937608. This patch also repairs the separately downloaded build 26615518 without replacing its weapon statistics, prices or unlocks.

# WARDOGS Companion 1.2.2 — continuous Click assist

- Removed the automatic ten-second stop. Click assist continues until F8 is pressed again, the cursor moves beyond the existing tolerance or the foreground window changes.
- Esc, disabling the feature, input rejection and normal app shutdown still stop input. No automatic restart is introduced.
- Updated the Settings instructions and active status text. The live counter and last-attempt total remain available.

# WARDOGS Companion 1.2.1 — Click assist status at a glance

- The main panel and compact Play view show Auto click: Off, Ready or Clicking, outside the scrolling build content.
- While clicking, a live counter shows completed mouse down/up pairs successfully sent through Windows input. This is not a count of clicks accepted by the game.
- The counter resets when a new attempt starts and retains the last attempt's total after stopping. It is not saved to your profile.
- Status refreshes four times per second independently of the click worker; all existing stop controls remain unchanged.

# WARDOGS Companion 1.2.0 — optional Click assist

- Enable Click assist in Settings for the current session; position the cursor over the team button and press F8 to start or stop.
- Esc, cursor movement, a foreground-window change, disabling the feature or a 10-second attempt limit also stops input.
- Requested click interval: 2–100 ms, default 2 ms, using a Windows high-resolution waitable timer when available. Timing and game acceptance are not guaranteed.
- Input is restricted to the foreground WardogsClient-Win64-Shipping.exe process. No injection, input hooks, game memory access or game-file changes are used. Team entry is not detected; stop when accepted.
- The feature is disabled on every launch. Existing builds, game data and profile settings remain unchanged.
- Corrected an outdated explanation that still described missing prices as excluded.

# WARDOGS Companion 1.1.1 — missing prices no longer hide useful gear

- All compatible, eligible attachments with supported effects can enter automatic recommendations, regardless of whether a purchase price is published. This covers every slot, Keep selections and preferred sights.
- Incomplete costs remain unknown. The known subtotal is checked against the budget; the app does not claim that the complete build fits it.
- Class/range recommendations and future-unlock suggestions keep missing total costs explicit.
- Spending tiers compare fully priced setups only and explain that scope; missing prices never restrict the main recommendation.
- Saved builds stay intact. Choose **Update setup**, or change goal/range, to recalculate.

Regression coverage includes the reported PP-19 Vityaz case: Medium range, levels 86/14/19/10/22 and a $2000 parts budget now consider the unpriced Tricon 1.5x Compact Prism Scope. Price availability does not imply ownership, level eligibility or effect support.

# WARDOGS Companion 1.1.0 — builds with a purpose

Recommendations now consider what the weapon is for, not just which parts improve three stats.

- **Role-aware sights:** Auto uses the weapon role; optional Close / Medium / Long settings use explicit sight bands. Long-range snipers no longer automatically receive a reflex for its ADS bonus.
- **Protected magazine capacity:** the automatic model uses a published default capacity when available, otherwise documented class floors. Smaller magazines no longer win solely through recoil/aim-time bonuses.
- **Contextual handling:** recoil, aim time, spread, equip speed and aim sway contribute with priorities adjusted for precision weapons, range and published recoil-axis balance.
- **Conservative scope support:** one ordinary multiplier is supported; isolated additive aim time requires a known base. Ambiguous stacking still fails closed.
- **Consistent recommendations:** class/range builds, spending alternatives and useful unlocks follow the same context. Precision weapons display relevant handling metrics.
- **Your choices stay yours:** saved parts are preserved on upgrade. Choose **Update setup**, or change the goal/range, to apply the new rules. Keep, ownership, explicit sight/capacity preferences and budget remain enforced.

The interface adds one compact range selector, defaulting to Auto. Method and policy details stay behind Why this setup? and in the documentation. Identical parts can still be correct for several weapons; recommendations are never randomized for variety.

Download **WARDOG-Companion-1.1.0-Setup.exe**, the portable ZIP, and SHA256SUMS.txt from this release. Existing updater identifiers and profile paths remain compatible. The original profile is backed up before saving the new context fields.

These are source-backed models and explicit product policies, not measured in-game effectiveness. Scope optical quality, full variable zoom ranges, armor, skills, carried weight and sustained fire/reload performance remain outside the model. OCR is experimental. This release remains unsigned. See docs/RECOMMENDATIONS.md and VALIDATION.md.
