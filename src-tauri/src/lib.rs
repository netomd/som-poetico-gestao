// Som Poético Gestão — motor em Rust.
// Banco SQLite local, comandos Tauri validados, valores em centavos,
// saldo sempre derivado das movimentações. Nenhum preço é inventado:
// campo sem valor fica NULL e a interface mostra "a definir".

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, State};

pub struct DbState {
    conn: Mutex<Connection>,
    db_path: PathBuf,
}

type CmdResult<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

// ---------- estruturas trocadas com a interface (camelCase) ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Volume {
    pub id: i64,
    pub numero: i64,
    pub titulo: String,
    pub subtitulo: Option<String>,
    pub autor: String,
    pub asin: Option<String>,
    pub url_amazon: Option<String>,
    pub kindle_unlimited: bool,
    pub ativo: bool,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Ponto {
    pub id: Option<i64>,
    pub nome: String,
    pub tipo: String,
    pub cidade: Option<String>,
    pub uf: Option<String>,
    pub contato_nome: Option<String>,
    pub contato_whatsapp: Option<String>,
    pub modelo: String,
    pub condicao_percentual: Option<f64>,
    pub data_entrada: Option<String>,
    pub status: String,
    pub observacoes: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Movimentacao {
    pub id: i64,
    pub ponto_id: i64,
    pub ponto_nome: String,
    pub volume_id: i64,
    pub volume_numero: i64,
    pub volume_titulo: String,
    pub tipo: String,
    pub quantidade: i64,
    pub data: String,
    pub valor_unitario_centavos: Option<i64>,
    pub observacoes: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NovaMovimentacao {
    pub ponto_id: i64,
    pub volume_id: i64,
    pub tipo: String,
    pub quantidade: i64,
    pub data: String,
    pub valor_unitario_centavos: Option<i64>,
    pub observacoes: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Saldo {
    pub ponto_id: i64,
    pub ponto_nome: String,
    pub volume_id: i64,
    pub volume_numero: i64,
    pub volume_titulo: String,
    pub saldo: i64,
    pub vendidas: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Acerto {
    pub id: i64,
    pub ponto_id: i64,
    pub ponto_nome: String,
    pub periodo_inicio: String,
    pub periodo_fim: String,
    pub valor_devido_centavos: i64,
    pub valor_pago_centavos: i64,
    pub data_pagamento: Option<String>,
    pub status: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NovoAcerto {
    pub ponto_id: i64,
    pub periodo_inicio: String,
    pub periodo_fim: String,
    // Se vier vazio, o Rust tenta calcular das vendas do período e da
    // condição cadastrada no ponto. Sem dado suficiente, retorna erro
    // pedindo o valor — nunca chuta.
    pub valor_devido_centavos: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KdpResultado {
    pub id: i64,
    pub importacao_id: i64,
    pub volume_id: Option<i64>,
    pub volume_numero: Option<i64>,
    pub titulo_original: String,
    pub mes: String,
    pub vendas_unidades: i64,
    pub paginas_ku: i64,
    pub royalties_centavos: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KdpImportacao {
    pub id: i64,
    pub arquivo_nome: String,
    pub importado_em: String,
    pub periodo: String,
    pub linhas: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KdpPreviaLinha {
    pub titulo_original: String,
    pub asin: Option<String>,
    pub volume_numero: Option<i64>,
    pub mes: String,
    pub vendas_unidades: i64,
    pub paginas_ku: i64,
    pub royalties_centavos: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KdpPrevia {
    pub linhas: Vec<KdpPreviaLinha>,
    pub total_vendas: i64,
    pub total_paginas_ku: i64,
    pub total_royalties_centavos: i64,
    pub sem_vinculo: i64,
    pub duplicado: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SerieMes {
    pub mes: String,
    pub vendas_fisicas: i64,
    pub vendas_kdp: i64,
    pub paginas_ku: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub pontos_ativos: i64,
    pub exemplares_em_pontos: i64,
    pub vendas_fisicas_unidades: i64,
    pub vendas_fisicas_centavos: i64,
    pub acertos_abertos_centavos: i64,
    pub kdp_vendas_unidades: i64,
    pub kdp_paginas_ku: i64,
    pub kdp_royalties_centavos: i64,
    pub serie_mensal: Vec<SerieMes>,
    pub ultimas_movimentacoes: Vec<Movimentacao>,
    pub caminho_banco: String,
}

#[derive(Deserialize)]
struct SeedVolume {
    numero: i64,
    titulo: String,
    subtitulo: Option<String>,
    autor: String,
    asin: Option<String>,
    url_amazon: Option<String>,
}

// ---------- banco: abertura, migrações, seed ----------

const SEED_VOLUMES: &str = include_str!("../seed_volumes.json");

fn abrir_banco(db_path: &PathBuf) -> CmdResult<Connection> {
    let conn = Connection::open(db_path).map_err(err)?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS volumes (
           id INTEGER PRIMARY KEY,
           numero INTEGER NOT NULL UNIQUE,
           titulo TEXT NOT NULL,
           subtitulo TEXT,
           autor TEXT NOT NULL,
           asin TEXT,
           url_amazon TEXT,
           kindle_unlimited INTEGER NOT NULL DEFAULT 1,
           ativo INTEGER NOT NULL DEFAULT 1
         );
         CREATE TABLE IF NOT EXISTS pontos_parceiros (
           id INTEGER PRIMARY KEY,
           nome TEXT NOT NULL,
           tipo TEXT NOT NULL DEFAULT 'comercio',
           cidade TEXT,
           uf TEXT,
           contato_nome TEXT,
           contato_whatsapp TEXT,
           modelo TEXT NOT NULL DEFAULT 'consignacao',
           condicao_percentual REAL,
           data_entrada TEXT,
           status TEXT NOT NULL DEFAULT 'ativo',
           observacoes TEXT
         );
         CREATE TABLE IF NOT EXISTS movimentacoes (
           id INTEGER PRIMARY KEY,
           ponto_id INTEGER NOT NULL REFERENCES pontos_parceiros(id),
           volume_id INTEGER NOT NULL REFERENCES volumes(id),
           tipo TEXT NOT NULL,
           quantidade INTEGER NOT NULL,
           data TEXT NOT NULL,
           valor_unitario_centavos INTEGER,
           observacoes TEXT
         );
         CREATE TABLE IF NOT EXISTS acertos (
           id INTEGER PRIMARY KEY,
           ponto_id INTEGER NOT NULL REFERENCES pontos_parceiros(id),
           periodo_inicio TEXT NOT NULL,
           periodo_fim TEXT NOT NULL,
           valor_devido_centavos INTEGER NOT NULL,
           valor_pago_centavos INTEGER NOT NULL DEFAULT 0,
           data_pagamento TEXT,
           status TEXT NOT NULL DEFAULT 'aberto'
         );
         CREATE TABLE IF NOT EXISTS kdp_importacoes (
           id INTEGER PRIMARY KEY,
           arquivo_nome TEXT NOT NULL,
           importado_em TEXT NOT NULL,
           periodo TEXT NOT NULL,
           linhas INTEGER NOT NULL,
           hash_arquivo TEXT NOT NULL UNIQUE
         );
         CREATE TABLE IF NOT EXISTS kdp_resultados (
           id INTEGER PRIMARY KEY,
           importacao_id INTEGER NOT NULL REFERENCES kdp_importacoes(id),
           volume_id INTEGER REFERENCES volumes(id),
           titulo_original TEXT NOT NULL,
           mes TEXT NOT NULL,
           vendas_unidades INTEGER NOT NULL DEFAULT 0,
           paginas_ku INTEGER NOT NULL DEFAULT 0,
           royalties_centavos INTEGER
         );
         PRAGMA user_version = 1;",
    )
    .map_err(err)?;

    // Seed dos 20 volumes só na primeira abertura (tabela vazia).
    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM volumes", [], |r| r.get(0))
        .map_err(err)?;
    if total == 0 {
        let volumes: Vec<SeedVolume> = serde_json::from_str(SEED_VOLUMES).map_err(err)?;
        for v in volumes {
            conn.execute(
                "INSERT INTO volumes (numero, titulo, subtitulo, autor, asin, url_amazon, kindle_unlimited, ativo)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 1)",
                params![v.numero, v.titulo, v.subtitulo, v.autor, v.asin, v.url_amazon],
            )
            .map_err(err)?;
        }
    }
    Ok(conn)
}

fn texto_opcional(v: &Option<String>) -> Option<String> {
    match v {
        Some(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        _ => None,
    }
}

// ---------- comandos: painel e volumes ----------

fn listar_movimentacoes(conn: &Connection, limite: i64) -> CmdResult<Vec<Movimentacao>> {
    let mut stmt = conn
        .prepare(
            "SELECT m.id, m.ponto_id, p.nome, m.volume_id, v.numero, v.titulo,
                    m.tipo, m.quantidade, m.data, m.valor_unitario_centavos, m.observacoes
             FROM movimentacoes m
             JOIN pontos_parceiros p ON p.id = m.ponto_id
             JOIN volumes v ON v.id = m.volume_id
             ORDER BY m.data DESC, m.id DESC
             LIMIT ?1",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map(params![limite], |r| {
            Ok(Movimentacao {
                id: r.get(0)?,
                ponto_id: r.get(1)?,
                ponto_nome: r.get(2)?,
                volume_id: r.get(3)?,
                volume_numero: r.get(4)?,
                volume_titulo: r.get(5)?,
                tipo: r.get(6)?,
                quantidade: r.get(7)?,
                data: r.get(8)?,
                valor_unitario_centavos: r.get(9)?,
                observacoes: r.get(10)?,
            })
        })
        .map_err(err)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(err)?);
    }
    Ok(out)
}

#[tauri::command]
fn dashboard_stats(state: State<DbState>) -> CmdResult<Dashboard> {
    let conn = state.conn.lock().map_err(err)?;
    let um = |sql: &str| -> CmdResult<i64> {
        conn.query_row(sql, [], |r| r.get::<_, Option<i64>>(0))
            .map(|v| v.unwrap_or(0))
            .map_err(err)
    };
    // Saldo em pontos: remessa/ajuste somam; venda/devolução/perda subtraem.
    let exemplares = um(
        "SELECT SUM(CASE WHEN tipo IN ('remessa','ajuste') THEN quantidade ELSE -quantidade END)
         FROM movimentacoes",
    )?;
    let mut serie: Vec<SerieMes> = Vec::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT mes,
                        COALESCE((SELECT SUM(quantidade) FROM movimentacoes
                                  WHERE tipo='venda' AND substr(data,1,7)=meses.mes),0),
                        COALESCE((SELECT SUM(vendas_unidades) FROM kdp_resultados
                                  WHERE mes=meses.mes),0),
                        COALESCE((SELECT SUM(paginas_ku) FROM kdp_resultados
                                  WHERE mes=meses.mes),0)
                 FROM (
                   SELECT substr(data,1,7) AS mes FROM movimentacoes WHERE tipo='venda'
                   UNION
                   SELECT mes FROM kdp_resultados
                 ) AS meses
                 ORDER BY mes",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(SerieMes {
                    mes: r.get(0)?,
                    vendas_fisicas: r.get(1)?,
                    vendas_kdp: r.get(2)?,
                    paginas_ku: r.get(3)?,
                })
            })
            .map_err(err)?;
        for row in rows {
            serie.push(row.map_err(err)?);
        }
    }
    Ok(Dashboard {
        pontos_ativos: um("SELECT COUNT(*) FROM pontos_parceiros WHERE status='ativo'")?,
        exemplares_em_pontos: exemplares,
        vendas_fisicas_unidades: um(
            "SELECT SUM(quantidade) FROM movimentacoes WHERE tipo='venda'",
        )?,
        vendas_fisicas_centavos: um(
            "SELECT SUM(quantidade * valor_unitario_centavos) FROM movimentacoes
             WHERE tipo='venda' AND valor_unitario_centavos IS NOT NULL",
        )?,
        acertos_abertos_centavos: um(
            "SELECT SUM(valor_devido_centavos - valor_pago_centavos) FROM acertos
             WHERE status != 'pago'",
        )?,
        kdp_vendas_unidades: um("SELECT SUM(vendas_unidades) FROM kdp_resultados")?,
        kdp_paginas_ku: um("SELECT SUM(paginas_ku) FROM kdp_resultados")?,
        kdp_royalties_centavos: um("SELECT SUM(royalties_centavos) FROM kdp_resultados")?,
        serie_mensal: serie,
        ultimas_movimentacoes: listar_movimentacoes(&conn, 8)?,
        caminho_banco: state.db_path.to_string_lossy().to_string(),
    })
}

#[tauri::command]
fn list_volumes(state: State<DbState>) -> CmdResult<Vec<Volume>> {
    let conn = state.conn.lock().map_err(err)?;
    let mut stmt = conn
        .prepare(
            "SELECT id, numero, titulo, subtitulo, autor, asin, url_amazon,
                    kindle_unlimited, ativo
             FROM volumes ORDER BY numero",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Volume {
                id: r.get(0)?,
                numero: r.get(1)?,
                titulo: r.get(2)?,
                subtitulo: r.get(3)?,
                autor: r.get(4)?,
                asin: r.get(5)?,
                url_amazon: r.get(6)?,
                kindle_unlimited: r.get::<_, i64>(7)? != 0,
                ativo: r.get::<_, i64>(8)? != 0,
            })
        })
        .map_err(err)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(err)?);
    }
    Ok(out)
}

