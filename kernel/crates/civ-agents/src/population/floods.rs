use super::*;
use crate::history::{ChronicleKind, FloodStep};

impl Population {
    /// Midnight processing for floods, high waters, and storm episodes (M6b slice BF).
    pub(super) fn floods_day(&mut self, ctx: &mut Ctx) {
        let (now, day) = (ctx.now, ctx.now.day_index());

        // 1. High-water monitoring along river reaches
        let mut receded = false;
        let (_, origins) = ctx.land.river_flow_state(ctx.map, ctx.land_params, day);
        for (r, sources) in origins.iter().enumerate() {
            let q = ctx.land.reach_discharges.get(r).copied().unwrap_or(0.0);
            // High water while the reach holds water beyond its banks: the excess its
            // floodplain takes, whatever the reach's size, as the day's depths are set
            // (`flood_depths`). Every water standing on a home, a field or a crossing's
            // reach is then a high water's, and what it spoils or scours is counted to it.
            // (Until 2026-12-05 only reaches holding 2 m³/s or more within their banks were
            // watched: a brook's floods spoiled stores no record counted; plan §8 36, third.)
            let is_high = ctx
                .land
                .floodplain
                .reaches
                .get(r)
                .is_some_and(|rh| rh.excess_volume_m3(f64::from(q)) > 0.0);

            let active_idx = self.floods.open_on(r as u16);

            let origin = crate::floods::Origin::recorded(sources.clone());
            if is_high {
                if let Some(idx) = active_idx {
                    let hw = &mut self.floods.high_waters[idx];
                    hw.origin.join(&origin);
                    if q > hw.peak_discharge {
                        hw.peak_discharge = q;
                    }
                } else {
                    // New high-water incident
                    let reach = &ctx.map.reaches[r];
                    let at = if let Some(&c) = reach.cells.first() {
                        cell_centre(ctx.map, c as usize)
                    } else {
                        (0.0, 0.0)
                    };
                    let settlement = ctx
                        .land
                        .settlements
                        .iter()
                        .find(|s| {
                            let (sx, sy) = s.hearth_m;
                            (sx - at.0).hypot(sy - at.1) < 500.0
                        })
                        .map(|s| s.id);

                    let hw_id = (self.floods.high_waters.len() + 1) as u32;

                    // Find or create active flood episode
                    let ep_id = if let Some(ep) = self.floods.current_flood_episode_mut() {
                        ep.high_waters.push(hw_id);
                        ep.origin.join(&origin);
                        if q > ep.peak_discharge {
                            ep.peak_discharge = q;
                        }
                        ep.id
                    } else {
                        let new_id = (self.floods.flood_episodes.len() + 1) as u32;
                        self.floods
                            .flood_episodes
                            .push(crate::floods::FloodEpisode {
                                origin: origin.clone(),
                                id: new_id,
                                settlement,
                                first_reach: r as u16,
                                began: now,
                                ended: None,
                                peak_discharge: q,
                                high_waters: vec![hw_id],
                                total_spoiled_kg: 0.0,
                                total_buildings: 0,
                                total_fields_lost: 0,
                                peak_depth_m: 0.0,
                            });
                        new_id
                    };

                    self.floods.high_waters.push(crate::floods::HighWater {
                        origin,
                        id: hw_id,
                        reach: r as u16,
                        settlement,
                        at,
                        began: now,
                        ended: None,
                        peak_discharge: q,
                        peak_stage: 0.0,
                        episode: Some(ep_id),
                        buildings_flooded: 0,
                        fields_flooded: 0,
                        spoiled_kg: 0.0,
                        scoured_crossings: 0,
                    });

                    self.chronicle_push(
                        now,
                        ChronicleKind::Flood,
                        Vec::new(),
                        settlement,
                        Some(at),
                        f64::from(FloodStep::Inundated as u8),
                        format!("The river rose above its banks: flow reached {q:.1} m³/s."),
                    );
                }
            } else if let Some(idx) = active_idx {
                // High water receded
                receded = true;
                self.floods.recede(idx, now);
                let hw = &self.floods.high_waters[idx];
                let at = hw.at;
                let settlement = hw.settlement;
                let ep_id = hw.episode;

                self.chronicle_push(
                    now,
                    ChronicleKind::Flood,
                    Vec::new(),
                    settlement,
                    Some(at),
                    f64::from(FloodStep::Receded as u8),
                    "Floodwaters receded.".to_owned(),
                );

                // If all high waters for this episode ended, close episode
                if let Some(ep_id) = ep_id
                    && !self.floods.open_in_episode(ep_id)
                    && let Some(ep) = self
                        .floods
                        .flood_episodes
                        .iter_mut()
                        .rev()
                        .find(|e| e.id == ep_id)
                {
                    ep.ended = Some(now);
                }
            }
        }

        let open = self.floods.open_waters();
        debug_assert!(
            self.floods.open_is_right(),
            "the high waters kept as open are not those of the list"
        );
        for &i in &open {
            let hw = &self.floods.high_waters[i];
            // The episode of an open high water is among the last.
            if let Some(id) = hw.episode
                && let Some(ep) = self
                    .floods
                    .flood_episodes
                    .iter_mut()
                    .rev()
                    .find(|ep| ep.id == id)
            {
                ep.origin.join(&hw.origin);
            }
        }

        if let Some(ep) = self.floods.current_flood_episode_mut() {
            let flooded_bld = ctx.land.buildings.iter().filter(|b| b.days_wet > 0).count() as u32;
            ep.total_buildings = ep.total_buildings.max(flooded_bld);
            // Its fields lost are counted as each drowned crop lapses (the day's field step).
            // The deepest water over a building or a field is kept as each day's depths are set:
            // the land keeps depths only for the day (record only; nothing decides on it).
            ep.peak_depth_m = ep
                .peak_depth_m
                .max(ctx.land.deepest_flood_over_works(ctx.map));
        }
        if !open.is_empty() {
            // Counted once: they are the same for every reach.
            let flooded_bld = ctx.land.buildings.iter().filter(|b| b.days_wet > 0).count() as u32;
            let fld_flooded = ctx
                .land
                .fields
                .iter()
                .filter(|f| f.submerged_days > 0)
                .count() as u32;
            for &i in &open {
                let hw = &mut self.floods.high_waters[i];
                hw.buildings_flooded = hw.buildings_flooded.max(flooded_bld);
                hw.fields_flooded = hw.fields_flooded.max(fld_flooded);
            }
        }

        // 2. Household flood memory. What a flood cost a household is remembered for its
        // people's years of memory (M6b slice BG).
        let keep_days = (ctx.params.levees.memory_years * DAYS_PER_YEAR as f64).round() as i64;
        // And what fire took that it knew of, for its own years (M6b slice BH).
        let fire_days = (ctx.params.rules.memory_years * DAYS_PER_YEAR as f64).round() as i64;
        for (_, hh) in self.households.iter_mut() {
            hh.forget_flood_losses(day, keep_days);
            hh.forget_fire_losses(day, fire_days);
            let home_cell = cell_of(ctx.map, hh.home);
            let home_cm = ctx
                .land
                .flood_depths
                .get(home_cell)
                .map(|&d| (d * 100.0) as u16)
                .unwrap_or(0);
            let field_cm = ctx
                .land
                .fields
                .iter()
                .filter(|f| f.household == hh.id)
                .map(|f| {
                    let cell = cell_of(ctx.map, f.rect.centre_m());
                    ctx.land.flood_depths.get(cell).copied().unwrap_or(0.0)
                })
                .map(|depth| (depth * 100.0).min(f32::from(u16::MAX)) as u16)
                .max()
                .unwrap_or(0);
            if home_cm > 0 || field_cm > 0 {
                hh.flood_memory.remember(home_cm, field_cm, day);
            }
        }

        // 3. A bank a gathering built that the water broke is told once (M6b slice BG).
        for pi in 0..self.polities.len() {
            let settlement = self.polities[pi].settlement;
            let works: Vec<PermanentId> = self.polities[pi]
                .banks
                .iter()
                .filter_map(|(_, site)| site.work)
                .filter(|w| !self.polities[pi].banks_failed.contains(w))
                .collect();
            for work in works {
                let Some(bank) = ctx.land.banks.iter().find(|b| b.work == work && b.breached)
                else {
                    continue;
                };
                let how = if bank.piping >= 1.0 {
                    "water found a way through it"
                } else {
                    "the water washed its crest away"
                };
                let mid = [(bank.a[0] + bank.b[0]) / 2.0, (bank.a[1] + bank.b[1]) / 2.0];
                let place = ctx
                    .land
                    .settlements
                    .iter()
                    .find(|t| t.id == settlement)
                    .map_or_else(|| "the village".to_owned(), |t| t.name.clone());
                let sentence = format!(
                    "The bank {place}'s people built against floodwater gave way: {how}, \
                     {:.0} m of it.",
                    bank.length_m()
                );
                self.polities[pi].banks_failed.push(work);
                self.chronicle_push(
                    now,
                    ChronicleKind::Flood,
                    Vec::new(),
                    Some(settlement),
                    Some((mid[0] as f32, mid[1] as f32)),
                    f64::from(FloodStep::BankGaveWay as u8),
                    sentence,
                );
            }
        }

        // 4. Banks laws keep are looked over when a high water goes down and at each year's
        // start (M6b slice BG; research 11-12 §5.5: event-driven maintenance plus periodic
        // inspection).
        if receded || day.rem_euclid(DAYS_PER_YEAR) == 0 {
            for pi in 0..self.polities.len() {
                self.look_over_banks(ctx, pi);
            }
        }

        // A storm episode is its calendar day; a second storm day starts a new episode.
        for ep in &mut self.floods.storm_episodes {
            if ep.ended.is_none() && ep.began.day_index() < day {
                ep.ended = Some(SimTime::from_minutes((ep.began.day_index() + 1) * 1440));
            }
        }
    }

