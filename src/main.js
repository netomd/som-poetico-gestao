"use strict";
/* Som Poético Gestão — interface.
   Fora do Tauri (navegador comum), mostra aviso e não quebra.
   Nenhum dado falso: tudo vem dos comandos Rust ou fica vazio honesto. */

const invoke =
  window.__TAURI__ && window.__TAURI__.core
    ? window.__TAURI__.core.invoke
    : null;

const $ = (id) => document.getElementById(id);
const esc = (s) =>
  String(s ?? "").replace(/[&<>"']/g, (c) => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
  }[c]));

const fmtNum = (n) => Number(n || 0).toLocaleString("pt-BR");
const fmtBRL = (centavos) =>
  centavos == null
    ? "a definir"
    : (centavos / 100).toLocaleString("pt-BR", {
        style: "currency", currency: "BRL",
      });
const fmtData = (iso) => {
  if (!iso || iso.length < 10) return iso || "—";
  const [a, m, d] = iso.slice(0, 10).split("-");
  return `${d}/${m}/${a}`;
};
const paraCentavos = (valor) => {
  if (valor === "" || valor == null) return null;
  const n = Number(String(valor).replace(",", "."));
  return Number.isFinite(n) ? Math.round(n * 100) : null;
};

let volumes = [];
let pontos = [];
let kdpPendente = null; // {nome, conteudo, periodo}

function mensagem(texto, tipo = "ok") {
  const el = $("mensagem");
  el.textContent = texto;
  el.className = `mensagem ${tipo}`;
  clearTimeout(mensagem._t);
  mensagem._t = setTimeout(() => el.classList.add("oculto"), 6000);
}

async function chamar(comando, args) {
  if (!invoke) throw new Error("Abra o aplicativo desktop para usar o sistema.");
  return invoke(comando, args);
}

/* ---------- navegação ---------- */
document.querySelectorAll("#nav button").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll("#nav button").forEach((b) =>
      b.classList.toggle("ativo", b === btn));
    document.querySelectorAll(".view").forEach((v) =>
      v.classList.toggle("oculto", v.id !== `view-${btn.dataset.view}`));
    window.scrollTo({ top: 0 });
  });
});

/* ---------- painel ---------- */
const ROTULO_TIPO = {
  remessa: "Remessa", venda: "Venda", devolucao: "Devolução",
  perda: "Perda", ajuste: "Ajuste",
};

function linhaMov(m, comAcao) {
  return `<tr>
    <td>${fmtData(m.data)}</td>
    <td>${esc(m.pontoNome)}</td>
    <td>Vol. ${m.volumeNumero} — ${esc(m.volumeTitulo)}</td>
    <td><span class="tag">${ROTULO_TIPO[m.tipo] || esc(m.tipo)}</span></td>
    <td class="num">${fmtNum(m.quantidade)}</td>
    ${comAcao ? `<td class="num">${fmtBRL(m.valorUnitarioCentavos)}</td>
    <td class="acoes"><button class="btn-mini perigo" data-excluir-mov="${m.id}">Excluir</button></td>` : ""}
  </tr>`;
}

