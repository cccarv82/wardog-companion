//! Itemized replacement kits. Missing inventory mass is never ballistic projectile mass.
use crate::{
    catalog::Catalog,
    engine::{Profile, Slot, Track},
    lab,
    reference::{Reference, Unlock},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Data {
    #[serde(default)]
    pub revision: String,
    pub items: Vec<Item>,
    pub armor: Vec<Armor>,
    #[serde(rename = "weightClasses")]
    pub weight_classes: Vec<WeightClass>,
    pub calibers: BTreeMap<String, Vec<String>>,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub grid: Option<[u32; 2]>,
    #[serde(rename = "maxStack", default = "one")]
    pub max_stack: u32,
    pub weight: Option<f64>,
    pub unlock: Option<Unlock>,
    #[serde(default)]
    pub vendor: Vec<Offer>,
    #[serde(default)]
    pub developer: bool,
}
fn one() -> u32 {
    1
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Offer {
    pub tag: String,
    pub price: f64,
    #[serde(default = "one")]
    pub amount: u32,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Armor {
    pub id: String,
    #[serde(rename = "coveredLocations")]
    pub covered: Vec<String>,
    pub durability: Option<f64>,
    pub stages: Vec<Stage>,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Stage {
    #[serde(rename = "damageReduction")]
    pub reduction: f64,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WeightClass {
    pub name: String,
    #[serde(rename = "minWeightKg")]
    pub minimum: f64,
}
impl Item {
    pub fn display_name(&self) -> String {
        if self.id.eq_ignore_ascii_case("Id.Item.MediumBackpack") && self.name == "Medium Backpack"
        {
            "Operator Backpack (source: Medium Backpack)".into()
        } else {
            self.name.clone()
        }
    }
    pub fn tagged(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
    pub fn eligible(&self, p: &Profile) -> bool {
        if self.developer {
            return false;
        }
        let Some(u) = &self.unlock else { return true };
        let track = match u.role.as_str() {
            "Wardog" => Track::Wardog,
            "Infantry" => Track::Assault,
            "Medic" => Track::Medic,
            "Recon" => Track::Recon,
            "Support" => Track::Support,
            _ => return false,
        };
        p.levels[track.index()] >= u.level
    }
    pub fn price(&self) -> Option<f64> {
        self.vendor
            .iter()
            .filter(|v| v.tag.eq_ignore_ascii_case(&self.id) && v.amount > 0)
            .map(|v| v.price / v.amount as f64)
            .min_by(f64::total_cmp)
    }
    pub fn cargo(&self) -> bool {
        !self.developer
            && (self.tagged("Item.Context.QuickSlot")
                || self.tagged("Item.Ammo")
                || self.tagged("Item.Context.Medical")
                || self.tags.iter().any(|t| t.starts_with("Item.Resource.")))
            && !self
                .tags
                .iter()
                .any(|t| t.starts_with("Inventory.Slot.Backpack"))
    }
}
impl Data {
    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.id.eq_ignore_ascii_case(id))
    }
    pub fn validate(&self) -> Result<(), String> {
        let mut ids = BTreeSet::new();
        if self.items.len() > 10000 || self.armor.len() > 100 || self.weight_classes.len() > 20 {
            return Err("Oversized planner data".into());
        }
        for i in &self.items {
            if i.id.is_empty()
                || !ids.insert(i.id.to_lowercase())
                || i.max_stack == 0
                || i.max_stack > 100000
                || i.grid
                    .is_some_and(|g| g.contains(&0) || g.iter().any(|n| *n > 100))
                || i.weight.is_some_and(|v| !v.is_finite() || v < 0.)
                || i.vendor
                    .iter()
                    .any(|p| !p.price.is_finite() || p.price < 0. || p.amount == 0)
            {
                return Err("Invalid planner item".into());
            }
        }
        if self.armor.iter().any(|a| {
            a.stages
                .iter()
                .any(|s| !s.reduction.is_finite() || !(0. ..=100.).contains(&s.reduction))
        }) || self
            .weight_classes
            .iter()
            .any(|c| !c.minimum.is_finite() || c.minimum < 0.)
        {
            return Err("Invalid planner protection or weight data".into());
        }
        Ok(())
    }
    pub fn ammo_choices(&self, weapon: &str) -> Vec<&Item> {
        let Some(calibers) = self.calibers.get(&weapon.to_lowercase()) else {
            return vec![];
        };
        self.items
            .iter()
            .filter(|i| {
                !i.developer
                    && i.tagged("Item.Ammo")
                    && calibers.iter().any(|c| {
                        i.tags
                            .iter()
                            .any(|t| t.eq_ignore_ascii_case(&format!("Item.Caliber.{c}")))
                    })
            })
            .collect()
    }
}
static SNAPSHOTS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/loadout-snapshots.json"))
        .expect("Pinned kit records")
});
pub fn restore_known(value: &mut Value) {
    if value.get("loadout").is_some() {
        return;
    }
    if let Some(s) = SNAPSHOTS.iter().find(|s| {
        s["revision"] == value["source_commit"]
            && s["game_build"] == value["game_build"]
            && s["sources"] == value["sources"]
    }) {
        value["loadout"] = s["data"].clone()
    }
}
pub fn import(items: &Value, equipment: &Value, weapons: &Value) -> Value {
    let items: Vec<_> = items["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|i| i["kind"] == "item")
        .map(|i| {
            let mut row = serde_json::Map::new();
            for key in [
                "id",
                "name",
                "description",
                "tags",
                "grid",
                "maxStack",
                "weight",
                "unlock",
                "vendor",
                "developer",
            ] {
                if let Some(v) = i.get(key) {
                    row.insert(key.into(), v.clone());
                }
            }
            Value::Object(row)
        })
        .collect();
    let calibers: BTreeMap<_, _> = weapons["weapons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| Some((w["id"].as_str()?.to_lowercase(), w["calibers"].clone())))
        .collect();
    json!({"items":items,"armor":equipment["armor"],"weightClasses":equipment["weightClasses"],"calibers":calibers})
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Position {
    Helmet,
    Armor,
    Vest,
    Backpack,
    Traversal,
    Specialist,
}
impl Position {
    pub const ALL: [Self; 6] = [
        Self::Helmet,
        Self::Armor,
        Self::Vest,
        Self::Backpack,
        Self::Traversal,
        Self::Specialist,
    ];
    pub fn accepts(self, i: &Item) -> bool {
        match self {
            Self::Traversal => {
                i.tags.iter().any(|t| t == "Inventory.Slot.Parachute")
                    || i.name.contains("Parachute")
            }
            _ => i.tagged(&format!("Inventory.Slot.{self}")),
        }
    }
}
impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Helmet => "Helmet",
            Self::Armor => "Armor",
            Self::Vest => "Vest",
            Self::Backpack => "Backpack",
            Self::Traversal => "Traversal",
            Self::Specialist => "Specialist",
        })
    }
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gun {
    pub id: String,
    pub parts: BTreeMap<Slot, String>,
    pub ammo: String,
    pub spares: u32,
    pub loose: u32,
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kit {
    pub revision: String,
    pub primary: Gun,
    pub secondary: Gun,
    pub gear: BTreeMap<Position, String>,
    pub cargo: BTreeMap<String, u32>,
    pub mounted: BTreeMap<String, u32>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub budget: u32,
    pub checkout_credit: u32,
    pub priorities: [u8; 3],
    pub max_weight: f64,
    pub supplements: bool,
    pub kit: Kit,
    pub prices: BTreeMap<String, f64>,
    pub weights: BTreeMap<String, f64>,
    pub keep_gear: BTreeSet<Position>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            budget: 12000,
            checkout_credit: 0,
            priorities: [40, 40, 20],
            max_weight: 0.,
            supplements: true,
            kit: Kit::default(),
            prices: BTreeMap::new(),
            weights: BTreeMap::new(),
            keep_gear: BTreeSet::new(),
        }
    }
}
impl Settings {
    pub fn normalize(&mut self) {
        self.budget = self.budget.min(100000);
        self.checkout_credit = self.checkout_credit.min(100000);
        self.priorities = self.priorities.map(|v| v.min(100));
        if !self.max_weight.is_finite() {
            self.max_weight = 0.
        }
        self.max_weight = self.max_weight.clamp(0., 100.);
        for map in [&mut self.prices, &mut self.weights] {
            map.retain(|_, v| v.is_finite() && *v >= 0.);
        }
        for gun in [&mut self.kit.primary, &mut self.kit.secondary] {
            gun.spares = gun.spares.min(10);
            gun.loose = gun.loose.min(1000);
        }
        self.kit.cargo.retain(|_, n| *n > 0);
        for q in self.kit.cargo.values_mut() {
            *q = (*q).min(100);
        }
    }
    pub fn key(&self, id: &str) -> String {
        format!("{}/{}", self.kit.revision, id.to_lowercase())
    }
}
#[derive(Deserialize)]
struct Supplements {
    records: Vec<Supplement>,
}
#[derive(Deserialize)]
struct Supplement {
    id: String,
    field: String,
    value: f64,
    source: String,
    scope: String,
    replace: bool,
}
static SUPPLEMENTS: LazyLock<Supplements> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/loadout-supplements.json"))
        .expect("Reviewed kit supplements")
});
pub fn ui_observations() -> &'static Value {
    static OBSERVED: LazyLock<Value> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../data/loadout-ui-observations.json"))
            .expect("UI observations")
    });
    &OBSERVED
}
fn supplement(id: &str, field: &str) -> Option<&'static Supplement> {
    SUPPLEMENTS
        .records
        .iter()
        .find(|r| r.id.eq_ignore_ascii_case(id) && r.field == field)
}
fn supplements_allowed(s: &Settings) -> bool {
    s.supplements
        && SNAPSHOTS
            .iter()
            .any(|v| v["revision"].as_str() == Some(s.kit.revision.as_str()))
}
pub fn resolved(item: &Item, field: &str, s: &Settings) -> (Option<f64>, String) {
    let map = if field == "price" {
        &s.prices
    } else {
        &s.weights
    };
    if let Some(v) = map.get(&s.key(&item.id)) {
        return (Some(*v), "My value, current source revision".into());
    }
    let base = if field == "price" {
        item.price()
    } else {
        item.weight
    };
    if supplements_allowed(s)
        && let Some(r) = supplement(&item.id, field)
        && (base.is_none() || r.replace)
    {
        return (Some(r.value), format!("{} · {}", r.scope, r.source));
    }
    (base, "Pinned game-data record".into())
}
#[derive(Debug, Clone, Serialize)]
pub struct Line {
    pub id: String,
    pub label: String,
    pub quantity: u32,
    pub cost: Option<f64>,
    pub weight: Option<f64>,
    pub evidence: Vec<String>,
}
#[derive(Debug, Clone, Default, Serialize)]
pub struct Report {
    pub cost: f64,
    pub checkout_cost: f64,
    pub weight: f64,
    pub unknown_prices: Vec<String>,
    pub unknown_weights: Vec<String>,
    pub issues: Vec<String>,
    pub lines: Vec<Line>,
    pub packing: String,
    pub cells: u32,
    pub capacity: u32,
    pub protection: f64,
    pub support: f64,
    pub nominal_healing: f64,
    pub weight_class: Option<String>,
}
impl Report {
    pub fn budget_ok(&self, budget: u32) -> bool {
        self.unknown_prices.is_empty() && self.checkout_cost <= budget as f64 + 1e-6
    }
    pub fn valid(&self) -> bool {
        self.issues.is_empty()
    }
    fn add(&mut self, data: &Data, s: &Settings, id: &str, n: u32, label: &str, p: &Profile) {
        if n == 0 {
            return;
        }
        let Some(item) = data.item(id) else {
            self.issues.push(format!("Unresolved item: {id}"));
            self.unknown_prices.push(id.into());
            self.unknown_weights.push(id.into());
            return;
        };
        let (price, pe) = resolved(item, "price", s);
        let (weight, we) = resolved(item, "weight", s);
        let cost = price.map(|v| v * n as f64);
        let mass = weight.map(|v| v * n as f64);
        if let Some(v) = cost {
            self.cost += v
        } else {
            self.unknown_prices.push(item.name.clone())
        }
        if let Some(v) = mass {
            self.weight += v
        } else {
            self.unknown_weights.push(item.name.clone())
        }
        if !item.eligible(p) {
            self.issues.push(format!(
                "{} is locked at the saved progression levels.",
                item.name
            ));
        }
        let mut evidence = vec![pe, we];
        if supplements_allowed(s)
            && item.id.eq_ignore_ascii_case("Id.Item.556mm.ArmorPiercing")
            && weight.is_none()
        {
            evidence.push(format!("Player UI observation: {} kg displayed per {}-round loose stack. Display precision is not exact inventory-mass evidence.",ui_observations()["medical_kit"]["loose_ap_stack_displayed_kg"],ui_observations()["medical_kit"]["loose_ap_stack_rounds"]));
        }
        self.lines.push(Line {
            id: id.into(),
            label: format!("{label} · {}", item.name),
            quantity: n,
            cost,
            weight: mass,
            evidence,
        });
    }
}
pub fn from_current(data: &Catalog, p: &Profile) -> Kit {
    let mut kit = Kit {
        revision: data.source_commit.clone(),
        primary: Gun {
            id: p.weapon_id.clone(),
            parts: p.lab_parts.clone(),
            spares: 2,
            loose: 80,
            ..Gun::default()
        },
        ..Kit::default()
    };
    if let Some(d) = &data.loadout {
        kit.primary.ammo = d
            .ammo_choices(&p.weapon_id)
            .first()
            .map(|i| i.id.clone())
            .unwrap_or_default();
    }
    kit
}
fn magazine<'a>(
    reference: &'a Reference,
    gun: &Gun,
) -> Option<&'a crate::reference::ReferenceItem> {
    gun.parts
        .get(&Slot::Magazine)
        .and_then(|id| lab::item(reference, id))
        .or_else(|| {
            let mags: Vec<_> = reference
                .items
                .iter()
                .filter(|p| lab::fits(p, Slot::Magazine))
                .collect();
            if mags.len() == 1 {
                Some(mags[0])
            } else {
                mags.into_iter()
                    .filter(|p| p.is_default)
                    .min_by_key(|p| p.magazine_capacity)
            }
        })
}
pub fn evaluate(data: &Data, references: &[Reference], p: &Profile, s: &Settings) -> Report {
    let mut r = Report::default();
    let kit = &s.kit;
    let mut cargo = kit.cargo.clone();
    for (index, gun) in [&kit.primary, &kit.secondary].into_iter().enumerate() {
        if gun.id.is_empty() {
            continue;
        }
        let Some(reference) = references
            .iter()
            .find(|w| w.weapon.id.eq_ignore_ascii_case(&gun.id))
        else {
            r.issues
                .push("Selected weapon is not in this catalogue".into());
            continue;
        };
        if reference.weapon.test_record
            || data.item(&gun.id).is_none_or(|item| {
                !item.tagged(if index == 0 {
                    "Inventory.Slot.Primary"
                } else {
                    "Inventory.Slot.Sidearm"
                })
            })
        {
            r.issues.push(format!(
                "{} is not confirmed for this weapon slot.",
                reference.weapon.name
            ));
        }
        r.add(
            data,
            s,
            &gun.id,
            1,
            if index == 0 { "Primary" } else { "Secondary" },
            p,
        );
        let mut check = p.clone();
        check.budget = 100000;
        check.lab_pins.clear();
        check.preferred_sight = None;
        check.minimum_capacity = 0;
        if let Err(e) = lab::evaluate(reference, &check, &gun.parts) {
            r.issues
                .push(format!("{} attachments: {e}", reference.weapon.name));
        }
        for (slot, id) in &gun.parts {
            if *slot != Slot::Magazine {
                r.add(data, s, id, 1, slot.label(), p);
            }
        }
        let mag = magazine(reference, gun);
        let capacity = mag.and_then(|m| m.magazine_capacity);
        if let Some(mag) = mag {
            let Some(mag_item) = data.item(&mag.id) else {
                r.issues
                    .push(format!("Missing inventory record for {}", mag.name));
                r.unknown_prices.push(mag.name.clone());
                r.unknown_weights.push(mag.name.clone());
                continue;
            };
            let count = 1 + gun.spares;
            r.add(data, s, &mag.id, count, "Loaded magazine", p);
            if gun.spares > 0 {
                *cargo.entry(mag.id.clone()).or_default() += gun.spares;
            }
            if let Some(ammo) = data.item(&gun.ammo) {
                if !data.ammo_choices(&gun.id).iter().any(|i| i.id == ammo.id) {
                    r.issues
                        .push("Ammunition caliber does not match weapon".into());
                }
                let suffix = ammo.id.split('.').skip(3).collect::<String>();
                let variant = if suffix == "Tracer" {
                    "FMJTracer".into()
                } else if suffix.is_empty() {
                    "FMJ".into()
                } else {
                    suffix
                };
                let loaded = s
                    .prices
                    .get(&s.key(&ammo.id))
                    .copied()
                    .zip(capacity)
                    .zip(mag_item.price())
                    .map(|((unit, capacity), base)| base + unit * capacity as f64)
                    .or_else(|| {
                        mag.vendor
                            .iter()
                            .find(|v| {
                                v.tag
                                    .eq_ignore_ascii_case(&format!("{}.{}", mag.id, variant))
                            })
                            .map(|v| v.price)
                    });
                if let Some(loaded) = loaded {
                    let base = data.item(&mag.id).and_then(Item::price);
                    if let Some(base) = base {
                        let adjustment = (loaded - base) * count as f64;
                        r.cost += adjustment;
                        if let Some(line) = r.lines.last_mut() {
                            line.cost = line.cost.map(|v| v + adjustment);
                            line.evidence.push("Source vendor price for a full loaded magazine; cartridge mass is not added twice.".into());
                        }
                    } else {
                        r.cost += loaded * count as f64;
                        if let Some(line) = r.lines.last_mut() {
                            line.cost = Some(loaded * count as f64);
                            line.evidence.push("Complete loaded-magazine vendor price; empty-shell price unpublished.".into());
                        }
                        if !r
                            .lines
                            .iter()
                            .any(|l| l.id.eq_ignore_ascii_case(&mag.id) && l.cost.is_none())
                        {
                            r.unknown_prices.retain(|n| n != &mag.name);
                        }
                    }
                } else if let Some(capacity) = capacity {
                    let (unit, source) = resolved(ammo, "price", s);
                    if let Some(unit) = unit {
                        let added = unit * capacity as f64 * count as f64;
                        r.cost += added;
                        r.lines.push(Line{id:ammo.id.clone(),label:"Loaded rounds · price only; magazine carries published mass".into(),quantity:capacity*count,cost:Some(added),weight:Some(0.),evidence:vec![source,"Loaded-magazine item mass used; cartridge inventory mass is not published separately.".into()]});
                    } else {
                        r.unknown_prices.push("Loaded ammunition".into())
                    }
                } else {
                    r.unknown_prices
                        .push("Magazine capacity and loaded rounds".into())
                }
            } else {
                r.issues
                    .push("Choose ammunition for every equipped weapon".into());
                r.unknown_prices.push("Loaded ammunition".into())
            }
        } else {
            r.issues.push(format!(
                "{} has no unambiguous magazine; select one in Customize.",
                reference.weapon.name
            ));
        }
        if gun.loose > 0 {
            *cargo.entry(gun.ammo.clone()).or_default() += gun.loose;
        }
    }
    for (position, id) in &kit.gear {
        if id.is_empty() {
            continue;
        }
        if data.item(id).is_none_or(|i| !position.accepts(i)) {
            r.issues.push(format!("Wrong item for {position}"));
        }
        r.add(data, s, id, 1, &position.to_string(), p);
        if *position == Position::Specialist && data.calibers.contains_key(&id.to_lowercase()) {
            r.issues.push("Specialist weapon loaded-resource accounting is not modeled; this kit is an unverified preview.".into());
        }
        if let Some(a) = data.armor.iter().find(|a| a.id.eq_ignore_ascii_case(id)) {
            r.protection += a.stages.first().map(|s| s.reduction / 100.).unwrap_or(0.)
                * (if *position == Position::Armor {
                    0.7
                } else {
                    0.3
                });
        }
    }
    for (id, n) in &kit.mounted {
        r.add(data, s, id, *n, "Mounted resource", p);
        let c4 = id.eq_ignore_ascii_case("Id.Item.C4Explosive")
            && kit
                .gear
                .get(&Position::Specialist)
                .is_some_and(|v| v.eq_ignore_ascii_case("Id.Item.C4Trigger"));
        let battery = data
            .item(id)
            .is_some_and(|i| i.tagged("Item.Resource.Magazine.Battery"))
            && kit
                .gear
                .get(&Position::Specialist)
                .and_then(|v| data.item(v))
                .is_some_and(|i| {
                    i.description.contains("Requires Battery")
                        || i.description.contains("Requires Batteries")
                });
        if *n != 1 || (!c4 && !battery) {
            r.issues.push("Mounted resources support one C4 on its detonator or one compatible battery in a battery-powered specialist tool.".into());
        }
    }
    for (id, n) in &cargo {
        // Spare magazines were counted with the weapon, not again as cargo.
        let spare = [&kit.primary, &kit.secondary]
            .iter()
            .filter_map(|g| {
                references
                    .iter()
                    .find(|w| w.weapon.id.eq_ignore_ascii_case(&g.id))
                    .and_then(|w| magazine(w, g))
                    .filter(|m| m.id.eq_ignore_ascii_case(id))
                    .map(|_| g.spares)
            })
            .sum::<u32>();
        r.add(data, s, id, n.saturating_sub(spare), "Inventory", p);
        if let Some(i) = data.item(id) {
            if i.tagged("Item.Context.Medical") {
                r.support += (*n).min(10) as f64 * 0.05;
                if supplements_allowed(s)
                    && let Some(h) = supplement(id, "heal")
                {
                    r.nominal_healing += h.value * *n as f64;
                }
            }
            if i.name.contains("Smoke") {
                r.support += (*n).min(4) as f64 * 0.1;
            }
        }
    }
    let has = |needle: &str| {
        kit.cargo
            .iter()
            .any(|(id, n)| *n > 0 && id.eq_ignore_ascii_case(needle))
            || kit.gear.values().any(|id| id.eq_ignore_ascii_case(needle))
            || kit
                .mounted
                .iter()
                .any(|(id, n)| *n > 0 && id.eq_ignore_ascii_case(needle))
    };
    if has("Id.Item.C4Explosive") && !has("Id.Item.C4Trigger") {
        r.issues
            .push("C4 charges require a Remote Detonator.".into());
    }
    if has("Id.Item.C4Trigger") && !has("Id.Item.C4Explosive") {
        r.issues.push("Remote Detonator has no C4 charges.".into());
    }
    if let Some(helmet) = kit.gear.get(&Position::Helmet).and_then(|id| data.item(id))
        && helmet
            .id
            .to_lowercase()
            .starts_with("id.item.ghilliehelmet")
        && !kit
            .gear
            .get(&Position::Armor)
            .is_some_and(|id| id.to_lowercase().starts_with("id.item.ghilliearmor"))
    {
        r.issues
            .push("Ghillie headwear requires a Ghillie body suit.".into());
    }
    for item in kit.gear.values().filter_map(|id| data.item(id)) {
        for (requirement, name) in [
            ("Requires Batteries", "Battery"),
            ("Requires Battery", "Battery"),
            ("Requires Build Supplies", "Build Supplies"),
        ] {
            if item.description.contains(requirement)
                && !kit.cargo.iter().chain(kit.mounted.iter()).any(|(id, n)| {
                    *n > 0
                        && data
                            .item(id)
                            .is_some_and(|supply| supply.name.contains(name))
                })
            {
                r.issues
                    .push(format!("{} requires {} in inventory.", item.name, name));
            }
        }
    }
    if kit.revision != data.revision {
        r.issues
            .push("Source revision changed; review or import this kit again".into())
    }
    let pack = kit
        .gear
        .get(&Position::Backpack)
        .and_then(|id| data.item(id));
    let rectangles: Option<Vec<[u32; 2]>> = cargo
        .iter()
        .map(|(id, n)| {
            let item = data.item(id)?;
            let grid = item.grid?;
            Some(vec![grid; n.div_ceil(item.max_stack) as usize])
        })
        .collect::<Option<Vec<_>>>()
        .map(|v| v.into_iter().flatten().collect());
    if let Some(rectangles) = rectangles {
        r.cells = rectangles.iter().map(|g| g[0] * g[1]).sum();
        if let Some(pack) = pack {
            if let Some((grid, slots)) = storage(pack) {
                r.capacity = slots;
                if r.cells > slots {
                    r.packing = "Does not fit".into();
                    r.issues.push("Inventory exceeds backpack capacity".into());
                } else if grid[0] * grid[1] != slots {
                    r.packing = "Capacity fits; irregular layout unverified".into();
                } else {
                    match pack_rectangles(
                        grid,
                        &rectangles,
                        !pack.description.contains("Only allows Vertical"),
                    ) {
                        Some(true) => {
                            r.packing = "Grid fit verified for published item shapes".into()
                        }
                        Some(false) => {
                            r.packing = "Does not fit".into();
                            r.issues.push("Item shapes do not fit backpack".into())
                        }
                        None => {
                            r.packing = "Packing search limit reached; layout unverified".into()
                        }
                    }
                }
            } else {
                r.packing = "Backpack dimensions unavailable".into()
            }
        } else if r.cells > 0 {
            r.packing = "Backpack required".into();
            r.issues.push("Inventory needs a backpack".into())
        } else {
            r.packing = "Grid fit · no backpack contents".into();
        }
    } else {
        r.packing = "One or more inventory item shapes are unpublished".into()
    }
    if r.unknown_weights.is_empty() {
        r.weight_class = data
            .weight_classes
            .iter()
            .filter(|c| r.weight >= c.minimum)
            .max_by(|a, b| a.minimum.total_cmp(&b.minimum))
            .map(|c| c.name.clone());
    }
    r.unknown_prices.sort();
    r.unknown_prices.dedup();
    r.unknown_weights.sort();
    r.unknown_weights.dedup();
    r.issues.sort();
    r.issues.dedup();
    r.checkout_cost = (r.cost - s.checkout_credit as f64).max(0.);
    if s.checkout_credit as f64 > r.cost && r.unknown_prices.is_empty() {
        r.issues
            .push("Checkout credit exceeds the complete replacement receipt.".into());
    }
    r
}
pub fn storage(item: &Item) -> Option<([u32; 2], u32)> {
    let grid = item
        .description
        .split("Grid:")
        .nth(1)?
        .split_whitespace()
        .next()?;
    let mut dimensions = grid.split('x').map(str::parse::<u32>);
    let shape = [dimensions.next()?.ok()?, dimensions.next()?.ok()?];
    let slots = item
        .description
        .split("Number of Slots:")
        .nth(1)?
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some((shape, slots))
}
fn pack_rectangles(grid: [u32; 2], rectangles: &[[u32; 2]], rotate: bool) -> Option<bool> {
    if grid.contains(&0) || grid[0] * grid[1] > 64 || rectangles.len() > 64 {
        return None;
    }
    let mut rectangles = rectangles.to_vec();
    rectangles.sort_by_key(|g| std::cmp::Reverse(g[0] * g[1]));
    fn visit(
        grid: [u32; 2],
        rectangles: &[[u32; 2]],
        rotate: bool,
        used: u64,
        nodes: &mut u32,
    ) -> Option<bool> {
        *nodes += 1;
        if *nodes > 20000 {
            return None;
        }
        let Some((first, rest)) = rectangles.split_first() else {
            return Some(true);
        };
        for shape in [*first, [first[1], first[0]]]
            .into_iter()
            .take(if rotate && first[0] != first[1] { 2 } else { 1 })
        {
            if shape[0] > grid[0] || shape[1] > grid[1] {
                continue;
            }
            for y in 0..=grid[1] - shape[1] {
                for x in 0..=grid[0] - shape[0] {
                    let mut mask = 0;
                    for dy in 0..shape[1] {
                        for dx in 0..shape[0] {
                            mask |= 1u64 << ((y + dy) * grid[0] + x + dx)
                        }
                    }
                    if mask & used == 0 {
                        match visit(grid, rest, rotate, used | mask, nodes) {
                            Some(true) => return Some(true),
                            None => return None,
                            _ => {}
                        }
                    }
                }
            }
        }
        Some(false)
    }
    visit(grid, &rectangles, rotate, 0, &mut 0)
}
#[derive(Debug, Clone)]
pub struct Suggestion {
    pub kit: Kit,
    pub report: Report,
    pub score: f64,
}
pub fn suggest(
    data: &Data,
    references: &[Reference],
    p: &Profile,
    s: &Settings,
) -> Result<Vec<Suggestion>, String> {
    if s.priorities.iter().all(|v| *v == 0) {
        return Err("Set at least one priority.".into());
    }
    references
        .iter()
        .find(|r| r.weapon.id.eq_ignore_ascii_case(&s.kit.primary.id))
        .ok_or("Choose a primary weapon first")?;
    let mut base = s.kit.clone();
    // The chosen weapons, attachments, ammo reserve and specialist stay fixed.
    // Gear and explicit medical/smoke packages form a bounded joint search.
    for pos in [
        Position::Helmet,
        Position::Armor,
        Position::Vest,
        Position::Backpack,
    ] {
        base.gear.remove(&pos);
    }
    let choices: Vec<Vec<String>> = [
        Position::Helmet,
        Position::Armor,
        Position::Vest,
        Position::Backpack,
    ]
    .iter()
    .map(|pos| {
        if s.keep_gear.contains(pos) {
            return vec![s.kit.gear.get(pos).cloned().unwrap_or_default()];
        }
        std::iter::once(String::new())
            .chain(
                data.items
                    .iter()
                    .filter(|i| {
                        pos.accepts(i)
                            && i.eligible(p)
                            && resolved(i, "price", s).0.is_some()
                            && resolved(i, "weight", s).0.is_some()
                    })
                    .filter(|i| {
                        !i.name.contains("Ghillie")
                            && !i.name.contains("Pilot")
                            && !i.name.contains("Tank")
                    })
                    .map(|i| i.id.clone()),
            )
            .collect()
    })
    .collect();
    let mut frontier: Vec<Suggestion> = Vec::new();
    let total = s.priorities.iter().map(|v| *v as f64).sum::<f64>();
    if choices.iter().map(Vec::len).product::<usize>() > 10000 {
        return Err("Too many gear combinations. Keep selected gear to narrow the search.".into());
    }
    for helmet in &choices[0] {
        for armor in &choices[1] {
            for vest in &choices[2] {
                for pack in &choices[3] {
                    for package in 0..4 {
                        let mut kit = base.clone();
                        for (pos, id) in [
                            Position::Helmet,
                            Position::Armor,
                            Position::Vest,
                            Position::Backpack,
                        ]
                        .into_iter()
                        .zip([helmet, armor, vest, pack])
                        {
                            if !id.is_empty() {
                                kit.gear.insert(pos, id.clone());
                            }
                        }
                        if package > 0 {
                            kit.cargo
                                .entry("Id.Item.Bandage".into())
                                .and_modify(|q| *q = (*q).max(if package >= 2 { 5 } else { 2 }))
                                .or_insert(if package >= 2 { 5 } else { 2 });
                        }
                        if package == 3
                            && let Some(smoke) = data
                                .items
                                .iter()
                                .find(|i| i.name == "M18 Smoke Grenade: White" && i.eligible(p))
                        {
                            kit.cargo
                                .entry(smoke.id.clone())
                                .and_modify(|q| *q = (*q).max(2))
                                .or_insert(2);
                        }
                        let mut trial = s.clone();
                        trial.kit = kit.clone();
                        if kit != s.kit {
                            trial.checkout_credit = 0;
                        }
                        let report = evaluate(data, references, p, &trial);
                        if !report.valid()
                            || !report.budget_ok(s.budget)
                            || !report.packing.starts_with("Grid fit")
                        {
                            continue;
                        }
                        if s.max_weight > 0.
                            && (!report.unknown_weights.is_empty() || report.weight > s.max_weight)
                        {
                            continue;
                        }
                        let mobility = 1. / (1. + report.weight / 15.);
                        let score = (s.priorities[0] as f64 * mobility
                            + s.priorities[1] as f64 * report.protection
                            + s.priorities[2] as f64 * report.support.min(1.))
                            / total;
                        let candidate = Suggestion { kit, report, score };
                        if frontier.iter().any(|a| {
                            (a.score - score).abs() < 1e-12
                                && a.report.cost == candidate.report.cost
                                && a.report.weight == candidate.report.weight
                        }) {
                            continue;
                        }
                        frontier.push(candidate);
                        frontier.sort_by(|a, b| {
                            b.score
                                .total_cmp(&a.score)
                                .then(a.report.cost.total_cmp(&b.report.cost))
                                .then(a.report.weight.total_cmp(&b.report.weight))
                        });
                        frontier.truncate(3);
                    }
                }
            }
        }
    }
    if frontier.is_empty() {
        Err("No fully priced, eligible kit fits the budget and published backpack grid. Review unknown prices, ammo, progression, weight limit or kept equipment.".into())
    } else {
        Ok(frontier)
    }
}
pub fn photo(revision: &str) -> Kit {
    Kit {
        revision: revision.into(),
        primary: Gun {
            id: "Id.Item.WEPN_029".into(),
            parts: BTreeMap::from([
                (Slot::Muzzle, "Id.Item.MUZL_024".into()),
                (Slot::Optic, "Id.Item.SGHT_026".into()),
                (Slot::Grip, "Id.Item.FGP_02".into()),
                (Slot::Magazine, "Id.Item.MAGZ_005".into()),
            ]),
            ammo: "Id.Item.556mm.ArmorPiercing".into(),
            spares: 2,
            loose: 80,
        },
        gear: BTreeMap::from([
            (Position::Helmet, "Id.Item.MediumHelmet".into()),
            (Position::Armor, "Id.Item.MediumArmor".into()),
            (Position::Vest, "Id.Item.SmallTacVest".into()),
            (Position::Backpack, "Id.Item.MediumBackpack".into()),
            (Position::Specialist, "Id.Item.C4Trigger".into()),
        ]),
        cargo: BTreeMap::from([
            ("Id.Item.C4Explosive".into(), 9),
            ("Id.Item.Bandage".into(), 5),
            ("Id.Item.M67Grenade".into(), 4),
        ]),
        mounted: BTreeMap::from([("Id.Item.C4Explosive".into(), 1)]),
        ..Kit::default()
    }
}
pub fn medical_photo(revision: &str) -> Kit {
    let mut kit = photo(revision);
    kit.primary.loose = 160;
    kit.gear.insert(
        Position::Specialist,
        "Id.Item.Defibrillator.Standard".into(),
    );
    kit.mounted = BTreeMap::from([("Id.Item.Battery".into(), 1)]);
    kit.cargo = BTreeMap::from([
        ("Id.Item.Bandage".into(), 10),
        ("Id.Item.StimPen".into(), 3),
        ("Id.Item.LargeBattery".into(), 1),
        ("Id.Item.Resuscitator.Cheap".into(), 1),
    ]);
    kit
}
#[derive(Default)]
pub struct State {
    pub shopping_kit: Option<Kit>,
    pub ready: BTreeSet<String>,
    pub missing_only: bool,
    pub selected_option: Option<usize>,
    pub initialized: bool,
    pub budget_input: String,
    pub limit_input: String,
    pub credit_input: String,
    pub epoch: u64,
    pub busy: bool,
    pub report: Option<Report>,
    pub suggestions: Vec<Suggestion>,
    pub error: Option<String>,
    pub details: bool,
    pub photo: bool,
    pub medical_photo: bool,
    pub cargo_choice: Option<Choice>,
    pub selected: Option<String>,
    pub price_input: String,
    pub weight_input: String,
}
impl State {
    pub fn invalidate_search(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        self.busy = false;
        self.suggestions.clear();
        self.selected_option = None;
        self.error = None;
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub id: String,
    pub name: String,
}
#[derive(Debug, Clone)]
pub enum Event {
    Preset(usize),
    ReadyItem(String, bool),
    MissingOnly(bool),
    Credit(String),
    PhotoMedical,
    LoadedResource(Choice),
    KeepGear(Position, bool),
    Budget(String),
    Priority(usize, u8),
    Limit(String),
    Save,
    Supplements(bool),
    Current,
    Photo,
    Gun(usize, Choice),
    Ammo(usize, Choice),
    Magazine(usize, Choice),
    Count(usize, bool, i32),
    Gear(Position, Choice),
    Cargo(Choice),
    AddCargo,
    Quantity(String, i32),
    Mounted(bool),
    Details,
    Item(String),
    Price(String),
    Weight(String),
    ApplyValues,
    ClearValues,
    Suggest,
    Ready(u64, Result<Vec<Suggestion>, String>),
    Use(usize),
}
pub fn starting_gun(reference: &Reference, data: &Data, p: &Profile) -> Gun {
    let mut gun = Gun {
        id: reference.weapon.id.clone(),
        spares: 2,
        loose: 80,
        ..Gun::default()
    };
    if let Some(m) = reference
        .items
        .iter()
        .filter(|i| lab::fits(i, Slot::Magazine) && i.eligible_by_level(p) == Some(true))
        .min_by_key(|i| i.magazine_capacity.unwrap_or(u32::MAX))
    {
        gun.parts.insert(Slot::Magazine, m.id.clone());
    }
    gun.ammo = data
        .ammo_choices(&gun.id)
        .first()
        .map(|i| i.id.clone())
        .unwrap_or_default();
    gun
}
impl std::fmt::Display for Choice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}
pub fn export(data: &Catalog, path: &std::path::Path) -> Result<(), String> {
    let records = data
        .loadout
        .as_ref()
        .ok_or("No source-bound equipment data")?;
    let profile = Profile {
        levels: [100; 5],
        budget: 100000,
        ..Profile::default()
    };
    let settings = Settings {
        kit: photo(&data.source_commit),
        ..Settings::default()
    };
    let report = evaluate(records, &data.weapons, &profile, &settings);
    let exact_reference = data.game_build == "26615518"
        && data.source_commit == "f9b691066b71d0c378a58d08a181b475e6eaffd8";
    let cost_matches = report.unknown_prices.is_empty() && (report.cost - 11990.).abs() < 1e-6;
    let subtotal_matches = (report.weight * 10.).round() / 10. == 22.1;
    if exact_reference
        && (!cost_matches
            || !subtotal_matches
            || !report.valid()
            || report.cells != 15
            || !report.packing.starts_with("Grid fit"))
    {
        return Err("Photo-reference regression failed".into());
    }
    let mut scenarios = Vec::new();
    for priorities in [[100, 0, 0], [0, 100, 0], [0, 0, 100], [40, 40, 20]] {
        let settings = Settings {
            priorities,
            ..settings.clone()
        };
        let result = suggest(records, &data.weapons, &profile, &settings);
        scenarios.push(json!({"priorities":priorities,"kits":result.as_ref().ok().map(|rows|rows.iter().map(|row|json!({"kit":row.kit,"score":row.score,"report":row.report})).collect::<Vec<_>>()),"error":result.err()}));
    }
    let medical_settings = Settings {
        kit: medical_photo(&data.source_commit),
        checkout_credit: 150,
        ..Settings::default()
    };
    let medical = evaluate(records, &data.weapons, &profile, &medical_settings);
    if exact_reference
        && ((medical.cost - 12060.).abs() > 1e-6
            || (medical.checkout_cost - 11910.).abs() > 1e-6
            || (medical.weight - 20.96).abs() > 1e-6
            || !medical.valid()
            || medical.cells != 15
            || !medical.packing.starts_with("Grid fit"))
    {
        return Err("Medical-photo reference regression failed".into());
    }
    let output = json!({"app_version":env!("CARGO_PKG_VERSION"),"game_build":data.game_build,"revision":data.source_commit,"ui_observations":ui_observations(),"medical_photo":{"target_inventory_value":12060,"target_checkout":11910,"explicit_observed_checkout_credit":150,"target_displayed_kg":21.0,"report":medical},"photo":{"target_cost":11990,"target_displayed_kg":22.1,"exact_source_reference":exact_reference,"cost_matches":cost_matches,"published_weight_subtotal_matches_display":subtotal_matches,"complete_weight_verified":report.unknown_weights.is_empty(),"report":report},"scenarios":scenarios});
    std::fs::write(
        path,
        serde_json::to_vec_pretty(&output).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Data, Vec<Reference>, Profile, Settings) {
        let snapshot = SNAPSHOTS
            .iter()
            .find(|s| s["game_build"] == "26615518")
            .unwrap();
        let mut data: Data = serde_json::from_value(snapshot["data"].clone()).unwrap();
        data.revision = snapshot["revision"].as_str().unwrap().into();
        let catalog = Catalog::bundled();
        let profile = Profile {
            levels: [100; 5],
            budget: 100000,
            ..Profile::default()
        };
        let settings = Settings {
            kit: photo(&data.revision),
            ..Settings::default()
        };
        (data, catalog.weapons, profile, settings)
    }
    #[test]
    fn photo_receipt_matches_independent_prices_and_displayed_weight_without_hiding_missing_mass() {
        let (data, refs, p, s) = fixture();
        data.validate().unwrap();
        let r = evaluate(&data, &refs, &p, &s);
        assert!((r.cost - 11990.).abs() < 1e-6, "{r:?}");
        assert!((r.weight - 22.08).abs() < 1e-6, "{r:?}");
        assert_eq!(format!("{:.1}", r.weight), "22.1");
        assert_eq!(r.cells, 15);
        assert_eq!(r.capacity, 15);
        assert!(r.packing.starts_with("Grid fit"), "{r:?}");
        assert!(r.budget_ok(11990));
        assert!(!r.budget_ok(11989));
        assert_eq!(r.unknown_weights, vec!["5.56mm AP"]);
        assert!(r.weight_class.is_none());
        assert!(r.unknown_prices.is_empty());
        assert!(r.valid(), "{:?}", r.issues);
    }
    #[test]
    fn supplements_are_explicit_and_manual_values_are_revision_scoped() {
        let (data, refs, p, mut s) = fixture();
        s.supplements = false;
        let r = evaluate(&data, &refs, &p, &s);
        assert!(!r.budget_ok(100000));
        assert!(r.unknown_prices.iter().any(|n| n.contains("Tricon")));
        let ammo = data.item("Id.Item.556mm.ArmorPiercing").unwrap();
        s.weights.insert(s.key(&ammo.id), 0.);
        assert_eq!(resolved(ammo, "weight", &s).0, Some(0.));
        s.kit.revision = "another revision".into();
        assert_eq!(resolved(ammo, "weight", &s).0, None);
        assert!(
            evaluate(&data, &refs, &p, &s)
                .issues
                .iter()
                .any(|e| e.contains("Source revision"))
        );
    }
    #[test]
    fn custom_magazine_and_ammo_prices_change_the_whole_receipt_in_correct_units() {
        let (data, refs, p, mut s) = fixture();
        s.prices.insert(s.key("Id.Item.MAGZ_005"), 100.);
        assert!((evaluate(&data, &refs, &p, &s).cost - 12110.).abs() < 1e-6);
        s.prices.clear();
        s.prices.insert(s.key("Id.Item.556mm.ArmorPiercing"), 5.);
        assert!((evaluate(&data, &refs, &p, &s).cost - 12175.).abs() < 1e-6);
    }
    #[test]
    fn medical_reference_reconciles_value_checkout_credit_and_mounted_battery() {
        let (data, refs, p, mut s) = fixture();
        s.kit = medical_photo(&data.revision);
        s.checkout_credit = 150;
        let r = evaluate(&data, &refs, &p, &s);
        assert!((r.cost - 12060.).abs() < 1e-6, "{r:?}");
        assert!((r.checkout_cost - 11910.).abs() < 1e-6);
        assert!((r.weight - 20.96).abs() < 1e-6, "{r:?}");
        assert_eq!(r.cells, 15);
        assert!(r.packing.starts_with("Grid fit"));
        assert!(r.valid(), "{:?}", r.issues);
        assert!(r.budget_ok(12000));
        assert!(!r.unknown_weights.is_empty());
        assert_eq!(
            r.lines
                .iter()
                .filter(|l| l.id == "Id.Item.Battery")
                .map(|l| l.quantity)
                .sum::<u32>(),
            1
        );
        assert!(
            r.lines
                .iter()
                .find(|l| l.id == "Id.Item.556mm.ArmorPiercing")
                .unwrap()
                .evidence
                .iter()
                .any(|e| e.contains("Player UI observation"))
        );
        s.checkout_credit = 0;
        assert!(!evaluate(&data, &refs, &p, &s).budget_ok(12000));
        s.kit.mounted.clear();
        s.kit.cargo.remove("Id.Item.LargeBattery");
        assert!(
            evaluate(&data, &refs, &p, &s)
                .issues
                .iter()
                .any(|e| e.contains("requires Battery"))
        );
    }
    #[test]
    fn kept_gear_and_equipment_dependencies_remain_constraints() {
        let (data, refs, p, mut s) = fixture();
        s.keep_gear.insert(Position::Helmet);
        s.priorities = [100, 0, 0];
        let options = suggest(&data, &refs, &p, &s).unwrap();
        assert!(
            options
                .iter()
                .all(|o| o.kit.gear.get(&Position::Helmet) == s.kit.gear.get(&Position::Helmet))
        );
        s.kit
            .gear
            .insert(Position::Helmet, "Id.Item.GhillieHelmet".into());
        assert!(
            evaluate(&data, &refs, &p, &s)
                .issues
                .iter()
                .any(|e| e.contains("Ghillie body suit"))
        );
        s.kit = photo(&data.revision);
        s.kit.secondary = s.kit.primary.clone();
        assert!(
            evaluate(&data, &refs, &p, &s)
                .issues
                .iter()
                .any(|e| e.contains("weapon slot"))
        );
    }
    #[test]
    fn ammo_variants_and_mounted_charges_are_not_counted_twice() {
        let (data, refs, p, s) = fixture();
        let r = evaluate(&data, &refs, &p, &s);
        let magazines: Vec<_> = r
            .lines
            .iter()
            .filter(|l| l.id == "Id.Item.MAGZ_005")
            .collect();
        assert_eq!(magazines.len(), 1);
        assert_eq!(magazines[0].quantity, 3);
        assert_eq!(magazines[0].cost, Some(600.));
        assert_eq!(
            r.lines
                .iter()
                .filter(|l| l.id == "Id.Item.C4Explosive")
                .map(|l| l.quantity)
                .sum::<u32>(),
            10
        );
        let mut bad = s.clone();
        bad.kit.gear.remove(&Position::Specialist);
        assert!(!evaluate(&data, &refs, &p, &bad).valid());
        bad = s.clone();
        bad.kit.primary.ammo = "Id.Item.9mm".into();
        assert!(
            evaluate(&data, &refs, &p, &bad)
                .issues
                .iter()
                .any(|e| e.contains("caliber"))
        );
        bad = s;
        bad.kit.mounted.clear();
        bad.kit.cargo.insert("Id.Item.C4Explosive".into(), 10);
        assert_eq!(evaluate(&data, &refs, &p, &bad).cells, 17);
    }
    #[test]
    fn packing_checks_shapes_rotation_and_stack_overflow() {
        assert_eq!(
            pack_rectangles([3, 2], &[[2, 1], [2, 1], [2, 1]], true),
            Some(true)
        );
        assert_eq!(
            pack_rectangles([3, 2], &[[2, 2], [2, 1]], false),
            Some(false)
        );
        assert_eq!(pack_rectangles([3, 2], &[[4, 1]], true), Some(false));
        assert_eq!(pack_rectangles([3, 2], &[[2, 3]], false), Some(false));
        assert_eq!(pack_rectangles([3, 2], &[[2, 3]], true), Some(true));
        let (data, refs, p, mut s) = fixture();
        s.kit.cargo.insert("Id.Item.Bandage".into(), 6);
        assert!(!evaluate(&data, &refs, &p, &s).valid());
    }
    #[test]
    fn joint_suggestions_obey_budget_progression_priorities_and_strict_weight_limits() {
        let (data, refs, p, mut s) = fixture();
        let original = serde_json::to_string(&s).unwrap();
        s.priorities = [100, 0, 0];
        let mobile = suggest(&data, &refs, &p, &s).unwrap();
        s.priorities = [0, 100, 0];
        let armored = suggest(&data, &refs, &p, &s).unwrap();
        assert!(armored[0].report.protection > mobile[0].report.protection);
        for option in mobile.iter().chain(&armored) {
            assert!(option.report.budget_ok(s.budget));
            assert!(option.report.valid());
            assert!(option.report.packing.starts_with("Grid fit"));
            assert_eq!(option.kit.primary.id, s.kit.primary.id);
        }
        s.max_weight = 100.;
        assert!(
            suggest(&data, &refs, &p, &s).is_err(),
            "Unknown ammo mass must block a hard weight guarantee"
        );
        s.max_weight = 0.;
        s.budget = 1;
        assert!(suggest(&data, &refs, &p, &s).is_err());
        s.budget = 12000;
        s.priorities = [0, 0, 0];
        assert!(suggest(&data, &refs, &p, &s).is_err());
        let mut restored: Settings = serde_json::from_str(&original).unwrap();
        restored.normalize();
        assert_eq!(restored.kit.cargo.len(), 3);
    }
    #[test]
    fn pinned_records_fail_closed_on_source_mismatch_and_reject_invalid_units() {
        let mut value: Value = serde_json::from_str(include_str!("../data/catalog.json")).unwrap();
        value["sources"][0]["sha256"] = json!("0".repeat(64));
        restore_known(&mut value);
        assert!(value.get("loadout").is_none());
        let (mut data, _, _, _) = fixture();
        data.items[0].weight = Some(-1.);
        assert!(data.validate().is_err());
        data.items[0].weight = None;
        data.items[0].vendor.push(Offer {
            tag: "bad".into(),
            price: 1.,
            amount: 0,
        });
        assert!(data.validate().is_err());
    }
}
