# Cobertura da API 2.0

Cada operação da especificação da API 2.0 e o método do SDK que a executa; verificado pelo teste `tests/v2_coverage.rs`.

Especificação: `docs/reference/api-v2-openapi.json` (cópia de 2026-12-18), **303 operações**: 260 com método no SDK e 43 apelidos (rotas `/task`, `/local` — marcadas `deprecated` na spec — e o prefixo `/api`) que têm o mesmo corpo e parâmetros de uma rota que o SDK já chama. A API 2.0 não tem GET: toda operação devolve o envelope `V2Result`.

Convenções da coluna SDK: `v2` é o `UmovV2Client`; `r`, `r2`, `r3` são referências (`impl Into<EntityRef>`): número → id interno (`/{id}`), texto → altId (`/alt-id/{altId}`). Quando há mais de uma referência, todas precisam ser do mesmo tipo. `id`, `id2`, `id3` são `i64` (rotas só por id); `alt_id` e `alt_jornada` são texto (rotas só por altId); `corpo` é o DTO tipado da operação e `corpo_opcional` um `Option<&corpo>`.


## Agentes

| Operação | SDK |
|---|---|
| `POST /agents` | `v2.agents().create(&corpo)` |
| `POST /agents/{agentId}/activity/{activityId}`<br>`POST /agents/alt-id/{agentId}/activity/alt-id/{activityAltId}` | `v2.agents().activities().add(r, r2)` |
| `DELETE /agents/{agentId}/activity/{activityId}`<br>`DELETE /agents/alt-id/{agentId}/activity/alt-id/{activityAltId}` | `v2.agents().activities().remove(r, r2)` |
| `PUT /agents/{id}`<br>`PUT /agents/alt-id/{alternativeIdentifier}` | `v2.agents().put(r, &corpo)` |
| `PATCH /agents/{id}`<br>`PATCH /agents/alt-id/{alternativeIdentifier}` | `v2.agents().patch(r, &corpo)` |

## Tipos de agente

| Operação | SDK |
|---|---|
| `POST /agentType` | `v2.agent_types().create(&corpo)` |
| `PUT /agentType/{agentTypeId}`<br>`PUT /agentType/alt-id/{agentTypeAltId}` | `v2.agent_types().put(r, &corpo)` |
| `PATCH /agentType/{agentTypeId}`<br>`PATCH /agentType/alt-id/{agentTypeAltId}` | `v2.agent_types().patch(r, &corpo)` |
| `DELETE /agentType/{agentTypeId}`<br>`DELETE /agentType/alt-id/{agentTypeAltId}` | `v2.agent_types().remove(r)` |

## Ausências

| Operação | SDK |
|---|---|
| `POST /absence` | `v2.absences().create(&corpo)` |
| `PUT /absence/{id}`<br>`PUT /absence/alt-id/{alternativeIdentifier}` | `v2.absences().put(r, &corpo)` |
| `PATCH /absence/{id}`<br>`PATCH /absence/alt-id/{alternativeIdentifier}` | `v2.absences().patch(r, &corpo)` |

## Jornadas de trabalho

| Operação | SDK |
|---|---|
| `POST /workJourney` | `v2.work_journeys().create(&corpo)` |
| `POST /workJourney/alt-id/{workJourneyAltId}/work-days` | `v2.work_journeys().work_days(alt_jornada).create(&corpo)` |
| `PUT /workJourney/alt-id/{workJourneyAltId}/work-days` | `v2.work_journeys().work_days(alt_jornada).put(&corpo)` |
| `DELETE /workJourney/alt-id/{workJourneyAltId}/work-days/{dayOfWeek}` | `v2.work_journeys().work_days(alt_jornada).remove(dia)` |
| `PATCH /workJourney/{workjourneyId}`<br>`PATCH /workJourney/alt-id/{workjourneyAltId}` | `v2.work_journeys().patch(r, &corpo)` |
| `DELETE /workJourney/{workjourneyId}`<br>`DELETE /workJourney/alt-id/{workjourneyAltId}` | `v2.work_journeys().remove(r)` |

## Jornadas diárias

| Operação | SDK |
|---|---|
| `POST /workDayJourney` | `v2.work_day_journeys().create(&corpo)` |
| `PATCH /workDayJourney/{workdayjourneyId}` | `v2.work_day_journeys().patch(id, &corpo)` |
| `DELETE /workDayJourney/{workdayjourneyId}` | `v2.work_day_journeys().remove(id)` |

## Políticas de senha

| Operação | SDK |
|---|---|
| `POST /password-policies` | `v2.password_policies().create(&corpo)` |
| `PUT /password-policies/{id}` | `v2.password_policies().put(id, &corpo)` |
| `DELETE /password-policies/{id}` | `v2.password_policies().remove(id)` |
| `POST /api/password-policies` | apelido de `POST /password-policies` — não exposto (use `v2.password_policies().create(&corpo)`) |
| `PUT /api/password-policies/{id}` | apelido de `PUT /password-policies/{id}` — não exposto (use `v2.password_policies().put(id, &corpo)`) |
| `DELETE /api/password-policies/{id}` | apelido de `DELETE /password-policies/{id}` — não exposto (use `v2.password_policies().remove(id)`) |

