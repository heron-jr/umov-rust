# Aprendendo Rust com este SDK

Este guia mostra como cada ideia do SDK TypeScript virou Rust **neste projeto**. Leia com o
código aberto ao lado: cada seção aponta o arquivo onde o conceito aparece.

## 1. Ferramentas: `cargo` é o seu `npm`

| npm | cargo |
| --- | --- |
| `package.json` | `Cargo.toml` |
| `package-lock.json` | `Cargo.lock` |
| `node_modules/` | `target/` (e `~/.cargo/registry`) |
| `npm install x` | `cargo add x` |
| `npm run build` / `tsc --noEmit` | `cargo build` / `cargo check` |
| `vitest` | `cargo test` |
| `eslint` | `cargo clippy` |
| `prettier` | `cargo fmt` |
| TypeDoc | `cargo doc --open` |

Uma biblioteca Rust é um **crate**. A raiz é [`src/lib.rs`](../src/lib.rs).

## 2. Módulos e visibilidade

Em TS, cada arquivo é um módulo e você escolhe o que exportar. Em Rust é igual, mas:

- os módulos são **declarados** explicitamente (`mod xml;` em [`src/v1/mod.rs`](../src/v1/mod.rs));
- tudo é **privado por padrão**: `pub` exporta para fora do crate; `pub(crate)` vale só dentro dele;
- `pub use` re-exporta, como o `export { X } from './x'`.

Por isso o usuário do SDK enxerga `umov::v1::types::Agent`, mas não enxerga `umov::v1::xml::parse_xml`:
o parser é detalhe interno (`pub(crate)`) e pode mudar sem quebrar ninguém.

## 3. Sem `null`, sem exceções: `Option` e `Result`

| TypeScript | Rust |
| --- | --- |
| `email?: string` | `email: Option<String>` (`Some("x")` ou `None`) |
| `throw new UmovNotFoundError()` | `return Err(Error::Api(...))` |
| `try { await f() } catch (e) {}` | `match f().await { Ok(v) => …, Err(e) => … }` |
| propagar o erro | o operador `?` |

O `?` é o que mais aparece: `let xml = self.transport.get(...).await?;` significa "se deu erro, devolva
o erro agora; se não, me dê o valor". Uma função que pode falhar devolve `Result<T>`, e o compilador
**obriga** quem chama a lidar com isso. Não existe erro "esquecido".

Veja [`src/error.rs`](../src/error.rs): a hierarquia de classes do TS (`UmovNotFoundError extends UmovApiError`)
virou um `enum Error` com variantes, e o tipo HTTP virou `ApiErrorKind`. Na prática:

```rust
match umov.agents().get(42).await {
    Ok(agent) => println!("{}", agent.name),
    Err(e) if e.is_not_found() => println!("não existe"),
    Err(e) => return Err(e),
}
```

## 4. `enum` com dados: a união do TS

`number | string | { id } | { altId }` (TS) virou:

```rust
pub enum EntityRef { Id(i64), AltId(String) }
```

em [`src/refs.rs`](../src/refs.rs). Com `impl From<&str> for EntityRef` e `impl From<i64> for EntityRef`,
os métodos recebem `impl Into<EntityRef>`, e por isso `get(42)` e `get("OS-1")` funcionam.

## 5. Structs, `derive` e `serde`

Um `interface` do TS virou uma `struct`. Os atributos `#[derive(...)]` geram código automaticamente:

```rust
#[skip_serializing_none]                    // campos None não são enviados
#[derive(Debug, Clone, Default, Serialize)] // {:?}, .clone(), ::default(), conversão p/ JSON/XML
#[serde(rename_all = "camelCase")]          // agent_type → agentType
pub struct AgentUpdate { pub agent_type: Option<RelationRef>, /* ... */ }
```

O **serde** é a biblioteca de (de)serialização do Rust. O SDK aproveita isso: os payloads viram
`serde_json::Value` e daí XML ([`src/v1/xml.rs`](../src/v1/xml.rs)); as respostas XML viram `Value`
e daí structs tipadas ([`src/v1/envelope.rs`](../src/v1/envelope.rs)).

**Struct update syntax**: sem argumentos nomeados, o Rust usa:

```rust
let filtros = ScheduleFilters { situation: Some(50), ..Default::default() };
let novo = AgentCreate { email: Some("a@b.c".into()), ..AgentCreate::new("Ana", "ana", "senha", "TEC") };
```

## 6. Ownership: `&`, `.clone()` e `Arc`

