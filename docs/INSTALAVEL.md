# Instalador Windows — como gerar e baixar

O código do sistema já está completo neste repositório. O instalador
`.exe` é compilado pelo **GitHub Actions** num computador Windows da
nuvem do GitHub — não precisa compilar nada no PC.

## Gerar o instalador

1. No GitHub, abra o repositório e vá na aba **Actions**.
2. Clique em **Build Windows (instalador)** na lista da esquerda.
3. Clique em **Run workflow**, confira a versão (ex.: `v0.1.0`) e confirme.
4. Aguarde o build terminar (o Rust compila do zero na primeira vez;
   pode levar alguns minutos). Bolinha verde = deu certo.
5. Vá em **Releases** (página inicial do repositório, coluna da direita).
   O workflow cria uma Release em **rascunho** com o instalador anexado
   (arquivo `.exe` com `setup` no nome). Baixe esse arquivo.
6. Se quiser, publique a Release (botão de editar → Publish) para ela
   deixar de ser rascunho. Não é obrigatório para baixar.

Alternativa: publicar uma tag de versão (`v0.1.0`, `v0.2.0`...) também
dispara o build automaticamente.

## Instalar

1. Execute o `.exe` baixado.
2. Como o app ainda não tem assinatura digital paga, o Windows
   SmartScreen pode mostrar **"O Windows protegeu o seu PC"**. Isso é
   esperado para aplicativo próprio sem assinatura: clique em
   **Mais informações → Executar assim mesmo**.
3. A instalação é só para o seu usuário (não pede senha de administrador).
4. Abra **Som Poético Gestão** pelo menu Iniciar. Na primeira abertura o
   banco local é criado já com os 20 volumes da coleção cadastrados.

## Onde ficam os dados

Banco SQLite na pasta de dados do aplicativo do seu usuário Windows
(`%APPDATA%\br.com.sompoetico.gestao`). O botão **Fazer backup do banco**
no Painel copia o arquivo para a subpasta `backups` e mostra o caminho.
Guarde cópias desse backup fora do computador de tempos em tempos.

## Se o build falhar

Abra a execução vermelha na aba Actions e leia o passo que falhou. Os
erros mais prováveis numa primeira compilação são de dependência ou de
configuração do Tauri; a mensagem do passo indica o arquivo e a linha.