## Equipes

| Operação | SDK |
|---|---|
| `POST /team` | `v2.teams().create(&corpo)` |
| `POST /team/alt-id/{teamAltId}/agent` | `v2.teams().agents().add_by_alt_id(alt_id, &corpo)` |
| `PATCH /team/{teamId}`<br>`PATCH /team/alt-id/{alternativeIdentifier}` | `v2.teams().patch(r, &corpo)` |
| `POST /team/{teamId}/agent/{agentId}`<br>`POST /team/alt-id/{teamAltId}/agent/{agentAltId}` | `v2.teams().agents().add(r, r2, corpo_opcional)` |
| `PUT /team/{teamId}/agent/{agentId}`<br>`PUT /team/alt-id/{teamAltId}/agent/{agentAltId}` | `v2.teams().agents().put(r, r2, &corpo)` |
| `PATCH /team/{teamId}/agent/{agentId}`<br>`PATCH /team/alt-id/{teamAltId}/agent/{agentAltId}` | `v2.teams().agents().patch(r, r2, &corpo)` |
| `DELETE /team/{teamId}/agent/{agentId}`<br>`DELETE /team/alt-id/{teamAltId}/agent/alt-id/{agentAltId}` | `v2.teams().agents().remove(r, r2)` |
| `DELETE /team/{teamId}/agents`<br>`DELETE /team/alt-id/{teamAltId}/agents` | `v2.teams().agents().remove_all(r)` |
| `POST /team/{teamId}/local/{localId}`<br>`POST /team/alt-id/{teamAltId}/local/alt-id/{localAltId}` | `v2.teams().locals().add(r, r2)` |
| `DELETE /team/{teamId}/local/{localId}`<br>`DELETE /team/alt-id/{teamAltId}/local/alt-id/{localAltId}` | `v2.teams().locals().remove(r, r2)` |

## Itens

| Operação | SDK |
|---|---|
| `POST /item` | `v2.items().create(&corpo)` |
| `PUT /item` | `v2.items().upsert(&corpo)` |
| `PUT /item/{itemId}`<br>`PUT /item/alt-id/{itemAltId}` | `v2.items().put(r, &corpo)` |
| `PATCH /item/{itemId}`<br>`PATCH /item/alt-id/{itemAltId}` | `v2.items().patch(r, &corpo)` |

## Subgrupos

| Operação | SDK |
|---|---|
| `POST /subgroup` | `v2.sub_groups().create(&corpo)` |
| `PUT /subgroup/{id}`<br>`PUT /subgroup/alt-id/{entryAltId}` | `v2.sub_groups().put(r, &corpo)` |
| `PATCH /subgroup/{id}`<br>`PATCH /subgroup/alt-id/{entryAltId}` | `v2.sub_groups().patch(r, &corpo)` |

## Informações adicionais de item

| Operação | SDK |
|---|---|
| `POST /aditional-info-items` | `v2.additional_info_items().create(&corpo)` |
| `PUT /aditional-info-items/{id}` | `v2.additional_info_items().put(id, &corpo)` |
| `POST /api/aditional-info-items` | apelido de `POST /aditional-info-items` — não exposto (use `v2.additional_info_items().create(&corpo)`) |
| `PUT /api/aditional-info-items/{id}` | apelido de `PUT /aditional-info-items/{id}` — não exposto (use `v2.additional_info_items().put(id, &corpo)`) |

## Locais

