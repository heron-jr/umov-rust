# Referência de recursos — @laivon/umov-sdk

> **Histórico.** Esta é a referência do SDK TypeScript original (`@laivon/umov-sdk`), mantida para consulta durante a
> conversão. A referência deste SDK Rust é a documentação gerada (`cargo doc --open`) e as tabelas de cobertura
> operação por operação: [cobertura da v1](../cobertura-v1.md) e [cobertura da 2.0](../cobertura-v2.md).

Todos os recursos vivem em `new UmovClient({ apiKey })`. Operações padrão (quando presentes):
`list(filters?, {page?})` · `iterate(filters?, {hydrate?})` · `get(ref)` · `create(payload)` · `update(ref, partial)` · `upsertBatch(items, {chunked?})` · `delete(ref)`.

`ref` aceita `id` numérico ou `{ altId: '...' }` (alternativeIdentifier). Batches são **atômicos** (upsert por altId); `create` avulso com altId existente retorna erro 400 (`UmovValidationError`, `apiErrors` = `alternativeIdentifierAlreadyInUse`).

## Pessoas

| Recurso | Operações | Notas |
|---|---|---|
| `agents` | L·I·G·C·U | custom fields; imagem por `image.imageUrlImport` |
| `agentTypes` | L·I·G·C·U | |
| `teams` | L·I·G·C·U + `addMember` / `getMember` / `removeMember` | **update com `agentRelationship` substitui TODOS os membros** |
| `teamTypes` | L·I·G·C·U | |
| `sms` | `send({to, message, sendDownloadLink})` | requer Zenvia via Help Desk |

## Formulários (somente leitura — limitação da API)

`activities` · `sections` · `sectionFields` · `mathExpressions` · `logicalExpressions` — L·I·G.

## Itens

| Recurso | Operações | Notas |
|---|---|---|
| `items` | L·I·G·C·U·B(100) | `subGroup` obrigatório no create |
| `groups`, `subGroups`, `itemCategories` | L·I·G·C·U | |
| `additionalInfoItems` | L·I·G·C·U | path da API tem a grafia `aditionalInfoItem` |
| `sectionItems` | L·I·G·C·U | vincula item↔seção com order/mandatory |

## Locais

| Recurso | Operações | Notas |
|---|---|---|
| `serviceLocals` | L·I·G·C·U·B(100) | geocoordenada derivada do endereço se omitida |
| `serviceLocalTypes`, `serviceLocalClassifications`, `local3Dimensions` | L·I·G·C·U | |

## Tarefas e execução

| Recurso | Operações | Notas |
|---|---|---|
| `schedules` | L·I·G·C·U·B(**50**) + `cancel(ref)` + `route(request)` | cancel = situation 70; route = roteirizador (máx 50 tarefas, exige GPS) |
| `activityHistories` | L·I·G + `hierarchical(id)` + `createForSchedule` + `setApproval` + `setExportStatus` | lista default = últimos 7 dias sem filtro de data |
| `geoCoordinates` | L·I·G | |
| `auditing` | L·G + `values.list/get` + `hierarchical(historyId, values?)` | auditoria do device (OS, IMEI, bateria...); read-only |

## Rotas

| Recurso | Operações | Notas |
|---|---|---|
| `itineraries` | L·I·G·C·U | GET não retorna vínculos — use os recursos abaixo |
| `itineraryActivities`, `itineraryAgents`, `itineraryServiceLocals` | L·G·B(100)·D + `deleteByPair` | `treatmentOrder` obrigatório em itineraryServiceLocal |

## Vínculos

| Recurso | Operações | Notas |
|---|---|---|
| `agentActivities` | L·G·B(100) | por altIds |
| `scheduleItems` | L·G·B(100)·D + `deleteByPair({scheduleAltId, itemAltId})` | |
| `sectionSubGroups` | L·G·B(100)·D + `deleteByPair({subGroup, section})` | par aceita id ou altId |
| `serviceLocalActivities` | L·G·B(100)·D | weekdays + custom fields |