async function carregarPainel() {
  const d = await chamar("dashboard_stats");
  $("hero-stats").innerHTML = `
    <div class="stat"><b>${fmtNum(d.pontosAtivos)}</b><span>pontos parceiros ativos</span></div>
    <div class="stat"><b>${fmtNum(d.exemplaresEmPontos)}</b><span>exemplares nos pontos</span></div>
    <div class="stat"><b>${fmtNum(d.kdpVendasUnidades)} <small>eBooks</small></b>
      <span>${fmtNum(d.kdpPaginasKu)} páginas KU · ${fmtBRL(d.kdpRoyaltiesCentavos)} em royalties</span></div>
    <div class="stat"><b>${fmtBRL(d.acertosAbertosCentavos)}</b><span>em acertos em aberto</span></div>`;
  $("caminho-banco").textContent = `Banco local: ${d.caminhoBanco}`;

  const serie = d.serieMensal || [];
  if (!serie.length) {
    $("grafico").innerHTML =
      `<p class="vazio">Ainda sem vendas lançadas nem relatório KDP importado.
       O gráfico nasce do primeiro lançamento.</p>`;
    $("grafico-nota").textContent = "";
  } else {
    const max = Math.max(1, ...serie.flatMap((s) =>
      [s.vendasFisicas, s.vendasKdp, s.paginasKu]));
    const barra = (valor, classe, rotulo) => `
      <div class="barra-linha">
        <div class="barra"><i class="${classe}" style="width:${Math.max(1.5, (valor / max) * 100)}%"></i></div>
        <span class="barra-rotulo">${rotulo}: ${fmtNum(valor)}</span>
      </div>`;
    $("grafico").innerHTML = serie.map((s) => `
      <div class="mes-linha">
        <span class="mes">${esc(s.mes)}</span>
        <div class="barras">
          ${barra(s.vendasFisicas, "fisica", "Livretos")}
          ${barra(s.vendasKdp, "kdp", "eBooks")}
          ${barra(s.paginasKu, "ku", "Páginas KU")}
        </div>
      </div>`).join("");
    $("grafico-nota").textContent =
      "Barras na mesma escala do maior valor do período. Páginas KU costumam dominar a escala.";
  }

  const ultimas = d.ultimasMovimentacoes || [];
  document.querySelector("#tabela-ultimas tbody").innerHTML =
    ultimas.map((m) => linhaMov(m, false)).join("");
  $("ultimas-vazio").classList.toggle("oculto", ultimas.length > 0);
  $("tabela-ultimas").classList.toggle("oculto", ultimas.length === 0);
}

/* ---------- pontos ---------- */
const ROTULO_MODELO = { consignacao: "Consignação", venda_firme: "Venda firme" };
const ROTULO_TIPO_PONTO = {
  loja: "Loja", supermercado: "Supermercado", comercio: "Comércio", outro: "Outro",
};

async function carregarPontos() {
  pontos = await chamar("list_pontos");
  const corpo = document.querySelector("#tabela-pontos tbody");
  corpo.innerHTML = pontos.map((p) => `<tr>
    <td><b>${esc(p.nome)}</b>${p.contatoNome ? `<br><span class="nota">${esc(p.contatoNome)}${p.contatoWhatsapp ? " · " + esc(p.contatoWhatsapp) : ""}</span>` : ""}</td>
    <td>${ROTULO_TIPO_PONTO[p.tipo] || esc(p.tipo)}</td>
    <td>${esc([p.cidade, p.uf].filter(Boolean).join(" / ") || "—")}</td>
    <td>${ROTULO_MODELO[p.modelo] || esc(p.modelo)}</td>
    <td class="num">${p.condicaoPercentual == null ? "a definir" : fmtNum(p.condicaoPercentual) + "%"}</td>
    <td><span class="tag ${esc(p.status)}">${esc(p.status)}</span></td>
    <td class="acoes">
      <button class="btn-mini" data-editar-ponto="${p.id}">Editar</button>
      <button class="btn-mini perigo" data-excluir-ponto="${p.id}">Excluir</button>
    </td></tr>`).join("");
  $("pontos-vazio").classList.toggle("oculto", pontos.length > 0);
  $("tabela-pontos").classList.toggle("oculto", pontos.length === 0);

  const opcoes = pontos.length
    ? pontos.map((p) => `<option value="${p.id}">${esc(p.nome)}</option>`).join("")
    : `<option value="">Cadastre um ponto primeiro</option>`;
  $("mov-ponto").innerHTML = opcoes;
  $("acerto-ponto").innerHTML = opcoes;
}

function limparFormPonto() {
  $("form-ponto").reset();
  $("ponto-id").value = "";
  $("form-ponto-titulo").textContent = "Novo ponto parceiro";
  $("btn-salvar-ponto").textContent = "Cadastrar ponto";
  $("btn-cancelar-ponto").classList.add("oculto");
}