| Operação | SDK |
|---|---|
| `POST /locals` | `v2.locals().create(&corpo)` |
| `PUT /locals/{id}`<br>`PUT /locals/alt-id/{alternativeIdentifier}` | `v2.locals().put(r, &corpo)` |
| `PATCH /locals/{id}`<br>`PATCH /locals/alt-id/{alternativeIdentifier}` | `v2.locals().patch(r, &corpo)` |
| `POST /locals/{localId}/activity/{activityId}`<br>`POST /locals/alt-id/{localAltId}/activity/alt-id/{activityAltId}` | `v2.locals().activities().add(r, r2, corpo_opcional)` |
| `PATCH /locals/{localId}/activity/{activityId}`<br>`PATCH /locals/alt-id/{localAltId}/activity/alt-id/{activityAltId}` | `v2.locals().activities().patch(r, r2, &corpo)` |
| `DELETE /locals/{localId}/activity/{activityId}`<br>`DELETE /locals/alt-id/{localAltId}/activity/alt-id/{activityAltId}` | `v2.locals().activities().remove(r, r2)` |
| `POST /locals/{localId}/item/{itemId}`<br>`POST /locals/alt-id/{localAltId}/item/alt-id/{itemAltId}` | `v2.locals().items().add(r, r2)` |
| `DELETE /locals/{localId}/item/{itemId}`<br>`DELETE /locals/alt-id/{localAltId}/item/alt-id/{itemAltId}` | `v2.locals().items().remove(r, r2)` |
| `PATCH /locals/{localId}/item/{itemId}/custom-field/{customFieldId}`<br>`PATCH /locals/alt-id/{localAltId}/item/alt-id/{itemAltId}/custom-field/alt-id/{customFieldAltId}` | `v2.locals().items().patch_custom_field(r, r2, r3, &corpo)` |
| `POST /locals/{localId}/tag/{tagId}`<br>`POST /locals/alt-id/{localAltId}/tag/alt-id/{tagAltId}` | `v2.locals().tags().add(r, r2, corpo_opcional)` |
| `PATCH /locals/{localId}/tag/{tagId}`<br>`PATCH /locals/alt-id/{localAltId}/tag/alt-id/{tagAltId}` | `v2.locals().tags().patch(r, r2, &corpo)` |
| `DELETE /locals/{localId}/tag/{tagId}`<br>`DELETE /locals/alt-id/{localAltId}/tag/alt-id/{tagAltId}` | `v2.locals().tags().remove(r, r2)` |
| `POST /local` | apelido de `POST /locals` — não exposto (use `v2.locals().create(&corpo)`) |
| `PUT /local/alt-id/{alternativeIdentifier}` | apelido de `PUT /locals/alt-id/{alternativeIdentifier}` — não exposto (use `v2.locals().put(r, &corpo)`) |
| `PATCH /local/alt-id/{alternativeIdentifier}` | apelido de `PATCH /locals/alt-id/{alternativeIdentifier}` — não exposto (use `v2.locals().patch(r, &corpo)`) |
| `POST /local/alt-id/{localAltId}/activity/alt-id/{activityAltId}` | apelido de `POST /locals/alt-id/{localAltId}/activity/alt-id/{activityAltId}` — não exposto (use `v2.locals().activities().add(r, r2, corpo_opcional)`) |
| `DELETE /local/alt-id/{localAltId}/activity/alt-id/{activityAltId}` | apelido de `DELETE /locals/alt-id/{localAltId}/activity/alt-id/{activityAltId}` — não exposto (use `v2.locals().activities().remove(r, r2)`) |
| `POST /local/alt-id/{localAltId}/item/alt-id/{itemAltId}` | apelido de `POST /locals/alt-id/{localAltId}/item/alt-id/{itemAltId}` — não exposto (use `v2.locals().items().add(r, r2)`) |
| `DELETE /local/alt-id/{localAltId}/item/alt-id/{itemAltId}` | apelido de `DELETE /locals/alt-id/{localAltId}/item/alt-id/{itemAltId}` — não exposto (use `v2.locals().items().remove(r, r2)`) |
| `PATCH /local/alt-id/{localAltId}/item/alt-id/{itemAltId}/custom-field/alt-id/{customFieldAltId}` | apelido de `PATCH /locals/alt-id/{localAltId}/item/alt-id/{itemAltId}/custom-field/alt-id/{customFieldAltId}` — não exposto (use `v2.locals().items().patch_custom_field(r, r2, r3, &corpo)`) |
| `POST /local/alt-id/{localAltId}/tag/alt-id/{tagAltId}` | apelido de `POST /locals/alt-id/{localAltId}/tag/alt-id/{tagAltId}` — não exposto (use `v2.locals().tags().add(r, r2, corpo_opcional)`) |
| `PATCH /local/alt-id/{localAltId}/tag/alt-id/{tagAltId}` | apelido de `PATCH /locals/alt-id/{localAltId}/tag/alt-id/{tagAltId}` — não exposto (use `v2.locals().tags().patch(r, r2, &corpo)`) |
| `DELETE /local/alt-id/{localAltId}/tag/alt-id/{tagAltId}` | apelido de `DELETE /locals/alt-id/{localAltId}/tag/alt-id/{tagAltId}` — não exposto (use `v2.locals().tags().remove(r, r2)`) |
| `PUT /local/{id}` | apelido de `PUT /locals/{id}` — não exposto (use `v2.locals().put(r, &corpo)`) |
| `PATCH /local/{id}` | apelido de `PATCH /locals/{id}` — não exposto (use `v2.locals().patch(r, &corpo)`) |
| `POST /local/{localId}/activity/{activityId}` | apelido de `POST /locals/{localId}/activity/{activityId}` — não exposto (use `v2.locals().activities().add(r, r2, corpo_opcional)`) |
| `DELETE /local/{localId}/activity/{activityId}` | apelido de `DELETE /locals/{localId}/activity/{activityId}` — não exposto (use `v2.locals().activities().remove(r, r2)`) |
| `POST /local/{localId}/item/{itemId}` | apelido de `POST /locals/{localId}/item/{itemId}` — não exposto (use `v2.locals().items().add(r, r2)`) |
| `DELETE /local/{localId}/item/{itemId}` | apelido de `DELETE /locals/{localId}/item/{itemId}` — não exposto (use `v2.locals().items().remove(r, r2)`) |
| `PATCH /local/{localId}/item/{itemId}/custom-field/{customFieldId}` | apelido de `PATCH /locals/{localId}/item/{itemId}/custom-field/{customFieldId}` — não exposto (use `v2.locals().items().patch_custom_field(r, r2, r3, &corpo)`) |
| `POST /local/{localId}/tag/{tagId}` | apelido de `POST /locals/{localId}/tag/{tagId}` — não exposto (use `v2.locals().tags().add(r, r2, corpo_opcional)`) |
| `PATCH /local/{localId}/tag/{tagId}` | apelido de `PATCH /locals/{localId}/tag/{tagId}` — não exposto (use `v2.locals().tags().patch(r, r2, &corpo)`) |
| `DELETE /local/{localId}/tag/{tagId}` | apelido de `DELETE /locals/{localId}/tag/{tagId}` — não exposto (use `v2.locals().tags().remove(r, r2)`) |

