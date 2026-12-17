//! Bateria contra o ambiente REAL configurado no `.env` (portada de `tests/integration/*.itest.ts`).
//!
//! Não roda no `cargo test` comum (`#[ignore]`). Para rodar:
//!
//! ```sh
//! cargo test --test integration -- --ignored --test-threads=1
//! ```
//!
//! Escritas se restringem a registros claramente marcados como teste: agentType `sdk-teste-r2`,
//! serviceLocals `sdk-teste-batch-*`, equipe `sdk-teste-team` (v1) e agentType `sdk-teste-v2` (v2).

use umov::prelude::*;
use umov::v1::resources::CustomFieldOwner;
use umov::v2::{V2AgentType, V2TaskPrioritize};
use umov::{ApiErrorKind, UmovV2Client};

fn env(name: &str) -> Option<String> {
    dotenvy::dotenv().ok();
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

/// Cliente v1, ou `None` (teste pulado) se `UMOV_API_KEY` não estiver configurada.
fn v1() -> Option<UmovClient> {
    let key = env("UMOV_API_KEY");
    if key.is_none() {
        eprintln!("UMOV_API_KEY ausente — teste pulado");
    }
    key.map(|k| UmovClient::new(k).unwrap())
}

fn v2() -> Option<UmovV2Client> {
    match (env("UMOV_APP_ID"), env("UMOV_APP_KEY")) {
        (Some(id), Some(key)) => Some(UmovV2Client::new(id, key).unwrap()),
        _ => {
            eprintln!("UMOV_APP_ID/UMOV_APP_KEY ausentes — teste pulado");
            None
        }
    }
}

// ------------------------------------------------------------------ v1: leitura

#[tokio::test]
#[ignore = "API real"]
async fn lista_agents_e_le_o_primeiro() {
    let Some(umov) = v1() else { return };
    let page = umov.agents().list(&AgentFilters::default()).await.unwrap();
    assert!(page.size > 0);
    let first = &page.entries[0];
    let agent = umov.agents().get(first.id).await.unwrap();
    assert_eq!(agent.id, first.id);
    assert!(!agent.name.is_empty());
}

#[tokio::test]
#[ignore = "API real"]
async fn auto_paginacao_cruza_paginas_sem_duplicatas() {
    let Some(umov) = v1() else { return };
    // Consome só o suficiente para cruzar a página 2 (se houver).
    let ids: Vec<i64> = umov
        .service_locals()
        .stream(ServiceLocalFilters::default())
        .map_ok(|s| s.id)
        .take(120)
        .try_collect()
        .await
        .unwrap();
    let unique: std::collections::HashSet<_> = ids.iter().collect();
    assert_eq!(unique.len(), ids.len(), "IDs duplicados entre páginas");
    eprintln!("serviceLocals lidos: {}", ids.len());
}

#[tokio::test]
#[ignore = "API real"]
async fn detalhe_de_tarefa_traz_agente_aninhado() {
    let Some(umov) = v1() else { return };
    let page = umov.schedules().list(&ScheduleFilters::default()).await.unwrap();
    let Some(first) = page.entries.first() else { return eprintln!("sem tarefas no ambiente") };
    let detail = umov.schedules().get(first.id).await.unwrap();
    assert_eq!(detail.id, first.id);
    assert!(detail.agent.is_some());
}

#[tokio::test]
#[ignore = "API real"]
async fn historico_com_filtro_antigo_e_arvore_hierarquica() {
    let Some(umov) = v1() else { return };
    let filters = ActivityHistoryFilters {
        initial_start_time_on_system: Some(umov::jiff::civil::date(2020, 1, 1).at(0, 0, 0, 0)),
        ..Default::default()
    };
    let page = umov.activity_histories().list(&filters).await.unwrap();
    let Some(first) = page.entries.first() else { return eprintln!("sem históricos no ambiente") };
    let tree = umov.activity_histories().hierarchical(first.id).await.unwrap();
    assert_eq!(tree.id, first.id);
    assert!(tree.activity.is_some());
}

#[tokio::test]
#[ignore = "API real"]
async fn custom_fields_de_um_local_listam_stubs() {
    let Some(umov) = v1() else { return };
    let locals = umov.service_locals().list(&ServiceLocalFilters::default()).await.unwrap();
    let Some(local) = locals.entries.first() else { return };
    umov.custom_fields(CustomFieldOwner::ServiceLocal, local.id).list(&Default::default()).await.unwrap();
}

#[tokio::test]
#[ignore = "API real"]
async fn cadastros_listam() {
    let Some(umov) = v1() else { return };
    umov.groups().list(&Default::default()).await.unwrap();
    umov.item_categories().list(&Default::default()).await.unwrap();
    umov.itineraries().list(&Default::default()).await.unwrap();
    umov.teams().list(&Default::default()).await.unwrap();
    umov.auditing().list(&Default::default()).await.unwrap();
    let entities = umov.custom_entities().list(&Default::default()).await.unwrap();
    if let Some(first) = entities.entries.first() {
        assert_eq!(umov.custom_entities().get(first.id).await.unwrap().id, first.id);
    }
}

#[tokio::test]
#[ignore = "API real"]
async fn mix_descobre_ou_explica_porque_nao() {
    let Some(umov) = v1() else { return };
    match umov.mix().items().await {
        Ok(_) => eprintln!("mix configurado"),
        Err(e) => assert!(e.to_string().contains("Mix não configurado"), "{e}"),
    }
}

// ------------------------------------------------------------------ v1: erros

#[tokio::test]
#[ignore = "API real"]
async fn registro_inexistente_vira_not_found() {
    let Some(umov) = v1() else { return };
    let err = umov.agents().get(999_999_999).await.unwrap_err();
    assert!(err.is_not_found(), "{err}");
}

#[tokio::test]
#[ignore = "API real"]
async fn token_invalido_vira_auth() {
    if v1().is_none() {
        return;
    }
    let bad = UmovClient::new("tokeninvalido123").unwrap();
    let err = bad.agents().list(&AgentFilters::default()).await.unwrap_err();
    assert_eq!(err.kind(), Some(ApiErrorKind::Auth), "{err}");
}

// ------------------------------------------------------------------ v1: escrita (registros de teste)

#[tokio::test]
#[ignore = "API real (escreve)"]
async fn agent_type_de_teste_atualiza_e_rejeita_duplicata() {
    let Some(umov) = v1() else { return };
    let types = umov.agent_types();
    if let Err(e) = types.get("sdk-teste-r2").await {
        return eprintln!("agentType sdk-teste-r2 indisponível ({e}) — teste pulado");
    }
    let stamp = "SDK teste integração (pode excluir)";
    types
        .update("sdk-teste-r2", &SimpleEntityUpdate { description: Some(stamp.into()), ..Default::default() })
        .await
        .unwrap();
    assert_eq!(types.get("sdk-teste-r2").await.unwrap().description.as_deref(), Some(stamp));

    let dup =
        SimpleEntityCreate { alternative_identifier: Some("sdk-teste-r2".into()), ..SimpleEntityCreate::new("dup") };
    let err = types.create(&dup).await.unwrap_err();
    assert_eq!(err.kind(), Some(ApiErrorKind::Validation));
    assert!(
        err.as_api().unwrap().api_errors.as_deref().unwrap_or("").contains("alternativeIdentifierAlreadyInUse"),
        "{err}"
    );
}

#[tokio::test]
#[ignore = "API real (escreve)"]
async fn batch_de_service_locals_faz_upsert() {
    let Some(umov) = v1() else { return };
    let local = |n: u8, desc: &str| ServiceLocalCreate {
        alternative_identifier: Some(format!("sdk-teste-batch-{n}")),
        active: Some(false),
        ..ServiceLocalCreate::new(desc)
    };
    let stubs = umov
        .service_locals()
        .upsert_batch(&[local(1, "SDK TESTE batch 1 (pode excluir)"), local(2, "SDK TESTE batch 2 (pode excluir)")])
        .await
        .unwrap();
    assert_eq!(stubs.len(), 2);

    // Mesmo altId de novo ⇒ atualiza o mesmo registro.
    let again =
        umov.service_locals().upsert_batch(&[local(1, "SDK TESTE batch 1 atualizado (pode excluir)")]).await.unwrap();
    assert_eq!(again[0].id, stubs[0].id);
}

#[tokio::test]
#[ignore = "API real (escreve)"]
async fn ciclo_de_membro_na_equipe_de_teste() {
    let Some(umov) = v1() else { return };
    let team = match umov.teams().get("sdk-teste-team").await {
        Ok(team) => team,
        Err(e) => return eprintln!("equipe sdk-teste-team indisponível ({e}) — teste pulado"),
    };
    let agents = umov.agents().list(&AgentFilters { active: Some(true), ..Default::default() }).await.unwrap();
    let agent_id = agents.entries[0].id;

    umov.teams().add_member(team.id, agent_id, Some(true)).await.unwrap();
    let member = umov.teams().get_member(team.id, agent_id).await.unwrap();
    assert_eq!(member.alternative_identifier.as_deref(), Some("sdk-teste-team"));
    umov.teams().remove_member(team.id, agent_id).await.unwrap();
    assert!(umov.teams().get_member(team.id, agent_id).await.unwrap_err().is_not_found());
}

#[tokio::test]
#[ignore = "API real"]
async fn from_credentials_quando_configurado() {
    let (Some(login), Some(password), Some(domain)) = (env("UMOV_LOGIN"), env("UMOV_PASSWORD"), env("UMOV_DOMAIN"))
    else {
        return eprintln!("UMOV_LOGIN/UMOV_PASSWORD não configurados — teste pulado");
    };
    let umov = UmovClient::from_credentials(&umov::v1::Credentials::new(login, password, domain)).await.unwrap();
    assert!(umov.agents().list(&AgentFilters::default()).await.unwrap().size > 0);
}

// ------------------------------------------------------------------ v2

#[tokio::test]
#[ignore = "API real (escreve)"]
async fn v2_cria_altera_e_remove_agent_type() {
    let Some(v2) = v2() else { return };
    let alt = "sdk-teste-v2";
    let created = v2
        .agent_types()
        .create(&V2AgentType {
            description: Some("SDK teste v2".into()),
            alternative_identifier: Some(alt.into()),
            active: Some(true),
        })
        .await
        .unwrap();
    assert_eq!(created.code, 200);
    assert!(created.id.is_some());

    let patched = v2
        .agent_types()
        .patch(alt, &V2AgentType { description: Some("SDK teste v2 (alterado)".into()), ..Default::default() })
        .await
        .unwrap();
    assert_eq!(patched.code, 200);

    assert_eq!(v2.agent_types().remove(alt).await.unwrap().code, 200);
}

#[tokio::test]
#[ignore = "API real"]
async fn v2_payload_invalido_traz_chave_estavel() {
    let Some(v2) = v2() else { return };
    let body = V2AgentType { alternative_identifier: Some("sdk-teste-v2-invalido".into()), ..Default::default() };
    let err = v2.agent_types().create(&body).await.unwrap_err();
    let api = err.as_api().expect("erro da API");
    assert_eq!(api.kind(), ApiErrorKind::Validation);
    assert!(api.has_key("field_required"), "{err}");
}

#[tokio::test]
#[ignore = "API real"]
async fn v2_http_200_com_code_400_vira_erro() {
    let Some(v2) = v2() else { return };
    let err = v2
        .tasks()
        .prioritize(&[V2TaskPrioritize { id: Some(1), priority: Some(0), ..Default::default() }])
        .await
        .unwrap_err();
    let api = err.as_api().expect("erro da API");
    assert_eq!(api.kind(), ApiErrorKind::Validation);
    assert!(api.has_key("error.prioritizeTasks"), "{err}");
}

#[tokio::test]
#[ignore = "API real"]
async fn v2_app_key_invalida_vira_auth() {
    let Some(id) = env("UMOV_APP_ID") else { return };
    let bad = UmovV2Client::new(id, "chave-invalida").unwrap();
    let err = bad
        .agent_types()
        .create(&V2AgentType { description: Some("x".into()), ..Default::default() })
        .await
        .unwrap_err();
    assert_eq!(err.kind(), Some(ApiErrorKind::Auth), "{err}");
}
