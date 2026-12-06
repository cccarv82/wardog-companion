//! Source-bound, configurable value tiers. Unpublished prices remain variables.
use crate::{
    catalog::Catalog,
    engine::{Engagement, Profile},
    lab,
    range::Reach,
    ranking,
    reference::{Price, Reference},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, LazyLock},
};

pub const ALL_CLASSES: &str = "All classes";
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub reach: Reach,
    pub class: String,
    pub accessories: bool,
    pub hp: u32,
    pub weights: [u8; 3],
    pub references: bool,
    pub prices: BTreeMap<String, f64>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            reach: Reach::Medium,
            class: ALL_CLASSES.into(),
            accessories: false,
            hp: 100,
            weights: [40, 40, 20],
            references: true,
            prices: BTreeMap::new(),
        }
    }
}
impl Settings {
    pub fn normalize(&mut self) {
        if ![100, 150, 200].contains(&self.hp) {
            self.hp = 100;
        }
        for value in &mut self.weights {
            *value = (*value).min(100);
        }
        self.prices
            .retain(|_, price| price.is_finite() && *price >= 0.);
    }
    pub fn price_key(revision: &str, id: &str) -> String {
        format!("{revision}/{}", id.to_lowercase())
    }
}

#[derive(Deserialize)]
struct PriceEvidence {
    snapshots: Vec<PriceSnapshot>,
    reference_prices: BTreeMap<String, f64>,
}
#[derive(Deserialize)]
struct PriceSnapshot {
    revision: String,
    game_build: String,
    items_sha256: String,
    prices: BTreeMap<String, f64>,
}
static PRICES: LazyLock<PriceEvidence> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/tier-price-evidence.json"))
        .expect("Reviewed tier price evidence")
});

