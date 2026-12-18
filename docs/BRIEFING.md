# Briefing original (histórico)

Este documento guarda as decisões que originaram o sistema. O código já
foi gerado a partir dele; ele não é uma ordem de execução para nenhuma
ferramenta — serve como registro do porquê de cada escolha.

## Fatos do projeto

- Editora Som Poético, Rio Branco/AC. Coleção Além dos Meus Olhos: 20
  livretos de reflexão de Celso Poesia (vol. 18 é de Halanna Miranda).
- Todos os 20 eBooks estão no Kindle Unlimited. Zero vendas Amazon
  relatado no início do projeto — o sistema acompanha a evolução daí.
- Livretos físicos 15×21 cm via pontos parceiros (loja, supermercado,
  comércio), consignação ou venda firme.
- A tabela de valores/custos da editora ainda não foi entregue: nenhum
  preço, margem ou condição é inventado. Campo sem valor = "a definir".

## Decisões

- Tauri v2 + Rust + SQLite local; interface reaproveitando o design do
  protótipo aprovado; instalador NSIS gerado pelo GitHub Actions.
- Sem servidor, sem login, sem nuvem: um computador, um banco, backup em
  arquivo.
- Importação KDP sempre com prévia e confirmação; título sem vínculo com
  volume fica visível, nunca é descartado em silêncio.
- Valores monetários em centavos; saldo sempre derivado das
  movimentações.

## O que foi entregue

Painel com indicadores e série mensal reais; CRUD de pontos parceiros;
movimentações e saldos; acertos com cálculo opcional e pagamento;
importação KDP tolerante a cabeçalhos com deduplicação; exportação CSV;
backup do banco. Detalhes do modelo em `docs/ARQUITETURA.md`.
