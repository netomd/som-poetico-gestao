# Arquitetura e modelo de dados

## Camadas

- `src/` — interface (HTML/CSS/JS), design do protótipo aprovado.
- `src-tauri/` — Rust: comandos, validação, SQLite, importação KDP, backup.
- Banco: SQLite local, migrações em `src-tauri/migrations/`.

## Tabelas (MVP)

- `volumes` — id, numero (1–20), titulo, subtitulo, autor, asin, url_amazon,
  kindle_unlimited (bool), ativo.
- `pontos_parceiros` — id, nome, tipo (loja/supermercado/comercio/outro),
  cidade, uf, contato_nome, contato_whatsapp, modelo
  (consignacao/venda_firme), condicao_percentual (nullable, a definir),
  data_entrada, status (ativo/pausado/encerrado), observacoes.
- `movimentacoes` — id, ponto_id, volume_id, tipo
  (remessa/venda/devolucao/perda/ajuste), quantidade, data, valor_unitario
  (nullable), observacoes. Saldo é sempre soma derivada.
- `acertos` — id, ponto_id, periodo_inicio, periodo_fim, valor_devido,
  valor_pago, data_pagamento (nullable), status (aberto/pago/parcial).
- `kdp_importacoes` — id, arquivo_nome, importado_em, periodo, linhas,
  hash_arquivo (deduplicação).
- `kdp_resultados` — id, importacao_id, volume_id (nullable até casar o
  título), titulo_original, mes, vendas_unidades, paginas_ku,
  royalties (nullable).

## Decisões

- Sem servidor, sem login, sem nuvem no MVP: um computador, um banco,
  backup em arquivo. Multiusuário só se um dia houver necessidade real.
- Importação KDP sempre com prévia e confirmação; título que não casar com
  volume fica pendente para vínculo manual, nunca é descartado em silêncio.
- Valores monetários em centavos (inteiro), exibidos em R$.
