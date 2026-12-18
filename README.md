# umov — SDK de integração com a uMov.me em Rust

SDK tipado para integrar o seu sistema à [uMov.me](https://www.umov.me). Ele cobre **toda** a
funcionalidade das duas APIs da plataforma, e **você escolhe qual usar** conforme as credenciais
que tem: só a API v1, só a API 2.0 ou as duas no mesmo cliente.

| | API v1 (CenterWeb) | API 2.0 |
|---|---|---|
| **Credencial** | token da API (`apiKey`), ou login, senha e domínio do Center | `AppId` + `AppKey`, fornecidos pelo suporte da uMov.me |
| **Formato** | XML (interno ao SDK: você trabalha com structs) | JSON (idem) |
| **Consultar dados** | sim: detalhe, listagem paginada, histórico de execução, auditoria | **não**: a uMov.me não oferece leitura na API 2.0 ¹ |
| **Gravar dados** | criar e atualizar, lote atômico por `alternativeIdentifier`, excluir vínculos | criar, substituir (PUT), atualizar só os campos enviados (PATCH), excluir |
| **Exclusivo desta API** | consultas; mensagens, push e SMS; importação de arquivos e layouts; roteirizador; token por login | escrita de formulários (atividades, seções, campos, fórmulas); ausências e jornadas; programação recorrente; priorizar, retroceder, transferir e copiar tarefas; tags, mídia e parâmetros do sistema |
| **Cobertura no SDK** | as 176 operações documentadas ² | as 303 operações da especificação ² |

¹ Verificado em 2026-12-18: a especificação oficial da API 2.0 tem 303 operações e nenhuma de
leitura, e a API responde `405 Request method 'GET' not supported`. Quem tem só a credencial
2.0 consegue gravar, mas precisa da v1 para consultar.

² Cada operação de cada API tem um método no SDK, e isso é verificado a cada `cargo test` pelos
testes de conformidade (`tests/v1_coverage.rs` e `tests/v2_coverage.rs`): o teste falha se faltar
uma operação ou se o SDK chamar uma rota que não existe. Na 2.0, 43 das 303 operações são
endereços alternativos de rotas já cobertas (38 marcadas como obsoletas na própria especificação),
e por isso não viraram métodos duplicados. As tabelas completas, operação por operação, estão em
[docs/cobertura-v1.md](docs/cobertura-v1.md) e [docs/cobertura-v2.md](docs/cobertura-v2.md).

## Instalação

No `Cargo.toml` do seu projeto:

```toml
[dependencies]
umov = { git = "https://github.com/heron-jr/umov-rust", branch = "main" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

O SDK é assíncrono: o `tokio` é o executor que roda as chamadas, como o event loop do Node.

## Escolhendo a API

```rust
use umov::prelude::*;

// Só a API v1: consulta e grava
let umov = UmovClient::new(api_key)?;
// ...ou obtendo o token por login, senha e domínio do Center (POST /token.xml):
let umov = UmovClient::from_credentials(&umov::v1::Credentials::new(login, senha, "ambiente")).await?;

// Só a API 2.0: grava
let umov = UmovClient::builder().v2(app_id, app_key).build()?;

// As duas no mesmo cliente
let umov = UmovClient::builder().api_key(api_key).v2(app_id, app_key).build()?;
```

Os recursos da v1 ficam direto no cliente (`umov.agents()`, `umov.schedules()`...) e os da 2.0
em `umov.v2()?` (`umov.v2()?.agents()`, `umov.v2()?.tasks()`...). Usar uma API sem a credencial
dela devolve `Error::Config`, com a explicação do que falta.

## API v1

```rust
// Detalhe por id interno (número) ou alternativeIdentifier (texto)
let agente = umov.agents().get("TEC-042").await?;

// Listagem auto-paginada e já com o detalhe de cada registro (resolve o N+1 da API)
let filtros = ScheduleFilters { situation: Some(50), ..Default::default() };
let mut tarefas = umov.schedules().stream_hydrated(filtros);
while let Some(tarefa) = tarefas.try_next().await? {
    println!("{} {:?}", tarefa.id, tarefa.date);
}

// Árvore completa de execução (base para laudos)
let laudo = umov.activity_histories().hierarchical(12345).await?;

// Gravação: create devolve o id; update é parcial (só os campos `Some`)
let id = umov.schedules().create(&ScheduleCreate {
    observation: Some("Trocar filtro".into()),
    ..ScheduleCreate::new("TEC-042", "LOJA-9", umov::jiff::civil::date(2026, 8, 1), "09:00")
}).await?;
umov.schedules().cancel("OS-123").await?;

// Lote atômico (upsert por alternativeIdentifier): máx. 50 tarefas ou 100 dos demais por chamada
umov.schedules().upsert_batch(&lote).await?;          // acima do limite: Error::InvalidInput
umov.items().upsert_batch_chunked(&itens).await?;     // divide em lotes (cada um atômico à parte)

// Custom fields (multivalor SUBSTITUI os valores existentes)
umov.custom_fields(umov::v1::resources::CustomFieldOwner::Agent, "TEC-042")
    .set_values(&CustomFieldValues::new().with("regioes", ["0", "1"]))
    .await?;

// Mensageria
use umov::v1::resources::MessageSend;
umov.messages().send(&MessageSend::new(vec!["TEC-042".into()], "Nova OS")).await?;
```

## API 2.0

```rust
use umov::v2::*;

let v2 = umov.v2()?; // ou, sem o cliente principal: UmovV2Client::new(app_id, app_key)?

// create → POST, put → PUT (substitui tudo), patch → PATCH (só o enviado), remove → DELETE
v2.agents().create(&V2Agent { name: Some("Ana".into()), login: Some("ana".into()), ..Default::default() }).await?;
v2.tasks().patch("OS-123", &V2Task { priority: Some(0), ..Default::default() }).await?;

// Vínculos por sub-rota (as duas referências do mesmo tipo: id com id, altId com altId)
v2.tasks().activities().add("OS-123", "VISTORIA", None).await?;

// Custom fields na 2.0 são uma lista; o helper converte do formato da v1
let campos = custom_fields_from_map(&CustomFieldValues::new().with("regiao", "sul"));

// Os erros trazem as chaves estáveis da 2.0 (não dependem do idioma da mensagem)
match v2.agents().create(&V2Agent::default()).await {
    Err(e) if e.as_api().is_some_and(|a| a.has_key("field_required")) => println!("{:?}", e.as_api().unwrap().messages),
    other => { other?; }
}
```

## Webhooks

A uMov.me chama o **seu** endpoint quando uma tarefa é executada. O SDK converte o corpo recebido:

```rust
let payload = umov::webhook::parse_callback_xml(&body)?;   // ou parse_callback_json
let laudo = umov.activity_histories().hierarchical(payload.activity_history_ids[0]).await?;
```

## Comportamentos embutidos

- **Rate limit**: 4 requisições por segundo (limite da uMov.me), compartilhado por todas as cópias do cliente.
- **Retry**: 429 sempre (respeitando `Retry-After`); 504 e falha de rede só em métodos idempotentes. POST nunca é repetido, porque pode já ter criado o registro.
- **Paginação (v1)**: o tamanho de página é configuração do ambiente (25, 50 ou 100). `stream` detecta o fim sozinho (no máximo uma requisição extra); informe `.page_size(PageSize::P100)` no builder para eliminá-la.
- **Erros tipados**: `Error::Api` com `kind()` → `Validation` (400), `Auth` (401), `NotFound` (404), `RateLimited` (429), `NotEnabled` (501), `Timeout` (504). Na 2.0, HTTP 200 com `code >= 400` no envelope também vira erro. Toda função documenta seus erros na seção `# Errors`.
- **Segurança**: a `apiKey` da v1 vai na URL (exigência da API), mas aparece como `***` em erros, logs e `Debug`, assim como a `AppKey` e as senhas (tipo `Secret`). O SDK não segue redirecionamentos, recusa `.` e `..` como id ou altId e limita o aninhamento do XML recebido.
- **Em tempo de compilação**: recursos somente leitura não têm `create`/`update`, e `delete` só existe nos vínculos que a API permite apagar.
- **Datas**: tipos do [`jiff`](https://docs.rs/jiff), reexportado como `umov::jiff` (você não precisa adicioná-lo).
- **Logs**: via [`tracing`](https://docs.rs/tracing) (`debug` por requisição e retry, `warn` em erro).

## Fora do escopo

Produtos da uMov.me que não são as APIs v1 e 2.0 e ainda não têm suporte no SDK:

- **API de roteirização** (`routingmachine.umov.me`): serviço separado, com outro token (`Authorization: Bearer`).
- **Autenticação integrada com terceiro**: é a uMov.me que chama um endpoint seu no login dos agentes.
- **Banco de Consulta (DB view)**: acesso de leitura direto ao banco, fora das APIs.

## Desenvolvimento

```sh
cargo test                     # unitários, HTTP com servidor falso e conformidade (não toca a API real)
cargo clippy --all-targets     # lint
cargo doc --open               # documentação navegável da API
cargo run --example leitura    # exemplo somente leitura contra o seu ambiente (.env)

# Bateria contra o ambiente real do .env (escreve em registros de teste: sdk-teste-*)
cargo test --test integration -- --ignored --test-threads=1
```

Novo em Rust? Veja [docs/APRENDENDO_RUST.md](docs/APRENDENDO_RUST.md). Referência das APIs:
[docs/reference/](docs/reference/).