    /// The observer raises river reach `reach` to `discharge_m3s` for `days` days (god tool, M6b slice BF; ADR-0022 §13).
    pub fn raise_river(
        &mut self,
        ctx: &mut Ctx,
        reach: usize,
        discharge_m3s: f32,
        days: u32,
    ) -> Result<super::influence::Reached, String> {
        let reach_obj = ctx
            .map
            .reaches
            .get(reach)
            .ok_or_else(|| format!("no reach {reach}"))?;
        let at = reach_obj
            .cells
            .first()
            .map_or((0.0, 0.0), |&c| cell_centre(ctx.map, c as usize));
        let settlement = ctx
            .land
            .settlements
            .iter()
            .find(|s| {
                let (sx, sy) = s.hearth_m;
                (sx - at.0).hypot(sy - at.1) < 500.0
            })
            .map(|s| s.id);
        let id = (self.floods.high_waters.len() + 1) as u32;
        let inf_id = self.influences.add(
            ctx.now,
            crate::influence::InfluenceKind::Flood,
            settlement.unwrap_or_else(|| PermanentId::from_raw(1).expect("id")),
            id,
        );
        if let Some(inf) = self.influences.list.iter_mut().find(|i| i.id == inf_id) {
            inf.until = ctx.now.day_index() + i64::from(days);
            inf.subject = id;
        }
        self.chronicle_push(
            ctx.now,
            ChronicleKind::Influence,
            Vec::new(),
            settlement,
            Some(at),
            f64::from(crate::influence::InfluenceKind::Flood.code()),
            format!(
                "The observer raised reach {reach} to {discharge_m3s:.1} m³/s for {days} days."
            ),
        );
        ctx.land
            .river_forcings
            .retain(|f| f.reach as usize != reach);
        ctx.land.river_forcings.push(civ_land::RiverForcing {
            reach: reach as u32,
            discharge_m3s,
            until_day: ctx.now.day_index() + i64::from(days),
            influence: inf_id,
        });
        let flows = ctx
            .land
            .river_flows(ctx.map, ctx.land_params, ctx.now.day_index());
        ctx.land.update_floods(ctx.map, flows);
        self.floods_day(ctx);
        Ok(super::influence::Reached {
            id: inf_id,
            repeat: false,
            holds: false,
            fit: 0.0,
            chance: 0.0,
        })
    }

