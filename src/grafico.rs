use crate::nucleo::demo_plan;

/// Countdown bars to the next eclipses from the demo date, deterministic.
pub fn chart_svg() -> String {
    let p = demo_plan();
    let items: Vec<_> = p.items.iter().take(8).collect();
    let max = items.iter().map(|i| i.days_until).max().unwrap_or(1).max(1) as f64;
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 560\" role=\"img\" aria-label=\"Days until upcoming eclipses\">\n");
    out.push_str("<rect width=\"880\" height=\"560\" fill=\"#160a10\"/><circle cx=\"800\" cy=\"70\" r=\"34\" fill=\"#fb7185\" opacity=\"0.9\"/><circle cx=\"818\" cy=\"62\" r=\"30\" fill=\"#160a10\"/>\n");
    out.push_str("<text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#fff1f2\">ARA 1403 — Days until each eclipse (from 2026-12-18)</text>\n");
    for (i, it) in items.iter().enumerate() {
        let y = 86 + i * 56;
        let w = it.days_until as f64 / max * 430.0;
        let color = if it.eclipse.kind == "solar" { "#fb7185" } else { "#a78bfa" };
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#fecdd3\">{} {} {}</text>",
            y + 20, it.eclipse.date, it.eclipse.kind, it.eclipse.etype
        ));
        out.push_str(&format!(
            "<rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"28\" rx=\"8\" fill=\"{}\"/>",
            y, w.max(6.0), color
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{} d</text>\n",
            312.0 + w.max(6.0), y + 20, it.days_until
        ));
    }
    out.push_str("<text x=\"40\" y=\"540\" font-family=\"monospace\" font-size=\"14\" fill=\"#fda4af\">rose = solar (certified glasses) · violet = lunar (naked-eye safe)</text>\n</svg>\n");
    out
}
