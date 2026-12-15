//! Núcleo do ARA 603 — Ponte de Mensagens.
//! Caixa única de vários canais a partir de JSONL local: normaliza,
//! deduplica, mascara segredos, pontua prioridade e resume. Offline.

use crate::json::{self, Valor};
use std::collections::{BTreeMap, BTreeSet};

pub const VERSAO: &str = "1.0.0";
pub const CANAIS: [&str; 6] = ["email", "whatsapp", "telegram", "sms", "slack", "chat"];

#[derive(Debug, Clone, PartialEq)]
pub struct Mensagem {
    pub id: String,
    pub canal: String,
    pub remetente: String,
    pub assunto: String,
    pub texto: String,
    pub quando: String, // ISO 8601 local, ordenável como texto
    pub lida: bool,
    pub prioridade: i64,
}

fn campo_texto(m: &BTreeMap<String, Valor>, chave: &str) -> String {
    match m.get(chave) {
        Some(Valor::Texto(s)) => s.clone(),
        Some(Valor::Numero(n)) => format!("{n}"),
        _ => String::new(),
    }
}

/// Mascara segredos antes de qualquer saída: token=…, Bearer …, senhas,
/// sequências longas de dígitos (cartão/telefone completo) e e-mails.
pub fn mascarar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let palavras: Vec<&str> = texto.split(' ').collect();
    let mut i = 0;
    while i < palavras.len() {
        let p = palavras[i];
        let minuscula = p.to_lowercase();
        if minuscula == "bearer" && i + 1 < palavras.len() {
            saida.push_str(p);
            saida.push_str(" ••••");
            i += 2;
        } else if ["token=", "senha=", "password=", "apikey=", "api_key="]
            .iter()
            .any(|k| minuscula.contains(k))
        {
            let pos = p.find('=').unwrap();
            saida.push_str(&p[..=pos]);
            saida.push_str("••••");
            i += 1;
        } else if p.contains('@') && p.contains('.') {
            let (antes, depois) = p.split_once('@').unwrap();
            let inicial: String = antes.chars().take(1).collect();
            saida.push_str(&format!("{inicial}•••@{depois}"));
            i += 1;
        } else {
            let digitos = p.chars().filter(|c| c.is_ascii_digit()).count();
            let so_digitos = p.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | '.'));
            if so_digitos && digitos >= 8 {
                let ultimos: String = p.chars().rev().take(4).collect::<String>()
                    .chars().rev().collect();
                saida.push_str(&format!("••••{ultimos}"));
            } else {
                saida.push_str(p);
            }
            i += 1;
        }
        if i < palavras.len() {
            saida.push(' ');
        }
    }
    saida
}

/// Prioridade determinística: palavras de urgência + canal + não lida.
pub fn pontuar(canal: &str, assunto: &str, texto: &str, lida: bool) -> i64 {
    let junto = format!("{} {}", assunto, texto).to_lowercase();
    let mut pontos = 0i64;
    for (palavra, peso) in [
        ("urgente", 40), ("emergência", 40), ("emergencia", 40),
        ("hoje", 15), ("amanhã", 10), ("amanha", 10), ("prazo", 15),
        ("pagamento", 10), ("reunião", 8), ("reuniao", 8), ("fatura", 8),
        ("obrigado", -5), ("parabéns", -5), ("promoção", -15), ("promocao", -15),
    ] {
        if junto.contains(palavra) {
            pontos += peso;
        }
    }
    pontos += match canal {
        "sms" => 10,
        "whatsapp" | "telegram" => 5,
        "email" => 3,
        _ => 0,
    };
    if !lida {
        pontos += 5;
    }
    pontos.clamp(0, 100)
}

pub fn parse_jsonl(texto: &str) -> Result<Vec<Mensagem>, String> {
    let mut mensagens = Vec::new();
    for (n, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let mapa = json::parse_objeto(linha)
            .map_err(|e| format!("linha {}: {e}", n + 1))?;
        let canal = campo_texto(&mapa, "canal").to_lowercase();
        if !CANAIS.contains(&canal.as_str()) {
            return Err(format!(
                "linha {}: canal desconhecido {canal:?} (use {})",
                n + 1,
                CANAIS.join(", ")
            ));
        }
        let remetente = campo_texto(&mapa, "remetente");
        let texto_msg = campo_texto(&mapa, "texto");
        let quando = campo_texto(&mapa, "quando");
        if remetente.is_empty() || texto_msg.is_empty() || quando.is_empty() {
            return Err(format!(
                "linha {}: remetente, texto e quando são obrigatórios",
                n + 1
            ));
        }
        let assunto = campo_texto(&mapa, "assunto");
        let lida = matches!(mapa.get("lida"), Some(Valor::Bool(true)));
        let id = {
            let bruto = campo_texto(&mapa, "id");
            if bruto.is_empty() {
                format!("{canal}-{remetente}-{quando}")
            } else {
                bruto
            }
        };
        mensagens.push(Mensagem {
            prioridade: pontuar(&canal, &assunto, &texto_msg, lida),
            id,
            canal,
            remetente: mascarar(&remetente),
            assunto: mascarar(&assunto),
            texto: mascarar(&texto_msg),
            quando,
            lida,
        });
    }
    Ok(mensagens)
}

