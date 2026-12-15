//! ARA 603 — Ponte de Mensagens (CLI + servidor local 127.0.0.1:6030).

use ara603::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 603 Ponte de Mensagens — caixa única de vários canais.

Uso: ara603 <comando> [opções]

Comandos:
  demo                          demonstração offline (simulação local rotulada)
  caixa ARQUIVO.jsonl           caixa única ordenada por prioridade (JSON)
  resumo ARQUIVO.jsonl          totais por canal e remetentes (JSON)
  buscar TERMO ARQUIVO.jsonl    busca local nas mensagens
  exportar ARQUIVO.jsonl        exporta a caixa em CSV
  enviar --canal C --para P --texto T [--url URL]
                                sem --url: simulação local rotulada, nada sai;
                                com --url http://… que VOCÊ indicar: POST real,
                                token lido de $ARA603_TOKEN e mascarado na saída
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             interface web em 127.0.0.1:6030
  --version / --help

Demo, testes e CI são 100% offline. Segredos sempre mascarados (••••).
";

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho).map_err(|e| format!("não li {caminho}: {e}"))
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn enviar(args: &[String]) -> Result<(), String> {
    let canal = opcao(args, "--canal").ok_or("informe --canal")?;
    if !nucleo::CANAIS.contains(&canal.as_str()) {
        return Err(format!("canal desconhecido {canal:?}"));
    }
    let para = opcao(args, "--para").ok_or("informe --para")?;
    let texto = opcao(args, "--texto").ok_or("informe --texto")?;
    match opcao(args, "--url") {
        None => {
            println!(
                "simulação local (nada foi enviado): [{canal}] para {} — {}",
                nucleo::mascarar(&para),
                nucleo::mascarar(&texto)
            );
            Ok(())
        }
        Some(url) => {
            // Único caminho com rede: a URL http que o usuário indicou.
            let resto = url
                .strip_prefix("http://")
                .ok_or("por ser só stdlib, --url aceita http:// (use um relay local para https)")?;
            let (host_porta, caminho) = match resto.split_once('/') {
                Some((h, c)) => (h.to_string(), format!("/{c}")),
                None => (resto.to_string(), "/".to_string()),
            };
            let host = if host_porta.contains(':') {
                host_porta.clone()
            } else {
                format!("{host_porta}:80")
            };
            let token = std::env::var("ARA603_TOKEN").unwrap_or_default();
            let corpo = format!(
                "{{\"canal\":{},\"para\":{},\"texto\":{}}}",
                json::texto(&canal),
                json::texto(&para),
                json::texto(&texto)
            );
            let mut fluxo = TcpStream::connect(&host)
                .map_err(|e| format!("não conectei em {host}: {e}"))?;
            let auth = if token.is_empty() {
                String::new()
            } else {
                format!("Authorization: Bearer {token}\r\n")
            };
            let pedido = format!(
                "POST {caminho} HTTP/1.1\r\nHost: {host_porta}\r\nContent-Type: application/json\r\n{auth}Content-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                corpo.len()
            );
            fluxo
                .write_all(pedido.as_bytes())
                .map_err(|e| e.to_string())?;
            let mut resposta = String::new();
            fluxo
                .read_to_string(&mut resposta)
                .map_err(|e| e.to_string())?;
            let status = resposta.lines().next().unwrap_or("sem resposta");
            println!(
                "enviado via {canal} para {} (token ••••): {status}",
                nucleo::mascarar(&para)
            );
            Ok(())
        }
    }
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = [0u8; 65536];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ARA 603 Ponte de Mensagens\",\"porta\":6030}",
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo(),
        ),
        ("POST", "/api/analisar") => match nucleo::analisar(&corpo) {
            Ok(json) => responder(&mut fluxo, "200 OK", "application/json; charset=utf-8", &json),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 603 Ponte de Mensagens em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara603 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo());
            Ok(())
        }
        "caixa" | "resumo" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            println!("{}", nucleo::analisar(&ler_arquivo(caminho)?)?);
            Ok(())
        }
        "buscar" => {
            let termo = resto.first().ok_or("informe o termo")?;
            let caminho = resto.get(1).ok_or("informe o arquivo .jsonl")?;
            let (caixa, _) = nucleo::caixa_unica(nucleo::parse_jsonl(&ler_arquivo(caminho)?)?);
            let achados = nucleo::buscar(&caixa, termo);
            for m in &achados {
                println!(
                    "[{}] {} {} — {}",
                    m.canal, m.quando, m.remetente, m.texto
                );
            }
            println!("{} mensagem(ns) com {termo:?}", achados.len());
            Ok(())
        }
        "exportar" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            print!("{}", nucleo::exportar_csv(&ler_arquivo(caminho)?)?);
            Ok(())
        }
        "enviar" => enviar(resto),
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(6030);
            servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