## Tipos de local

| Operação | SDK |
|---|---|
| `POST /localTypes` | `v2.local_types().create(&corpo)` |
| `PATCH /localTypes/{localTypeId}`<br>`PATCH /localTypes/alt-id/{localTypeAltId}` | `v2.local_types().patch(r, &corpo)` |
| `DELETE /localTypes/{localTypeId}`<br>`DELETE /localTypes/alt-id/{localTypeAltId}` | `v2.local_types().remove(r)` |

## Grupos de local

| Operação | SDK |
|---|---|
| `DELETE /localGroups/{groupId}` | `v2.local_groups().remove(id)` |

## Classificações de local

| Operação | SDK |
|---|---|
| `DELETE /localClassifications/{classificationId}` | `v2.local_classifications().remove(id)` |

## Tags

| Operação | SDK |
|---|---|
| `POST /tags` | `v2.tags().create(&corpo)` |
| `PATCH /tags/{id}`<br>`PATCH /tags/alt-id/{alternativeIdentifier}` | `v2.tags().patch(r, &corpo)` |

## Tarefas

| Operação | SDK |
|---|---|
| `POST /tasks` | `v2.tasks().create(&corpo)` |
| `PUT /tasks` | `v2.tasks().upsert(&corpo)` |
| `POST /tasks/copy` | `v2.tasks().copy(&corpo)` |
| `POST /tasks/history` | `v2.tasks().history(&corpo)` |
| `PATCH /tasks/prioritize` | `v2.tasks().prioritize(&itens)` |
| `POST /tasks/recede` | `v2.tasks().recede(&corpo)` |
| `POST /tasks/transfer` | `v2.tasks().transfer(&corpo)` |
| `PATCH /tasks/{id}`<br>`PATCH /tasks/alt-id/{alternativeIdentifier}` | `v2.tasks().patch(r, &corpo)` |
| `PUT /tasks/{taskId}`<br>`PUT /tasks/alt-id/{taskAltId}` | `v2.tasks().put(r, &corpo)` |
| `POST /tasks/{taskId}/activity/{activityId}`<br>`POST /tasks/alt-id/{taskAltId}/activity/alt-id/{activityAltId}` | `v2.tasks().activities().add(r, r2, corpo_opcional)` |
| `PATCH /tasks/{taskId}/activity/{activityId}`<br>`PATCH /tasks/alt-id/{taskAltId}/activity/alt-id/{activityAltId}` | `v2.tasks().activities().patch(r, r2, &corpo)` |
| `DELETE /tasks/{taskId}/activity/{activityId}`<br>`DELETE /tasks/alt-id/{taskAltId}/activity/alt-id/{activityAltId}` | `v2.tasks().activities().remove(r, r2)` |
| `POST /tasks/{taskId}/item/{itemId}`<br>`POST /tasks/alt-id/{taskAltId}/item/alt-id/{itemAltId}` | `v2.tasks().items().add(r, r2, corpo_opcional)` |
| `PUT /tasks/{taskId}/item/{itemId}`<br>`PUT /tasks/alt-id/{taskAltId}/item/alt-id/{itemAltId}` | `v2.tasks().items().put(r, r2, &corpo)` |
| `PATCH /tasks/{taskId}/item/{itemId}`<br>`PATCH /tasks/alt-id/{taskAltId}/item/alt-id/{itemAltId}` | `v2.tasks().items().patch(r, r2, &corpo)` |
| `DELETE /tasks/{taskId}/item/{itemId}`<br>`DELETE /tasks/alt-id/{taskAltId}/item/alt-id/{itemAltId}` | `v2.tasks().items().remove(r, r2)` |
| `POST /task` | apelido de `POST /tasks` — não exposto (use `v2.tasks().create(&corpo)`) |
| `PATCH /task/alt-id/{alternativeIdentifier}` | apelido de `PATCH /tasks/alt-id/{alternativeIdentifier}` — não exposto (use `v2.tasks().patch(r, &corpo)`) |
| `PUT /task/alt-id/{taskAltId}` | apelido de `PUT /tasks/alt-id/{taskAltId}` — não exposto (use `v2.tasks().put(r, &corpo)`) |
| `POST /task/alt-id/{taskAltId}/activity/alt-id/{activityAltId}` | apelido de `POST /tasks/alt-id/{taskAltId}/activity/alt-id/{activityAltId}` — não exposto (use `v2.tasks().activities().add(r, r2, corpo_opcional)`) |
| `PATCH /task/alt-id/{taskAltId}/activity/alt-id/{activityAltId}` | apelido de `PATCH /tasks/alt-id/{taskAltId}/activity/alt-id/{activityAltId}` — não exposto (use `v2.tasks().activities().patch(r, r2, &corpo)`) |
| `DELETE /task/alt-id/{taskAltId}/activity/alt-id/{activityAltId}` | apelido de `DELETE /tasks/alt-id/{taskAltId}/activity/alt-id/{activityAltId}` — não exposto (use `v2.tasks().activities().remove(r, r2)`) |
| `POST /task/alt-id/{taskAltId}/item/alt-id/{itemAltId}` | apelido de `POST /tasks/alt-id/{taskAltId}/item/alt-id/{itemAltId}` — não exposto (use `v2.tasks().items().add(r, r2, corpo_opcional)`) |
| `DELETE /task/alt-id/{taskAltId}/item/alt-id/{itemAltId}` | apelido de `DELETE /tasks/alt-id/{taskAltId}/item/alt-id/{itemAltId}` — não exposto (use `v2.tasks().items().remove(r, r2)`) |
| `POST /task/history` | apelido de `POST /tasks/history` — não exposto (use `v2.tasks().history(&corpo)`) |
| `PATCH /task/prioritize` | apelido de `PATCH /tasks/prioritize` — não exposto (use `v2.tasks().prioritize(&itens)`) |
| `PATCH /task/{id}` | apelido de `PATCH /tasks/{id}` — não exposto (use `v2.tasks().patch(r, &corpo)`) |
| `PUT /task/{taskId}` | apelido de `PUT /tasks/{taskId}` — não exposto (use `v2.tasks().put(r, &corpo)`) |
| `POST /task/{taskId}/activity/{activityId}` | apelido de `POST /tasks/{taskId}/activity/{activityId}` — não exposto (use `v2.tasks().activities().add(r, r2, corpo_opcional)`) |
| `PATCH /task/{taskId}/activity/{activityId}` | apelido de `PATCH /tasks/{taskId}/activity/{activityId}` — não exposto (use `v2.tasks().activities().patch(r, r2, &corpo)`) |
| `DELETE /task/{taskId}/activity/{activityId}` | apelido de `DELETE /tasks/{taskId}/activity/{activityId}` — não exposto (use `v2.tasks().activities().remove(r, r2)`) |
| `POST /task/{taskId}/item/{itemId}` | apelido de `POST /tasks/{taskId}/item/{itemId}` — não exposto (use `v2.tasks().items().add(r, r2, corpo_opcional)`) |
| `DELETE /task/{taskId}/item/{itemId}` | apelido de `DELETE /tasks/{taskId}/item/{itemId}` — não exposto (use `v2.tasks().items().remove(r, r2)`) |