$("form-ponto").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  const condicao = $("ponto-condicao").value;
  const ponto = {
    id: $("ponto-id").value ? Number($("ponto-id").value) : null,
    nome: $("ponto-nome").value,
    tipo: $("ponto-tipo").value,
    cidade: $("ponto-cidade").value || null,
    uf: $("ponto-uf").value || null,
    contatoNome: $("ponto-contato").value || null,
    contatoWhatsapp: $("ponto-whatsapp").value || null,
    modelo: $("ponto-modelo").value,
    condicaoPercentual: condicao === "" ? null : Number(condicao),
    dataEntrada: $("ponto-entrada").value || null,
    status: $("ponto-status").value,
    observacoes: $("ponto-obs").value || null,
  };
  try {
    if (ponto.id) {
      await chamar("update_ponto", { ponto });
      mensagem("Ponto atualizado.");
    } else {
      await chamar("create_ponto", { ponto });
      mensagem("Ponto parceiro cadastrado.");
    }
    limparFormPonto();
    await recarregarTudo();
  } catch (e) { mensagem(String(e), "erro"); }
});

$("btn-cancelar-ponto").addEventListener("click", limparFormPonto);

document.addEventListener("click", async (ev) => {
  const editar = ev.target.closest("[data-editar-ponto]");
  if (editar) {
    const p = pontos.find((x) => x.id === Number(editar.dataset.editarPonto));
    if (!p) return;
    $("ponto-id").value = p.id;
    $("ponto-nome").value = p.nome;
    $("ponto-tipo").value = p.tipo;
    $("ponto-cidade").value = p.cidade || "";
    $("ponto-uf").value = p.uf || "";
    $("ponto-contato").value = p.contatoNome || "";
    $("ponto-whatsapp").value = p.contatoWhatsapp || "";
    $("ponto-modelo").value = p.modelo;
    $("ponto-condicao").value = p.condicaoPercentual ?? "";
    $("ponto-entrada").value = p.dataEntrada || "";
    $("ponto-status").value = p.status;
    $("ponto-obs").value = p.observacoes || "";
    $("form-ponto-titulo").textContent = `Editar: ${p.nome}`;
    $("btn-salvar-ponto").textContent = "Salvar alterações";
    $("btn-cancelar-ponto").classList.remove("oculto");
    $("form-ponto").scrollIntoView({ behavior: "smooth" });
    return;
  }
  const excluirPonto = ev.target.closest("[data-excluir-ponto]");
  if (excluirPonto) {
    if (!confirm("Excluir este ponto parceiro?")) return;
    try {
      await chamar("delete_ponto", { id: Number(excluirPonto.dataset.excluirPonto) });
      mensagem("Ponto excluído.");
      await recarregarTudo();
    } catch (e) { mensagem(String(e), "erro"); }
    return;
  }
  const excluirMov = ev.target.closest("[data-excluir-mov]");
  if (excluirMov) {
    if (!confirm("Excluir esta movimentação? O saldo será recalculado.")) return;
    try {
      await chamar("delete_movimentacao", { id: Number(excluirMov.dataset.excluirMov) });
      mensagem("Movimentação excluída.");
      await recarregarTudo();
    } catch (e) { mensagem(String(e), "erro"); }
    return;
  }
  const excluirAcerto = ev.target.closest("[data-excluir-acerto]");
  if (excluirAcerto) {
    if (!confirm("Excluir este acerto?")) return;
    try {
      await chamar("delete_acerto", { id: Number(excluirAcerto.dataset.excluirAcerto) });
      mensagem("Acerto excluído.");
      await recarregarTudo();
    } catch (e) { mensagem(String(e), "erro"); }
    return;
  }
  const pagar = ev.target.closest("[data-pagar-acerto]");
  if (pagar) {
    const valor = prompt("Valor pago neste acerto (R$):", "");
    if (valor == null) return;
    const centavos = paraCentavos(valor);
    if (centavos == null) { mensagem("Valor inválido.", "erro"); return; }
    try {
      await chamar("registrar_pagamento", {
        id: Number(pagar.dataset.pagarAcerto),
        valorPagoCentavos: centavos,
        dataPagamento: new Date().toISOString().slice(0, 10),
      });
      mensagem("Pagamento registrado.");
      await recarregarTudo();
    } catch (e) { mensagem(String(e), "erro"); }
  }
});

