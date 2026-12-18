//! Eclipse Scout core: a curated catalog of major solar/lunar eclipses
//! 2025-2030 (real dates/types, general visibility region), countdowns
//! from any date, kind filtering, Saros-cycle arithmetic and safety keys.

#[derive(Clone, Debug, PartialEq)]
pub struct Eclipse {
    pub date: &'static str,   // YYYY-MM-DD (UTC date of greatest eclipse)
    pub kind: &'static str,   // "solar" | "lunar"
    pub etype: &'static str,  // "total" | "annular" | "partial"
    pub region: &'static str, // general visibility, English
}

/// Selected major eclipses 2025-2030. Dates/types are the well-known
/// published ones; regions are deliberately general (exact local
/// circumstances require official ephemerides - see README limits).
pub const CATALOG: &[Eclipse] = &[
    Eclipse { date: "2025-03-14", kind: "lunar", etype: "total", region: "Americas, western Europe and Africa" },
    Eclipse { date: "2025-03-29", kind: "solar", etype: "partial", region: "NW Africa, Europe, northern Russia, NE Americas" },
    Eclipse { date: "2025-09-07", kind: "lunar", etype: "total", region: "Asia, Australia, Europe, Africa" },
    Eclipse { date: "2025-09-21", kind: "solar", etype: "partial", region: "South Pacific, New Zealand, Antarctica" },
    Eclipse { date: "2026-02-17", kind: "solar", etype: "annular", region: "Antarctica, southern South America, Africa" },
    Eclipse { date: "2026-03-03", kind: "lunar", etype: "total", region: "Americas, East Asia, Australia" },
    Eclipse { date: "2026-08-12", kind: "solar", etype: "total", region: "Arctic, Greenland, Iceland, Spain" },
    Eclipse { date: "2026-08-28", kind: "lunar", etype: "partial", region: "Americas, Europe, Africa" },
    Eclipse { date: "2027-02-06", kind: "solar", etype: "annular", region: "Chile, Argentina, Atlantic, southern Africa" },
    Eclipse { date: "2027-08-02", kind: "solar", etype: "total", region: "North Africa and the Middle East (incl. Egypt)" },
    Eclipse { date: "2028-01-12", kind: "lunar", etype: "partial", region: "Americas, Europe, Africa, Asia" },
    Eclipse { date: "2028-01-26", kind: "solar", etype: "annular", region: "South America, Atlantic, southern Europe" },
    Eclipse { date: "2028-07-06", kind: "lunar", etype: "partial", region: "Americas, Europe, Africa" },
    Eclipse { date: "2028-07-22", kind: "solar", etype: "total", region: "Australia and New Zealand" },
    Eclipse { date: "2028-12-31", kind: "lunar", etype: "total", region: "Europe, Africa, Asia, Australia" },
    Eclipse { date: "2029-01-14", kind: "solar", etype: "partial", region: "North America" },
    Eclipse { date: "2029-06-12", kind: "solar", etype: "partial", region: "Arctic, northern Europe, Alaska" },
    Eclipse { date: "2029-06-26", kind: "lunar", etype: "total", region: "Americas, Europe, Africa" },
    Eclipse { date: "2029-12-20", kind: "lunar", etype: "total", region: "Americas, Europe, Africa, Asia" },
    Eclipse { date: "2030-06-01", kind: "solar", etype: "annular", region: "Europe, North Africa, Asia" },
    Eclipse { date: "2030-06-15", kind: "lunar", etype: "partial", region: "Europe, Africa, Asia, Australia" },
    Eclipse { date: "2030-11-25", kind: "solar", etype: "total", region: "Southern Africa and Australia" },
];

pub const DEMO_FROM: &str = "2026-12-18";
/// One Saros: 223 synodic months = 6585.32 days (18 years, 11 days, ~8 h).
pub const SAROS_DAYS: f64 = 6585.32;