## Tipos de tarefa

| Operação | SDK |
|---|---|
| `POST /taskType` | `v2.task_types().create(&corpo)` |
| `DELETE /taskType/alt-id/{altId}` | `v2.task_types().remove(alt_id)` |
| `POST /taskType/taskTypeActivity` | `v2.task_types().link_activity(&corpo)` |
| `DELETE /taskType/taskTypeActivity/{taskTypeActivityId}` | `v2.task_types().unlink_activity(id)` |
| `PUT /taskType/{id}`<br>`PUT /taskType/alt-id/{altId}` | `v2.task_types().put(r, &corpo)` |
| `PATCH /taskType/{id}`<br>`PATCH /taskType/alt-id/{altId}` | `v2.task_types().patch(r, &corpo)` |
| `DELETE /taskType/{taskTypeId}/activities`<br>`DELETE /taskType/alt-id/{taskTypeAltId}/activities` | `v2.task_types().activities().remove_all(r)` |
| `POST /taskType/{taskTypeId}/activity/{activityId}`<br>`POST /taskType/alt-id/{taskTypeAltId}/activity/alt-id/{activityAltId}` | `v2.task_types().activities().add(r, r2)` |
| `DELETE /taskType/{taskTypeId}/activity/{activityId}`<br>`DELETE /taskType/alt-id/{taskTypeAltId}/activity/alt-id/{activityAltId}` | `v2.task_types().activities().remove(r, r2)` |

## Programações de tarefa