#[derive(Debug, Clone, Serialize)]
pub struct Part {
    pub id: String,
    pub name: String,
    pub slot: String,
    pub price: Option<f64>,
    pub factory: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct UnknownPrice {
    pub name: String,
    pub quantity: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Build {
    pub known_cost: f64,
    pub unknown: BTreeMap<String, UnknownPrice>,
    pub recoil: Option<f64>,
    pub parts: Vec<Part>,
    pub notes: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Candidate {
    pub id: String,
    pub name: String,
    pub class: String,
    pub distance: u32,
    pub damage: Option<f64>,
    pub rpm: Option<f64>,
    pub recoil: Option<f64>,
    pub source_price: Option<f64>,
    pub reference_price: Option<f64>,
    pub build: Option<Build>,
    pub build_error: Option<String>,
    #[serde(skip)]
    reference: Option<Arc<Reference>>,
}
pub fn prepare(data: &Catalog, reach: Reach) -> Vec<Candidate> {
    let evidence = PRICES.snapshots.iter().find(|snapshot| {
        snapshot.revision == data.source_commit
            && snapshot.game_build == data.game_build
            && data
                .sources
                .iter()
                .any(|s| s.path == "items.json" && s.sha256 == snapshot.items_sha256)
    });
    data.weapons
        .iter()
        .filter(|r| !r.weapon.test_record)
        .map(|r| {
            let w = &r.weapon;
            let source_price = w
                .price
                .or_else(|| evidence.and_then(|e| e.prices.get(&w.id.to_lowercase()).copied()));
            Candidate {
                id: w.id.clone(),
                name: w.name.clone(),
                class: w.class_name.clone(),
                distance: reach.distance(),
                damage: if w.comparable {
                    w.damage_per_hit
                        .zip(ranking::falloff(w, reach.distance()).ok())
                        .map(|(d, f)| d * f)
                } else {
                    None
                },
                rpm: w.rpm,
                recoil: w.recoil_index,
                source_price,
                reference_price: evidence
                    .and_then(|_| PRICES.reference_prices.get(&w.id.to_lowercase()).copied()),
                build: None,
                build_error: None,
                reference: Some(Arc::new(r.clone())),
            }
        })
        .collect()
}
pub fn optimize(mut rows: Vec<Candidate>, reach: Reach) -> Vec<Candidate> {
    let profile = Profile {
        levels: [100; 5],
        budget: 100_000,
        goal: reach.goal(),
        engagement: Engagement::for_distance(reach.distance()),
        ..Profile::default()
    };
    for row in &mut rows {
        let Some(reference) = row.reference.take() else {
            continue;
        };
        let mut reference = (*reference).clone();
        // Factory parts are included with the weapon for purchase-value comparisons.
        for part in reference.items.iter_mut().filter(|part| part.is_default) {
            part.vendor = vec![Price {
                tag: part.id.clone(),
                price: 0.,
            }];
        }
        match lab::suggest(&reference, &profile).and_then(|parts| {
            lab::evaluate(&reference, &profile, &parts).map(|estimate| (parts, estimate))
        }) {
            Ok((parts, estimate)) => {
                let notes = crate::purpose::notes(&reference, &profile, &parts);
                let mut unknown: BTreeMap<String, UnknownPrice> = BTreeMap::new();
                let parts = parts
                    .iter()
                    .filter_map(|(slot, id)| {
                        let part = lab::item(&reference, id)?;
                        let price = part
                            .vendor
                            .iter()
                            .find(|p| p.tag.eq_ignore_ascii_case(id))
                            .map(|p| p.price);
                        if price.is_none() {
                            let item = unknown.entry(id.to_lowercase()).or_insert(UnknownPrice {
                                name: part.name.clone(),
                                quantity: 0,
                            });
                            item.quantity += 1;
                        }
                        Some(Part {
                            id: id.clone(),
                            name: part.name.clone(),
                            slot: slot.label().into(),
                            price,
                            factory: part.is_default,
                        })
                    })
                    .collect();
                let recoil = (reference.weapon.recoil_pattern.len() >= 10).then(|| {
                    reference
                        .weapon
                        .recoil_pattern
                        .iter()
                        .take(10)
                        .map(|p| (p.x * estimate.factors[1]).hypot(p.y * estimate.factors[0]))
                        .sum::<f64>()
                        / 10.
                });
                row.build = Some(Build {
                    known_cost: estimate.cost,
                    unknown,
                    recoil,
                    parts,
                    notes,
                });
            }
            Err(error) => row.build_error = Some(error),
        }
    }
    rows
}

#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub candidate: Candidate,
    pub ttk: Option<f64>,
    pub recoil: Option<f64>,
    pub weapon_price: Option<f64>,
    pub price_origin: String,
    pub known_cost: f64,
    pub unknown: BTreeMap<String, UnknownPrice>,
    pub low: Option<u8>,
    pub high: Option<u8>,
    pub reason: Option<String>,
    pub score_low: f64,
    pub score_high: f64,
}
impl Entry {
    pub fn tier(&self) -> String {
        match (self.low, self.high) {
            (Some(low), Some(high)) if low == high => tier_label(low).into(),
            (Some(low), Some(high)) => format!("{}–{}", tier_label(low), tier_label(high)),
            _ => "ND".into(),
        }
    }
}
pub fn tier_label(tier: u8) -> &'static str {
    ["S", "A", "B", "C", "D"]
        .get(tier as usize)
        .copied()
        .unwrap_or("ND")
}
#[derive(Debug, Clone, Default, Serialize)]
pub struct Report {
    pub entries: Vec<Entry>,
    pub partial: bool,
    pub error: Option<String>,
}

fn cost_position(row: &Entry, peer: &Entry) -> (f64, f64) {
    let delta = row.known_cost - peer.known_cost;
    let positive = row.unknown.keys().any(|key| {
        row.unknown[key].quantity > peer.unknown.get(key).map(|p| p.quantity).unwrap_or(0)
    });
    let negative = peer.unknown.keys().any(|key| {
        peer.unknown[key].quantity > row.unknown.get(key).map(|p| p.quantity).unwrap_or(0)
    });
    let lower = if negative { f64::NEG_INFINITY } else { delta };
    let upper = if positive { f64::INFINITY } else { delta };
    if lower > 1e-9 {
        (1., 1.)
    } else if upper < -1e-9 {
        (0., 0.)
    } else if lower.abs() < 1e-9 && upper.abs() < 1e-9 {
        (0.5, 0.5)
    } else {
        (
            if lower >= -1e-9 { 0.5 } else { 0. },
            if upper <= 1e-9 { 0.5 } else { 1. },
        )
    }
}
pub fn rank(rows: &[Candidate], settings: &Settings, revision: &str) -> Report {
    let mut entries: Vec<_> = rows
        .iter()
        .filter(|row| settings.class == ALL_CLASSES || row.class == settings.class)
        .map(|row| {
            let key = Settings::price_key(revision, &row.id);
            let (price, origin) = if let Some(price) = settings
                .prices
                .get(&key)
                .copied()
                .filter(|v| v.is_finite() && *v >= 0.)
            {
                (Some(price), "My price")
            } else if let Some(price) = row.source_price {
                (Some(price), "Source price")
            } else if settings.references && row.reference_price.is_some() {
                (row.reference_price, "Player reference · build unverified")
            } else {
                (None, "Price unavailable")
            };
            let build = settings.accessories.then_some(row.build.as_ref()).flatten();
            let mut unknown = build.map(|b| b.unknown.clone()).unwrap_or_default();
            if price.is_none() {
                unknown.insert(
                    format!("weapon/{}", row.id),
                    UnknownPrice {
                        name: row.name.clone(),
                        quantity: 1,
                    },
                );
            }
            Entry {
                candidate: row.clone(),
                ttk: row
                    .damage
                    .zip(row.rpm)
                    .and_then(|(d, r)| ranking::ttk(d, r, settings.hp)),
                recoil: if settings.accessories {
                    build.and_then(|b| b.recoil)
                } else {
                    row.recoil
                },
                weapon_price: price,
                price_origin: origin.into(),
                known_cost: price.unwrap_or(0.) + build.map(|b| b.known_cost).unwrap_or(0.),
                unknown,
                low: None,
                high: None,
                reason: None,
                score_low: 0.,
                score_high: 0.,
            }
        })
        .collect();
    let mut weights = settings.weights.map(|w| w.min(100) as f64);
    let preliminary: Vec<_> = entries
        .iter()
        .filter(|e| {
            (!settings.accessories || e.candidate.build.is_some())
                && (weights[0] == 0. || e.ttk.is_some())
                && (weights[2] == 0. || e.weapon_price.is_some())
        })
        .collect();
    let partial = settings.class != ALL_CLASSES
        && weights[1] > 0.
        && preliminary.iter().any(|e| e.recoil.is_none());
    if partial {
        weights[1] = 0.;
    }
    let total = weights.iter().sum::<f64>();
    let mut report = Report {
        partial,
        ..Report::default()
    };
    if total == 0. {
        report.error = Some("Set a weight for at least one available metric.".into());
    }
    for e in &mut entries {
        e.reason = if settings.accessories && e.candidate.build.is_none() {
            Some(
                e.candidate
                    .build_error
                    .clone()
                    .unwrap_or("Setup is not ready.".into()),
            )
        } else if weights[0] > 0. && e.ttk.is_none() {
            Some(
                if e.candidate.rpm.is_none() {
                    "RPM is not published."
                } else {
                    "Damage/falloff baseline is unsupported at this distance."
                }
                .into(),
            )
        } else if weights[1] > 0. && e.recoil.is_none() {
            Some("Ten-shot recoil pattern is unavailable.".into())
        } else if weights[2] > 0. && e.weapon_price.is_none() {
            Some("Weapon price is unknown. Enter a price to include it.".into())
        } else if total == 0. {
            report.error.clone()
        } else {
            None
        };
    }
    let valid: Vec<_> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| e.reason.is_none().then_some(i))
        .collect();
    if valid.len() < 2 {
        for e in &mut entries {
            if e.reason.is_none() {
                e.reason = Some("At least two comparable weapons are required.".into());
            }
        }
    } else {
        let denominator = (valid.len() - 1) as f64;
        for &index in &valid {
            let mut fixed = 0.;
            let mut low_cost = 0.;
            let mut high_cost = 0.;
            for &peer in &valid {
                if index == peer {
                    continue;
                }
                for (metric, weight) in weights.iter().enumerate().take(2) {
                    if *weight == 0. {
                        continue;
                    }
                    let value = if metric == 0 {
                        entries[index].ttk.unwrap()
                    } else {
                        entries[index].recoil.unwrap()
                    };
                    let other = if metric == 0 {
                        entries[peer].ttk.unwrap()
                    } else {
                        entries[peer].recoil.unwrap()
                    };
                    fixed += weight / total
                        * if other < value - 1e-9 {
                            1.
                        } else if (other - value).abs() < 1e-9 {
                            0.5
                        } else {
                            0.
                        };
                }
                let (low, high) = cost_position(&entries[index], &entries[peer]);
                low_cost += low;
                high_cost += high;
            }
            entries[index].score_low = (fixed + weights[2] / total * low_cost) / denominator;
            entries[index].score_high = (fixed + weights[2] / total * high_cost) / denominator;
        }
        for &index in &valid {
            let min = valid
                .iter()
                .filter(|&&p| p != index && entries[p].score_high < entries[index].score_low - 1e-9)
                .count();
            let max = valid
                .iter()
                .filter(|&&p| p != index && entries[p].score_low < entries[index].score_high - 1e-9)
                .count();
            entries[index].low = Some((5 * min / valid.len()).min(4) as u8);
            entries[index].high = Some((5 * max / valid.len()).min(4) as u8);
        }
    }
    entries.sort_by(|a, b| {
        a.low
            .unwrap_or(9)
            .cmp(&b.low.unwrap_or(9))
            .then(a.high.cmp(&b.high))
            .then_with(|| a.score_low.total_cmp(&b.score_low))
            .then(a.candidate.name.cmp(&b.candidate.name))
    });
    report.entries = entries;
    report
}

