use crate::*;
use iced::widget::column;
use loadouts::{Choice, Event, Position};

fn message(e: Event) -> Message {
    Message::Planner(e)
}
fn choices<'a>(items: impl Iterator<Item = &'a loadouts::Item>) -> Vec<Choice> {
    let mut rows: Vec<_> = items
        .map(|i| Choice {
            id: i.id.clone(),
            name: i.display_name(),
        })
        .collect();
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    rows
}
fn selected(rows: &[Choice], id: &str) -> Option<Choice> {
    rows.iter().find(|c| c.id.eq_ignore_ascii_case(id)).cloned()
}
impl App {
    fn choose_planner_option(&mut self, index: usize) {
        if let Some(option) = self.planner.suggestions.get(index).cloned() {
            self.profile.planner.kit = option.kit;
            self.profile.planner.checkout_credit = (option.report.cost
                - option.report.checkout_cost)
                .max(0.)
                .round() as u32;
            self.planner.credit_input = self.profile.planner.checkout_credit.to_string();
            self.planner.selected_option = Some(index);
            self.planner.photo = false;
            self.refresh_planner();
            self.save();
        }
    }
    pub(super) fn refresh_planner(&mut self) {
        if !self.planner.initialized {
            self.planner.budget_input = self.profile.planner.budget.to_string();
            self.planner.limit_input = self.profile.planner.max_weight.to_string();
            self.planner.credit_input = self.profile.planner.checkout_credit.to_string();
            self.planner.initialized = true;
        }
        if self.profile.planner.kit.primary.id.is_empty() {
            self.profile.planner.kit = loadouts::from_current(&self.catalog, &self.profile);
        }
        if self.planner.shopping_kit.as_ref() != Some(&self.profile.planner.kit) {
            self.planner.ready.clear();
            self.planner.shopping_kit = Some(self.profile.planner.kit.clone());
        }
        self.planner.report = self.catalog.loadout.as_ref().map(|data| {
            loadouts::evaluate(
                data,
                &self.catalog.weapons,
                &self.profile,
                &self.profile.planner,
            )
        });
    }
    pub(super) fn update_planner(&mut self, event: Event) -> Task<Message> {
        let persist = !matches!(&event, Event::Priority(..));
        let credited_kit = (self.profile.planner.checkout_credit > 0
            && !matches!(&event, Event::Photo | Event::PhotoMedical))
        .then(|| self.profile.planner.kit.clone());
        match event {
            Event::ReadyItem(key, value) => {
                if value {
                    self.planner.ready.insert(key);
                } else {
                    self.planner.ready.remove(&key);
                }
                return Task::none();
            }
            Event::MissingOnly(value) => {
                self.planner.missing_only = value;
                return Task::none();
            }
            Event::Preset(index) => {
                self.profile.planner.priorities = match index {
                    0 => [40, 40, 20],
                    1 => [70, 15, 15],
                    2 => [15, 70, 15],
                    _ => [15, 15, 70],
                };
            }
            Event::Credit(value) => {
                if value.len() > 6 || !value.chars().all(|c| c.is_ascii_digit()) {
                    return Task::none();
                }
                self.planner.credit_input = value.clone();
                self.profile.planner.checkout_credit =
                    value.parse::<u32>().unwrap_or(0).min(100000);
            }
            Event::PhotoMedical => {
                self.profile.planner.kit = loadouts::medical_photo(&self.catalog.source_commit);
                self.profile.planner.checkout_credit = 150;
                self.planner.credit_input = "150".into();
                self.planner.photo = true;
                self.planner.medical_photo = true;
                self.planner.details = true;
            }
            Event::LoadedResource(choice) => {
                self.profile.planner.kit.mounted.clear();
                if !choice.id.is_empty() {
                    self.profile.planner.kit.mounted.insert(choice.id, 1);
                }
                self.planner.photo = false;
            }
            Event::KeepGear(pos, value) => {
                if value {
                    self.profile.planner.keep_gear.insert(pos);
                } else {
                    self.profile.planner.keep_gear.remove(&pos);
                }
            }
            Event::Ready(epoch, result) => {
                if epoch != self.planner.epoch {
                    return Task::none();
                }
                self.planner.busy = false;
                match result {
                    Ok(s) => {
                        self.planner.suggestions = s;
                        self.planner.error = None;
                        self.choose_planner_option(0);
                    }
                    Err(e) => self.planner.error = Some(e),
                }
                return Task::none();
            }
            Event::Suggest => {
                let Some(data) = self.catalog.loadout.clone() else {
                    return Task::none();
                };
                self.planner.epoch = self.planner.epoch.wrapping_add(1);
                let epoch = self.planner.epoch;
                let references = self.catalog.weapons.clone();
                let profile = self.profile.clone();
                let settings = self.profile.planner.clone();
                self.planner.busy = true;
                self.planner.error = None;
                self.planner.suggestions.clear();
                self.planner.selected_option = None;
                self.save();
                return background(
                    move || {
                        std::panic::catch_unwind(|| {
                            loadouts::suggest(&data, &references, &profile, &settings)
                        })
                        .unwrap_or_else(|_| {
                            Err("Kit search failed; the current kit was preserved.".into())
                        })
                    },
                    move |r| message(Event::Ready(epoch, r)),
                );
            }
            Event::Details => {
                self.planner.details = !self.planner.details;
                return Task::none();
            }
            Event::Cargo(choice) => {
                self.planner.cargo_choice = Some(choice);
                return Task::none();
            }
            Event::Item(id) => {
                if let Some(item) = self.catalog.loadout.as_ref().and_then(|d| d.item(&id)) {
                    self.planner.price_input =
                        loadouts::resolved(item, "price", &self.profile.planner)
                            .0
                            .map(|v| v.to_string())
                            .unwrap_or_default();
                    self.planner.weight_input =
                        loadouts::resolved(item, "weight", &self.profile.planner)
                            .0
                            .map(|v| v.to_string())
                            .unwrap_or_default();
                    self.planner.selected = Some(id);
                }
                return Task::none();
            }
            Event::Price(s) => {
                self.planner.price_input = s;
                return Task::none();
            }
            Event::Weight(s) => {
                self.planner.weight_input = s;
                return Task::none();
            }
            Event::Save => {
                self.save();
                return Task::none();
            }
            Event::Budget(s) => {
                if s.len() > 6 || !s.chars().all(|c| c.is_ascii_digit()) {
                    return Task::none();
                }
                self.planner.budget_input = s.clone();
                if let Ok(v) = s.parse::<u32>() {
                    self.profile.planner.budget = v.min(100000)
                } else if s.is_empty() {
                    self.profile.planner.budget = 0
                } else {
                    return Task::none();
                }
            }
            Event::Priority(i, v) => {
                if let Some(weight) = self.profile.planner.priorities.get_mut(i) {
                    *weight = v;
                }
            }
            Event::Limit(s) => {
                if s.len() > 6
                    || !s
                        .chars()
                        .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
                {
                    return Task::none();
                }
                self.planner.limit_input = s.clone();
                if let Ok(v) = s.replace(',', ".").parse::<f64>() {
                    if v.is_finite() && v >= 0. {
                        self.profile.planner.max_weight = v.min(100.)
                    }
                } else if s.is_empty() {
                    self.profile.planner.max_weight = 0.
                }
            }
            Event::Supplements(v) => self.profile.planner.supplements = v,
            Event::Current => {
                let current = loadouts::from_current(&self.catalog, &self.profile);
                self.profile.planner.kit.primary = current.primary;
                self.profile.planner.kit.revision = current.revision;
                self.planner.photo = false;
            }
            Event::Photo => {
                self.profile.planner.checkout_credit = 0;
                self.planner.credit_input = "0".into();
                self.planner.medical_photo = false;
                self.profile.planner.kit = loadouts::photo(&self.catalog.source_commit);
                self.planner.photo = true;
                self.planner.details = true;
            }
            Event::Gun(index, choice) => {
                let gun = if choice.id.is_empty() {
                    loadouts::Gun::default()
                } else if let (Some(r), Some(d)) = (
                    self.catalog.weapon(&choice.id),
                    self.catalog.loadout.as_ref(),
                ) {
                    loadouts::starting_gun(r, d, &self.profile)
                } else {
                    return Task::none();
                };
                if index == 0 {
                    self.profile.planner.kit.primary = gun
                } else {
                    self.profile.planner.kit.secondary = gun
                }
                self.planner.photo = false;
            }
            Event::Ammo(index, choice) => {
                let gun = if index == 0 {
                    &mut self.profile.planner.kit.primary
                } else {
                    &mut self.profile.planner.kit.secondary
                };
                gun.ammo = choice.id;
                self.planner.photo = false;
            }
            Event::Magazine(index, choice) => {
                let gun = if index == 0 {
                    &mut self.profile.planner.kit.primary
                } else {
                    &mut self.profile.planner.kit.secondary
                };
                gun.parts.insert(Slot::Magazine, choice.id);
                self.planner.photo = false;
            }
            Event::Count(index, spares, delta) => {
                let gun = if index == 0 {
                    &mut self.profile.planner.kit.primary
                } else {
                    &mut self.profile.planner.kit.secondary
                };
                let count = if spares {
                    &mut gun.spares
                } else {
                    &mut gun.loose
                };
                *count =
                    (*count as i64 + delta as i64).clamp(0, if spares { 10 } else { 1000 }) as u32;
                self.planner.photo = false;
            }
            Event::Gear(position, choice) => {
                if position == Position::Specialist {
                    self.profile.planner.kit.mounted.clear();
                }
                if choice.id.is_empty() {
                    self.profile.planner.kit.gear.remove(&position);
                } else {
                    self.profile.planner.kit.gear.insert(position, choice.id);
                }
                self.planner.photo = false;
            }
            Event::AddCargo => {
                if let Some(choice) = &self.planner.cargo_choice {
                    let n = self
                        .profile
                        .planner
                        .kit
                        .cargo
                        .entry(choice.id.clone())
                        .or_default();
                    *n = (*n + 1).min(100);
                }
                self.planner.photo = false;
            }
            Event::Quantity(id, delta) => {
                if let Some(n) = self.profile.planner.kit.cargo.get_mut(&id) {
                    *n = (*n as i64 + delta as i64).clamp(0, 100) as u32;
                }
                self.profile.planner.kit.cargo.retain(|_, n| *n > 0);
                self.planner.photo = false;
            }
            Event::Mounted(v) => {
                if v {
                    self.profile
                        .planner
                        .kit
                        .mounted
                        .insert("Id.Item.C4Explosive".into(), 1);
                } else {
                    self.profile.planner.kit.mounted.clear();
                }
                self.planner.photo = false;
            }
            Event::ApplyValues => {
                let parse = |s: &str| {
                    s.trim()
                        .replace(',', ".")
                        .parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite() && *v >= 0.)
                };
                let (price, weight) = (
                    parse(&self.planner.price_input),
                    parse(&self.planner.weight_input),
                );
                if (!self.planner.price_input.trim().is_empty() && price.is_none())
                    || (!self.planner.weight_input.trim().is_empty() && weight.is_none())
                {
                    self.planner.error =
                        Some("Enter finite nonnegative values; leave unknown fields empty.".into());
                    return Task::none();
                }
                if let Some(id) = &self.planner.selected {
                    let key = self.profile.planner.key(id);
                    if let Some(v) = price {
                        self.profile.planner.prices.insert(key.clone(), v);
                    } else {
                        self.profile.planner.prices.remove(&key);
                    }
                    if let Some(v) = weight {
                        self.profile.planner.weights.insert(key, v);
                    } else {
                        self.profile.planner.weights.remove(&key);
                    }
                }
            }
            Event::ClearValues => {
                if let Some(id) = &self.planner.selected {
                    let key = self.profile.planner.key(id);
                    self.profile.planner.prices.remove(&key);
                    self.profile.planner.weights.remove(&key);
                    if let Some(item) = self.catalog.loadout.as_ref().and_then(|d| d.item(id)) {
                        self.planner.price_input =
                            loadouts::resolved(item, "price", &self.profile.planner)
                                .0
                                .map(|v| v.to_string())
                                .unwrap_or_default();
                        self.planner.weight_input =
                            loadouts::resolved(item, "weight", &self.profile.planner)
                                .0
                                .map(|v| v.to_string())
                                .unwrap_or_default();
                    }
                }
            }
            Event::Use(index) => {
                self.choose_planner_option(index);
                return Task::none();
            }
        }
        if credited_kit.is_some_and(|old| old != self.profile.planner.kit) {
            self.profile.planner.checkout_credit = 0;
            self.planner.credit_input = "0".into();
        }
        self.planner.epoch = self.planner.epoch.wrapping_add(1);
        self.planner.busy = false;
        self.planner.suggestions.clear();
        self.planner.selected_option = None;
        self.planner.error = None;
        self.refresh_planner();
        if persist {
            self.save();
        }
        Task::none()
    }
    pub(super) fn planner_view(&self) -> Element<'_, Message> {
        let settings = &self.profile.planner;
        let Some(data) = &self.catalog.loadout else {
            return column![text("Loadout planner").size(28),text("This dataset has no source-bound equipment records. Update game data to a supported catalogue.").width(Fill)].spacing(12).into();
        };
        let mut body = column![
            text("Your loadout").size(28),
            row![
                column![
                    text("Budget").size(11).color(MUTED),
                    text_input("Total budget", &self.planner.budget_input)
                        .on_input(|v| message(Event::Budget(v)))
                ]
                .spacing(4)
                .width(Fill),
                button(if self.planner.busy {
                    "Building…"
                } else {
                    "Build shopping list"
                })
                .on_press_maybe((!self.planner.busy).then_some(message(Event::Suggest)))
                .padding([10, 14])
            ]
            .spacing(10)
            .align_y(iced::Bottom)
        ]
        .spacing(12)
        .width(Fill);
        let mut presets = row![].spacing(6);
        for (index, (name, weights)) in [
            ("Balanced", [40, 40, 20]),
            ("Mobile", [70, 15, 15]),
            ("Protected", [15, 70, 15]),
            ("Support", [15, 15, 70]),
        ]
        .into_iter()
        .enumerate()
        {
            presets = presets.push(
                button(text(name).size(12))
                    .on_press(message(Event::Preset(index)))
                    .style(if settings.priorities == weights {
                        button::primary
                    } else {
                        button::secondary
                    }),
            );
        }
        body = body.push(presets.wrap()).push(
            text("Choose a profile, then build your list.")
                .size(11)
                .color(MUTED),
        );
        let weapon = data
            .item(&settings.kit.primary.id)
            .map(|i| i.name.as_str())
            .unwrap_or("Choose a weapon");
        body = body.push(
            row![
                text(weapon).size(17).width(Fill),
                button("Use current weapon")
                    .on_press(message(Event::Current))
                    .style(button::text)
            ]
            .align_y(iced::Center),
        );
        if !self.planner.suggestions.is_empty() {
            let mut options = row![].spacing(6);
            for (index, _) in self.planner.suggestions.iter().enumerate() {
                options = options.push(
                    button(
                        text(if index == 0 {
                            "Recommended".into()
                        } else {
                            format!("Alternative {}", index + 1)
                        })
                        .size(12),
                    )
                    .on_press(message(Event::Use(index)))
                    .style(if self.planner.selected_option == Some(index) {
                        button::primary
                    } else {
                        button::secondary
                    }),
                );
            }
            body = body.push(options.wrap());
        }
        if let Some(error) = &self.planner.error {
            body = body.push(text(error).size(12).color(ACCENT).width(Fill));
        }
        if let Some(report) = &self.planner.report {
            let rows = crate::shopping::list(data, &settings.kit, report);
            let complete = rows
                .iter()
                .filter(|r| self.planner.ready.contains(&r.key))
                .count();
            let total = format!(
                "{}{}",
                money(report.checkout_cost),
                if report.unknown_prices.is_empty() {
                    ""
                } else {
                    " + ?"
                }
            );
            let status = if report.budget_ok(settings.budget) {
                "Within budget"
            } else if report.unknown_prices.is_empty() {
                "Over budget"
            } else {
                "Price incomplete"
            };
            let mut summary = column![
                row![
                    column![
                        text("Full kit cost").size(11).color(MUTED),
                        text(total).size(26)
                    ]
                    .width(Fill),
                    column![
                        text(status)
                            .size(12)
                            .color(if report.budget_ok(settings.budget) {
                                GREEN
                            } else {
                                ACCENT
                            }),
                        text(format!("{complete}/{} items ready", rows.len()))
                            .size(12)
                            .color(MUTED)
                    ]
                    .width(Fill)
                ]
                .spacing(12),
                text(format!(
                    "{:.1} kg{} · storage {} / {}",
                    report.weight,
                    if report.unknown_weights.is_empty() {
                        ""
                    } else {
                        " + unverified"
                    },
                    report.cells,
                    report.capacity
                ))
                .size(11)
                .color(MUTED)
            ]
            .spacing(8);
            if settings.checkout_credit > 0 {
                summary = summary.push(
                    text(format!(
                        "Full item value {} · declared checkout credit {}",
                        money(report.cost),
                        money(settings.checkout_credit as f64)
                    ))
                    .size(11)
                    .color(MUTED)
                    .width(Fill),
                );
            }
            if settings.max_weight > 0.
                && (!report.unknown_weights.is_empty() || report.weight > settings.max_weight)
            {
                summary = summary.push(
                    text("Weight limit exceeded or unverifiable. Review customization.")
                        .size(11)
                        .color(ACCENT)
                        .width(Fill),
                );
            }
            for issue in &report.issues {
                summary = summary.push(text(issue.as_str()).size(11).color(ACCENT).width(Fill));
            }
            body = body.push(card(summary));
            body = body.push(
                row![
                    text("Buy & pack").size(20),
                    space::horizontal(),
                    checkbox(self.planner.missing_only)
                        .label("Only missing")
                        .on_toggle(|v| message(Event::MissingOnly(v)))
                ]
                .align_y(iced::Center),
            );
            body = body.push(
                text("Tick each item when you have the full quantity.")
                    .size(11)
                    .color(MUTED),
            );
            for group in crate::shopping::Group::ALL {
                let entries: Vec<_> = rows
                    .iter()
                    .filter(|r| {
                        r.group == group
                            && (!self.planner.missing_only || !self.planner.ready.contains(&r.key))
                    })
                    .collect();
                if entries.is_empty() {
                    continue;
                }
                let mut items = column![text(group.label()).size(13).color(ACCENT)].spacing(10);
                for item in entries {
                    let ready = self.planner.ready.contains(&item.key);
                    let key = item.key.clone();
                    let price = item.cost.map(money).unwrap_or_else(|| {
                        if item.known_cost > 0. {
                            format!("{} + ?", money(item.known_cost))
                        } else {
                            "Price unknown".into()
                        }
                    });
                    let mut label = column![
                        checkbox(ready)
                            .label(item.name.clone())
                            .on_toggle(move |v| message(Event::ReadyItem(key.clone(), v)))
                    ]
                    .spacing(3)
                    .width(Fill);
                    if !item.note.is_empty() {
                        label =
                            label.push(text(item.note.clone()).size(10).color(MUTED).width(Fill));
                    }
                    let mut prices = column![text(price).size(14)].spacing(3).width(100);
                    if item.quantity > 1
                        && let Some(cost) = item.cost
                    {
                        prices = prices.push(
                            text(format!("{} each", money(cost / item.quantity as f64)))
                                .size(10)
                                .color(MUTED),
                        );
                    }
                    items = items.push(
                        row![
                            text(format!("{} ×", item.quantity)).size(14).width(36),
                            label,
                            prices
                        ]
                        .spacing(8)
                        .align_y(iced::Center),
                    );
                }
                body = body.push(card(items));
            }
            if self.planner.missing_only && complete == rows.len() && !rows.is_empty() {
                body = body.push(
                    text("Everything on this list is ready.")
                        .size(16)
                        .color(GREEN),
                );
            }
        }
        body = body.push(
            button(if self.planner.details {
                "Close customization"
            } else {
                "Customize kit & advanced settings"
            })
            .on_press(message(Event::Details))
            .style(button::secondary),
        );
        if self.planner.details {
            if self.planner.photo {
                body=body.push(text(if self.planner.medical_photo{"Medic example · reference value $12,060 / checkout $11,910 / displayed 21.0 kg"}else{"C4 example · reference value $11,990 / displayed 22.1 kg"}).size(11).color(MUTED).width(Fill));
            }
            body = body.push(text("Customization").size(22));
            body = body.push(
                row![
                    button("C4 example")
                        .on_press(message(Event::Photo))
                        .style(button::secondary),
                    button("Medic example")
                        .on_press(message(Event::PhotoMedical))
                        .style(button::secondary)
                ]
                .spacing(8)
                .wrap(),
            );
            body = body.push(
                column![
                    text("Maximum kg · 0 = no limit").size(11).color(MUTED),
                    text_input("Weight limit", &self.planner.limit_input)
                        .on_input(|v| message(Event::Limit(v)))
                ]
                .spacing(4),
            );
            let sum: u32 = settings.priorities.iter().map(|v| *v as u32).sum();
            for (index, name) in ["Mobility", "Protection", "Support"]
                .into_iter()
                .enumerate()
            {
                body = body.push(
                    column![
                        text(format!(
                            "{name}: {}%",
                            (100 * settings.priorities[index] as u32)
                                .checked_div(sum)
                                .unwrap_or(0)
                        ))
                        .size(12),
                        slider(0..=100, settings.priorities[index], move |v| message(
                            Event::Priority(index, v)
                        ))
                        .on_release(message(Event::Save))
                    ]
                    .spacing(4),
                );
            }

            body=body.push(column![text("Owned / bundled checkout credit ($)").size(11).color(MUTED),text_input("0 unless explicitly known",&self.planner.credit_input).on_input(|v|message(Event::Credit(v))),text("Budget uses replacement cost minus this explicit credit. Do not enter an assumed discount; unknown prices still block budget verification.").size(11).color(MUTED).width(Fill)].spacing(6));
            body=body.push(checkbox(settings.supplements).label("Use reviewed patch/wiki supplements (mixed-build estimates)").on_toggle(|v|message(Event::Supplements(v))))
                .push(text("Mobility uses published item-weight subtotals. Protection is a relative equipment score, not predicted damage prevention. Support rewards medical/smoke coverage, not healing speed. Unknown mass blocks strict weight limits. Full loaded magazines include ammunition cost; loose rounds are counted once. Quickslot shortcuts do not add duplicate items.").size(11).color(MUTED).width(Fill));
            for (index, gun) in [&settings.kit.primary, &settings.kit.secondary]
                .into_iter()
                .enumerate()
            {
                let mut guns: Vec<_> = self
                    .catalog
                    .weapons
                    .iter()
                    .filter(|r| {
                        !r.weapon.test_record
                            && data.item(&r.weapon.id).is_some_and(|item| {
                                item.tagged(if index == 0 {
                                    "Inventory.Slot.Primary"
                                } else {
                                    "Inventory.Slot.Sidearm"
                                })
                            })
                    })
                    .map(|r| Choice {
                        id: r.weapon.id.clone(),
                        name: r.weapon.name.clone(),
                    })
                    .collect();
                guns.sort_by(|a, b| a.name.cmp(&b.name));
                if index == 1 {
                    guns.insert(
                        0,
                        Choice {
                            id: String::new(),
                            name: "No sidearm".into(),
                        },
                    );
                }
                let mut panel = column![
                    text(if index == 0 { "Primary" } else { "Sidearm" }).size(16),
                    pick_list(guns.clone(), selected(&guns, &gun.id), move |c| message(
                        Event::Gun(index, c)
                    ))
                    .width(Fill)
                ]
                .spacing(8);
                if !gun.id.is_empty() {
                    let ammo = choices(data.ammo_choices(&gun.id).into_iter());
                    panel = panel.push(
                        pick_list(ammo.clone(), selected(&ammo, &gun.ammo), move |c| {
                            message(Event::Ammo(index, c))
                        })
                        .placeholder("Choose ammunition")
                        .width(Fill),
                    );
                    if let Some(reference) = self.catalog.weapon(&gun.id) {
                        let mags = choices(
                            reference
                                .items
                                .iter()
                                .filter(|i| lab::fits(i, Slot::Magazine))
                                .filter_map(|i| data.item(&i.id)),
                        );
                        panel = panel.push(
                            pick_list(
                                mags.clone(),
                                gun.parts
                                    .get(&Slot::Magazine)
                                    .and_then(|id| selected(&mags, id)),
                                move |c| message(Event::Magazine(index, c)),
                            )
                            .placeholder("Choose magazine")
                            .width(Fill),
                        );
                    }
                    for (spares, label, count, step) in [
                        (true, "Spare magazines", gun.spares, 1),
                        (false, "Loose rounds", gun.loose, 10),
                    ] {
                        panel = panel.push(
                            row![
                                text(format!("{label}: {count}")).size(12),
                                space::horizontal(),
                                button("−")
                                    .on_press(message(Event::Count(index, spares, -step)))
                                    .style(button::secondary),
                                button("+")
                                    .on_press(message(Event::Count(index, spares, step)))
                                    .style(button::secondary)
                            ]
                            .spacing(6),
                        );
                    }
                }
                body = body.push(card(panel));
            }
            let mut gear = column![text("Gear").size(16)].spacing(8);
            for pos in Position::ALL {
                let mut rows =
                    choices(data.items.iter().filter(|i| !i.developer && pos.accepts(i)));
                rows.insert(
                    0,
                    Choice {
                        id: String::new(),
                        name: format!("No {pos}"),
                    },
                );
                let id = settings
                    .kit
                    .gear
                    .get(&pos)
                    .map(String::as_str)
                    .unwrap_or("");
                gear = gear.push(
                    column![
                        text(pos.to_string()).size(11).color(MUTED),
                        pick_list(rows.clone(), selected(&rows, id), move |c| message(
                            Event::Gear(pos, c)
                        ))
                        .width(Fill)
                    ]
                    .spacing(4),
                );
                if matches!(
                    pos,
                    Position::Helmet | Position::Armor | Position::Vest | Position::Backpack
                ) {
                    gear = gear.push(
                        checkbox(settings.keep_gear.contains(&pos))
                            .label(format!("Keep {pos} when suggesting"))
                            .on_toggle(move |v| message(Event::KeepGear(pos, v))),
                    );
                }
            }
            if settings
                .kit
                .gear
                .get(&Position::Specialist)
                .is_some_and(|id| id.eq_ignore_ascii_case("Id.Item.C4Trigger"))
            {
                gear = gear.push(
                    checkbox(
                        settings
                            .kit
                            .mounted
                            .get("Id.Item.C4Explosive")
                            .copied()
                            .unwrap_or(0)
                            > 0,
                    )
                    .label("1 C4 charge mounted on detonator")
                    .on_toggle(|v| message(Event::Mounted(v))),
                );
            }
            body = body.push(card(gear));
            if settings
                .kit
                .gear
                .get(&Position::Specialist)
                .and_then(|id| data.item(id))
                .is_some_and(|i| {
                    i.description.contains("Requires Battery")
                        || i.description.contains("Requires Batteries")
                })
            {
                let mut batteries = choices(
                    data.items
                        .iter()
                        .filter(|i| i.tagged("Item.Resource.Magazine.Battery")),
                );
                batteries.insert(
                    0,
                    Choice {
                        id: String::new(),
                        name: "No mounted battery".into(),
                    },
                );
                let id = settings
                    .kit
                    .mounted
                    .keys()
                    .next()
                    .map(String::as_str)
                    .unwrap_or("");
                body = body.push(
                    column![
                        text("Specialist battery (outside backpack)")
                            .size(11)
                            .color(MUTED),
                        pick_list(batteries.clone(), selected(&batteries, id), |c| message(
                            Event::LoadedResource(c)
                        ))
                        .width(Fill)
                    ]
                    .spacing(4),
                );
            }
            let cargo = choices(data.items.iter().filter(|i| i.cargo()));
            let mut inventory = column![
                text("Backpack contents").size(16),
                pick_list(cargo, self.planner.cargo_choice.clone(), |c| message(
                    Event::Cargo(c)
                ))
                .placeholder("Add an inventory item")
                .width(Fill),
                button("Add one").on_press_maybe(
                    self.planner
                        .cargo_choice
                        .is_some()
                        .then_some(message(Event::AddCargo))
                )
            ]
            .spacing(8);
            for (id, n) in &settings.kit.cargo {
                let name = data.item(id).map(|i| i.name.as_str()).unwrap_or(id);
                inventory = inventory.push(
                    row![
                        button(text(format!("{n} × {name}")).size(12))
                            .on_press(message(Event::Item(id.clone())))
                            .style(button::text)
                            .width(Fill),
                        button("−")
                            .on_press(message(Event::Quantity(id.clone(), -1)))
                            .style(button::secondary),
                        button("+")
                            .on_press(message(Event::Quantity(id.clone(), 1)))
                            .style(button::secondary)
                    ]
                    .spacing(6),
                );
            }
            body = body.push(card(inventory));
            if let Some(report) = &self.planner.report {
                let mut lines =
                    column![text("Itemized costs, weights & evidence").size(16)].spacing(8);
                for line in &report.lines {
                    lines = lines.push(
                        button(
                            text(format!(
                                "{} × {} · {} · {}",
                                line.quantity,
                                line.label,
                                line.cost.map(money).unwrap_or("Price unknown".into()),
                                line.weight
                                    .map(|w| format!("{w:.2} kg"))
                                    .unwrap_or("Weight unknown".into())
                            ))
                            .size(11),
                        )
                        .on_press(message(Event::Item(line.id.clone())))
                        .style(button::text),
                    );
                    if self.planner.selected.as_ref() == Some(&line.id) {
                        for source in &line.evidence {
                            lines =
                                lines.push(text(source.as_str()).size(10).color(MUTED).width(Fill));
                        }
                    }
                }
                body = body.push(card(lines));
            }
            if let Some(id) = &self.planner.selected {
                let name = data.item(id).map(|i| i.name.as_str()).unwrap_or(id);
                if let Some(item) = data.item(id) {
                    body = body.push(
                        text(item.description.as_str())
                            .size(11)
                            .color(MUTED)
                            .width(Fill),
                    );
                    if let Some(armor) = data.armor.iter().find(|a| a.id.eq_ignore_ascii_case(id)) {
                        body = body.push(
                            text(format!(
                                "Published coverage: {} · durability {}",
                                armor.covered.join(", "),
                                armor
                                    .durability
                                    .map(|v| v.to_string())
                                    .unwrap_or("unknown".into())
                            ))
                            .size(11)
                            .color(MUTED)
                            .width(Fill),
                        );
                    }
                }
                body=body.push(card(column![text(name).size(16),text("Override per-unit replacement price / carried kg. Blank fields stay unknown. Values apply only to this source revision.").size(11).color(MUTED).width(Fill),row![text_input("Unit price",&self.planner.price_input).on_input(|v|message(Event::Price(v))),text_input("Unit kg",&self.planner.weight_input).on_input(|v|message(Event::Weight(v)))].spacing(6),row![button("Save values").on_press(message(Event::ApplyValues)),button("Use source values").on_press(message(Event::ClearValues)).style(button::secondary)].spacing(6)].spacing(8)));
            }
        }
        body.into()
    }
}