| Operação | SDK |
|---|---|
| `POST /task-schedule` | `v2.task_schedules().create(&corpo)` |
| `PUT /task-schedule/{taskScheduleId}`<br>`PUT /task-schedule/alt-id/{taskScheduleAltId}` | `v2.task_schedules().put(r, &corpo)` |
| `PATCH /task-schedule/{taskScheduleId}`<br>`PATCH /task-schedule/alt-id/{taskScheduleAltId}` | `v2.task_schedules().patch(r, &corpo)` |
| `POST /task-schedule/{taskScheduleId}/activity/{activityId}`<br>`POST /task-schedule/alt-id/{taskScheduleAltId}/activity/alt-id/{activityAltId}` | `v2.task_schedules().activities().add(r, r2)` |
| `DELETE /task-schedule/{taskScheduleId}/activity/{activityId}`<br>`DELETE /task-schedule/alt-id/{taskScheduleAltId}/activity/alt-id/{activityAltId}` | `v2.task_schedules().activities().remove(r, r2)` |
| `POST /task-schedule/{taskScheduleId}/agent/{agentId}`<br>`POST /task-schedule/alt-id/{taskScheduleAltId}/agent/alt-id/{agentAltId}` | `v2.task_schedules().agents().add(r, r2)` |
| `DELETE /task-schedule/{taskScheduleId}/agent/{agentId}`<br>`DELETE /task-schedule/alt-id/{taskScheduleAltId}/agent/alt-id/{agentAltId}` | `v2.task_schedules().agents().remove(r, r2)` |
| `POST /task-schedule/{taskScheduleId}/duplicate`<br>`POST /task-schedule/alt-id/{taskScheduleAltId}/duplicate` | `v2.task_schedules().duplicate(r, &corpo)` |
| `POST /task-schedule/{taskScheduleId}/service-local/{serviceLocalId}`<br>`POST /task-schedule/alt-id/{taskScheduleAltId}/service-local/alt-id/{serviceLocalAltId}` | `v2.task_schedules().service_locals().add(r, r2, corpo_opcional)` |
| `PATCH /task-schedule/{taskScheduleId}/service-local/{serviceLocalId}`<br>`PATCH /task-schedule/alt-id/{taskScheduleAltId}/service-local/alt-id/{serviceLocalAltId}` | `v2.task_schedules().service_locals().patch(r, r2, &corpo)` |
| `DELETE /task-schedule/{taskScheduleId}/service-local/{serviceLocalId}`<br>`DELETE /task-schedule/alt-id/{taskScheduleAltId}/service-local/alt-id/{serviceLocalAltId}` | `v2.task_schedules().service_locals().remove(r, r2)` |
| `POST /task-schedule/{taskScheduleId}/team/{teamId}`<br>`POST /task-schedule/alt-id/{taskScheduleAltId}/team/alt-id/{teamAltId}` | `v2.task_schedules().teams().add(r, r2)` |
| `DELETE /task-schedule/{taskScheduleId}/team/{teamId}`<br>`DELETE /task-schedule/alt-id/{taskScheduleAltId}/team/alt-id/{teamAltId}` | `v2.task_schedules().teams().remove(r, r2)` |

## Geocoordenadas

| Operação | SDK |
|---|---|
| `POST /geocoordinate` | `v2.geocoordinates().create(&corpo)` |

## Atividades

