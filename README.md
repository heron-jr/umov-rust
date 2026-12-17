# umov — SDK Rust para a uMov.me

SDK tipado para as duas APIs da [uMov.me](https://www.umov.me), convertido do SDK TypeScript
[`@laivon/umov-sdk`](https://github.com/heron-jr/umov-sdk):

- **API v1 (CenterWeb, XML)**: leitura e escrita. O XML é 100% interno; você trabalha com structs.
- **API 2.0 (JSON, `AppId`/`AppKey`)**: **só escrita** (não existe GET). O uso natural é ler pela v1 e escrever pela v2.

## Instalação

No `Cargo.toml` do seu projeto:

```toml
[dependencies]
umov = { git = "https://github.com/heron-jr/umov-sdk-rs" } # ou: { path = "../UmovRust" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Uso

```rust
use umov::prelude::*;

#[tokio::main]
async fn main() -> umov::Result<()> {
    let umov = UmovClient::new(std::env::var("UMOV_API_KEY").unwrap())?;
    // ou por login/senha do Center (POST /token.xml):
    // let umov = UmovClient::from_credentials(&umov::v1::Credentials::new(login, senha, "ambiente")).await?;

    // Detalhe por id interno (número) ou alternativeIdentifier (texto)
    let agent = umov.agents().get("TEC-042").await?;

    // Listagem auto-paginada, já hidratada (resolve o N+1 da API)
    let filtros = ScheduleFilters { situation: Some(50), ..Default::default() };
    let mut tarefas = umov.schedules().stream_hydrated(filtros);
    while let Some(tarefa) = tarefas.try_next().await? {
        println!("{} {:?}", tarefa.id, tarefa.date);
    }

    // Árvore completa de execução (base para laudos)
    let laudo = umov.activity_histories().hierarchical(12345).await?;

    // Escrita: create devolve o id; update é parcial (só os campos `Some`)
    let id = umov.schedules().create(&ScheduleCreate {
        observation: Some("Trocar filtro".into()),
        ..ScheduleCreate::new("TEC-042", "LOJA-9", umov::jiff::civil::date(2026, 8, 1), "09:00")
    }).await?;
    umov.schedules().cancel("OS-123").await?;

    // Custom fields (multivalor SUBSTITUI os valores existentes)
    umov.custom_fields(umov::v1::resources::CustomFieldOwner::Agent, "TEC-042")
        .set_values(&CustomFieldValues::new().with("regioes", ["0", "1"]))
        .await?;
    Ok(())
}
```

### Lote, mensageria e webhook

```rust
// Batch atômico (upsert por alternativeIdentifier): máx. 50 para tarefas, 100 para os demais
umov.schedules().upsert_batch(&tarefas).await?;            // erro InvalidInput acima do limite
umov.items().upsert_batch_chunked(&itens).await?;          // divide em lotes (cada um atômico à parte)

// Mensageria
use umov::v1::resources::MessageSend;
umov.messages().send(&MessageSend { send_notification: Some(true), ..MessageSend::new(vec!["TEC-042".into()], "Nova OS") }).await?;

// Custom entities
let entries = umov.custom_entities().entries("CADASTRO-X");
entries.create(&CustomEntityEntryCreate::new("Reg 1", CustomFieldValues::new().with("campo", "valor"))).await?;

// Webhook (num handler axum/actix, por exemplo)
let payload = umov::webhook::parse_callback_xml(&body)?;
let laudo = umov.activity_histories().hierarchical(payload.activity_history_ids[0]).await?;
```

### API 2.0 (JSON)

```rust
use umov::v2::*;

let umov = UmovClient::builder().api_key(api_key).v2(2, app_key).build()?; // as duas no mesmo cliente
let v2 = umov.v2()?;                                                        // ou UmovV2Client::new(2, app_key)?

// create → POST, put → PUT (total), patch → PATCH (parcial), remove → DELETE
let r = v2.agents().create(&V2Agent { name: Some("Ana".into()), login: Some("ana".into()), ..Default::default() }).await?;
v2.tasks().patch("OS-123", &V2Task { priority: Some(0), ..Default::default() }).await?;
v2.tasks().activities().add("OS-123", "VISTORIA", None).await?; // refs do mesmo tipo nos dois lados

// Custom fields na v2 são uma lista; converta o estilo v1 com o helper
let campos = custom_fields_from_map(&CustomFieldValues::new().with("regiao", "sul"));

// Erros trazem as chaves estáveis da v2
match v2.agents().create(&V2Agent::default()).await {
    Err(e) if e.as_api().is_some_and(|a| a.has_key("field_required")) => println!("{:?}", e.as_api().unwrap().messages),
    other => { other?; }
}

// Rotas sem wrapper
v2.transport().post("alguma/rota", &serde_json::json!({ "x": 1 })).await?;
```

## Comportamentos embutidos

- **Rate limit**: 4 req/s (limite da uMov.me), compartilhado por todas as cópias do cliente.
- **Retry**: 429 sempre (respeita `Retry-After`); 504 e falha de rede só em métodos idempotentes. POST nunca é repetido, porque pode já ter criado o registro.
- **Paginação**: o tamanho de página é configuração do ambiente (25, 50 ou 100). `stream` detecta o fim sozinho (no máximo uma requisição extra); informe `.page_size(PageSize::P100)` no builder para eliminá-la.
- **Segredos**: a apiKey vai na URL (exigência da API), mas é trocada por `***` em toda mensagem de erro, log e `Debug`. A AppKey e a senha também.
- **Erros tipados**: `Error::Api` com `kind()` → `Validation` (400), `Auth` (401), `NotFound` (404), `RateLimited` (429), `NotEnabled` (501), `Timeout` (504). Na v2, HTTP 200 com `code >= 400` no envelope também vira erro.
- **Compile-time**: recursos somente leitura não têm `create`/`update`; `delete` só existe nos vínculos que a API documenta.
- **Logs**: via [`tracing`](https://docs.rs/tracing) (`debug` por requisição/retry, `warn` em erro e em valor de filtro já percent-encodado).

## Desenvolvimento

```sh
cargo test                     # unitários + HTTP com servidor falso (não toca a API real)
cargo clippy --all-targets     # lint
cargo doc --open               # documentação navegável da API
cargo run --example leitura    # exemplo somente leitura contra o seu ambiente (.env)

# Bateria contra o ambiente real do .env (escreve em registros de teste: sdk-teste-*)
cargo test --test integration -- --ignored --test-threads=1
```

Novo em Rust? Veja [docs/APRENDENDO_RUST.md](docs/APRENDENDO_RUST.md), que mostra como cada conceito
do SDK TypeScript foi traduzido. Referência da API: [docs/reference/](docs/reference/).
