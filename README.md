# ARA 603 — Ponte de Mensagens

![Demonstração do ARA 603](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: tubos pneumáticos convergindo numa caixa">

**Caixa única de vários canais — todos os tubos de correio interno desaguando numa caixa só, sem sair da sua máquina.**

O ARA 603 junta mensagens de email, WhatsApp, Telegram, SMS, Slack e chat
numa caixa única ordenada por prioridade. Ele lê um arquivo JSONL local
(uma mensagem por linha), deduplica, mascara segredos e resume por canal
e remetente. É uma ferramenta local e determinística em Rust, só com a
biblioteca padrão — nenhuma crate externa, nenhuma nuvem.

## O que ele faz

- **Caixa única** — os seis canais viram uma fila só, ordenada por
  prioridade (urgência, prazo, canal, não lida) e cronologia.
- **Deduplicação** — a mesma mensagem entregue duas vezes (mesmo `id`)
  entra uma vez só.
- **Segredos mascarados** — `token=••••`, `Bearer ••••`, telefones e
  cartões viram `••••5678` e e-mails viram `f•••@empresa.com` em
  qualquer saída, UI ou log.
- **Busca local** em remetente, assunto e texto.
- **Exportação CSV** da caixa ordenada.
- **Envio opcional** — sem `--url`, o comando `enviar` é uma simulação
  local rotulada e nada sai da máquina; com `--url http://…` que *você*
  indicar, faz o POST real com o token de `$ARA603_TOKEN` (mascarado na
  saída). Demo, testes e CI são 100% offline.

## Formato de entrada (JSONL)

```json
{"id":"t1","canal":"telegram","remetente":"Equipe ARA","texto":"URGENTE: reunião movida para hoje às 14h","quando":"2026-12-15T09:05","lida":false}
```

Campos: `canal` (`email`, `whatsapp`, `telegram`, `sms`, `slack`,
`chat`), `remetente`, `texto` e `quando` são obrigatórios; `id`,
`assunto` e `lida` são opcionais. Veja `exemplo/mensagens.jsonl`.

## Demonstração (valores conferidos)

```console
$ ./bin/ara603 demo
```

A demo embutida (simulação local com 8 linhas de exemplo) resulta em
**7 mensagens na caixa única**, **5 não lidas** e **1 duplicada
removida**. No topo, a do Telegram — "URGENTE: reunião movida para hoje
às 14h" — com **prioridade 73**; em seguida o email da fatura
(prioridade 41, com o `token=` mascarado); a promoção fica por último
(prioridade 8). Por canal: email 2, whatsapp 1, telegram 1, sms 1,
slack 1, chat 1.

![Interface: tubos pneumáticos convergindo na caixa](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Sem dependências externas.

```bash
./bin/ara603 demo                                    # simulação local offline
./bin/ara603 caixa exemplo/mensagens.jsonl           # caixa única em JSON
./bin/ara603 resumo exemplo/mensagens.jsonl          # totais por canal/remetente
./bin/ara603 buscar reunião exemplo/mensagens.jsonl  # busca local
./bin/ara603 exportar exemplo/mensagens.jsonl        # CSV da caixa
./bin/ara603 enviar --canal email --para ana@empresa.com --texto "oi"   # simulação
ARA603_TOKEN=... ./bin/ara603 enviar --canal chat --para ana --texto "oi" --url http://127.0.0.1:9000/hook
./bin/ara603 grafico                                 # regenera assets/grafico.svg
./bin/ara603 serve                                   # http://127.0.0.1:6030
./bin/ara603 --version
```

## Interface web

`./bin/ara603 serve` sobe a central de tubos pneumáticos em
**http://127.0.0.1:6030** (somente localhost): bocas dos tubos por
canal com contadores, caixa central com o placar, fichas filtráveis e
buscáveis e um formulário para colar um JSONL e analisar na hora.

API JSON local:

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ARA 603 Ponte de Mensagens","porta":6030}` |
| `GET /api/demo` | a caixa única da demo (simulação local) |
| `POST /api/analisar` | corpo JSONL puro → caixa, totais e duplicadas |

## Testes

```bash
make test    # cargo test: núcleo, máscaras, prioridade, CSV, gráfico
make check   # testes + grafico byte a byte
```

## Privacidade

Local e privado por construção: o JSONL é lido do seu disco, a
interface escuta só em `127.0.0.1`, segredos são mascarados antes de
qualquer saída e o único caminho com rede é o `enviar --url` com a URL
que você mesmo passar. Sem contas, sem telemetria, sem nuvem.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