// ---------- comandos: pontos parceiros ----------

fn ler_ponto(r: &rusqlite::Row) -> rusqlite::Result<Ponto> {
    Ok(Ponto {
        id: Some(r.get(0)?),
        nome: r.get(1)?,
        tipo: r.get(2)?,
        cidade: r.get(3)?,
        uf: r.get(4)?,
        contato_nome: r.get(5)?,
        contato_whatsapp: r.get(6)?,
        modelo: r.get(7)?,
        condicao_percentual: r.get(8)?,
        data_entrada: r.get(9)?,
        status: r.get(10)?,
        observacoes: r.get(11)?,
    })
}

const COLS_PONTO: &str = "id, nome, tipo, cidade, uf, contato_nome, contato_whatsapp,
                          modelo, condicao_percentual, data_entrada, status, observacoes";

#[tauri::command]
fn list_pontos(state: State<DbState>) -> CmdResult<Vec<Ponto>> {
    let conn = state.conn.lock().map_err(err)?;
    let sql = format!("SELECT {COLS_PONTO} FROM pontos_parceiros ORDER BY nome");
    let mut stmt = conn.prepare(&sql).map_err(err)?;
    let rows = stmt.query_map([], ler_ponto).map_err(err)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(err)?);
    }
    Ok(out)
}