/* ---------- estoque ---------- */
async function carregarEstoque() {
  const [saldos, movs] = await Promise.all([
    chamar("saldos"),
    chamar("list_movimentacoes"),
  ]);
  document.querySelector("#tabela-saldos tbody").innerHTML = saldos.map((s) => `<tr>
    <td>${esc(s.pontoNome)}</td>
    <td>Vol. ${s.volumeNumero} — ${esc(s.volumeTitulo)}</td>
    <td class="num">${fmtNum(s.vendidas)}</td>
    <td class="num"><b>${fmtNum(s.saldo)}</b></td></tr>`).join("");
  $("saldos-vazio").classList.toggle("oculto", saldos.length > 0);
  $("tabela-saldos").classList.toggle("oculto", saldos.length === 0);

  document.querySelector("#tabela-movs tbody").innerHTML =
    movs.map((m) => linhaMov(m, true)).join("");
  $("movs-vazio").classList.toggle("oculto", movs.length > 0);
  $("tabela-movs").classList.toggle("oculto", movs.length === 0);
}

$("form-mov").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  try {
    await chamar("create_movimentacao", {
      mov: {
        pontoId: Number($("mov-ponto").value),
        volumeId: Number($("mov-volume").value),
        tipo: $("mov-tipo").value,
        quantidade: Number($("mov-qtd").value),
        data: $("mov-data").value,
        valorUnitarioCentavos: paraCentavos($("mov-valor").value),
        observacoes: $("mov-obs").value || null,
      },
    });
    mensagem("Movimentação registrada.");
    $("mov-qtd").value = "";
    $("mov-obs").value = "";
    await recarregarTudo();
  } catch (e) { mensagem(String(e), "erro"); }
});

/* ---------- acertos ---------- */
async function carregarAcertos() {
  const acertos = await chamar("list_acertos");
  document.querySelector("#tabela-acertos tbody").innerHTML = acertos.map((a) => `<tr>
    <td>${esc(a.pontoNome)}</td>
    <td>${fmtData(a.periodoInicio)} a ${fmtData(a.periodoFim)}</td>
    <td class="num">${fmtBRL(a.valorDevidoCentavos)}</td>
    <td class="num">${fmtBRL(a.valorPagoCentavos)}</td>
    <td class="num"><b>${fmtBRL(a.valorDevidoCentavos - a.valorPagoCentavos)}</b></td>
    <td><span class="tag ${esc(a.status)}">${esc(a.status)}</span></td>
    <td class="acoes">
      ${a.status !== "pago" ? `<button class="btn-mini" data-pagar-acerto="${a.id}">Registrar pagamento</button>` : ""}
      <button class="btn-mini perigo" data-excluir-acerto="${a.id}">Excluir</button>
    </td></tr>`).join("");
  $("acertos-vazio").classList.toggle("oculto", acertos.length > 0);
  $("tabela-acertos").classList.toggle("oculto", acertos.length === 0);
}

$("form-acerto").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  try {
    await chamar("create_acerto", {
      acerto: {
        pontoId: Number($("acerto-ponto").value),
        periodoInicio: $("acerto-inicio").value,
        periodoFim: $("acerto-fim").value,
        valorDevidoCentavos: paraCentavos($("acerto-valor").value),
      },
    });
    mensagem("Acerto fechado.");
    $("acerto-valor").value = "";
    await recarregarTudo();
  } catch (e) { mensagem(String(e), "erro"); }
});

/* ---------- Amazon KDP ---------- */
async function carregarKdp() {
  const [resultados, importacoes] = await Promise.all([
    chamar("list_kdp_resultados"),
    chamar("list_kdp_importacoes"),
  ]);
  document.querySelector("#tabela-kdp tbody").innerHTML = resultados.map((r) => `<tr>
    <td>${esc(r.mes)}</td>
    <td>${r.volumeNumero ? "Vol. " + r.volumeNumero : '<span class="tag aberto">sem vínculo</span>'}</td>
    <td>${esc(r.tituloOriginal)}</td>
    <td class="num">${fmtNum(r.vendasUnidades)}</td>
    <td class="num">${fmtNum(r.paginasKu)}</td>
    <td class="num">${fmtBRL(r.royaltiesCentavos)}</td></tr>`).join("");
  $("kdp-vazio").classList.toggle("oculto", resultados.length > 0);
  $("tabela-kdp").classList.toggle("oculto", resultados.length === 0);
  $("kdp-importacoes").textContent = importacoes.length
    ? "Importações: " + importacoes
        .map((i) => `${i.arquivoNome} (${i.periodo}, ${i.linhas} linhas)`)
        .join(" · ")
    : "";
}

