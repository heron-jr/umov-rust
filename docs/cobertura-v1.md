# Cobertura da API v1

Cada operação documentada da API v1 e o método do SDK que a executa; verificado pelo teste
`tests/v1_coverage.rs`.

A lista de operações (176) está em `tests/fixtures/v1_operations.json`, curada a partir de
`docs/reference/api-map.json`. As rotas são relativas a `https://api.umov.me/CenterWeb/api/{apiKey}/`
(exceto `token.xml`, que não leva a apiKey); `{}` é um id interno, um alternativeIdentifier ou o
nome de uma entidade. O teste confere os dois sentidos: toda operação da lista é alcançável pelo
SDK, e toda requisição que o SDK faz está na lista.

Observações:

- `ref` aceita id interno (`get(42)`) ou alternativeIdentifier (`get("OS-1")`). A tabela marca
  "id ou altId" onde a doc documenta as duas formas. Nos demais, a API real aceita altId mesmo
  sem a doc mostrar (verificado em 2026-12-18 em 31 recursos), com duas exceções:
  `mathExpression` e `logicalExpression` só aceitam id; por altId a API responde
  `405 Method not allowed`, que o SDK devolve como `Error::Api`.
- `GET agentActivity/{}.xml` e `GET serviceLocalActivity/{}.xml` (`get` desses vínculos) não estão
  nas páginas da doc, mas as respostas da própria API trazem esse link em cada entrada. Ficam
  liberados de forma explícita no teste.
- **Custom fields** (validado na API real em 2026-12-18): o registro dono dos campos só pode ir
  por **altId** no lote `set_values`. Listar, ler e `set_value` exigem o **id** do registro; as
  mesmas rotas por altId respondem 404 (o `set_value` recusa o altId antes de chamar a API). A
  antiga rota de gravação `POST {}/{}/customField.xml`, herdada do SDK TypeScript, responde
  `405 Method Not Allowed`; o SDK usa o lote documentado.
- O callback de tarefas (a uMov chamando a URL do cliente) não é uma rota da API; o SDK trata
  esse corpo em `umov::webhook`.

## Autenticação

| Operação | SDK |
|---|---|
| `POST token.xml` | `umov::v1::get_token(&credenciais)` / `UmovClient::from_credentials` / `UmovClientBuilder::build_with_credentials` |

## Pessoas

| Operação | SDK |
|---|---|
| `GET agent.xml` | `umov.agents().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET agent/{}.xml`<br>`GET agent/alternativeIdentifier/{}.xml` | `umov.agents().get(ref)` (id ou altId) |
| `POST agent.xml` | `umov.agents().create(&payload)` |
| `POST agent/{}.xml`<br>`POST agent/alternativeIdentifier/{}.xml` | `umov.agents().update(ref, &payload)` (id ou altId) |
| `GET agentType.xml` | `umov.agent_types().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET agentType/{}.xml`<br>`GET agentType/alternativeIdentifier/{}.xml` | `umov.agent_types().get(ref)` (id ou altId) |
| `POST agentType.xml` | `umov.agent_types().create(&payload)` |
| `POST agentType/{}.xml` | `umov.agent_types().update(ref, &payload)` |
| `GET team.xml` | `umov.teams().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET team/{}.xml` | `umov.teams().get(ref)` |
| `POST team.xml` | `umov.teams().create(&payload)` |
| `POST team/{}.xml` | `umov.teams().update(ref, &payload)` |
| `POST team/{}/agent.xml` | `umov.teams().add_member(equipe, agente, responsavel)` |
| `GET team/{}/agent/{}.xml` | `umov.teams().get_member(equipe, agente)` |
| `DELETE team/{}/agent/{}.xml` | `umov.teams().remove_member(equipe, agente)` |
| `GET teamType.xml` | `umov.team_types().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET teamType/{}.xml` | `umov.team_types().get(ref)` |
| `POST teamType.xml` | `umov.team_types().create(&payload)` |
| `POST teamType/{}.xml` | `umov.team_types().update(ref, &payload)` |
| `POST smsRequest.xml` | `umov.sms().send(&sms)` |