fn validar_ponto(p: &Ponto) -> CmdResult<()> {
    if p.nome.trim().is_empty() {
        return Err("Informe o nome do ponto parceiro.".into());
    }
    if !["loja", "supermercado", "comercio", "outro"].contains(&p.tipo.as_str()) {
        return Err("Tipo de ponto inválido.".into());
    }
    if !["consignacao", "venda_firme"].contains(&p.modelo.as_str()) {
        return Err("Modelo inválido: consignação ou venda firme.".into());
    }
    if let Some(c) = p.condicao_percentual {
        if !(0.0..=100.0).contains(&c) {
            return Err("Condição percentual deve ficar entre 0 e 100.".into());
        }
    }
    Ok(())
}

#[tauri::command]
fn create_ponto(state: State<DbState>, ponto: Ponto) -> CmdResult<i64> {
    validar_ponto(&ponto)?;
    let conn = state.conn.lock().map_err(err)?;
    conn.execute(
        "INSERT INTO pontos_parceiros
           (nome, tipo, cidade, uf, contato_nome, contato_whatsapp, modelo,
            condicao_percentual, data_entrada, status, observacoes)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![
            ponto.nome.trim(),
            ponto.tipo,
            texto_opcional(&ponto.cidade),
            texto_opcional(&ponto.uf),
            texto_opcional(&ponto.contato_nome),
            texto_opcional(&ponto.contato_whatsapp),
            ponto.modelo,
            ponto.condicao_percentual,
            texto_opcional(&ponto.data_entrada),
            ponto.status,
            texto_opcional(&ponto.observacoes),
        ],
    )
    .map_err(err)?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
fn update_ponto(state: State<DbState>, ponto: Ponto) -> CmdResult<()> {
    validar_ponto(&ponto)?;
    let id = ponto.id.ok_or("Ponto sem id para atualizar.")?;
    let conn = state.conn.lock().map_err(err)?;
    let n = conn
        .execute(
            "UPDATE pontos_parceiros SET nome=?1, tipo=?2, cidade=?3, uf=?4,
                    contato_nome=?5, contato_whatsapp=?6, modelo=?7,
                    condicao_percentual=?8, data_entrada=?9, status=?10,
                    observacoes=?11
             WHERE id=?12",
            params![
                ponto.nome.trim(),
                ponto.tipo,
                texto_opcional(&ponto.cidade),
                texto_opcional(&ponto.uf),
                texto_opcional(&ponto.contato_nome),
                texto_opcional(&ponto.contato_whatsapp),
                ponto.modelo,
                ponto.condicao_percentual,
                texto_opcional(&ponto.data_entrada),
                ponto.status,
                texto_opcional(&ponto.observacoes),
                id,
            ],
        )
        .map_err(err)?;
    if n == 0 {
        return Err("Ponto não encontrado.".into());
    }
    Ok(())
}

#[tauri::command]
fn delete_ponto(state: State<DbState>, id: i64) -> CmdResult<()> {
    let conn = state.conn.lock().map_err(err)?;
    let movs: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM movimentacoes WHERE ponto_id=?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(err)?;
    if movs > 0 {
        return Err(
            "Este ponto já tem movimentações. Em vez de excluir, mude o status para encerrado."
                .into(),
        );
    }
    conn.execute("DELETE FROM acertos WHERE ponto_id=?1", params![id])
        .map_err(err)?;
    conn.execute("DELETE FROM pontos_parceiros WHERE id=?1", params![id])
        .map_err(err)?;
    Ok(())
}

// ---------- comandos: movimentações e saldos ----------

#[tauri::command]
fn list_movimentacoes(state: State<DbState>) -> CmdResult<Vec<Movimentacao>> {
    let conn = state.conn.lock().map_err(err)?;
    listar_movimentacoes(&conn, 500)
}

#[tauri::command]
fn create_movimentacao(state: State<DbState>, mov: NovaMovimentacao) -> CmdResult<i64> {
    if !["remessa", "venda", "devolucao", "perda", "ajuste"].contains(&mov.tipo.as_str()) {
        return Err("Tipo de movimentação inválido.".into());
    }
    if mov.quantidade <= 0 {
        return Err("Quantidade deve ser maior que zero.".into());
    }
    if mov.data.len() != 10 {
        return Err("Informe a data da movimentação.".into());
    }
    let conn = state.conn.lock().map_err(err)?;
    conn.execute(
        "INSERT INTO movimentacoes
           (ponto_id, volume_id, tipo, quantidade, data, valor_unitario_centavos, observacoes)
         VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![
            mov.ponto_id,
            mov.volume_id,
            mov.tipo,
            mov.quantidade,
            mov.data,
            mov.valor_unitario_centavos,
            texto_opcional(&mov.observacoes),
        ],
    )
    .map_err(err)?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
fn delete_movimentacao(state: State<DbState>, id: i64) -> CmdResult<()> {
    let conn = state.conn.lock().map_err(err)?;
    conn.execute("DELETE FROM movimentacoes WHERE id=?1", params![id])
        .map_err(err)?;
    Ok(())
}

#[tauri::command]
fn saldos(state: State<DbState>) -> CmdResult<Vec<Saldo>> {
    let conn = state.conn.lock().map_err(err)?;
    let mut stmt = conn
        .prepare(
            "SELECT m.ponto_id, p.nome, m.volume_id, v.numero, v.titulo,
                    SUM(CASE WHEN m.tipo IN ('remessa','ajuste') THEN m.quantidade
                             ELSE -m.quantidade END) AS saldo,
                    SUM(CASE WHEN m.tipo='venda' THEN m.quantidade ELSE 0 END) AS vendidas
             FROM movimentacoes m
             JOIN pontos_parceiros p ON p.id = m.ponto_id
             JOIN volumes v ON v.id = m.volume_id
             GROUP BY m.ponto_id, m.volume_id
             ORDER BY p.nome, v.numero",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Saldo {
                ponto_id: r.get(0)?,
                ponto_nome: r.get(1)?,
                volume_id: r.get(2)?,
                volume_numero: r.get(3)?,
                volume_titulo: r.get(4)?,
                saldo: r.get(5)?,
                vendidas: r.get(6)?,
            })
        })
        .map_err(err)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(err)?);
    }
    Ok(out)
}

