# Modeling limits — 1.1

- Source: a pinned community snapshot of game-file values, not live server/account data. Unknown values remain unknown.
- 40 weapon records include two test/vehicle records excluded from rankings. All 298 source attachment records are searchable; that does not establish fit or modeled support for every combination.
- Automatic suggestions use explicit compatibility and supported handling effects with conservative stacking. Conditional bipod deployment and unsupported operations are excluded.
- Weapon-attachment recommendations do not incorporate worn equipment or character weight penalties. The separate Loadout planner totals published item weights and replacement prices, checks source-backed storage geometry and compares gear with explicit heuristic priorities. Unknown carried mass is not replaced by ballistic projectile mass. Protection scores are not predicted damage reduction; support scores are not measured healing throughput. Player skills and conditional gear effects remain unmodeled.
- Raw TTK uses hypothetical target HP, ideal hits and published RPM. It excludes armor/body multipliers, misses, reloads, trigger/burst gaps and flight time. It is not measured game kill time.
- Cubic falloff interiors lack source tangents and are excluded. Recoil index is a pattern statistic, not validated overall controllability.
- Spending gain is a weighted preference score under fixed constraints. The 70/95% thresholds are app policies, not performance guarantees.
- Part budget excludes weapon, unlock fees, ammunition and unchanged equipment. Remaining purchase cost is a separate view.
- Profile currently includes Overall and four infantry roles with a 100-level input cap. Driver/Pilot and level-150 equipment progression are outside this release.
- New source revisions omit separately reviewed community muzzle links until revalidated; update review discloses that coverage reduction.
- Patch impact requires a usable previous dataset. It does not infer history or prove a live game buff/nerf, and it never silently swaps saved parts.
- Runtime dataset validation is structural. A user-edited derived catalogue is not cryptographically authenticated; the official update path verifies original file hashes against the pinned source manifest.
- OCR is experimental, local and confirmation-based. A supported Windows OCR language is required; fullscreen/resolution/occlusion can affect capture. Manual selection remains available.
- Global shortcuts can be owned by another copy or application. Close earlier instances and restart; Minimize is the fallback.
- Prior in-game behavior was player reported. New release desktop tests are not a new in-game numerical validation campaign.

- Role/range sight bands, capacity floors and six-factor handling priorities are deterministic policies, not measured combat performance. Source zoom settings are not assumed to describe full variable optical zoom. See docs/RECOMMENDATIONS.md.
- Existing saved parts are preserved across the model update. Explicit choices can override contextual defaults; mismatches are explained. Unchanged slots remain unconfirmed.

- Missing prices do not exclude recommended attachments. Known subtotals remain budget-constrained; incomplete totals and budget fit are marked unknown. Spending tiers compare fully priced setups only.