| Operação | SDK |
|---|---|
| `POST /activities` | `v2.activities().create(&corpo)` |
| `DELETE /activities/alt-id/{activityTypeAltId}` | `v2.activities().remove(alt_id)` |
| `POST /activities/copy` | `v2.activities().copy(&corpo)` |
| `POST /activities/default` | `v2.activities().set_default(&corpo)` |
| `DELETE /activities/default` | `v2.activities().unset_default(&corpo)` |
| `PATCH /activities/{activityId}`<br>`PATCH /activities/alt-id/{activityAltId}` | `v2.activities().patch(r, &corpo)` |
| `PUT /activities/{activityId}/ancestors` | `v2.activities().ancestors().replace(id, &itens)` |
| `PATCH /activities/{activityId}/ancestors` | `v2.activities().ancestors().add(id, &corpo)` |
| `DELETE /activities/{activityId}/ancestors/{ancestorId}` | `v2.activities().ancestors().remove(id, id2)` |
| `PUT /activities/{activityId}/impediments` | `v2.activities().impediments().replace(id, &itens)` |
| `PATCH /activities/{activityId}/impediments` | `v2.activities().impediments().add(id, &corpo)` |
| `DELETE /activities/{activityId}/impediments/{ancestorId}` | `v2.activities().impediments().remove(id, id2)` |
| `POST /activities/{activityId}/sections` | `v2.activities().sections().create(id, &corpo)` |
| `PATCH /activities/{activityId}/sections/{sectionId}`<br>`PATCH /activities/alt-id/{activityAltId}/sections/{sectionAltId}` | `v2.activities().sections().patch(r, r2, &corpo)` |
| `POST /activities/{activityId}/sections/{sectionId}/fields`<br>`POST /activities/alt-id/{activityAltId}/sections/alt-id/{sectionAltId}/fields` | `v2.activities().sections().fields().create(r, r2, &corpo)` |
| `PATCH /activities/{activityId}/sections/{sectionId}/fields/{sectionFieldId}`<br>`PATCH /activities/alt-id/{activityAltId}/sections/alt-id/{sectionAltId}/field/{sectionFieldAltId}` | `v2.activities().sections().fields().patch(r, r2, r3, &corpo)` |
| `POST /activities/{activityId}/sections/{sectionId}/items/{itemId}`<br>`POST /activities/alt-id/{activityAltId}/sections/alt-id/{sectionAltId}/items/alt-id/{itemAltId}` | `v2.activities().sections().items().add(r, r2, r3)` |
| `DELETE /activities/{activityId}/sections/{sectionId}/items/{itemId}`<br>`DELETE /activities/alt-id/{activityAltId}/sections/alt-id/{sectionAltId}/items/alt-id/{itemAltId}` | `v2.activities().sections().items().remove(r, r2, r3)` |
| `POST /activities/{activityId}/sections/{sectionId}/subgroups/{subgroupId}`<br>`POST /activities/alt-id/{activityAltId}/sections/alt-id/{sectionAltId}/subgroups/alt-id/{subgroupAltId}` | `v2.activities().sections().sub_groups().add(r, r2, r3)` |
| `DELETE /activities/{activityId}/sections/{sectionId}/subgroups/{subgroupId}`<br>`DELETE /activities/alt-id/{activityAltId}/sections/alt-id/{sectionAltId}/subgroups/alt-id/{subgroupAltId}` | `v2.activities().sections().sub_groups().remove(r, r2, r3)` |

## Tipos de atividade

| Operação | SDK |
|---|---|
| `POST /activityType` | `v2.activity_types().create(&corpo)` |
| `PATCH /activityType/{activityTypeId}`<br>`PATCH /activityType/alt-id/{activityTypeAltId}` | `v2.activity_types().patch(r, &corpo)` |
| `DELETE /activityType/{activityTypeId}`<br>`DELETE /activityType/alt-id/{activityTypeAltId}` | `v2.activity_types().remove(r)` |

## Fórmulas

| Operação | SDK |
|---|---|
| `POST /formulas/validacao/{tipo}` | `v2.formulas().validation().create(tipo, &corpo)` |
| `PATCH /formulas/validacao/{tipo}/{formulaId}` | `v2.formulas().validation().patch(tipo, id, &corpo)` |
| `DELETE /formulas/validacao/{tipo}/{formulaId}` | `v2.formulas().validation().remove(tipo, id)` |
| `POST /formulas/valor/{tipo}` | `v2.formulas().value().create(tipo, &corpo)` |
| `PATCH /formulas/valor/{tipo}/{formulaId}` | `v2.formulas().value().patch(tipo, id, &corpo)` |
| `DELETE /formulas/valor/{tipo}/{formulaId}` | `v2.formulas().value().remove(tipo, id)` |

## Entidades customizáveis (datasets)

| Operação | SDK |
|---|---|
| `POST /custom-entity` | `v2.custom_entities().create(&corpo)` |
| `PUT /custom-entity/{id}`<br>`PUT /custom-entity/alt-id/{entryAltId}` | `v2.custom_entities().put(r, &corpo)` |
| `PATCH /custom-entity/{id}`<br>`PATCH /custom-entity/alt-id/{entryAltId}` | `v2.custom_entities().patch(r, &corpo)` |
| `DELETE /internal/custom-entities/delete-all` | `v2.custom_entities().delete_all(&corpo)` |

## Registros de entidade customizável

| Operação | SDK |
|---|---|
| `POST /custom-entity-entry` | `v2.custom_entity_entries().create(&corpo)` |
| `PUT /custom-entity-entry` | `v2.custom_entity_entries().upsert(&corpo)` |
| `DELETE /custom-entity-entry/mixItem/{mixId}/{itemId}` | `v2.custom_entity_entries().remove_mix_item(id, id2)` |
| `PUT /custom-entity-entry/{entryId}`<br>`PUT /custom-entity-entry/alt-id/{entryAltId}` | `v2.custom_entity_entries().put(r, &corpo)` |
| `PATCH /custom-entity-entry/{entryId}`<br>`PATCH /custom-entity-entry/alt-id/{entryAltId}` | `v2.custom_entity_entries().patch(r, &corpo)` |
| `DELETE /custom-entity-entry/{entryId}`<br>`DELETE /custom-entity-entry/alt-id/{entryAltId}` | `v2.custom_entity_entries().remove(r)` |

## Campos customizáveis

| Operação | SDK |
|---|---|
| `POST /customField/entity/{entityName}` | `v2.custom_fields().create(entidade, &corpo)` |
| `PATCH /customField/entity/{entityName}/alt-id/{customFieldAltId}` | `v2.custom_fields().patch(entidade, alt_id, &corpo)` |