## Customizáveis

| Recurso | Operações | Notas |
|---|---|---|
| `customFields.of(entity, ref)` | `list` · `get(fieldRef)` · `setValues(values)` | **multi-valor SUBSTITUI os valores existentes**; nomes com espaço viram `__`; arrays viram pipe |
| `customEntities` | L·G (estrutura read-only) | filtro `structuralFunction` |
| `customEntities.entries(entityRef)` | L·G·C·U·B(100) | batch exige entidade por altId |
| `mix` | `types()` / `mixes()` / `items()` / `itemsOfMix(id)` | custom entities descobertas por `structuralFunction=mix` e cacheadas |

### Custom fields: o que `customFields` envia

Vale para `customFields` em qualquer payload (agents, schedules, serviceLocals...) e para `customFields.of(...).setValues`.

| Valor no objeto | O que vai no XML |
|---|---|
| `null` / `undefined` | **omitido** — o campo não é enviado e o valor existente permanece |
| `''` (string vazia) | **enviado** como `<campo></campo>` e **limpa** o campo |
| array (`['0', '1']`) | unido por pipe: `<campo>0\|1</campo>` |
| número / boolean | convertido com `String(...)` |

Atenção ao campo **multi-valor**: a API uMov **substitui** os valores existentes, não acrescenta. Enviar `''` (ou um array vazio, que vira `''`) apaga todos os valores do campo; enviar `['2']` deixa apenas `2`, descartando o que havia. Por isso um `''` vindo de um formulário ou de um mapeamento descuidado é destrutivo.

O SDK mantém `''` sendo enviado de propósito, porque limpar um campo é um uso legítimo. Quem quer "não mexer" deve passar `null`/`undefined` (ou não incluir a chave), nunca `''`.

## Mensageria

| Recurso | Operações | Notas |
|---|---|---|
| `messages` | `send({recipients, description, ...})` | máx 500 chars; entrega no próximo sync salvo `sendNotification` |
| `pushNotifications` | `send({message, agents})` | efêmera no device |

## Arquivos

| Recurso | Operações | Notas |
|---|---|---|
| `importFiles` | `schedule(names[])` | arquivos já devem estar no FTP |
| `importLayouts` | L·G + `byEntity(entity)` | read-only |
| `exportLayouts` | L·G | read-only |

## API 2.0 (JSON)

Recursos de **escrita** em `umov.v2.*` (ou `new UmovV2Client({ appId, appKey })`). A v2 não tem leitura — use os recursos v1 acima. Conhecimento da API: [api-v2.md](api-v2.md).

Notação: C=`create` (POST) · U=`put` (PUT total) · P=`patch` (PATCH parcial) · D=`remove` (DELETE). `ref` aceita `id` ou `{ altId }` (`/alt-id/{altId}`); vínculos (`x.add/remove/patch(ref, subRef)`) exigem refs do **mesmo tipo** nos dois lados. `V2IdRef` = rota que só aceita id. Toda operação devolve `V2Result { code, id?, messages }`.

