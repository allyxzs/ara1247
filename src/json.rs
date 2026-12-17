//! Minimal JSON helpers (no external crates): parse supplier objects, escape strings.
use crate::nucleo::Supplier;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse {"suppliers":[{...}, ...]} (also accepts a bare array).
pub fn parse_suppliers(input: &str) -> Result<Vec<Supplier>, String> {
    // Supplier objects sit one level below the root object, or at top level
    // in a bare array.
    let base: i32 = if input.trim_start().starts_with('[') { 0 } else { 1 };
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == base {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == base {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "supplier") {
                            let orders = field_num(obj, "orders").unwrap_or(0.0);
                            if !(0.0..=1_000_000.0).contains(&orders) {
                                return Err(format!("orders out of range in {}", name));
                            }
                            out.push(Supplier {
                                name,
                                quality: field_num(obj, "quality").ok_or("missing quality")?,
                                delivery: field_num(obj, "delivery").ok_or("missing delivery")?,
                                price: field_num(obj, "price").ok_or("missing price")?,
                                service: field_num(obj, "service").ok_or("missing service")?,
                                target: field_num(obj, "target").ok_or("missing target")?,
                                previous: field_num(obj, "previous").unwrap_or(0.0),
                                orders: orders as u32,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no suppliers found".into());
    }
    Ok(out)
}