/// Days since civil epoch (Howard Hinnant's algorithm), proleptic Gregorian.
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn parse_date(s: &str) -> Result<i64, String> {
    let p: Vec<&str> = s.trim().split('-').collect();
    if p.len() != 3 { return Err(format!("invalid date: {s}")); }
    let y: i64 = p[0].parse().map_err(|_| format!("invalid date: {s}"))?;
    let m: i64 = p[1].parse().map_err(|_| format!("invalid date: {s}"))?;
    let d: i64 = p[2].parse().map_err(|_| format!("invalid date: {s}"))?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || !(1900..=2200).contains(&y) {
        return Err(format!("date out of range: {s}"));
    }
    let days = days_from_civil(y, m, d);
    if civil_from_days(days) != (y, m, d) { return Err(format!("invalid date: {s}")); }
    Ok(days)
}

pub fn fmt_date(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Approximate date one Saros later (same series returns ~18y 11d later,
/// shifted ~120 degrees of longitude by the extra ~8 hours).
pub fn saros_next(date: &str) -> Result<String, String> {
    Ok(fmt_date(parse_date(date)? + SAROS_DAYS.round() as i64))
}

/// Safety checklist keys per kind (UI/CLI translate them).
pub fn safety_keys(kind: &str) -> Vec<&'static str> {
    if kind == "solar" {
        vec!["certified_glasses", "never_direct", "no_sunglasses", "supervise_children", "check_filter"]
    } else {
        vec!["naked_eye_safe", "dark_sky", "binoculars_ok", "dress_warm"]
    }
}

#[derive(Clone, Debug)]
pub struct Planned {
    pub eclipse: Eclipse,
    pub days_until: i64,
    pub saros_next: String,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub from: String,
    pub kind: String,
    pub items: Vec<Planned>,
    pub solar: usize,
    pub lunar: usize,
}

/// Upcoming eclipses (on/after `from`), optionally filtered by kind.
pub fn plan(from: &str, kind: &str) -> Result<Plan, String> {
    let kind = match kind { "solar" | "lunar" | "all" => kind, _ => return Err(format!("invalid kind: {kind}")) };
    let base = parse_date(from)?;
    let mut items = Vec::new();
    let (mut solar, mut lunar) = (0usize, 0usize);
    for e in CATALOG {
        let days = parse_date(e.date)? - base;
        if days < 0 { continue; }
        if kind != "all" && e.kind != kind { continue; }
        if e.kind == "solar" { solar += 1; } else { lunar += 1; }
        items.push(Planned { eclipse: e.clone(), days_until: days, saros_next: saros_next(e.date)? });
    }
    items.sort_by_key(|p| p.days_until);
    Ok(Plan { from: from.to_string(), kind: kind.to_string(), items, solar, lunar })
}

pub fn demo_plan() -> Plan { plan(DEMO_FROM, "all").unwrap() }

fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }

pub fn plan_json(p: &Plan) -> String {
    let mut out = format!(
        "{{\"from\":\"{}\",\"kind\":\"{}\",\"count\":{},\"solar\":{},\"lunar\":{},\"saros_days\":{},\"eclipses\":[",
        p.from, p.kind, p.items.len(), p.solar, p.lunar, SAROS_DAYS
    );
    for (i, it) in p.items.iter().enumerate() {
        if i > 0 { out.push(','); }
        let safety: Vec<String> = safety_keys(it.eclipse.kind).iter().map(|k| format!("\"{k}\"")).collect();
        out.push_str(&format!(
            "{{\"date\":\"{}\",\"kind\":\"{}\",\"type\":\"{}\",\"region\":\"{}\",\"days_until\":{},\"saros_next\":\"{}\",\"safety\":[{}]}}",
            it.eclipse.date, it.eclipse.kind, it.eclipse.etype, esc(it.eclipse.region),
            it.days_until, it.saros_next, safety.join(",")
        ));
    }
    out.push_str("]}");
    out
}
