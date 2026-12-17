use ara1247::grafico::chart_svg;
use ara1247::json::parse_suppliers;
use ara1247::nucleo::{demo_suppliers, score, summary_json, Summary};
use ara1247::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1247 — Painel de Fornecedores (demo, 2026-12-17)",
        "es" => "ARA 1247 — Panel de Proveedores (demo, 2026-12-17)",
        _ => "ARA 1247 — Supplier Scoreboard (demo, 2026-12-17)",
    };
    println!("{}", title);
    for (i, a) in s.ranking.iter().enumerate() {
        println!(
            "{}. {:<18} composite {:>6.2} {:<7} target {:>5.1} {} trend {:+.2} ({}) weakest {} -> {}",
            i + 1,
            a.name,
            a.composite,
            a.grade,
            a.target,
            if a.met {
                format!("met +{:.2}", a.gap)
            } else {
                format!("missing {:.2}", a.missing)
            },
            a.trend_delta,
            a.trend,
            a.weakest,
            a.next_action
        );
    }
    println!(
        "{} suppliers · mean composite {:.2} · goals met {}/{} · {} at risk · {} orders · best {} · worst {}",
        s.count, s.mean_composite, s.goals_met, s.count, s.at_risk, s.total_orders, s.best, s.worst
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:12470").expect("bind 127.0.0.1:12470");
    println!("ARA 1247 Supplier Scoreboard at http://127.0.0.1:12470");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1247\",\"porta\":12470}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = score(&demo_suppliers()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/score") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_suppliers(body).and_then(|r| score(&r)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1247 1.0.0"),
        "demo" => show(&score(&demo_suppliers()).unwrap(), lang),
        "score" | "painel" => {
            let path = args
                .get(1)
                .expect("usage: ara1247 score exemplo/fornecedores.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let suppliers = parse_suppliers(&raw).expect("parse suppliers");
            show(&score(&suppliers).expect("score"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_suppliers())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!(
                "commands: demo | score <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]"
            );
            std::process::exit(2);
        }
    }
}