## Formulários (somente leitura)

| Operação | SDK |
|---|---|
| `GET activity.xml` | `umov.activities().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET activity/{}.xml`<br>`GET activity/alternativeIdentifier/{}.xml` | `umov.activities().get(ref)` (id ou altId) |
| `GET section.xml` | `umov.sections().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET section/{}.xml`<br>`GET section/alternativeIdentifier/{}.xml` | `umov.sections().get(ref)` (id ou altId) |
| `GET sectionField.xml` | `umov.section_fields().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET sectionField/{}.xml`<br>`GET sectionField/alternativeIdentifier/{}.xml` | `umov.section_fields().get(ref)` (id ou altId) |
| `GET mathExpression.xml` | `umov.math_expressions().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET mathExpression/{}.xml` | `umov.math_expressions().get(ref)` |
| `GET logicalExpression.xml` | `umov.logical_expressions().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET logicalExpression/{}.xml` | `umov.logical_expressions().get(ref)` |

## Itens

| Operação | SDK |
|---|---|
| `GET item.xml` | `umov.items().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET item/{}.xml`<br>`GET item/alternativeIdentifier/{}.xml` | `umov.items().get(ref)` (id ou altId) |
| `POST item.xml` | `umov.items().create(&payload)` |
| `POST item/{}.xml`<br>`POST item/alternativeIdentifier/{}.xml` | `umov.items().update(ref, &payload)` (id ou altId) |
| `POST batch/items.xml` | `umov.items().upsert_batch(&itens)` / `upsert_batch_chunked` |
| `GET group.xml` | `umov.groups().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET group/{}.xml`<br>`GET group/alternativeIdentifier/{}.xml` | `umov.groups().get(ref)` (id ou altId) |
| `POST group.xml` | `umov.groups().create(&payload)` |
| `POST group/{}.xml` | `umov.groups().update(ref, &payload)` |
| `GET subGroup.xml` | `umov.sub_groups().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET subGroup/{}.xml`<br>`GET subGroup/alternativeIdentifier/{}.xml` | `umov.sub_groups().get(ref)` (id ou altId) |
| `POST subGroup.xml` | `umov.sub_groups().create(&payload)` |
| `POST subGroup/{}.xml` | `umov.sub_groups().update(ref, &payload)` |
| `GET itemCategory.xml` | `umov.item_categories().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET itemCategory/{}.xml`<br>`GET itemCategory/alternativeIdentifier/{}.xml` | `umov.item_categories().get(ref)` (id ou altId) |
| `POST itemCategory.xml` | `umov.item_categories().create(&payload)` |
| `POST itemCategory/{}.xml` | `umov.item_categories().update(ref, &payload)` |
| `GET aditionalInfoItem.xml` | `umov.additional_info_items().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET aditionalInfoItem/{}.xml` | `umov.additional_info_items().get(ref)` |
| `POST aditionalInfoItem.xml` | `umov.additional_info_items().create(&payload)` |
| `POST aditionalInfoItem/{}.xml` | `umov.additional_info_items().update(ref, &payload)` |
| `GET sectionItem.xml` | `umov.section_items().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET sectionItem/{}.xml` | `umov.section_items().get(ref)` |
| `POST sectionItem.xml` | `umov.section_items().create(&payload)` |
| `POST sectionItem/{}.xml` | `umov.section_items().update(ref, &payload)` |

## Locais

