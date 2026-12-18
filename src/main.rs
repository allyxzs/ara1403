use ara1403::grafico::chart_svg;
use ara1403::json::parse_query;
use ara1403::nucleo::{demo_plan, plan_json, safety_keys, Plan};
use ara1403::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(p: &Plan, lang: &str) {
    let (title, days, solar, lunar) = match lang {
        "pt" => ("ARA 1403 — Caçador de Eclipses", "dias", "solar", "lunar"),
        "es" => ("ARA 1403 — Cazador de Eclipses", "días", "solar", "lunar"),
        _ => ("ARA 1403 — Eclipse Scout", "days", "solar", "lunar"),
    };
    println!("{} (from {}, kind={})", title, p.from, p.kind);
    for it in &p.items {
        println!("- {} {:<5} {:<7} in {:>4} {} · {} · Saros next ~{}",
            it.eclipse.date, if it.eclipse.kind == "solar" { solar } else { lunar },
            it.eclipse.etype, it.days_until, days, it.eclipse.region, it.saros_next);
    }
    println!("{} upcoming · {} solar · {} lunar", p.items.len(), p.solar, p.lunar);
    if let Some(next) = p.items.first() {
        println!("next: {} {} {} in {} {} · safety: {}",
            next.eclipse.date, next.eclipse.kind, next.eclipse.etype,
            next.days_until, days, safety_keys(next.eclipse.kind).join(", "));
    }
    println!("Saros: 223 synodic months = 6585.32 days (18y 11d ~8h); solar = certified glasses, never direct; lunar = naked-eye safe.");
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:14030").expect("bind 127.0.0.1:14030");
    println!("ARA 1403 Eclipse Scout at http://127.0.0.1:14030");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1403\",\"porta\":14030}");
        } else if first.starts_with("GET /api/demo") {
            respond(&mut stream, "200 OK", "application/json", &plan_json(&demo_plan()));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_query(body) {
                Ok(p) => respond(&mut stream, "200 OK", "application/json", &plan_json(&p)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1403 1.0.0"),
        "demo" => show(&demo_plan(), lang),
        "plan" | "planejar" => {
            let path = args.get(1).expect("usage: ara1403 plan exemplo/consulta.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            show(&parse_query(&raw).expect("parse query"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
