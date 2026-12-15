//! Gráfico SVG determinístico gerado pelo próprio agente (demo).

use crate::nucleo;

pub fn grafico_svg() -> String {
    let (caixa, duplicadas) =
        nucleo::caixa_unica(nucleo::parse_jsonl(nucleo::DEMO_JSONL).expect("demo válida"));
    let nao_lidas = caixa.iter().filter(|m| !m.lida).count();
    let mut canais: Vec<(&str, usize, &str)> = vec![
        ("email", 0, "#b5533c"),
        ("whatsapp", 0, "#2e7d6b"),
        ("telegram", 0, "#3a6ea5"),
        ("sms", 0, "#c9932b"),
        ("slack", 0, "#6b4e8e"),
        ("chat", 0, "#557"),
    ];
    for m in &caixa {
        if let Some(c) = canais.iter_mut().find(|c| c.0 == m.canal) {
            c.1 += 1;
        }
    }
    let maior = canais.iter().map(|c| c.1).max().unwrap_or(1).max(1);
    let mut barras = String::new();
    let mut y = 100;
    for (nome, valor, cor) in &canais {
        let largura = 420 * valor / maior;
        barras.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-size=\"15\" fill=\"#2b2b26\">{nome}</text>\
             <rect x=\"150\" y=\"{y}\" width=\"{largura}\" height=\"22\" rx=\"11\" fill=\"{cor}\"/>\
             <text x=\"{}\" y=\"{}\" font-size=\"15\" fill=\"#2b2b26\">{valor}</text>\n",
            y + 16,
            162 + largura,
            y + 16
        ));
        y += 36;
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"400\" \
         viewBox=\"0 0 720 400\" font-family=\"Georgia, serif\">\n\
         <rect width=\"720\" height=\"400\" fill=\"#efe9dc\"/>\n\
         <text x=\"40\" y=\"46\" font-size=\"24\" fill=\"#2b2b26\">ARA 603 — Ponte de Mensagens</text>\n\
         <text x=\"40\" y=\"74\" font-size=\"15\" fill=\"#6a6558\">demo local: {} mensagens na caixa única · \
         {nao_lidas} não lidas · {duplicadas} duplicada removida</text>\n\
         {barras}\
         <rect x=\"300\" y=\"332\" width=\"120\" height=\"44\" rx=\"8\" fill=\"#8a5a33\"/>\n\
         <text x=\"316\" y=\"360\" font-size=\"15\" fill=\"#fff8e6\">caixa única</text>\n\
         </svg>\n",
        caixa.len()
    )
}
