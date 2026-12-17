use ara1247::grafico::chart_svg;
use ara1247::json::parse_suppliers;
use ara1247::nucleo::{
    composite, demo_suppliers, grade, score, summary_json, trend, weakest, Supplier,
};
use ara1247::web::PAGE;

#[test]
fn demo_ranking_and_goals() {
    let s = score(&demo_suppliers()).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.best, "Prisma Packaging");
    assert_eq!(s.worst, "Serra Plastics");
    assert_eq!(s.ranking[0].composite, 93.2);
    assert_eq!(s.ranking[0].grade, "elite");
    assert!(s.ranking[0].met);
    assert_eq!(s.goals_met, 3);
    assert_eq!(s.goals_missing, 3);
    assert_eq!(s.at_risk, 1);
    assert_eq!(s.mean_composite, 82.52);
    assert_eq!(s.total_orders, 877);
}

#[test]
fn missing_points_and_trend() {
    let s = score(&demo_suppliers()).unwrap();
    let serra = s.ranking.iter().find(|a| a.name == "Serra Plastics").unwrap();
    assert_eq!(serra.composite, 62.3);
    assert!(!serra.met);
    assert_eq!(serra.missing, 12.7);
    assert_eq!(serra.trend, "down");
    assert_eq!(serra.weakest, "delivery");
    assert_eq!(serra.next_action, "fix_delivery");
    let mare = s.ranking.iter().find(|a| a.name == "Mare Logistics").unwrap();
    assert_eq!(mare.missing, 0.05);
    assert_eq!(mare.trend, "up");
}

#[test]
fn weighted_composite() {
    let s = Supplier {
        name: "x".into(),
        quality: 100.0,
        delivery: 0.0,
        price: 0.0,
        service: 0.0,
        target: 50.0,
        previous: 0.0,
        orders: 1,
    };
    assert_eq!(composite(&s), 35.0);
    assert_eq!(weakest(&s), "delivery");
}

#[test]
fn grades_and_trends() {
    assert_eq!(grade(95.0), "elite");
    assert_eq!(grade(85.0), "strong");
    assert_eq!(grade(70.0), "watch");
    assert_eq!(grade(40.0), "at_risk");
    assert_eq!(trend(2.0), "up");
    assert_eq!(trend(-2.0), "down");
    assert_eq!(trend(0.2), "flat");
}

#[test]
fn errors() {
    assert!(score(&[]).is_err());
    let bad = vec![Supplier {
        name: "x".into(),
        quality: 101.0,
        delivery: 0.0,
        price: 0.0,
        service: 0.0,
        target: 50.0,
        previous: 0.0,
        orders: 1,
    }];
    assert!(score(&bad).is_err());
    assert!(parse_suppliers("{}").is_err());
    assert!(parse_suppliers("{\"suppliers\":[{\"supplier\":\"x\"}]}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/fornecedores.json").unwrap();
    let suppliers = parse_suppliers(&raw).unwrap();
    assert_eq!(suppliers.len(), 6);
    let s = score(&suppliers).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"best\":\"Prisma Packaging\""));
    assert!(json.contains("\"goals_met\":3"));
    // Bare array form is also accepted.
    let bare = parse_suppliers(
        "[{\"supplier\":\"A\",\"quality\":90,\"delivery\":90,\"price\":90,\"service\":90,\"target\":80,\"previous\":85,\"orders\":3}]",
    )
    .unwrap();
    assert_eq!(bare.len(), 1);
    assert_eq!(score(&bare).unwrap().ranking[0].composite, 90.0);
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_suppliers()), chart_svg(&demo_suppliers()));
    let svg = chart_svg(&demo_suppliers());
    assert!(svg.contains("Prisma Packaging"));
    assert!(svg.contains("white tick = goal"));
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{",
        "pt:{",
        "es:{",
        "localStorage",
        "ara1247-lang",
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "document.documentElement.lang",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Every i18n key must exist in all three dictionaries.
    for key in [
        "title", "subtitle", "kpi_mean", "kpi_met", "kpi_missing", "kpi_orders",
        "scoreboard", "filter_all", "filter_met", "filter_missing", "filter_risk",
        "selected", "composite", "target", "met", "missing", "points_short",
        "trend_up", "trend_down", "trend_flat", "vs_previous", "orders",
        "quality", "delivery", "price", "service", "elite", "strong", "watch",
        "at_risk", "weakest", "next_action", "audit_quality", "fix_delivery",
        "renegotiate_price", "service_review", "try", "tryhint", "analyze",
        "ok", "err", "limits", "best", "worst",
    ] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in [
            "README.md",
            "README.pt-BR.md",
            "README.es.md",
            "assets/demo.gif",
            "assets/logo.svg",
            "assets/print.png",
            "assets/grafico.svg",
            "127.0.0.1:12470",
            "/api/score",
        ] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