    /// The observer sends a gale with `wind_speed_ms` from `direction_deg` (god tool, M6b slice BF; ADR-0022 §13).
    pub fn send_storm(
        &mut self,
        ctx: &mut Ctx,
        wind_speed_ms: f32,
        direction_deg: f32,
    ) -> Result<super::influence::Reached, String> {
        let settlement = ctx.land.settlements.first().map(|s| s.id);
        let id = (self.floods.storm_episodes.len() + 1) as u32;
        let inf_id = self.influences.add(
            ctx.now,
            crate::influence::InfluenceKind::Storm,
            settlement.unwrap_or_else(|| PermanentId::from_raw(1).expect("id")),
            id,
        );
        // Today's visible wind changes; the latent wind anomalies and natural storm series do not.
        ctx.land.weather.today.wind_ms = wind_speed_ms;
        ctx.land.weather.today.gust_ms = wind_speed_ms;
        ctx.land.weather.today.wind_from_deg = direction_deg;
        let storm_pa = 0.5 * 1.225 * f64::from(wind_speed_ms).powi(2);
        let mut owners: Vec<PermanentId> = ctx
            .land
            .buildings
            .iter()
            .filter(|b| !b.condition.is_empty() && b.standing())
            .map(|b| b.household)
            .collect();
        owners.sort_unstable();
        owners.dedup();
        for household in owners {
            self.check_household_origin(ctx, household, storm_pa, inf_id);
        }
        self.chronicle_push(
            ctx.now,
            ChronicleKind::Influence,
            Vec::new(),
            settlement,
            None,
            f64::from(crate::influence::InfluenceKind::Storm.code()),
            format!("The observer sent a gale: wind reached {wind_speed_ms:.1} m/s from {direction_deg:.0}°."),
        );
        Ok(super::influence::Reached {
            id: inf_id,
            repeat: false,
            holds: false,
            fit: 0.0,
            chance: 0.0,
        })
    }
}