A grande diferença do Rust: todo valor tem **um dono**, e o compilador verifica quem pode usá-lo e por
quanto tempo (o *borrow checker*). Sem garbage collector.

- `&x`: empresta para leitura (`list(&filters)` não "consome" os filtros);
- passar `x` sem `&`: entrega a posse (`stream(filters)` fica com os filtros, porque o stream vive mais
  que a chamada);
- `Arc<T>`: dono compartilhado com contador de referências (como um objeto JS referenciado em vários
  lugares). O `UmovClient` guarda `Arc<Transport>`, então clonar o cliente é barato e todas as cópias
  dividem a conexão e o rate limiter.

Quando o compilador reclamar de *lifetime* ("may not live long enough"), quase sempre é isto:
algo precisa viver mais do que você garantiu. A resposta costuma ser `.clone()` num `Arc` ou passar a posse.

## 7. Generics + traits: o `Resource`

O `defineResource<TDetail, TCreate, TUpdate, TFilters>` do TS virou `Resource<D, C, U, F>` em
[`src/v1/resource.rs`](../src/v1/resource.rs). Dois truques do Rust aparecem ali:

1. **Métodos condicionais**: `create` está num bloco `impl<D, C: Serialize, U, F>`, então só existe
   quando `C` é serializável. Recursos somente leitura usam `C = NoWrite`, um `enum` sem variantes
   (impossível de construir e sem `Serialize`). Resultado: `umov.activities().create(...)` **não compila**.
   No TS isso dependia de remover a função em tempo de execução (`readOnly()`).
2. **`impl` em instanciações específicas**: `impl Schedules { fn cancel(...) }`
   ([`src/v1/resources/schedules.rs`](../src/v1/resources/schedules.rs)) adiciona métodos só ao
   `Resource<Schedule, ScheduleCreate, …>`.

**Traits** são parecidos com `interface` do TS, mas também servem para restringir generics. Em
[`src/v1/resources/links.rs`](../src/v1/resources/links.rs), o trait `DeletableLink` faz `delete` só
existir nos vínculos que a API permite apagar.

## 8. `async`/`await` e streams

O `async`/`await` é quase igual ao do TS, com uma diferença: o Rust não tem runtime embutido. Quem
executa as futures é o **tokio** (`#[tokio::main]`, `#[tokio::test]`).

O `async function*` do TS (gerador assíncrono) virou um **Stream** ([`src/v1/pagination.rs`](../src/v1/pagination.rs)):

```rust
use umov::prelude::*; // traz TryStreamExt (try_next, try_collect, map_ok…)

let mut s = umov.agents().stream_hydrated(AgentFilters::default());
while let Some(agent) = s.try_next().await? { /* … */ }          // = for await (const a of …)
let todos: Vec<_> = umov.agents().stream(Default::default()).try_collect().await?;
```

## 9. Testes

- **Unitários**: no próprio arquivo, num bloco `#[cfg(test)] mod tests` (veja o fim de
  [`src/v1/xml.rs`](../src/v1/xml.rs)). Enxergam itens privados.
- **De integração**: em [`tests/`](../tests). Cada arquivo é um crate separado que só vê a API pública.
  [`tests/v1_http.rs`](../tests/v1_http.rs) sobe um servidor HTTP falso (`wiremock`), o equivalente a mockar o `fetch`.
- **Contra a API real**: [`tests/integration.rs`](../tests/integration.rs), marcados com `#[ignore]`.

```sh
cargo test                                   # tudo, menos os #[ignore]
cargo test xml                               # só testes cujo nome contém "xml"
cargo test --test integration -- --ignored   # bateria real
```

## 10. Logs com `tracing`

O `logger` opcional do TS virou o crate `tracing`, padrão do ecossistema. O SDK só emite eventos; quem
usa escolhe como exibir. Num binário:

```toml
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```
```rust
tracing_subscriber::fmt().with_env_filter("umov=debug").init();
```

## Próximos passos sugeridos

1. Rode `cargo doc --open` e navegue pelo SDK como usuário.
2. Leia `src/refs.rs` → `src/v1/xml.rs` → `src/v1/resource.rs`, nessa ordem (do simples ao genérico).
3. Quebre algo de propósito (tire um `pub`, troque um tipo) e leia a mensagem do compilador; elas são
   excelentes e quase sempre sugerem a correção.
4. Livro oficial, gratuito: <https://doc.rust-lang.org/book/> (capítulos 4, ownership, e 6, enums, são os mais importantes).