## Roteiros

| Operação | SDK |
|---|---|
| `POST /itinerary` | `v2.itineraries().create(&corpo)` |
| `POST /itinerary/duplicate` | `v2.itineraries().duplicate(&corpo)` |
| `PUT /itinerary/{itineraryId}`<br>`PUT /itinerary/alt-id/{itineraryAltId}` | `v2.itineraries().put(r, &corpo)` |
| `PATCH /itinerary/{itineraryId}`<br>`PATCH /itinerary/alt-id/{itineraryAltId}` | `v2.itineraries().patch(r, &corpo)` |
| `DELETE /itinerary/{itineraryId}`<br>`DELETE /itinerary/alt-id/{itineraryAltId}` | `v2.itineraries().remove(r)` |
| `POST /itinerary/{itineraryId}/activity/{activityId}`<br>`POST /itinerary/alt-id/{itineraryAltId}/activity/alt-id/{activityAltId}` | `v2.itineraries().activities().add(r, r2)` |
| `DELETE /itinerary/{itineraryId}/activity/{activityId}`<br>`DELETE /itinerary/alt-id/{itineraryAltId}/activity/alt-id/{activityAltId}` | `v2.itineraries().activities().remove(r, r2)` |
| `POST /itinerary/{itineraryId}/agent/{agentId}`<br>`POST /itinerary/alt-id/{itineraryAltId}/agent/alt-id/{agentAltId}` | `v2.itineraries().agents().add(r, r2)` |
| `DELETE /itinerary/{itineraryId}/agent/{agentId}`<br>`DELETE /itinerary/alt-id/{itineraryAltId}/agent/alt-id/{agentAltId}` | `v2.itineraries().agents().remove(r, r2)` |
| `POST /itinerary/{itineraryId}/service-local/{serviceLocalId}`<br>`POST /itinerary/alt-id/{itineraryAltId}/service-local/alt-id/{serviceLocalAltId}` | `v2.itineraries().service_locals().add(r, r2, corpo_opcional)` |
| `PATCH /itinerary/{itineraryId}/service-local/{serviceLocalId}`<br>`PATCH /itinerary/alt-id/{itineraryAltId}/service-local/alt-id/{serviceLocalAltId}` | `v2.itineraries().service_locals().patch(r, r2, &corpo)` |
| `DELETE /itinerary/{itineraryId}/service-local/{serviceLocalId}`<br>`DELETE /itinerary/alt-id/{itineraryAltId}/service-local/alt-id/{serviceLocalAltId}` | `v2.itineraries().service_locals().remove(r, r2)` |
| `POST /itinerary/{itineraryId}/team/{teamId}`<br>`POST /itinerary/alt-id/{itineraryAltId}/team/alt-id/{teamAltId}` | `v2.itineraries().teams().add(r, r2)` |
| `DELETE /itinerary/{itineraryId}/team/{teamId}`<br>`DELETE /itinerary/alt-id/{itineraryAltId}/team/alt-id/{teamAltId}` | `v2.itineraries().teams().remove(r, r2)` |

## Mídia

| Operação | SDK |
|---|---|
| `POST /media` | `v2.media().upload(&corpo)` |
| `POST /media/tags` | `v2.media().tags(&corpo)` |

## Parâmetros do sistema

| Operação | SDK |
|---|---|
| `PATCH /systemParameters` | `v2.system_parameters().patch(&corpo)` |

## Aparência

| Operação | SDK |
|---|---|
| `PATCH /appearances` | `v2.appearances().patch(&corpo)` |

## Feature toggles

| Operação | SDK |
|---|---|
| `POST /feature-toggle` | `v2.feature_toggles().create(&corpo)` |
| `PATCH /feature-toggle/{featureId}` | `v2.feature_toggles().patch(id, &corpo)` |
| `POST /feature-toggle/{featureId}/client/{clientId}` | `v2.feature_toggles().client().add(id, id2)` |
| `DELETE /feature-toggle/{featureId}/client/{clientId}` | `v2.feature_toggles().client().remove(id, id2)` |
| `POST /feature-toggle/{featureId}/client/{clientId}/agent/{agentId}` | `v2.feature_toggles().agent().add(id, id2, id3)` |
| `DELETE /feature-toggle/{featureId}/client/{clientId}/agent/{agentId}` | `v2.feature_toggles().agent().remove(id, id2, id3)` |
| `POST /feature-toggle/{featureId}/global` | `v2.feature_toggles().global().add(id)` |
| `DELETE /feature-toggle/{featureId}/global` | `v2.feature_toggles().global().remove(id)` |
| `POST /feature-toggle/{featureId}/partner/{partnerId}` | `v2.feature_toggles().partner().add(id, id2)` |
| `DELETE /feature-toggle/{featureId}/partner/{partnerId}` | `v2.feature_toggles().partner().remove(id, id2)` |