| Operação | SDK |
|---|---|
| `GET serviceLocal.xml` | `umov.service_locals().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET serviceLocal/{}.xml`<br>`GET serviceLocal/alternativeIdentifier/{}.xml` | `umov.service_locals().get(ref)` (id ou altId) |
| `POST serviceLocal.xml` | `umov.service_locals().create(&payload)` |
| `POST serviceLocal/{}.xml`<br>`POST serviceLocal/alternativeIdentifier/{}.xml` | `umov.service_locals().update(ref, &payload)` (id ou altId) |
| `POST batch/serviceLocals.xml` | `umov.service_locals().upsert_batch(&itens)` / `upsert_batch_chunked` |
| `GET serviceLocalType.xml` | `umov.service_local_types().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET serviceLocalType/{}.xml`<br>`GET serviceLocalType/alternativeIdentifier/{}.xml` | `umov.service_local_types().get(ref)` (id ou altId) |
| `POST serviceLocalType.xml` | `umov.service_local_types().create(&payload)` |
| `POST serviceLocalType/{}.xml`<br>`POST serviceLocalType/alternativeIdentifier/{}.xml` | `umov.service_local_types().update(ref, &payload)` (id ou altId) |
| `GET serviceLocalClassification.xml` | `umov.service_local_classifications().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET serviceLocalClassification/{}.xml`<br>`GET serviceLocalClassification/alternativeIdentifier/{}.xml` | `umov.service_local_classifications().get(ref)` (id ou altId) |
| `POST serviceLocalClassification.xml` | `umov.service_local_classifications().create(&payload)` |
| `POST serviceLocalClassification/{}.xml`<br>`POST serviceLocalClassification/alternativeIdentifier/{}.xml` | `umov.service_local_classifications().update(ref, &payload)` (id ou altId) |
| `GET local3Dimension.xml` | `umov.local_3_dimensions().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET local3Dimension/{}.xml`<br>`GET local3Dimension/alternativeIdentifier/{}.xml` | `umov.local_3_dimensions().get(ref)` (id ou altId) |
| `POST local3Dimension.xml` | `umov.local_3_dimensions().create(&payload)` |
| `POST local3Dimension/{}.xml`<br>`POST local3Dimension/alternativeIdentifier/{}.xml` | `umov.local_3_dimensions().update(ref, &payload)` (id ou altId) |

## Tarefas

| Operação | SDK |
|---|---|
| `GET schedule.xml` | `umov.schedules().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET schedule/{}.xml`<br>`GET schedule/alternativeIdentifier/{}.xml` | `umov.schedules().get(ref)` (id ou altId) |
| `POST schedule.xml` | `umov.schedules().create(&payload)` |
| `POST schedule/{}.xml`<br>`POST schedule/alternativeIdentifier/{}.xml` | `umov.schedules().update(ref, &payload)` / `cancel(ref)` (id ou altId) |
| `POST batch/schedules.xml` | `umov.schedules().upsert_batch(&itens)` / `upsert_batch_chunked` |
| `POST scheduleRouting.xml` | `umov.schedules().route(&requisicao)` |

## Execução (histórico, geocoordenadas, auditoria)

| Operação | SDK |
|---|---|
| `GET activityHistory.xml` | `umov.activity_histories().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET activityHistory/{}.xml` | `umov.activity_histories().get(ref)` |
| `POST activityHistory/{}.xml` | `umov.activity_histories().set_approval(id, status)` / `set_export_status(id, &update)` |
| `GET activityHistoryHierarchical/{}.xml` | `umov.activity_histories().hierarchical(id)` |
| `GET activityHistoryItem/{}.xml` | `umov.activity_histories().item(id)` |
| `POST schedule/{}/activityHistory.xml`<br>`POST schedule/alternativeIdentifier/{}/activityHistory.xml` | `umov.activity_histories().create_for_schedule(tarefa, &payload)` (id ou altId) |
| `GET geoCoordinate.xml` | `umov.geo_coordinates().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET geoCoordinate/{}.xml` | `umov.geo_coordinates().get(ref)` |
| `GET auditing.xml` | `umov.auditing().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET auditing/{}.xml` | `umov.auditing().get(ref)` |
| `GET auditingValue.xml` | `umov.auditing().values().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET auditingValue/{}.xml` | `umov.auditing().values().get(id)` |
| `GET auditingHierarchical/{}.xml` | `umov.auditing().hierarchical(historico, &campos)` |

