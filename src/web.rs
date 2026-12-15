//! Interface-objeto: tubos pneumáticos de correio interno convergindo
//! numa caixa central de madeira.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 603 — Ponte de Mensagens</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:'Courier New',ui-monospace,monospace;
background:repeating-linear-gradient(0deg,#e8dfca 0 46px,#e2d6ba 46px 48px);color:#2b2b26;min-height:100vh}
header{text-align:center;padding:20px 10px 0}h1{margin:0;font-size:32px;letter-spacing:2px;text-transform:uppercase}
.sub{color:#6a6558;margin:4px 0 0}
.central{position:relative;max-width:1040px;margin:8px auto 0;height:300px}
svg.tubos{position:absolute;inset:0;width:100%;height:100%}
.boca{position:absolute;background:#3d3a33;color:#f4ecd9;border:3px solid #b08d4f;border-radius:50%;
width:86px;height:86px;display:flex;flex-direction:column;align-items:center;justify-content:center;
font-size:12px;text-align:center;box-shadow:inset 0 0 18px #000}
.boca b{font-size:19px}
.caixa{position:absolute;left:50%;bottom:6px;transform:translateX(-50%);background:linear-gradient(#a06a38,#7c4f24);
color:#fff8e6;border:4px solid #5d3b18;border-radius:10px;padding:12px 26px;text-align:center;
box-shadow:0 10px 20px #0005}.caixa b{font-size:22px}
.capsula{position:absolute;width:34px;height:16px;border-radius:9px;background:linear-gradient(#d9b36c,#a87f35);
border:2px solid #6e521f;animation:voa 3.2s ease-in infinite}
@keyframes voa{0%{left:12%;top:66px;opacity:0}15%{opacity:1}100%{left:48%;top:218px;opacity:0}}
main{max-width:1040px;margin:0 auto;padding:6px 14px 36px;display:grid;grid-template-columns:1.25fr .75fr;gap:16px}
@media(max-width:760px){main{grid-template-columns:1fr}}
.ficha{background:#fffdf4;border:2px solid #8a7a55;border-radius:6px;padding:16px;box-shadow:4px 4px 0 #8a7a5566}
.ficha h2{margin-top:0;text-transform:uppercase;letter-spacing:1px;font-size:18px}
.msg{border-bottom:1px dashed #b3a37e;padding:8px 0;font-size:14px}
.msg .meta{color:#6a6558;font-size:12px}
.prio{float:right;background:#b5533c;color:#fff;border-radius:9px;padding:0 9px;font-weight:bold}
.lida{opacity:.62}.filtros button{margin:0 4px 8px 0}
button{background:#3d3a33;color:#f4ecd9;border:2px solid #b08d4f;border-radius:6px;
padding:7px 13px;font:inherit;cursor:pointer}button:hover{background:#57534a}
textarea,input{width:100%;font:inherit;font-size:12px;border:2px solid #8a7a55;border-radius:6px;
background:#fff;padding:8px}textarea{min-height:120px}
.nota{font-size:12px;color:#6a6558}
</style></head><body>
<header><h1>📬 Ponte de Mensagens</h1>
<p class="sub">ARA 603 · caixa única de vários canais — tubos internos, 127.0.0.1:6030</p></header>
<section class="central" aria-label="Tubos pneumáticos convergindo na caixa">
<svg class="tubos" viewBox="0 0 1040 300" preserveAspectRatio="none" aria-hidden="true">
<g fill="none" stroke="#8f96a0" stroke-width="17" opacity=".85">
<path d="M90 60 Q300 60 500 235"/><path d="M300 42 Q430 90 515 235"/>
<path d="M520 36 L520 232"/><path d="M740 42 Q615 90 528 235"/>
<path d="M950 60 Q745 60 545 235"/></g>
<g fill="none" stroke="#c7ccd4" stroke-width="5">
<path d="M90 60 Q300 60 500 235"/><path d="M520 36 L520 232"/>
<path d="M950 60 Q745 60 545 235"/></g></svg>
<div class="capsula"></div>
<div class="boca" style="left:4%;top:16px">email<b id="n-email">–</b></div>
<div class="boca" style="left:25%;top:0">whatsapp<b id="n-whatsapp">–</b></div>
<div class="boca" style="left:47%;top:0">telegram<b id="n-telegram">–</b></div>
<div class="boca" style="right:25%;top:0">sms<b id="n-sms">–</b></div>
<div class="boca" style="right:4%;top:16px">slack/chat<b id="n-outros">–</b></div>
<div class="caixa">📥 CAIXA ÚNICA<br><b id="resumo">…</b></div>
</section>
<main>
<section class="ficha"><h2>Fichas que chegaram pelos tubos</h2>
<div class="filtros" id="filtros"></div>
<input id="busca" placeholder="buscar nas fichas (remetente, assunto, texto)…">
<div id="mensagens"></div></section>
<section class="ficha"><h2>Despachar outro lote</h2>
<p class="nota">Cole mensagens em JSONL (uma por linha: canal, remetente, texto, quando).
Análise 100% local; segredos são mascarados (••••). Enviar de verdade só pelo
comando <code>enviar --url</code> no terminal, com a URL que você indicar.</p>
<textarea id="jsonl" aria-label="Mensagens JSONL"></textarea>
<p><button id="analisar">Soprar pelos tubos</button></p>
<div id="resultado"></div></section>
</main>
<script>
let dados=null,filtro='todos';
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function desenhar(){
 const termo=document.getElementById('busca').value.toLowerCase();
 const lista=dados.mensagens.filter(m=>(filtro==='todos'||m.canal===filtro)&&
  (m.remetente+' '+m.assunto+' '+m.texto).toLowerCase().includes(termo));
 document.getElementById('mensagens').innerHTML=lista.map(m=>
  '<div class="msg'+(m.lida?' lida':'')+'"><span class="prio">'+m.prioridade+'</span>'+
  '<b>'+esc(m.remetente)+'</b> '+(m.assunto?'· '+esc(m.assunto):'')+
  '<div>'+esc(m.texto)+'</div><div class="meta">'+esc(m.canal)+' · '+esc(m.quando)+
  (m.lida?' · lida':' · <b>não lida</b>')+'</div></div>').join('')||'<p>Nenhuma ficha aqui.</p>';
}
function mostrar(d){
 dados=d;
 document.getElementById('resumo').textContent=d.total+' mensagens · '+d.nao_lidas+' não lidas';
 const conta=c=>{const x=d.por_canal.find(p=>p.canal===c);return x?x.total:0};
 ['email','whatsapp','telegram','sms'].forEach(c=>
  document.getElementById('n-'+c).textContent=conta(c));
 document.getElementById('n-outros').textContent=conta('slack')+conta('chat');
 document.getElementById('filtros').innerHTML=['todos',...d.por_canal.map(p=>p.canal)]
  .map(c=>'<button data-c="'+c+'">'+c+'</button>').join('');
 document.querySelectorAll('#filtros button').forEach(b=>b.onclick=()=>{filtro=b.dataset.c;desenhar()});
 desenhar();
}
document.getElementById('busca').oninput=desenhar;
fetch('/api/demo').then(r=>r.json()).then(mostrar);
document.getElementById('analisar').onclick=async()=>{
 const r=await fetch('/api/analisar',{method:'POST',
  body:document.getElementById('jsonl').value});
 const d=await r.json();
 document.getElementById('resultado').innerHTML=d.erro?
  '<p>⚠️ '+esc(d.erro)+'</p>':'<p>✅ '+d.total+' mensagem(ns), '+d.nao_lidas+
  ' não lida(s), '+d.duplicadas_removidas+' duplicada(s) removida(s).</p>';
 if(!d.erro) mostrar(d);
};
</script></body></html>
"##;