| Recurso | Operações | Notas |
|---|---|---|
| `agents` | C U P · `activities.add/remove` | `accessRole` obrigatório se `webUser` |
| `agentTypes` | C U P D | |
| `absences` | C U P | `action` '0' ignora agenda / '1' transfere (`destinationAgent`) / '2' bloqueia login |
| `workJourneys` | C P D · `workDays.create/put(altId, body)` · `workDays.remove(altId, 'MONDAY'…)` | dias só por altId da jornada |
| `workDayJourneys` | C · P D (id) | |
| `passwordPolicies` | C · U D (id) | todos os campos obrigatórios |
| `teams` | C P · `agents.add/put/patch/remove` · `agents.addByAltId(teamAlt, body)` · `agents.removeAll(ref)` · `locals.add/remove` | por altId a rota do agente é `/team/alt-id/{t}/agent/{agentAlt}` (sem `alt-id/`) |
| `items` | C · `upsert(body)` (PUT `/item`) · U P | |
| `subGroups` | C U P | |
| `additionalInfoItems` | C · U (id) | path `/aditional-info-items` |
| `locals` | C U P · `activities.add/remove/patch` · `items.add/remove` · `items.patchCustomField(local, item, field, body)` · `tags.add/remove/patch` | SDK usa `/locals` (a spec também aceita `/local`) |
| `localTypes` | C P D | `localFilter` obrigatório |
| `localGroups`, `localClassifications` | D (id) | |
| `tags` | C P | `entity` obrigatório |
| `tasks` | C U P · `activities.add/remove/patch` · `items.add/put/remove/patch` · `history(cmd)` · `prioritize(items[])` · `recede(sel)` · `transfer(dto)` · `copy(body)` | situações 20/30/40/50/70; `teamExecutionId` obrigatório com `team`; datas `yyyy-MM-dd` aceitam `Date` |
| `taskTypes` | C U P D · `activities.add/remove` · `activities.removeAll(ref)` · `linkActivity(body)` · `unlinkActivity(id)` | |
| `taskSchedules` | C U P · `duplicate(ref, body)` · `activities/agents/teams.add/remove` · `serviceLocals.add/remove/patch` | programação recorrente de tarefas |
| `geocoordinates` | C | `agentId`, `latitude`, `longitude` obrigatórios; `hour` em `HHmmss` |
| `activities` | C P · `remove(altId)` · `copy` · `setDefault/unsetDefault` · `ancestors.replace/add/remove` · `impediments.*` · `sections.create/patch` · `sections.fields.create/patch` · `sections.items.add/remove` · `sections.subGroups.add/remove` | **escrita de formulários** (v1 só lê); paths irregulares documentados no módulo |
| `activityTypes` | C P D | |
| `formulas` | `value.create/patch/remove(tipo, …)` · `validation.*` | `/formulas/valor/{tipo}` e `/formulas/validacao/{tipo}` |
| `customEntities` | C U P · `deleteAll({ customEntityAltIds })` | deleteAll só se o cadastro estiver vazio |
| `customEntityEntries` | C · `upsert(body)` · U P D · `removeMixItem(mixId, itemId)` | |
| `customFields` | `create(entity, body)` · `patch(entity, altId, body)` | `entity` ∈ AGENT, CUSTOM_ENTITY, ITEM, LOCAL_ACTIVITY, LOCAL_ITEM, SERVICE_LOCAL, TASK, TASK_ITEM |
| `itineraries` | C U P D · `duplicate(body)` · `activities/agents/teams.add/remove` · `serviceLocals.add/remove/patch` | DELETE bloqueado se vinculado a programação |
| `media` | `upload({ file, description?, type? })` (multipart) · `tags(body)` | |
| `systemParameters`, `appearances` | `patch(body)` | parâmetros do ambiente / white label |
| `featureToggles` | C · P(id) · `client/agent/global/partner.add/remove(...)` | administrativo |

Fora do SDK: Routing API (`routingmachine.umov.me`, Bearer), Importer v2, Banco de Consulta.

## Webhook (import separado)

```ts
import { parseCallbackXml, parseCallbackJson } from '@laivon/umov-sdk/webhook'
```

Parsers puros das duas variantes do callback de tarefas. Fluxo típico: callback chega → `parseCallbackXml(body)` → `activityHistories.hierarchical(id)` → gerar laudo.

## Autenticação por credenciais

```ts
const umov = await UmovClient.fromCredentials({ login, password, domain: 'seu-ambiente' })
// ou só o token: const token = await getToken({ login, password, domain })
```

Validado contra a API real: POST /token.xml com `<apiToken><login/><password/><domain/></apiToken>` (form-encoded `data=`); o token retorna em `<result><message>`. Atenção: regenerar o token no Center invalida integrações existentes.

