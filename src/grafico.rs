use crate::nucleo::{score, Supplier};

/// Composite-score bars per supplier with a white target tick,
/// deterministic byte-for-byte.
pub fn chart_svg(suppliers: &[Supplier]) -> String {
    let s = score(suppliers).expect("demo suppliers are valid");
    let colors = |g: &str| match g {
        "elite" => "#2dd4bf",
        "strong" => "#22d3ee",
        "watch" => "#facc15",
        _ => "#fb7185",
    };
    let h = 110 + s.ranking.len() * 62;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Supplier composite score vs target\">\n",
        h
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#031614\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#ecfdf5\">ARA 1247 — Supplier composite vs target (0-100)</text>\n",
        h
    ));
    out.push_str("<text x=\"40\" y=\"72\" font-family=\"monospace\" font-size=\"14\" fill=\"#99f6e4\">bar = composite · white tick = goal</text>\n");
    for (i, a) in s.ranking.iter().enumerate() {
        let y = 92 + i * 62;
        let w = a.composite / 100.0 * 460.0;
        let tx = 250.0 + a.target / 100.0 * 460.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#ccfbf1\">{}</text>",
            y + 22, a.name
        ));
        out.push_str(&format!(
            "<rect x=\"250\" y=\"{}\" width=\"460\" height=\"32\" rx=\"9\" fill=\"#0b2e2a\"/>",
            y
        ));
        out.push_str(&format!(
            "<rect x=\"250\" y=\"{}\" width=\"{:.1}\" height=\"32\" rx=\"9\" fill=\"{}\"/>",
            y, w, colors(a.grade)
        ));
        out.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{}\" width=\"4\" height=\"40\" fill=\"#ffffff\"/>",
            tx - 2.0, y - 4
        ));
        out.push_str(&format!(
            "<text x=\"722\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{:.2} {}</text>\n",
            y + 22, a.composite, if a.met { "met" } else { "missing" }
        ));
    }
    out.push_str("</svg>\n");
    out
}