$("btn-kdp-analisar").addEventListener("click", async () => {
  const arquivo = $("kdp-arquivo").files[0];
  const periodo = $("kdp-periodo").value;
  if (!periodo) { mensagem("Informe o mês do relatório.", "erro"); return; }
  if (!arquivo) { mensagem("Escolha o arquivo CSV do KDP.", "erro"); return; }
  try {
    const conteudo = await arquivo.text();
    const previa = await chamar("analisar_kdp_csv", { conteudo, periodo });
    kdpPendente = { nome: arquivo.name, conteudo, periodo };
    $("kdp-previa").classList.remove("oculto");
    $("kdp-previa-resumo").textContent =
      `${previa.linhas.length} linhas · ${fmtNum(previa.totalVendas)} vendas · ` +
      `${fmtNum(previa.totalPaginasKu)} páginas KU · ` +
      `${fmtBRL(previa.totalRoyaltiesCentavos)} em royalties · ` +
      `${previa.semVinculo} sem vínculo com volume.` +
      (previa.duplicado
        ? " Atenção: este arquivo já foi importado para este período — importar de novo será recusado."
        : "");
    document.querySelector("#tabela-kdp-previa tbody").innerHTML =
      previa.linhas.map((l) => `<tr>
        <td>${esc(l.tituloOriginal)}</td>
        <td>${l.volumeNumero ? "Vol. " + l.volumeNumero : '<span class="tag aberto">sem vínculo</span>'}</td>
        <td>${esc(l.mes)}</td>
        <td class="num">${fmtNum(l.vendasUnidades)}</td>
        <td class="num">${fmtNum(l.paginasKu)}</td>
        <td class="num">${fmtBRL(l.royaltiesCentavos)}</td></tr>`).join("");
    $("btn-kdp-importar").classList.toggle("oculto", previa.duplicado);
  } catch (e) { mensagem(String(e), "erro"); }
});

$("btn-kdp-importar").addEventListener("click", async () => {
  if (!kdpPendente) return;
  try {
    const imp = await chamar("importar_kdp_csv", {
      arquivoNome: kdpPendente.nome,
      conteudo: kdpPendente.conteudo,
      periodo: kdpPendente.periodo,
    });
    mensagem(`Relatório importado: ${imp.linhas} linhas do período ${imp.periodo}.`);
    kdpPendente = null;
    $("kdp-previa").classList.add("oculto");
    $("btn-kdp-importar").classList.add("oculto");
    $("kdp-arquivo").value = "";
    await recarregarTudo();
  } catch (e) { mensagem(String(e), "erro"); }
});

/* ---------- exportação e backup ---------- */
document.querySelectorAll("[data-exportar]").forEach((btn) => {
  btn.addEventListener("click", async () => {
    try {
      const csv = await chamar("exportar_csv", { tabela: btn.dataset.exportar });
      const blob = new Blob(["\ufeff" + csv], { type: "text/csv;charset=utf-8" });
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = `som-poetico-${btn.dataset.exportar}.csv`;
      a.click();
      URL.revokeObjectURL(a.href);
      mensagem("CSV exportado.");
    } catch (e) { mensagem(String(e), "erro"); }
  });
});

$("btn-backup").addEventListener("click", async () => {
  try {
    const caminho = await chamar("backup_banco");
    mensagem(`Backup salvo em: ${caminho}`);
  } catch (e) { mensagem(String(e), "erro"); }
});

/* ---------- início ---------- */
async function recarregarTudo() {
  await carregarPontos();
  await Promise.all([carregarPainel(), carregarEstoque(), carregarAcertos(), carregarKdp()]);
}

(async function iniciar() {
  const hoje = new Date().toISOString().slice(0, 10);
  $("mov-data").value = hoje;
  $("acerto-fim").value = hoje;
  $("kdp-periodo").value = hoje.slice(0, 7);
  if (!invoke) {
    $("aviso-navegador").classList.remove("oculto");
    return;
  }
  try {
    volumes = await chamar("list_volumes");
    $("mov-volume").innerHTML = volumes
      .map((v) => `<option value="${v.id}">Vol. ${v.numero} — ${esc(v.titulo)}</option>`)
      .join("");
    await recarregarTudo();
  } catch (e) {
    mensagem(`Erro ao carregar o sistema: ${e}`, "erro");
  }
})();
