//! Buyer-facing rows derived from the existing itemized receipt.
use crate::loadouts::{Data, Kit, Report};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Weapon,
    Gear,
    Ammo,
    Supplies,
}
impl Group {
    pub const ALL: [Self; 4] = [Self::Weapon, Self::Gear, Self::Ammo, Self::Supplies];
    pub fn label(self) -> &'static str {
        match self {
            Self::Weapon => "Weapon & accessories",
            Self::Gear => "Protection & gear",
            Self::Ammo => "Magazines & ammunition",
            Self::Supplies => "Medical & utility",
        }
    }
}
#[derive(Debug, Clone)]
pub struct Row {
    pub key: String,
    pub name: String,
    pub quantity: u32,
    pub group: Group,
    pub cost: Option<f64>,
    pub known_cost: f64,
    pub note: String,
}
pub fn list(data: &Data, kit: &Kit, report: &Report) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let mut indices = BTreeMap::new();
    let mut loaded = None;
    for line in &report.lines {
        if line.label.starts_with("Loaded rounds") {
            if let Some(index) = loaded {
                let row: &mut Row = &mut rows[index];
                row.known_cost += line.cost.unwrap_or(0.);
                row.cost = row.cost.zip(line.cost).map(|(a, b)| a + b);
            }
            continue;
        }
        let item = data.item(&line.id);
        let magazine = line.label.starts_with("Loaded magazine");
        let group = if magazine {
            Group::Ammo
        } else if kit
            .gear
            .values()
            .any(|id| id.eq_ignore_ascii_case(&line.id))
        {
            Group::Gear
        } else if item.is_some_and(|i| i.tagged("Item.Ammo") && !i.tagged("Item.Archetype.Grenade"))
        {
            Group::Ammo
        } else if [&kit.primary, &kit.secondary].iter().any(|g| {
            g.id.eq_ignore_ascii_case(&line.id)
                || g.parts.values().any(|id| id.eq_ignore_ascii_case(&line.id))
        }) {
            Group::Weapon
        } else {
            Group::Supplies
        };
        let key = format!(
            "{}{}",
            line.id.to_lowercase(),
            if magazine { "/loaded" } else { "" }
        );
        let mut name = item
            .map(|i| i.display_name())
            .unwrap_or_else(|| line.id.clone());
        let note = if magazine {
            let ammo = [&kit.primary, &kit.secondary]
                .iter()
                .find(|g| {
                    g.parts
                        .get(&crate::engine::Slot::Magazine)
                        .is_some_and(|id| id.eq_ignore_ascii_case(&line.id))
                })
                .and_then(|g| data.item(&g.ammo));
            if let Some(ammo) = ammo {
                name = format!("{name} · {}", ammo.name);
            }
            "Loaded; ammunition included".into()
        } else {
            String::new()
        };
        let index = if let Some(index) = indices.get(&key).copied() {
            let row: &mut Row = &mut rows[index];
            row.quantity += line.quantity;
            row.known_cost += line.cost.unwrap_or(0.);
            row.cost = row.cost.zip(line.cost).map(|(a, b)| a + b);
            index
        } else {
            let index = rows.len();
            indices.insert(key.clone(), index);
            rows.push(Row {
                key,
                name,
                quantity: line.quantity,
                group,
                cost: line.cost,
                known_cost: line.cost.unwrap_or(0.),
                note,
            });
            index
        };
        if magazine {
            loaded = Some(index);
            if report
                .unknown_prices
                .iter()
                .any(|s| s == "Loaded ammunition")
            {
                rows[index].cost = None;
            }
        }
    }
    for row in &mut rows {
        if row.key.ends_with("/loaded") {
            let fitted = [&kit.primary, &kit.secondary]
                .iter()
                .filter(|gun| {
                    gun.parts
                        .get(&crate::engine::Slot::Magazine)
                        .is_some_and(|id| format!("{}/loaded", id.to_lowercase()) == row.key)
                })
                .count() as u32;
            row.note = format!(
                "{} fitted · {} spare · ammunition included",
                fitted,
                row.quantity.saturating_sub(fitted)
            );
        } else if let Some((_, mounted)) = kit
            .mounted
            .iter()
            .find(|(id, _)| id.to_lowercase() == row.key)
        {
            row.note = format!(
                "{} equipped · {} packed",
                mounted,
                row.quantity.saturating_sub(*mounted)
            );
        }
    }
    rows.sort_by(|a, b| a.group.cmp(&b.group).then(a.name.cmp(&b.name)));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog::Catalog, engine::Profile, loadouts};
    #[test]
    fn shopping_rows_keep_receipt_total_and_merge_stored_and_mounted_items() {
        let data = Catalog::bundled();
        let records = data.loadout.as_ref().unwrap();
        let profile = Profile {
            levels: [100; 5],
            ..Profile::default()
        };
        let settings = loadouts::Settings {
            kit: loadouts::photo(&data.source_commit),
            ..loadouts::Settings::default()
        };
        let report = loadouts::evaluate(records, &data.weapons, &profile, &settings);
        let rows = list(records, &settings.kit, &report);
        assert!((rows.iter().map(|r| r.known_cost).sum::<f64>() - report.cost).abs() < 1e-6);
        assert_eq!(
            rows.iter()
                .filter(|r| r.key.starts_with("id.item.c4explosive"))
                .map(|r| r.quantity)
                .sum::<u32>(),
            10
        );
        let magazines = rows
            .iter()
            .find(|r| r.key == "id.item.magz_005/loaded")
            .unwrap();
        assert_eq!(magazines.quantity, 3);
        assert!(magazines.note.starts_with("1 fitted · 2 spare"));
        assert!(
            rows.iter()
                .any(|r| r.group == Group::Gear && r.key == "id.item.c4trigger")
        );
        assert!(magazines.name.contains("AP"));
        let rounds = rows
            .iter()
            .find(|r| r.key == "id.item.556mm.armorpiercing")
            .unwrap();
        assert_eq!(rounds.quantity, 80);
    }
    #[test]
    fn separate_loaded_round_costs_are_folded_into_magazines_not_a_second_purchase() {
        let data = Catalog::bundled();
        let records = data.loadout.as_ref().unwrap();
        let kit = loadouts::photo(&data.source_commit);
        let report = Report {
            lines: vec![
                loadouts::Line {
                    id: "Id.Item.MAGZ_005".into(),
                    label: "Loaded magazine".into(),
                    quantity: 3,
                    cost: Some(180.),
                    weight: None,
                    evidence: vec![],
                },
                loadouts::Line {
                    id: kit.primary.ammo.clone(),
                    label: "Loaded rounds · price only".into(),
                    quantity: 105,
                    cost: Some(420.),
                    weight: None,
                    evidence: vec![],
                },
            ],
            ..Report::default()
        };
        let rows = list(records, &kit, &report);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].quantity, 3);
        assert_eq!(rows[0].cost, Some(600.));
    }
}
