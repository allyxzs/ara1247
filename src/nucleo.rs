//! Core of ARA 1247 Supplier Scoreboard: composite scores, goals and ranking.
//!
//! Each supplier is scored 0-100 on quality, delivery, price and service.
//! The composite is a fixed weighted mean; every supplier also carries a
//! target (goal) and the previous period's composite, so the panel shows
//! goals met/missing and trend, not just a static number.

#[derive(Debug, Clone, PartialEq)]
pub struct Supplier {
    pub name: String,
    pub quality: f64,
    pub delivery: f64,
    pub price: f64,
    pub service: f64,
    pub target: f64,
    pub previous: f64,
    pub orders: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Scored {
    pub name: String,
    pub quality: f64,
    pub delivery: f64,
    pub price: f64,
    pub service: f64,
    pub target: f64,
    pub previous: f64,
    pub orders: u32,
    pub composite: f64,
    pub grade: &'static str, // elite|strong|watch|at_risk
    pub gap: f64,            // composite - target (negative = missing)
    pub met: bool,
    pub missing: f64, // points still needed to reach the target (0 if met)
    pub trend_delta: f64,
    pub trend: &'static str, // up|down|flat
    pub weakest: &'static str,
    pub next_action: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_composite: f64,
    pub goals_met: usize,
    pub goals_missing: usize,
    pub at_risk: usize,
    pub total_orders: u32,
    pub best: String,
    pub worst: String,
    pub ranking: Vec<Scored>,
}

/// Fixed weights: quality .35, delivery .30, price .20, service .15.
pub fn composite(s: &Supplier) -> f64 {
    round2(s.quality * 0.35 + s.delivery * 0.30 + s.price * 0.20 + s.service * 0.15)
}

pub fn grade(score: f64) -> &'static str {
    if score >= 90.0 {
        "elite"
    } else if score >= 80.0 {
        "strong"
    } else if score >= 65.0 {
        "watch"
    } else {
        "at_risk"
    }
}

pub fn trend(delta: f64) -> &'static str {
    if delta > 0.5 {
        "up"
    } else if delta < -0.5 {
        "down"
    } else {
        "flat"
    }
}

pub fn weakest(s: &Supplier) -> &'static str {
    let mut best = ("quality", s.quality);
    for cand in [("delivery", s.delivery), ("price", s.price), ("service", s.service)] {
        if cand.1 < best.1 {
            best = cand;
        }
    }
    best.0
}

pub fn action_for(weakest: &str) -> &'static str {
    match weakest {
        "quality" => "audit_quality",
        "delivery" => "fix_delivery",
        "price" => "renegotiate_price",
        _ => "service_review",
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn score(suppliers: &[Supplier]) -> Result<Summary, String> {
    if suppliers.is_empty() {
        return Err("no suppliers".into());
    }
    let mut ranking = Vec::new();
    for s in suppliers {
        if s.name.is_empty() {
            return Err("supplier without name".into());
        }
        for v in [s.quality, s.delivery, s.price, s.service, s.target, s.previous] {
            if !(0.0..=100.0).contains(&v) {
                return Err(format!("score out of 0..100 in {}", s.name));
            }
        }
        let comp = composite(s);
        let gap = round2(comp - s.target);
        let delta = round2(comp - s.previous);
        let weak = weakest(s);
        ranking.push(Scored {
            name: s.name.clone(),
            quality: s.quality,
            delivery: s.delivery,
            price: s.price,
            service: s.service,
            target: s.target,
            previous: s.previous,
            orders: s.orders,
            composite: comp,
            grade: grade(comp),
            gap,
            met: gap >= 0.0,
            missing: if gap < 0.0 { round2(-gap) } else { 0.0 },
            trend_delta: delta,
            trend: trend(delta),
            weakest: weak,
            next_action: action_for(weak),
        });
    }
    ranking.sort_by(|a, b| {
        b.composite
            .partial_cmp(&a.composite)
            .unwrap()
            .then_with(|| a.name.cmp(&b.name))
    });
    let mean = round2(ranking.iter().map(|a| a.composite).sum::<f64>() / ranking.len() as f64);
    Ok(Summary {
        count: ranking.len(),
        mean_composite: mean,
        goals_met: ranking.iter().filter(|a| a.met).count(),
        goals_missing: ranking.iter().filter(|a| !a.met).count(),
        at_risk: ranking.iter().filter(|a| a.grade == "at_risk").count(),
        total_orders: ranking.iter().map(|a| a.orders).sum(),
        best: ranking[0].name.clone(),
        worst: ranking[ranking.len() - 1].name.clone(),
        ranking,
    })
}

pub fn demo_suppliers() -> Vec<Supplier> {
    vec![
        Supplier { name: "Vetor Components".into(), quality: 94.0, delivery: 91.0, price: 82.0, service: 88.0, target: 88.0, previous: 86.2, orders: 184 },
        Supplier { name: "Prisma Packaging".into(), quality: 96.0, delivery: 94.0, price: 88.0, service: 92.0, target: 90.0, previous: 91.0, orders: 142 },
        Supplier { name: "Orion Metals".into(), quality: 88.0, delivery: 79.0, price: 85.0, service: 80.0, target: 85.0, previous: 84.5, orders: 210 },
        Supplier { name: "Mare Logistics".into(), quality: 81.0, delivery: 73.0, price: 90.0, service: 78.0, target: 80.0, previous: 76.4, orders: 98 },
        Supplier { name: "Lume Electronics".into(), quality: 90.0, delivery: 86.0, price: 74.0, service: 95.0, target: 84.0, previous: 82.7, orders: 167 },
        Supplier { name: "Serra Plastics".into(), quality: 62.0, delivery: 58.0, price: 71.0, service: 60.0, target: 75.0, previous: 71.3, orders: 76 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|a| {
            format!(
                "{{\"supplier\":\"{}\",\"quality\":{},\"delivery\":{},\"price\":{},\"service\":{},\"target\":{},\"previous\":{},\"orders\":{},\"composite\":{},\"grade\":\"{}\",\"gap\":{},\"met\":{},\"missing\":{},\"trend_delta\":{},\"trend\":\"{}\",\"weakest\":\"{}\",\"next_action\":\"{}\"}}",
                crate::json::escape(&a.name), a.quality, a.delivery, a.price, a.service,
                a.target, a.previous, a.orders, a.composite, a.grade, a.gap, a.met,
                a.missing, a.trend_delta, a.trend, a.weakest, a.next_action
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1247\",\"date\":\"2026-12-17\",\"count\":{},\"mean_composite\":{},\"goals_met\":{},\"goals_missing\":{},\"at_risk\":{},\"total_orders\":{},\"best\":\"{}\",\"worst\":\"{}\",\"ranking\":[{}]}}",
        s.count, s.mean_composite, s.goals_met, s.goals_missing, s.at_risk,
        s.total_orders, crate::json::escape(&s.best), crate::json::escape(&s.worst),
        items.join(",")
    )
}
