# Som Poético Gestão — Coleção Além dos Meus Olhos

Sistema desktop para Windows que gerencia a evolução dos resultados da
coleção Além dos Meus Olhos, da Editora Som Poético (Rio Branco/AC):

- **Amazon KDP** — importação do relatório em CSV (com prévia e
  confirmação), vendas de eBooks e páginas lidas no Kindle Unlimited por
  volume e mês, sem duplicar importação repetida.
- **Livretos físicos 15×21 cm** — pontos parceiros (lojas, supermercados,
  comércios) em consignação ou venda firme, remessas, vendas, devoluções,
  saldo por ponto sempre calculado das movimentações.
- **Acertos** — fechamento por ponto e período, com cálculo a partir das
  vendas registradas quando houver dado, e registro de pagamento.
- **Painel** — indicadores e evolução mensal alimentados só por dado real.
  Campo sem valor definido aparece como "a definir"; nenhum preço, margem
  ou estatística é inventado.

## Como o instalador é gerado

O código deste repositório já está completo. Quem compila é o **GitHub
Actions** num runner Windows (`.github/workflows/build-windows.yml`):
disparando o workflow manualmente ou publicando uma tag `v*`, ele gera o
instalador `.exe` (NSIS) e anexa numa Release do repositório.
Passo a passo em `docs/INSTALAVEL.md`.

## Arquitetura

- **Tauri v2 + Rust** — shell desktop leve, interface HTML/CSS/JS em `src/`
  reaproveitando a linguagem visual do protótipo aprovado
  (`prototipo/index.html`, guardado como referência).
- **SQLite local** (`rusqlite` embutido) — banco no computador do usuário,
  sem servidor e sem mensalidade. Seed dos 20 volumes na primeira abertura.
- Valores monetários em **centavos** no banco; saldo sempre derivado das
  movimentações; toda escrita passa por comando Rust validado.

Estrutura:

```
src/                  interface (index.html, styles.css, main.js)
src-tauri/            Rust: comandos, banco, importação KDP, backup
dados/                dados reais dos 20 volumes (fonte do seed)
docs/                 arquitetura, instalador e briefing original
prototipo/            protótipo visual aprovado (referência de design)
.github/workflows/    build do instalador no Windows
```

## Rodar em desenvolvimento (opcional)

Requer Node 20+ e Rust estável. `npm install` e depois `npm run dev`.
Para gerar o instalador localmente no Windows: `npm run build`.
