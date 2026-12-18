# Briefing — transformar o protótipo em sistema utilizável

Você é o desenvolvedor deste projeto. Objetivo: pegar o protótipo visual
aprovado em `prototipo/index.html` e construir o sistema real por baixo dele,
sem redesenhar a interface.

## Fatos do projeto (não inventar nada fora disto)

- Editora Som Poético, Rio Branco/AC. Coleção Além dos Meus Olhos: 20
  livretos de reflexão de Celso Poesia (vol. 18 é de Halanna Miranda).
- Todos os 20 eBooks estão no Kindle Unlimited. Zero vendas Amazon relatado
  no início do projeto — o sistema existe para acompanhar a evolução a
  partir daí.
- Livretos físicos 15×21 cm vendidos via pontos parceiros (loja,
  supermercado, comércio), consignação ou venda firme.
- A tabela de valores/custos da editora ainda não foi entregue: nenhum
  preço, margem ou condição pode ser inventado no código ou nas telas.
  Onde faltar valor, campo editável vazio com "a definir".
- Dados reais dos 20 volumes em `dados/colecao-20-volumes.json` (seed).

## Arquitetura (decidida, não trocar sem perguntar)

- Tauri v2 + Rust + SQLite local. Interface HTML/CSS/JS reaproveitando o
  design do protótipo (aspecto Claude: fundo claro quente, tinta escura,
  um acento). Nada de gradiente decorativo, pílulas ou cards genéricos.
- Banco SQLite no diretório de dados do app, com migrações versionadas.
- Build Windows via GitHub Actions (`windows-latest`), instalador NSIS.

## MVP — nesta ordem, uma fase por vez, com teste ao fim de cada uma

1. **Esqueleto Tauri** abrindo a interface do protótipo, buildando no
   Windows (local e Actions). Critério: instalador gerado e app abrindo.
2. **Banco + seed**: tabelas de `docs/ARQUITETURA.md`, seed dos 20 volumes.
3. **Pontos parceiros**: CRUD completo (nome, tipo, cidade, contato,
   modelo consignação/venda firme, data de entrada, status).
4. **Estoque e movimentação**: remessa para ponto, venda, devolução,
   perda; saldo por volume e por ponto sempre derivado das movimentações,
   nunca editado à mão.
5. **Acertos**: fechamento por ponto e período, valor devido calculado das
   vendas e da condição cadastrada; registrar pagamento.
6. **Amazon/KDP**: importação do relatório do KDP (CSV/Excel) com
   prévia antes de gravar, deduplicação por período/título; vendas e
   páginas lidas no Kindle Unlimited por volume e mês.
7. **Painel de evolução**: os indicadores do protótipo alimentados pelos
   dados reais (vendas Amazon, páginas KU, livretos em pontos, acertos em
   aberto), gráfico mensal, comparação entre períodos.
8. **Backup e exportação**: backup do banco em arquivo, exportação CSV
   das tabelas principais, restauração com confirmação.

## Regras

- Nunca inventar dado, preço ou estatística. Campo sem dado = vazio.
- Toda escrita no banco passa por comando Rust validado; a interface nunca
  acessa o SQLite direto.
- Migração de banco sempre aditiva e testada com banco da versão anterior.
- Commit pequeno por fase, mensagem em português dizendo o que mudou e
  como foi testado.
- Antes de cada fase, resuma o plano em tópicos e aguarde aprovação.