// ---------- comandos: acertos ----------

#[tauri::command]
fn list_acertos(state: State<DbState>) -> CmdResult<Vec<Acerto>> {
    let conn = state.conn.lock().map_err(err)?;
    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.ponto_id, p.nome, a.periodo_inicio, a.periodo_fim,
                    a.valor_devido_centavos, a.valor_pago_centavos,
                    a.data_pagamento, a.status
             FROM acertos a
             JOIN pontos_parceiros p ON p.id = a.ponto_id
             ORDER BY a.periodo_fim DESC, a.id DESC",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Acerto {
                id: r.get(0)?,
                ponto_id: r.get(1)?,
                ponto_nome: r.get(2)?,
                periodo_inicio: r.get(3)?,
                periodo_fim: r.get(4)?,
                valor_devido_centavos: r.get(5)?,
                valor_pago_centavos: r.get(6)?,
                data_pagamento: r.get(7)?,
                status: r.get(8)?,
            })
        })
        .map_err(err)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(err)?);
    }
    Ok(out)
}

#[tauri::command]
fn create_acerto(state: State<DbState>, acerto: NovoAcerto) -> CmdResult<i64> {
    if acerto.periodo_inicio.len() != 10 || acerto.periodo_fim.len() != 10 {
        return Err("Informe o período do acerto.".into());
    }
    let conn = state.conn.lock().map_err(err)?;
    let valor = match acerto.valor_devido_centavos {
        Some(v) if v >= 0 => v,
        _ => {
            // Tenta calcular: vendas do período com valor unitário, aplicando
            // a condição percentual cadastrada no ponto, se houver.
            let bruto: Option<i64> = conn
                .query_row(
                    "SELECT SUM(quantidade * valor_unitario_centavos) FROM movimentacoes
                     WHERE ponto_id=?1 AND tipo='venda'
                       AND data BETWEEN ?2 AND ?3
                       AND valor_unitario_centavos IS NOT NULL",
                    params![acerto.ponto_id, acerto.periodo_inicio, acerto.periodo_fim],
                    |r| r.get(0),
                )
                .map_err(err)?;
            let condicao: Option<f64> = conn
                .query_row(
                    "SELECT condicao_percentual FROM pontos_parceiros WHERE id=?1",
                    params![acerto.ponto_id],
                    |r| r.get(0),
                )
                .map_err(err)?;
            match (bruto, condicao) {
                (Some(b), Some(c)) => ((b as f64) * c / 100.0).round() as i64,
                (Some(b), None) => b,
                _ => {
                    return Err(
                        "Não há vendas com valor no período para calcular. Informe o valor devido do acerto."
                            .into(),
                    )
                }
            }
        }
    };
    conn.execute(
        "INSERT INTO acertos
           (ponto_id, periodo_inicio, periodo_fim, valor_devido_centavos,
            valor_pago_centavos, status)
         VALUES (?1,?2,?3,?4,0,'aberto')",
        params![
            acerto.ponto_id,
            acerto.periodo_inicio,
            acerto.periodo_fim,
            valor
        ],
    )
    .map_err(err)?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
fn registrar_pagamento(
    state: State<DbState>,
    id: i64,
    valor_pago_centavos: i64,
    data_pagamento: String,
) -> CmdResult<()> {
    if valor_pago_centavos < 0 {
        return Err("Valor pago não pode ser negativo.".into());
    }
    let conn = state.conn.lock().map_err(err)?;
    let devido: i64 = conn
        .query_row(
            "SELECT valor_devido_centavos FROM acertos WHERE id=?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|_| "Acerto não encontrado.".to_string())?;
    let status = if valor_pago_centavos >= devido {
        "pago"
    } else if valor_pago_centavos > 0 {
        "parcial"
    } else {
        "aberto"
    };
    conn.execute(
        "UPDATE acertos SET valor_pago_centavos=?1, data_pagamento=?2, status=?3
         WHERE id=?4",
        params![valor_pago_centavos, data_pagamento, status, id],
    )
    .map_err(err)?;
    Ok(())
}

#[tauri::command]
fn delete_acerto(state: State<DbState>, id: i64) -> CmdResult<()> {
    let conn = state.conn.lock().map_err(err)?;
    conn.execute("DELETE FROM acertos WHERE id=?1", params![id])
        .map_err(err)?;
    Ok(())
}

// ---------- Amazon KDP: leitura tolerante do CSV ----------

fn normalizar(s: &str) -> String {
    let mut out = String::new();
    for c in s.trim().to_lowercase().chars() {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'û' => 'u',
            'ç' => 'c',
            outro => outro,
        };
        if c.is_alphanumeric() || c == ' ' {
            out.push(c);
        } else {
            out.push(' ');
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_numero(s: &str) -> f64 {
    // Aceita "1.234,56", "1234.56", "R$ 12,34", "12".
    let limpo: String = s
        .trim()
        .replace("R$", "")
        .replace('$', "")
        .trim()
        .to_string();
    if limpo.is_empty() || limpo == "-" {
        return 0.0;
    }
    let normalizado = if limpo.contains(',') {
        limpo.replace('.', "").replace(',', ".")
    } else {
        limpo
    };
    normalizado.parse::<f64>().unwrap_or(0.0)
}

fn hash_simples(texto: &str) -> String {
    // FNV-1a de 64 bits: suficiente para deduplicar importação repetida.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in texto.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

struct LinhaKdp {
    titulo: String,
    asin: Option<String>,
    mes: String,
    vendas: i64,
    paginas: i64,
    royalties_centavos: Option<i64>,
}

fn mes_da_data(s: &str, padrao: &str) -> String {
    let s = s.trim();
    // 2026-12-05 / 2026-12
    if s.len() >= 7 && s.as_bytes().get(4) == Some(&b'-') {
        return s[..7].to_string();
    }
    // 05/12/2026
    let partes: Vec<&str> = s.split('/').collect();
    if partes.len() == 3 && partes[2].len() == 4 {
        return format!("{}-{:0>2}", partes[2], partes[1]);
    }
    padrao.to_string()
}

fn parsear_kdp(conteudo: &str, periodo: &str) -> CmdResult<Vec<LinhaKdp>> {
    let primeira = conteudo.lines().next().unwrap_or("");
    let delimitador = if primeira.matches(';').count() > primeira.matches(',').count() {
        b';'
    } else {
        b','
    };
    let mut leitor = csv::ReaderBuilder::new()
        .delimiter(delimitador)
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(conteudo.as_bytes());
    let cabecalhos: Vec<String> = leitor
        .headers()
        .map_err(err)?
        .iter()
        .map(normalizar)
        .collect();
    let achar = |nomes: &[&str]| -> Option<usize> {
        cabecalhos.iter().position(|h| {
            nomes.iter().any(|n| h == n || h.contains(n))
        })
    };
    let col_titulo = achar(&["titulo", "title", "livro", "obra"])
        .ok_or("Não achei a coluna de título no CSV. Confira se é o relatório do KDP.")?;
    let col_asin = achar(&["asin"]);
    let col_vendas = achar(&["unidades vendidas", "unidades", "vendas", "quantidade", "units"]);
    let col_paginas = achar(&["paginas", "kenp", "pages read", "paginas lidas"]);
    let col_royalties = achar(&["royalties", "royalty", "valor", "ganhos", "earnings"]);
    let col_data = achar(&["data", "date", "mes", "periodo"]);

    let mut linhas = Vec::new();
    for registro in leitor.records() {
        let registro = registro.map_err(err)?;
        let pegar = |col: Option<usize>| -> String {
            col.and_then(|i| registro.get(i)).unwrap_or("").trim().to_string()
        };
        let titulo = pegar(Some(col_titulo));
        if titulo.is_empty() {
            continue;
        }
        let asin = {
            let a = pegar(col_asin);
            if a.is_empty() { None } else { Some(a) }
        };
        let royalties_txt = pegar(col_royalties);
        linhas.push(LinhaKdp {
            titulo,
            asin,
            mes: mes_da_data(&pegar(col_data), periodo),
            vendas: parse_numero(&pegar(col_vendas)).round() as i64,
            paginas: parse_numero(&pegar(col_paginas)).round() as i64,
            royalties_centavos: if royalties_txt.is_empty() {
                None
            } else {
                Some((parse_numero(&royalties_txt) * 100.0).round() as i64)
            },
        });
    }
    if linhas.is_empty() {
        return Err("Nenhuma linha de dados encontrada no CSV.".into());
    }
    Ok(linhas)
}

fn casar_volume(conn: &Connection, linha: &LinhaKdp) -> Option<(i64, i64)> {
    // 1) ASIN exato. 2) Título normalizado igual ou contido.
    if let Some(asin) = &linha.asin {
        if let Ok(par) = conn.query_row(
            "SELECT id, numero FROM volumes WHERE asin = ?1",
            params![asin],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
        ) {
            return Some(par);
        }
    }
    let alvo = normalizar(&linha.titulo);
    let mut stmt = conn
        .prepare("SELECT id, numero, titulo FROM volumes")
        .ok()?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .ok()?;
    for row in rows.flatten() {
        let titulo_norm = normalizar(&row.2);
        if alvo == titulo_norm || alvo.contains(&titulo_norm) || titulo_norm.contains(&alvo) {
            return Some((row.0, row.1));
        }
    }
    None
}

#[tauri::command]
fn analisar_kdp_csv(
    state: State<DbState>,
    conteudo: String,
    periodo: String,
) -> CmdResult<KdpPrevia> {
    if periodo.len() != 7 {
        return Err("Informe o mês do relatório no formato AAAA-MM.".into());
    }
    let conn = state.conn.lock().map_err(err)?;
    let hash = hash_simples(&format!("{periodo}\n{conteudo}"));
    let duplicado: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM kdp_importacoes WHERE hash_arquivo=?1",
            params![hash],
            |r| r.get(0),
        )
        .map_err(err)?;
    let linhas_brutas = parsear_kdp(&conteudo, &periodo)?;
    let mut linhas = Vec::new();
    let (mut tv, mut tp, mut tr, mut sem) = (0i64, 0i64, 0i64, 0i64);
    for l in &linhas_brutas {
        let vinculo = casar_volume(&conn, l);
        if vinculo.is_none() {
            sem += 1;
        }
        tv += l.vendas;
        tp += l.paginas;
        tr += l.royalties_centavos.unwrap_or(0);
        linhas.push(KdpPreviaLinha {
            titulo_original: l.titulo.clone(),
            asin: l.asin.clone(),
            volume_numero: vinculo.map(|v| v.1),
            mes: l.mes.clone(),
            vendas_unidades: l.vendas,
            paginas_ku: l.paginas,
            royalties_centavos: l.royalties_centavos,
        });
    }
    Ok(KdpPrevia {
        linhas,
        total_vendas: tv,
        total_paginas_ku: tp,
        total_royalties_centavos: tr,
        sem_vinculo: sem,
        duplicado: duplicado > 0,
    })
}

#[tauri::command]
fn importar_kdp_csv(
    state: State<DbState>,
    arquivo_nome: String,
    conteudo: String,
    periodo: String,
) -> CmdResult<KdpImportacao> {
    if periodo.len() != 7 {
        return Err("Informe o mês do relatório no formato AAAA-MM.".into());
    }
    let mut conn = state.conn.lock().map_err(err)?;
    let hash = hash_simples(&format!("{periodo}\n{conteudo}"));
    let ja: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM kdp_importacoes WHERE hash_arquivo=?1",
            params![hash],
            |r| r.get(0),
        )
        .map_err(err)?;
    if ja > 0 {
        return Err("Este arquivo já foi importado para este período. Nada foi duplicado.".into());
    }
    let linhas = parsear_kdp(&conteudo, &periodo)?;
    // Vínculos calculados antes da transação (leitura separada da escrita).
    let vinculos: Vec<Option<i64>> = linhas
        .iter()
        .map(|l| casar_volume(&conn, l).map(|v| v.0))
        .collect();
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_default();
    let tx = conn.transaction().map_err(err)?;
    tx.execute(
        "INSERT INTO kdp_importacoes (arquivo_nome, importado_em, periodo, linhas, hash_arquivo)
         VALUES (?1,?2,?3,?4,?5)",
        params![arquivo_nome, agora, periodo, linhas.len() as i64, hash],
    )
    .map_err(err)?;
    let importacao_id = tx.last_insert_rowid();
    for (l, volume_id) in linhas.iter().zip(vinculos.iter()) {
        tx.execute(
            "INSERT INTO kdp_resultados
               (importacao_id, volume_id, titulo_original, mes, vendas_unidades,
                paginas_ku, royalties_centavos)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                importacao_id,
                volume_id,
                l.titulo,
                l.mes,
                l.vendas,
                l.paginas,
                l.royalties_centavos
            ],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)?;
    Ok(KdpImportacao {
        id: importacao_id,
        arquivo_nome,
        importado_em: agora,
        periodo,
        linhas: linhas.len() as i64,
    })
}

#[tauri::command]
fn list_kdp_resultados(state: State<DbState>) -> CmdResult<Vec<KdpResultado>> {
    let conn = state.conn.lock().map_err(err)?;
    let mut stmt = conn
        .prepare(
            "SELECT k.id, k.importacao_id, k.volume_id, v.numero, k.titulo_original,
                    k.mes, k.vendas_unidades, k.paginas_ku, k.royalties_centavos
             FROM kdp_resultados k
             LEFT JOIN volumes v ON v.id = k.volume_id
             ORDER BY k.mes DESC, v.numero, k.titulo_original
             LIMIT 1000",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(KdpResultado {
                id: r.get(0)?,
                importacao_id: r.get(1)?,
                volume_id: r.get(2)?,
                volume_numero: r.get(3)?,
                titulo_original: r.get(4)?,
                mes: r.get(5)?,
                vendas_unidades: r.get(6)?,
                paginas_ku: r.get(7)?,
                royalties_centavos: r.get(8)?,
            })
        })
        .map_err(err)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(err)?);
    }
    Ok(out)
}