#[derive(Default)]
pub struct State {
    pub epoch: u64,
    pub base: BTreeMap<u32, Vec<Candidate>>,
    pub builds: BTreeMap<u32, Vec<Candidate>>,
    pub pending: BTreeSet<u32>,
    pub report: Report,
    pub selected: Option<String>,
    pub method: bool,
    pub details: bool,
    pub show_nd: bool,
    pub price_input: String,
    pub error: Option<String>,
}
impl State {
    pub fn invalidate(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        self.base.clear();
        self.builds.clear();
        self.pending.clear();
        self.error = None;
        self.selected = None;
        self.price_input.clear();
        self.report = Report::default();
    }
    pub fn accept(&mut self, epoch: u64, distance: u32, rows: Vec<Candidate>) -> bool {
        if epoch != self.epoch {
            return false;
        }
        self.pending.remove(&distance);
        self.builds.insert(distance, rows);
        true
    }
}

#[derive(Serialize)]
pub struct ExportCheck {
    pub settings: Settings,
    pub expected: Vec<(String, String)>,
}
#[derive(Serialize)]
pub struct Export {
    pub format: u32,
    pub app_version: String,
    pub game_build: String,
    pub revision: String,
    pub rows: Vec<Candidate>,
    pub checks: Vec<ExportCheck>,
}
pub fn export(data: &Catalog, path: &std::path::Path) -> Result<(), String> {
    let mut rows = Vec::new();
    let mut checks = Vec::new();
    for reach in Reach::ALL {
        rows.extend(optimize(prepare(data, reach), reach));
    }
    for reach in Reach::ALL {
        let current: Vec<_> = rows
            .iter()
            .filter(|r| r.distance == reach.distance())
            .cloned()
            .collect();
        for accessories in [false, true] {
            for class in std::iter::once(ALL_CLASSES.into()).chain(data.classes()) {
                for weights in [[40, 40, 20], [0, 0, 100], [100, 0, 0]] {
                    for hp in [100, 150, 200] {
                        for references in [true, false] {
                            let settings = Settings {
                                reach,
                                accessories,
                                class: class.clone(),
                                weights,
                                hp,
                                references,
                                ..Settings::default()
                            };
                            let expected = rank(&current, &settings, &data.source_commit)
                                .entries
                                .into_iter()
                                .map(|e| (e.candidate.id.clone(), e.tier()))
                                .collect();
                            checks.push(ExportCheck { settings, expected });
                        }
                    }
                }
            }
        }
    }
    let report = Export {
        format: 1,
        app_version: env!("CARGO_PKG_VERSION").into(),
        game_build: data.game_build.clone(),
        revision: data.source_commit.clone(),
        rows,
        checks,
    };
    std::fs::write(
        path,
        serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn candidate(id: &str, price: Option<f64>) -> Candidate {
        Candidate {
            id: id.into(),
            name: id.into(),
            class: "Rifles".into(),
            distance: 100,
            damage: Some(25.),
            rpm: Some(600.),
            recoil: Some(1.),
            source_price: price,
            reference_price: None,
            build: None,
            build_error: None,
            reference: None,
        }
    }
    fn build(unknown: &str) -> Build {
        Build {
            known_cost: 0.,
            unknown: if unknown.is_empty() {
                BTreeMap::new()
            } else {
                BTreeMap::from([(
                    unknown.into(),
                    UnknownPrice {
                        name: unknown.into(),
                        quantity: 1,
                    },
                )])
            },
            recoil: Some(1.),
            parts: vec![],
            notes: vec![],
        }
    }
    #[test]
    fn equal_metrics_preserve_ties_and_zero_weights_stay_finite() {
        let rows = vec![candidate("A", Some(100.)), candidate("B", Some(100.))];
        let report = rank(&rows, &Settings::default(), "revision");
        assert!(report.entries.iter().all(|e| e.tier() == "S"));
        let settings = Settings {
            weights: [0, 0, 0],
            ..Settings::default()
        };
        let report = rank(&rows, &settings, "revision");
        assert!(report.error.is_some());
        assert!(
            report
                .entries
                .iter()
                .all(|e| e.low.is_none() && e.score_low.is_finite())
        );
    }
    #[test]
    fn shared_unknown_prices_cancel_but_distinct_unknowns_create_ranges() {
        let mut rows = vec![candidate("A", Some(1.)), candidate("B", Some(10.))];
        rows[0].build = Some(build("scope"));
        rows[1].build = Some(build(""));
        let settings = Settings {
            accessories: true,
            weights: [0, 0, 100],
            ..Settings::default()
        };
        let report = rank(&rows, &settings, "revision");
        assert!(
            report
                .entries
                .iter()
                .all(|e| e.low == Some(0) && e.high == Some(2))
        );
        rows[1].build = Some(build("scope"));
        let report = rank(&rows, &settings, "revision");
        assert_eq!(report.entries[0].candidate.id, "A");
        assert_eq!(report.entries[0].tier(), "S");
        assert_eq!(report.entries[1].tier(), "B");
        let mut doubled = rows.clone();
        doubled[0]
            .build
            .as_mut()
            .unwrap()
            .unknown
            .get_mut("scope")
            .unwrap()
            .quantity = 2;
        let interval = rank(&doubled, &settings, "revision");
        assert!(
            interval
                .entries
                .iter()
                .all(|e| e.low == Some(0) && e.high == Some(2))
        );
        for price in [0., 5., 500., 1e9] {
            let mut complete = rows.clone();
            for row in &mut complete {
                let b = row.build.as_mut().unwrap();
                b.unknown.clear();
                b.known_cost = price;
            }
            assert_eq!(
                rank(&complete, &settings, "revision").entries[0]
                    .candidate
                    .id,
                "A"
            );
        }
    }
    #[test]
    fn missing_recoil_is_explicit_and_manual_prices_are_revision_scoped() {
        let mut rows = vec![
            candidate("A", None),
            candidate("B", Some(20.)),
            candidate("C", Some(30.)),
        ];
        rows[0].reference_price = Some(10.);
        rows[2].recoil = None;
        let mut settings = Settings::default();
        settings
            .prices
            .insert(Settings::price_key("old", "A"), 1000.);
        let report = rank(&rows, &settings, "new");
        let a = report
            .entries
            .iter()
            .find(|e| e.candidate.id == "A")
            .unwrap();
        assert_eq!(a.weapon_price, Some(10.));
        assert!(a.price_origin.starts_with("Player reference"));
        assert!(
            report
                .entries
                .iter()
                .find(|e| e.candidate.id == "C")
                .unwrap()
                .low
                .is_none()
        );
        settings.class = "Rifles".into();
        assert!(rank(&rows, &settings, "new").partial);
        settings.weights = [0, 100, 0];
        assert!(rank(&rows, &settings, "new").error.is_some());
        settings.class = ALL_CLASSES.into();
        settings.references = false;
        settings.weights = [100, 0, 0];
        assert!(
            rank(&rows, &settings, "new")
                .entries
                .iter()
                .all(|e| e.low.is_some())
        );
    }
    #[test]
    fn source_price_evidence_is_bound_to_revision_and_item_hash() {
        let mut data = Catalog::bundled();
        assert!(
            prepare(&data, Reach::Medium)
                .iter()
                .any(|c| c.source_price.is_some())
        );
        data.source_commit = "0".repeat(40);
        assert!(
            prepare(&data, Reach::Medium)
                .iter()
                .all(|c| c.source_price.is_none() && c.reference_price.is_none())
        );
        data = Catalog::bundled();
        data.sources
            .iter_mut()
            .find(|s| s.path == "items.json")
            .unwrap()
            .sha256 = "0".repeat(64);
        assert!(
            prepare(&data, Reach::Medium)
                .iter()
                .all(|c| c.source_price.is_none() && c.reference_price.is_none())
        );
    }
    #[test]
    fn optimized_factory_parts_are_included_without_mutating_the_catalog() {
        let data = Catalog::bundled();
        let rows = optimize(prepare(&data, Reach::Medium), Reach::Medium);
        assert_eq!(data, Catalog::bundled());
        let factory: Vec<_> = rows
            .iter()
            .filter_map(|r| r.build.as_ref())
            .flat_map(|b| &b.parts)
            .filter(|p| p.factory)
            .collect();
        assert!(!factory.is_empty());
        assert!(factory.iter().all(|p| p.price == Some(0.)));
    }
    #[test]
    fn stale_background_results_cannot_replace_a_new_dataset_cache() {
        let mut state = State::default();
        let old = state.epoch;
        state.pending.insert(100);
        state.invalidate();
        assert!(!state.accept(old, 100, vec![candidate("Old", Some(1.))]));
        assert!(state.builds.is_empty());
        assert!(state.accept(state.epoch, 100, vec![candidate("New", Some(1.))]));
        assert_eq!(state.builds[&100][0].id, "New");
    }
}
