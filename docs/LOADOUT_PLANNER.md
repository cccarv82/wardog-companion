# Complete-kit planner

The planner uses the active catalogue's raw item records, equipment statistics and weapon caliber joins. Legacy catalogues recover these fields only when the revision, declared build and complete nine-file source receipt exactly match an embedded reviewed snapshot. Both importers preserve the same information for new catalogues. No player profile, screenshot or game asset is embedded in these records.

## What is optimized

The selected primary weapon, accessories, sidearm, loaded-magazine type, reserve ammunition, specialist and existing cargo remain fixed. A bounded search jointly compares eligible helmets, body armor, vests, backpacks and four medical/smoke packages. Gear marked Keep is preserved. Up to three choices are returned, ordered by the selected priorities, then replacement cost and published weight. Changing profile constraints or planner inputs invalidates outstanding background results.

Mobility is `1 / (1 + published_kg / 15)`. Protection combines the first published armor stage with torso/head policy weights of 70/30. Support rewards medical quantities and smoke coverage, capped at one. These policy scores are relative preferences, not measured speed, damage prevention, heal rate or tactical superiority. Unknown mass means only the published subtotal can be compared. Any unknown carried mass prevents a hard maximum-weight guarantee. The search is not a universal optimizer of weapon choice, firing performance, conditional Ghillie effects or every possible utility combination.

Progression eligibility follows the active snapshot's five supported tracks; satisfying a level requirement is not proof of paying an unlock fee. Unlock payments, discounts, ownership of worn gear and server-specific vendor restrictions are not included. Attachment ownership restrictions remain active. Unmodeled or missing data is never made free to fit a budget.

## Cost and inventory accounting

The total is an itemized replacement receipt: weapon, installed accessories, all full loaded magazines, loose ammunition, worn gear, specialist and consumables. A source price for a fully loaded magazine includes its rounds; loose rounds are counted once. A magazine's published item mass is counted once rather than adding ballistic projectile mass. Partly consumed magazine contents are not discounted in the replacement receipt. A separate explicit checkout credit supports known owned/bundled items. Budget checks use replacement cost minus this credit, while unresolved prices still prevent verification. Credits apply only to the current exact kit; edits clear the credit and automatic alternatives do not inherit it. No ownership or discount is inferred automatically.

Spare magazines count toward storage; the installed magazine does not. The reviewed C4 configuration carries one charge on the equipped detonator and the remainder in backpack stacks. One battery can be mounted in a battery-powered specialist tool. Spare batteries occupy backpack storage. Quickslot shortcuts do not duplicate stored items. Armor, helmet, vest, backpack and specialist items occupy their equipment positions. Vests do not add backpack storage.

Item footprint, maximum stack and backpack internal dimensions are separate source fields. A bounded backtracking packer checks rectangular layouts and rotation, respecting the Pouch's vertical-placement restriction. Capacity alone does not prove fit. Nonrectangular layouts with an unspecified blocked-cell mask remain unverified and do not enter automatic suggestions. Sling/storage variants, generic specialist-resource behavior, irregular inventory masks and loose-reload/internal-magazine weapons require additional modeling; unsupported configurations are marked instead of silently certified.

## Reviewed internet supplements

`data/loadout-supplements.json` records values, URLs, scope and replacement policy. Complements apply only to the two reviewed source revisions, can be disabled, and never silently override manual values or newer unknown revisions.

- [BULKHEAD, Minor Balance Patch 0.31](https://store.steampowered.com/news/app/1867240/view/679641571029680706): selected updated purchase prices, including Bandage $180 and Individual First Aid Kit $750. These are patch-scoped overlays, not a new extraction.
- [WARDOGS Tracker ammunition table](https://wardogstracker.gg/database/ammunition): selected vendor bundle prices converted to per-round replacement values. The site declares build 26706134; the raw catalogues remain older snapshots.
- [WARDOGS Wiki Galil table](https://wardogs.wiki/Galil) and [WARDOGS Hub attachment table](https://wardogshub.gg/attachments/): Tricon 1.5x purchase price $650, missing from our raw source. Community attribution remains explicit.
- [MetaBot armor/weight guide](https://metabot.gg/en/wardogs/guides/armor-and-weight-guide) and [Clutchbase](https://clutchbase.app/wardogs/database): selected missing helmet weights and storage/name cross-checks. Observed/community values do not establish current-build behavior.
- [WARDOGS Tracker Bandage](https://wardogstracker.gg/database/equipment/bandage) and [IFAK](https://wardogstracker.gg/database/equipment/individual-first-aid-kit): nominal healing metadata. Application time and actual effective healing are not assumed.
- [Community Season 3 vendor table](https://wardogscalculator.com/): selected missing weapon prices, with unverified build attribution.

No current, independently verified inventory mass for loose rifle ammunition was found. Ballistic `massKg` is projectile mass, not carried cartridge/box weight, and is deliberately not used to fill this gap. Generic item duration, healing timing and exact conditional equipment stacking remain outside the model.

Subsequent player screenshots display an 80-round AP stack at **0 kg**. This is recorded as rounded UI evidence in `data/loadout-ui-observations.json` and shown alongside the unresolved mass, rather than being treated as an exact per-cartridge measurement. The same receipt records the displayed Medium-class effects (speed −12%, jump −10%, sway +8/+10%, stamina regeneration −35%, ADS +5%) without replacing source multipliers with rounded percentages.

## Reference receipt

The reviewed example uses Galil, Hexagon Brake, Tricon 1.5x, TDG Vertical Foregrip, three full 35-round AP magazines including the installed one, 80 loose AP rounds, Level 2 armor and helmet, Small Tac Vest, Operator/Medium Backpack, Remote Detonator, one mounted plus nine stored C4 charges, five bandages and four M67 grenades. Item counts are reconstructed from the supplied image; gear and ammo type were confirmed separately.

Independent source values total **$11,990** and **22.08 kg of published item mass**, rounding to the screenshot's **22.1 kg**. The packing model uses **15 of 15 cells**. Loose-ammo mass is still unknown, so matching the displayed subtotal does not establish complete carried-weight validation. Replacing published values with a fitted residual is prohibited.

The second, medical reference keeps the same weapon and protection, uses 160 loose AP rounds, a Defibrillator with one standard battery, a spare High Capacity Battery, ten bandages, three Stim Pens and an Emergency Resuscitator. It totals **$12,060 replacement value**, **20.96 kg of published mass** (displayed as 21.0 kg), and **15/15 storage cells**. The observed checkout is **$11,910**. The reference explicitly carries the observed **$150 checkout credit**, equal to one standard battery's price; the reason for the billing difference is unverified and is not generalized to other kits.

`--loadout-audit-output <path.json>` exports this receipt, coverage flags and four priority scenarios without opening a window or touching a player profile. The exact reviewed build/revision must pass the receipt regression. Other snapshots report their differences rather than claiming to match the same photo.

## Shopping workflow (1.4.1)

Set the total budget, select a quick priority profile and press Build shopping list. The first eligible suggestion becomes the displayed kit automatically; alternative buttons preserve the other suggestions. Editing constraints invalidates the alternatives, so build again after changing a preference.

Buy & pack groups quantities and replacement prices. Loaded rounds are folded into loaded-magazine purchases; loose reserves remain separate. Mounted and stored supplies share one purchase row with placement notes. Ready checkmarks and Only missing are session-only preparation aids, reset when kit contents change, and do not represent inventory ownership or discounts. The summary remains the full-kit checkout amount, not the cost of unchecked rows. Detailed controls and provenance remain under Customize kit & advanced settings.
