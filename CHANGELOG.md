# Changelog

Todas as mudanças relevantes deste SDK ficam registradas aqui.

O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/), e o projeto usa
[Versionamento Semântico](https://semver.org/lang/pt-BR/): mudanças que quebram quem já usa o SDK
sobem a versão principal (ou a secundária, enquanto estiver em `0.x`).

## [Não lançado]

## [0.1.0] - 2026-12-18

Primeira versão: conversão para Rust do SDK TypeScript `@laivon/umov-sdk` 0.3.1.

### Adicionado

- **API v1 (CenterWeb, XML):** todos os recursos do SDK TypeScript, com structs tipadas no lugar
  do XML. Inclui listagem, detalhe, criação, atualização, upsert em lote (atômico, com variantes
  `_chunked`), auto-paginação com `stream` e `stream_hydrated` (resolve o N+1 da API), vínculos,
  custom fields, entidades customizadas, Mix, mensagens, push, SMS e arquivos de importação.
- **API 2.0 (JSON):** todas as rotas de escrita (`UmovV2Client`, ou `UmovClient::v2()`).
- **Webhooks:** `webhook::parse_callback_xml` e `webhook::parse_callback_json`.
- **Comportamentos embutidos:** rate limit de 4 req/s compartilhado entre as cópias do cliente;
  retry com backoff em 429 (respeitando `Retry-After`) e, só em métodos idempotentes, em 504 e
  falhas de rede; credenciais redigidas em erros, logs e `Debug`.
- **Erros tipados:** `Error` com `kind()` e `is_not_found()`. Toda função pública documenta seus
  erros na seção `# Errors`.
- **Segurança de tipos:** `create`/`update` em recursos somente leitura não compilam; refs por id
  ou altId (`get(42)`, `get("TEC-042")`).
- **Datas com o `jiff`:** campos `jiff::civil::Date` e `jiff::civil::DateTime` (sem fuso, como a
  API espera). O crate é reexportado como `umov::jiff`: `umov::jiff::civil::date(2026, 8, 1)`.

### Segurança

- O XML (inclusive o de webhook, que vem de fora) aceita no máximo 256 níveis de aninhamento.
  Sem o limite, um documento com centenas de milhares de níveis derrubava o processo.
- O cliente HTTP padrão não segue redirecionamentos: um redirect para outro domínio reenviaria o
  header `AppKey` e o corpo da requisição. Na v2, qualquer status fora de 2xx agora é erro.
- `.` e `..` são recusados como id/altId (`Error::InvalidInput`): mudariam a rota chamada.
- Senhas de agentes usam o tipo `Secret`, que aparece como `***` no `Debug`. O header `AppKey` é
  marcado como sensível.

### Diferenças em relação ao SDK TypeScript

- Parar de ler um `stream_hydrated` cancela na hora as buscas que ainda não saíram (o TS
  aguardava as requisições já disparadas).

[Não lançado]: https://github.com/heron-jr/umov-rust/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/heron-jr/umov-rust/releases/tag/v0.1.0