## Comportamentos validados contra a API real (equipes)

- `teams.addMember`: corpo `<agentTeam><agent><id/></agent><responsible/></agentTeam>` (variantes com `<agent>` cru ou `agentRelationship` retornam 400).
- `teams.getMember`: a API responde com raiz `<team>` (o time com o bloco `agentRelationship` do membro).
- `TeamCreate.teamType`: a relação só resolve por **id interno** — altId retorna `nonExistingId`.
- Sub-paths de membro (`team/{id}/agent...`) só aceitam **id interno do time** — a forma `alternativeIdentifier/` retorna 404; por isso a assinatura exige id numérico.

## Escape e serialização de XML (`src/core/xml.ts`)

O SDK monta e lê o XML por você — esta é a principal razão para não montar o corpo à mão. O que ele realmente faz:

**Escrita (`serializeEntity`)**

- **CDATA**: um valor `string` é envolvido em `<![CDATA[...]]>` quando contém qualquer um de `<` `>` `&` `%` `\n` `\r` (regex `NEEDS_CDATA`). Strings sem esses caracteres, números e booleans vão como texto puro (`String(valor)`). Aspas, apóstrofos e acentos não disparam CDATA.
- **Percent-escape dentro do CDATA**: só o conteúdo que vai em CDATA é transformado, com `%` → `%25` **e depois** `&` → `%26`. A ordem importa: se `&` fosse trocado primeiro, o `%` do `%26` recém-criado seria trocado de novo e `&` viraria `%2526`, que a leitura não consegue reverter corretamente. `<` e `>` ficam literais (o CDATA os protege).
- **Divisão de `]]>`**: a sequência `]]>` fecharia o CDATA antes da hora. Ela é partida em seções adjacentes (`]]` + `>`), então `a]]>b` vira `<![CDATA[a]]]]><![CDATA[>b]]>`.
- **Arrays**: fora de `customFields`, um array repete o elemento (`tags: ['a','b']` → `<tags>a</tags><tags>b</tags>`). Dentro de `customFields`, um array vira **uma** tag com valores unidos por pipe (`['0','1']` → `<campo>0|1</campo>`).
- **Nomes de custom fields**: apenas as chaves de `customFields` são transformadas, com espaço → `__` (`'numero da nota'` → `numero__da__nota`). Chaves de outros objetos são escritas como estão. A volta (`__` → espaço) não é automática; existe `decodeCustomFieldName` para uso opt-in, e há uma ambiguidade documentada na função (um `__` literal no nome real é indistinguível de um espaço).
- `null` e `undefined` são omitidos (ver "Custom fields: o que `customFields` envia" acima para o caso de `''`).

**Leitura (`parseXml`)**

- Todos os valores permanecem `string` (sem coerção numérica ou booleana) e atributos ganham o prefixo `$` (`$id`, `$link`).
- `decodeText` é aplicado simetricamente em toda string da resposta, na ordem inversa da escrita: `%26` → `&` e depois `%25` → `%`. Chaves não são decodificadas — por isso `parseXml` continua devolvendo `foo__bar` para custom fields.

**Query string (filtros): passe o valor cru**

Os valores de filtro são encodados pelo transport (`encodeURIComponent`: espaço → `%20`, `:` → `%3A`), e o corpo de escrita também é encodado ao ir como `data=`. Portanto passe sempre o valor **cru**: `'2026-10-14 00:00:00'`, nunca `'2026-10-14%2000:00:00'`. Um valor já encodado é encodado de novo (`%20` → `%2520`) e a API responde **HTTP 200 com lista vazia**, sem nenhum erro — falha silenciosa que leva a concluir que não há registros.

Desde `04a0056` o transport detecta a assinatura `%` + dois dígitos hex em valores de query e emite um aviso (`type: 'warning'` no logger, ou `console.warn` se não houver logger), uma vez por chave por instância. Um `%` solto (`'50% off'`) não casa e não gera aviso.
