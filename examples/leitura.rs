//! Exemplo somente leitura contra o seu ambiente.
//!
//! ```sh
//! cargo run --example leitura
//! ```
//!
//! Lê `UMOV_API_KEY` do ambiente ou do `.env`. Nada é escrito.

use umov::prelude::*;

#[tokio::main]
async fn main() -> umov::Result<()> {
    dotenvy::dotenv().ok();
    let api_key = std::env::var("UMOV_API_KEY").expect("defina UMOV_API_KEY no .env");
    let umov = UmovClient::new(api_key)?;

    // 1. Uma página de agentes (só stubs: id + link)
    let page = umov.agents().list(&AgentFilters { active: Some(true), ..Default::default() }).await?;
    println!("Primeira página: {} agentes ativos", page.entries.len());

    // 2. Detalhe completo do primeiro
    if let Some(stub) = page.entries.first() {
        let agent = umov.agents().get(stub.id).await?;
        let tipo = agent.agent_type.and_then(|t| t.description).unwrap_or_else(|| "sem tipo".into());
        println!("Agente {}: {} ({tipo})", agent.id, agent.name);
    }

    // 3. Stream hidratado: as 5 primeiras tarefas, já com o detalhe
    let mut tarefas = umov.schedules().stream_hydrated(ScheduleFilters::default()).take(5);
    while let Some(tarefa) = tarefas.try_next().await? {
        let local = tarefa.service_local.and_then(|l| l.description).unwrap_or_default();
        println!("Tarefa {} em {:?} — {local}", tarefa.id, tarefa.date);
    }

    // 4. Erros são tipados
    match umov.agents().get(999_999_999).await {
        Err(e) if e.is_not_found() => println!("999999999 não existe (como esperado)"),
        other => println!("inesperado: {other:?}"),
    }
    Ok(())
}