#[tauri::command]
fn list_kdp_importacoes(state: State<DbState>) -> CmdResult<Vec<KdpImportacao>> {
    let conn = state.conn.lock().map_err(err)?;
    let mut stmt = conn
        .prepare(
            "SELECT id, arquivo_nome, importado_em, periodo, linhas
             FROM kdp_importacoes ORDER BY id DESC",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(KdpImportacao {
                id: r.get(0)?,
                arquivo_nome: r.get(1)?,
                importado_em: r.get(2)?,
                periodo: r.get(3)?,
                linhas: r.get(4)?,
            })
        })
        .map_err(err)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(err)?);
    }
    Ok(out)
}

// ---------- exportação e backup ----------

fn escapar_csv(valor: &str) -> String {
    if valor.contains(';') || valor.contains('"') || valor.contains('\n') {
        format!("\"{}\"", valor.replace('"', "\"\""))
    } else {
        valor.to_string()
    }
}

#[tauri::command]
fn exportar_csv(state: State<DbState>, tabela: String) -> CmdResult<String> {
    let conn = state.conn.lock().map_err(err)?;
    let (cabecalho, sql) = match tabela.as_str() {
        "pontos" => (
            "id;nome;tipo;cidade;uf;contato;whatsapp;modelo;condicao_percentual;entrada;status",
            "SELECT id, nome, tipo, cidade, uf, contato_nome, contato_whatsapp, modelo,
                    condicao_percentual, data_entrada, status
             FROM pontos_parceiros ORDER BY nome",
        ),
        "movimentacoes" => (
            "id;data;ponto;volume;tipo;quantidade;valor_unitario_centavos",
            "SELECT m.id, m.data, p.nome, v.numero, m.tipo, m.quantidade,
                    m.valor_unitario_centavos
             FROM movimentacoes m
             JOIN pontos_parceiros p ON p.id=m.ponto_id
             JOIN volumes v ON v.id=m.volume_id
             ORDER BY m.data, m.id",
        ),
        "acertos" => (
            "id;ponto;inicio;fim;devido_centavos;pago_centavos;pagamento;status",
            "SELECT a.id, p.nome, a.periodo_inicio, a.periodo_fim,
                    a.valor_devido_centavos, a.valor_pago_centavos,
                    a.data_pagamento, a.status
             FROM acertos a JOIN pontos_parceiros p ON p.id=a.ponto_id
             ORDER BY a.periodo_fim",
        ),
        "kdp" => (
            "mes;volume;titulo;vendas;paginas_ku;royalties_centavos",
            "SELECT k.mes, v.numero, k.titulo_original, k.vendas_unidades,
                    k.paginas_ku, k.royalties_centavos
             FROM kdp_resultados k LEFT JOIN volumes v ON v.id=k.volume_id
             ORDER BY k.mes, v.numero",
        ),
        _ => return Err("Tabela de exportação desconhecida.".into()),
    };
    let mut stmt = conn.prepare(sql).map_err(err)?;
    let colunas = stmt.column_count();
    let mut saida = String::from(cabecalho);
    saida.push('\n');
    let mut rows = stmt.query([]).map_err(err)?;
    while let Some(row) = rows.next().map_err(err)? {
        let mut celulas = Vec::new();
        for i in 0..colunas {
            let valor: rusqlite::types::Value = row.get(i).map_err(err)?;
            let texto = match valor {
                rusqlite::types::Value::Null => String::new(),
                rusqlite::types::Value::Integer(n) => n.to_string(),
                rusqlite::types::Value::Real(n) => n.to_string().replace('.', ","),
                rusqlite::types::Value::Text(t) => t,
                rusqlite::types::Value::Blob(_) => String::new(),
            };
            celulas.push(escapar_csv(&texto));
        }
        saida.push_str(&celulas.join(";"));
        saida.push('\n');
    }
    Ok(saida)
}

