# Instalador Windows — como ele aparece no GitHub

O repositório sozinho não gera instalador. Quem gera é o GitHub Actions
rodando `.github/workflows/build-windows.yml` num computador Windows da
nuvem do GitHub.

Fluxo:
1. Fase 1 do `CLAUDE.md` pronta (esqueleto Tauri buildando).
2. Disparar o workflow manualmente (aba Actions → Build Windows → Run
   workflow) ou publicar uma tag `v0.1.0`.
3. O Actions compila o Rust, monta o instalador NSIS `.exe` e anexa numa
   Release em rascunho do repositório.
4. Baixar o `.exe` da Release e instalar no Windows.

Observações:
- Sem assinatura digital paga, o Windows SmartScreen mostra aviso de
  "editor desconhecido" na primeira instalação. É normal em app próprio;
  assinatura de código é etapa posterior, se um dia for distribuir.
- Repositório privado: Actions e Releases ficam visíveis só para quem tem
  acesso ao repositório.
- O instalador não vai no commit: ele é produto do build, fica na Release.