## Rotas

| Operação | SDK |
|---|---|
| `GET itinerary.xml` | `umov.itineraries().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET itinerary/{}.xml`<br>`GET itinerary/alternativeIdentifier/{}.xml` | `umov.itineraries().get(ref)` (id ou altId) |
| `POST itinerary.xml` | `umov.itineraries().create(&payload)` |
| `POST itinerary/{}.xml`<br>`POST itinerary/alternativeIdentifier/{}.xml` | `umov.itineraries().update(ref, &payload)` (id ou altId) |

## Vínculos

| Operação | SDK |
|---|---|
| `GET agentActivity.xml` | `umov.agent_activities().list(&filtros)` / `list_page` / `stream` |
| `POST batch/agentActivities.xml` | `umov.agent_activities().upsert_batch(&itens)` / `upsert_batch_chunked` |
| `GET scheduleItem.xml` | `umov.schedule_items().list(&filtros)` / `list_page` / `stream` |
| `GET scheduleItem/{}.xml` | `umov.schedule_items().get(ref)` |
| `POST batch/scheduleItems.xml` | `umov.schedule_items().upsert_batch(&itens)` / `upsert_batch_chunked` |
| `DELETE scheduleItem/{}.xml` | `umov.schedule_items().delete(id)` |
| `DELETE scheduleItem/schedule/{}/item/{}.xml` | `umov.schedule_items().delete_by_pair(a, b)` |
| `GET sectionSubGroup.xml` | `umov.section_sub_groups().list(&filtros)` / `list_page` / `stream` |
| `GET sectionSubGroup/{}.xml` | `umov.section_sub_groups().get(ref)` |
| `POST batch/sectionSubGroups.xml` | `umov.section_sub_groups().upsert_batch(&itens)` / `upsert_batch_chunked` |
| `DELETE sectionSubGroup/{}/{}.xml` | `umov.section_sub_groups().delete_by_pair(a, b)` |
| `POST sectionSubGroup.xml` | `umov.section_sub_groups().create(&payload)` |
| `POST sectionSubGroup/{}/{}.xml` | `umov.section_sub_groups().update_by_pair(subgrupo, secao, &payload)` |
| `GET serviceLocalActivity.xml` | `umov.service_local_activities().list(&filtros)` / `list_page` / `stream` |
| `POST batch/serviceLocalActivities.xml` | `umov.service_local_activities().upsert_batch(&itens)` / `upsert_batch_chunked` |
| `DELETE serviceLocalActivity/{}.xml` | `umov.service_local_activities().delete(id)` |
| `GET itineraryActivity.xml` | `umov.itinerary_activities().list(&filtros)` / `list_page` / `stream` |
| `GET itineraryActivity/{}.xml` | `umov.itinerary_activities().get(ref)` |
| `POST batch/itineraryActivities.xml` | `umov.itinerary_activities().upsert_batch(&itens)` / `upsert_batch_chunked` |
| `DELETE itineraryActivity/{}.xml` | `umov.itinerary_activities().delete(id)` |
| `DELETE itineraryActivity/itinerary/{}/activity/{}.xml` | `umov.itinerary_activities().delete_by_pair(a, b)` |
| `GET itineraryAgent.xml` | `umov.itinerary_agents().list(&filtros)` / `list_page` / `stream` |
| `GET itineraryAgent/{}.xml` | `umov.itinerary_agents().get(ref)` |
| `POST batch/itineraryAgents.xml` | `umov.itinerary_agents().upsert_batch(&itens)` / `upsert_batch_chunked` |
| `DELETE itineraryAgent/{}.xml` | `umov.itinerary_agents().delete(id)` |
| `DELETE itineraryAgent/itinerary/{}/agent/{}.xml` | `umov.itinerary_agents().delete_by_pair(a, b)` |
| `GET itineraryServiceLocal.xml` | `umov.itinerary_service_locals().list(&filtros)` / `list_page` / `stream` |
| `GET itineraryServiceLocal/{}.xml` | `umov.itinerary_service_locals().get(ref)` |
| `POST batch/itineraryServiceLocals.xml` | `umov.itinerary_service_locals().upsert_batch(&itens)` / `upsert_batch_chunked` |
| `DELETE itineraryServiceLocal/{}.xml` | `umov.itinerary_service_locals().delete(id)` |
| `DELETE itineraryServiceLocal/itinerary/{}/serviceLocal/{}.xml` | `umov.itinerary_service_locals().delete_by_pair(a, b)` |

