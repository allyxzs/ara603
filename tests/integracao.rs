use ara603::{grafico, json, nucleo};

#[test]
fn demo_valores_conferidos() {
    let d = nucleo::demo();
    assert!(d.contains("\"total\":7"), "{d}");
    assert!(d.contains("\"nao_lidas\":5"), "{d}");
    assert!(d.contains("\"duplicadas_removidas\":1"), "{d}");
    assert!(d.contains("\"simulacao_local\":true"), "{d}");
}

#[test]
fn prioridade_urgente_no_topo() {
    let (caixa, dup) = nucleo::caixa_unica(nucleo::parse_jsonl(nucleo::DEMO_JSONL).unwrap());
    assert_eq!(dup, 1);
    assert_eq!(caixa[0].id, "t1");
    assert_eq!(caixa[0].prioridade, 73);
    assert_eq!(caixa[1].id, "e1");
    assert_eq!(caixa[1].prioridade, 41);
    assert_eq!(caixa.last().unwrap().id, "e2"); // promoção vai para o fim
}

#[test]
fn segredos_mascarados_na_demo() {
    let d = nucleo::demo();
    assert!(!d.contains("segredo123"), "token vazou: {d}");
    assert!(d.contains("token=••••"), "{d}");
    assert!(!d.contains("0800-1234-5678"), "telefone vazou: {d}");
    assert!(d.contains("••••5678"), "{d}");
    assert!(!d.contains("financeiro@empresa.com"), "email vazou: {d}");
    assert!(d.contains("f•••@empresa.com"), "{d}");
}

#[test]
fn mascarar_bearer_e_senha() {
    assert_eq!(nucleo::mascarar("Authorization Bearer abc123"), "Authorization Bearer ••••");
    assert_eq!(nucleo::mascarar("senha=minhasenha ok"), "senha=•••• ok");
}

#[test]
fn canal_desconhecido_erro() {
    let erro = nucleo::parse_jsonl(
        "{\"canal\":\"fax\",\"remetente\":\"x\",\"texto\":\"oi\",\"quando\":\"2026-12-15T10:00\"}",
    )
    .unwrap_err();
    assert!(erro.contains("canal desconhecido"), "{erro}");
}

#[test]
fn campo_obrigatorio_erro() {
    let erro = nucleo::parse_jsonl("{\"canal\":\"email\",\"remetente\":\"x\"}").unwrap_err();
    assert!(erro.contains("obrigatórios"), "{erro}");
}

#[test]
fn json_objeto_plano_e_escapes() {
    let m = json::parse_objeto("{\"a\":\"oi \\\"mundo\\\"\",\"n\":42,\"b\":true}").unwrap();
    assert_eq!(m["a"], json::Valor::Texto("oi \"mundo\"".to_string()));
    assert_eq!(m["n"], json::Valor::Numero(42.0));
    assert_eq!(m["b"], json::Valor::Bool(true));
    assert!(json::parse_objeto("não é json").is_err());
}

#[test]
fn buscar_encontra_e_ignora_caixa() {
    let (caixa, _) = nucleo::caixa_unica(nucleo::parse_jsonl(nucleo::DEMO_JSONL).unwrap());
    assert_eq!(nucleo::buscar(&caixa, "REUNIÃO").len(), 1);
    assert_eq!(nucleo::buscar(&caixa, "inexistente").len(), 0);
}

#[test]
fn exportar_csv_cabecalho_e_linhas() {
    let csv = nucleo::exportar_csv(nucleo::DEMO_JSONL).unwrap();
    let linhas: Vec<&str> = csv.lines().collect();
    assert_eq!(linhas[0], "quando,canal,remetente,assunto,prioridade,lida");
    assert_eq!(linhas.len(), 8); // cabeçalho + 7 mensagens
    assert!(linhas[1].contains("telegram"));
}

#[test]
fn grafico_deterministico_com_valores() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("7 mensagens na caixa única"), "{g}");
    assert!(g.contains("5 não lidas"), "{g}");
}

#[test]
fn pontuacao_limitada_e_promocao_negativa() {
    assert_eq!(nucleo::pontuar("email", "Promoção", "promoção", true), 0);
    assert!(nucleo::pontuar("sms", "urgente", "emergência hoje prazo", false) <= 100);
}
