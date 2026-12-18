# Changelog

Todas as mudanças relevantes deste SDK ficam registradas aqui.

O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/), e o projeto usa
[Versionamento Semântico](https://semver.org/lang/pt-BR/): mudanças que quebram quem já usa o SDK
sobem a versão principal (ou a secundária, enquanto estiver em `0.x`).

## [Não lançado]

### Adicionado

- **Cobertura completa das duas APIs, verificada por teste.** `tests/v1_coverage.rs` e
  `tests/v2_coverage.rs` chamam cada método do SDK e conferem, nos dois sentidos, contra as 176
  operações documentadas da v1 e as 303 da especificação da 2.0. Tabelas operação por operação em
  `docs/cobertura-v1.md` e `docs/cobertura-v2.md`.
- API 2.0: `tasks().upsert(&tarefa)` (`PUT /tasks`, rota nova da especificação).
- API v1: `activity_histories().item(id)`, `section_sub_groups().create(...)` e
  `.update_by_pair(...)`, e `custom_fields(...).set_value(campo, valor)` para gravar um campo só.

### Corrigido

- API v1: `custom_fields(...).set_values` usava `POST {dono}/{ref}/customField.xml`, rota herdada do
  SDK TypeScript que a API responde com `405 Method Not Allowed`. Agora usa o lote documentado,
  `POST batch/{dono}/{ref}/customFields.xml` (validado na API real).
- API v1: `set_value` recusa o registro por altId (`Error::InvalidInput`), porque a API só aceita
  o id dele nessa rota.

### Alterado

- Documentação reescrita como produto de integração: você escolhe v1, 2.0 ou as duas, conforme as
  credenciais. A ausência de consulta na 2.0 é uma limitação da própria API (0 GET na
  especificação; a API responde 405), não uma escolha do SDK.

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