## Custom fields de um registro

| Operação | SDK |
|---|---|
| `GET {}/{}/customField.xml` | `umov.custom_fields(dono, id_do_registro).list(&filtros)` / `list_page` / `stream` |
| `GET {}/{}/customField/{}.xml`<br>`GET {}/{}/customField/alternativeIdentifier/{}.xml` | `umov.custom_fields(dono, id_do_registro).get(campo)` (campo por id ou altId) |
| `POST {}/{}/customField/{}.xml`<br>`POST {}/{}/customField/alternativeIdentifier/{}.xml` | `umov.custom_fields(dono, id_do_registro).set_value(campo, valor)` (campo por id ou altId) |
| `POST batch/{}/{}/customFields.xml`<br>`POST batch/{}/alternativeIdentifier/{}/customFields.xml` | `umov.custom_fields(dono, registro).set_values(&valores)` (registro por id ou altId) |

## Cadastros customizáveis e Mix

| Operação | SDK |
|---|---|
| `GET customEntity.xml` | `umov.custom_entities().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET customEntity/{}.xml` | `umov.custom_entities().get(ref)` |
| `GET customEntity/{}/customEntityEntry.xml` | `umov.custom_entities().entries(cadastro).list(&filtros)` / `list_page` / `stream`; Mix: `umov.mix().types()` / `mixes()` / `items()` + `.list(..)`, `umov.mix().items_of_mix(id)` |
| `GET customEntity/{}/customEntityEntry/{}.xml`<br>`GET customEntity/alternativeIdentifier/{}/customEntityEntry/alternativeIdentifier/{}.xml` | `umov.custom_entities().entries(cadastro).get(entry)` (id/id ou altId/altId) |
| `POST customEntity/{}/customEntityEntry.xml`<br>`POST customEntity/alternativeIdentifier/{}/customEntityEntry.xml` | `umov.custom_entities().entries(cadastro).create(&payload)` (cadastro por id ou altId) |
| `POST customEntity/{}/customEntityEntry/{}.xml`<br>`POST customEntity/{}/customEntityEntry/alternativeIdentifier/{}.xml` | `umov.custom_entities().entries(cadastro).update(entry, &payload)` (entry por id ou altId) |
| `POST batch/customEntity/alternativeIdentifier/{}/customEntityEntries.xml` | `umov.custom_entities().entries("ALT").upsert_batch(&itens)` / `upsert_batch_chunked` |

## Mensageria

| Operação | SDK |
|---|---|
| `POST message.xml` | `umov.messages().send(&mensagem)` |
| `POST scheduleNotification.xml` | `umov.push_notifications().send(&notificacao)` |

## Arquivos

| Operação | SDK |
|---|---|
| `POST importfiles.xml` | `umov.import_files().schedule(&arquivos)` |
| `GET importLayout.xml` | `umov.import_layouts().list(&filtros)` / `stream` |
| `GET importLayout/{}.xml` | `umov.import_layouts().get(ref)` |
| `GET importLayout/entity/{}.xml` | `umov.import_layouts().by_entity(entidade)` |
| `GET exportLayout.xml` | `umov.export_layouts().list(&filtros)` / `list_page` / `exists` / `stream` |
| `GET exportLayout/{}.xml` | `umov.export_layouts().get(ref)` |
