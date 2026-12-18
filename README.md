# Som Poético — Gestão da Coleção Além dos Meus Olhos

Sistema desktop (Windows) para gerenciar a evolução dos resultados da coleção
Além dos Meus Olhos, da Editora Som Poético (Rio Branco/AC):

- eBooks na Amazon KDP (20 volumes, todos no Kindle Unlimited);
- livretos físicos 15×21 cm em pontos parceiros (lojas, supermercados e
  comércios), em consignação ou venda firme.

## Estado atual

`prototipo/index.html` é o protótipo visual aprovado (design travado).
Ele é **demonstrativo**: indicadores fixos, sem persistência. A tarefa deste
repositório é transformar esse protótipo em sistema utilizável, mantendo o
design e construindo o motor por baixo.

## Arquitetura decidida

- **Tauri v2** — shell desktop em Rust, interface HTML/CSS reaproveitando o
  design aprovado. Executável leve para Windows.
- **Rust** — comandos, regras de negócio e acesso a dados.
- **SQLite local** — banco no computador do usuário, sem servidor e sem
  mensalidade. Backup/exportação em arquivo.
- **GitHub Actions (runner Windows)** — compila o instalador `.exe`/`.msi`.

## Como continuar

Leia `CLAUDE.md` (briefing completo para o Claude Code) e
`docs/ARQUITETURA.md` (modelo de dados e fases do MVP).