/// Deduplica por id (primeira ocorrência vence) e ordena: não lidas de
/// maior prioridade primeiro, depois cronologia decrescente.
pub fn caixa_unica(mensagens: Vec<Mensagem>) -> (Vec<Mensagem>, usize) {
    let mut vistos = BTreeSet::new();
    let mut unicas = Vec::new();
    let mut duplicadas = 0;
    for m in mensagens {
        if vistos.insert(m.id.clone()) {
            unicas.push(m);
        } else {
            duplicadas += 1;
        }
    }
    unicas.sort_by(|a, b| {
        b.prioridade
            .cmp(&a.prioridade)
            .then_with(|| b.quando.cmp(&a.quando))
            .then_with(|| a.id.cmp(&b.id))
    });
    (unicas, duplicadas)
}

pub fn buscar<'a>(mensagens: &'a [Mensagem], termo: &str) -> Vec<&'a Mensagem> {
    let termo = termo.to_lowercase();
    mensagens
        .iter()
        .filter(|m| {
            format!("{} {} {}", m.remetente, m.assunto, m.texto)
                .to_lowercase()
                .contains(&termo)
        })
        .collect()
}

fn mensagem_json(m: &Mensagem) -> String {
    format!(
        "{{\"id\":{},\"canal\":{},\"remetente\":{},\"assunto\":{},\"texto\":{},\"quando\":{},\"lida\":{},\"prioridade\":{}}}",
        json::texto(&m.id),
        json::texto(&m.canal),
        json::texto(&m.remetente),
        json::texto(&m.assunto),
        json::texto(&m.texto),
        json::texto(&m.quando),
        m.lida,
        m.prioridade
    )
}

pub fn analisar(texto_jsonl: &str) -> Result<String, String> {
    let (caixa, duplicadas) = caixa_unica(parse_jsonl(texto_jsonl)?);
    let nao_lidas = caixa.iter().filter(|m| !m.lida).count();
    let mut por_canal: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut remetentes: BTreeMap<&str, usize> = BTreeMap::new();
    for m in &caixa {
        let e = por_canal.entry(m.canal.as_str()).or_default();
        e.0 += 1;
        if !m.lida {
            e.1 += 1;
        }
        *remetentes.entry(m.remetente.as_str()).or_default() += 1;
    }
    let canais_json: Vec<String> = por_canal
        .iter()
        .map(|(c, (total, nl))| {
            format!(
                "{{\"canal\":{},\"total\":{},\"nao_lidas\":{}}}",
                json::texto(c),
                total,
                nl
            )
        })
        .collect();
    let mut top: Vec<(&&str, &usize)> = remetentes.iter().collect();
    top.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    let remetentes_json: Vec<String> = top
        .iter()
        .take(5)
        .map(|(r, n)| format!("{{\"remetente\":{},\"mensagens\":{}}}", json::texto(r), n))
        .collect();
    let mensagens_json: Vec<String> = caixa.iter().map(mensagem_json).collect();
    Ok(format!(
        "{{\"simulacao_local\":true,\"total\":{},\"nao_lidas\":{},\"duplicadas_removidas\":{},\"por_canal\":[{}],\"top_remetentes\":[{}],\"mensagens\":[{}]}}",
        caixa.len(),
        nao_lidas,
        duplicadas,
        canais_json.join(","),
        remetentes_json.join(","),
        mensagens_json.join(",")
    ))
}

pub fn exportar_csv(texto_jsonl: &str) -> Result<String, String> {
    let (caixa, _) = caixa_unica(parse_jsonl(texto_jsonl)?);
    let mut out = String::from("quando,canal,remetente,assunto,prioridade,lida\n");
    for m in &caixa {
        let limpo = |s: &str| s.replace(',', ";").replace('\n', " ");
        out.push_str(&format!(
            "{},{},{},{},{},{}\n",
            m.quando,
            m.canal,
            limpo(&m.remetente),
            limpo(&m.assunto),
            m.prioridade,
            if m.lida { "sim" } else { "não" }
        ));
    }
    Ok(out)
}

pub const DEMO_JSONL: &str = r#"{"id":"e1","canal":"email","remetente":"financeiro@empresa.com","assunto":"Fatura de dezembro","texto":"A fatura vence hoje, pagamento pelo boleto token=segredo123","quando":"2026-12-15T08:10","lida":false}
{"id":"w1","canal":"whatsapp","remetente":"Mãe","texto":"Almoço domingo ao meio-dia, traz a sobremesa!","quando":"2026-12-15T08:42","lida":false}
{"id":"t1","canal":"telegram","remetente":"Equipe ARA","texto":"URGENTE: reunião movida para hoje às 14h","quando":"2026-12-15T09:05","lida":false}
{"id":"s1","canal":"sms","remetente":"Banco","texto":"Código de confirmação enviado, ligue 0800-1234-5678 se não foi você","quando":"2026-12-15T09:20","lida":true}
{"id":"e2","canal":"email","remetente":"loja@exemplo.com","assunto":"Promoção imperdível","texto":"Promoção de fim de ano, só hoje!","quando":"2026-12-15T07:30","lida":false}
{"id":"w1","canal":"whatsapp","remetente":"Mãe","texto":"Almoço domingo ao meio-dia, traz a sobremesa!","quando":"2026-12-15T08:42","lida":false}
{"id":"k1","canal":"slack","remetente":"ana@empresa.com","texto":"Obrigado pela revisão, prazo cumprido","quando":"2026-12-15T10:01","lida":true}
{"id":"c1","canal":"chat","remetente":"Suporte","texto":"Seu chamado foi atualizado, resposta amanhã","quando":"2026-12-15T10:15","lida":false}
"#;

pub fn demo() -> String {
    analisar(DEMO_JSONL).expect("demo embutida é válida")
}
