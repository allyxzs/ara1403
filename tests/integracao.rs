use ara1403::grafico::chart_svg;
use ara1403::json::parse_query;
use ara1403::nucleo::{
    civil_from_days, days_from_civil, demo_plan, parse_date, plan, plan_json, safety_keys,
    saros_next, CATALOG,
};
use ara1403::web::PAGE;

#[test]
fn catalog_real_dates_sorted() {
    assert_eq!(CATALOG.len(), 22);
    assert!(CATALOG.iter().all(|e| ("2025-01-01" <= e.date) && (e.date <= "2030-12-31")));
    assert!(CATALOG.windows(2).all(|w| w[0].date < w[1].date));
    // Well-known anchors: total solar 2026-08-12 (Spain) and 2027-08-02 (Egypt).
    assert!(CATALOG.iter().any(|e| e.date == "2026-08-12" && e.kind == "solar" && e.etype == "total"));
    assert!(CATALOG.iter().any(|e| e.date == "2027-08-02" && e.kind == "solar" && e.etype == "total"));
    assert!(CATALOG.iter().any(|e| e.date == "2025-03-14" && e.kind == "lunar" && e.etype == "total"));
}

#[test]
fn civil_date_math() {
    assert_eq!(civil_from_days(days_from_civil(2026, 12, 18)), (2026, 12, 18));
    assert_eq!(parse_date("2027-02-06").unwrap() - parse_date("2026-12-18").unwrap(), 50);
    assert_eq!(parse_date("2024-02-29").unwrap() + 1, parse_date("2024-03-01").unwrap());
    assert!(parse_date("2026-02-30").is_err());
    assert!(parse_date("18/12/2026").is_err());
}

#[test]
fn demo_countdown_and_next() {
    let p = demo_plan();
    assert_eq!(p.from, "2026-12-18");
    assert_eq!(p.items.len(), 14);
    assert_eq!(p.solar + p.lunar, 14);
    let next = &p.items[0];
    assert_eq!(next.eclipse.date, "2027-02-06");
    assert_eq!(next.days_until, 50);
    assert!(p.items.windows(2).all(|w| w[0].days_until <= w[1].days_until));
}

#[test]
fn filter_by_kind() {
    let solar = plan("2026-12-18", "solar").unwrap();
    assert!(solar.items.iter().all(|i| i.eclipse.kind == "solar"));
    assert_eq!(solar.lunar, 0);
    let lunar = plan("2025-01-01", "lunar").unwrap();
    assert!(lunar.items.iter().all(|i| i.eclipse.kind == "lunar"));
    assert_eq!(lunar.items[0].eclipse.date, "2025-03-14");
    assert!(plan("2026-12-18", "comet").is_err());
    assert_eq!(plan("2031-01-01", "all").unwrap().items.len(), 0);
}

#[test]
fn saros_cycle() {
    // +6585 days approx: 18 years and 11 days later (leap years absorbed).
    let next = saros_next("2026-08-12").unwrap();
    assert!(next.starts_with("2044-08-"), "got {next}");
    assert_eq!(parse_date(&next).unwrap() - parse_date("2026-08-12").unwrap(), 6585);
}

#[test]
fn safety_checklists() {
    assert!(safety_keys("solar").contains(&"certified_glasses"));
    assert!(safety_keys("solar").contains(&"never_direct"));
    assert!(safety_keys("lunar").contains(&"naked_eye_safe"));
    assert!(!safety_keys("lunar").contains(&"certified_glasses"));
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/consulta.json").unwrap();
    let p = parse_query(&raw).unwrap();
    assert_eq!(p.items[0].eclipse.date, "2027-02-06");
    let j = plan_json(&p);
    assert!(j.contains("\"days_until\":50"));
    assert!(j.contains("\"saros_days\":6585.32"));
    assert!(parse_query("{}").is_ok()); // defaults to demo date
    assert!(parse_query("nope").is_err());
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("2027-02-06"));
    assert!(chart_svg().contains("#fb7185"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1403-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "#fb7185", "moon"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "planner", "safety", "saros", "limits",
                "certified_glasses", "never_direct", "naked_eye_safe", "days"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png",
                     "assets/grafico.svg", "14030"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