#[tauri::command]
fn backup_banco(state: State<DbState>) -> CmdResult<String> {
    let conn = state.conn.lock().map_err(err)?;
    // Garante que tudo saiu do WAL para o arquivo principal antes de copiar.
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
        .map_err(err)?;
    let pasta = state
        .db_path
        .parent()
        .map(|p| p.join("backups"))
        .ok_or("Pasta do banco não encontrada.")?;
    std::fs::create_dir_all(&pasta).map_err(err)?;
    let carimbo = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let destino = pasta.join(format!("som-poetico-gestao-backup-{carimbo}.db"));
    std::fs::copy(&state.db_path, &destino).map_err(err)?;
    Ok(destino.to_string_lossy().to_string())
}

// ---------- entrada ----------

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db_path = dir.join("som-poetico-gestao.db");
            let conn = abrir_banco(&db_path).map_err(|e| -> Box<dyn std::error::Error> {
                Box::new(std::io::Error::other(e))
            })?;
            app.manage(DbState {
                conn: Mutex::new(conn),
                db_path,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            dashboard_stats,
            list_volumes,
            list_pontos,
            create_ponto,
            update_ponto,
            delete_ponto,
            list_movimentacoes,
            create_movimentacao,
            delete_movimentacao,
            saldos,
            list_acertos,
            create_acerto,
            registrar_pagamento,
            delete_acerto,
            analisar_kdp_csv,
            importar_kdp_csv,
            list_kdp_resultados,
            list_kdp_importacoes,
            exportar_csv,
            backup_banco
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Som Poético Gestão");
}
