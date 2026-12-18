//! Comportamento HTTP da API 2.0 contra um servidor falso (wiremock).

use std::time::Duration;

use umov::v2::{V2Agent, V2AgentType, V2Task};
use umov::{ApiErrorKind, Error, UmovClient, UmovV2Client};
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const APP_KEY: &str = "APP-KEY-SECRETA";

fn v2(server: &MockServer) -> UmovV2Client {
    UmovClient::builder()
        .v2(2, APP_KEY)
        .v2_base_url(server.uri())
        .requests_per_second(1000.0)
        .retry_base(Duration::from_millis(1))
        .build()
        .unwrap()
        .v2()
        .unwrap()
        .clone()
}

fn ok_envelope(id: i64) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_string(format!(r#"{{"code":200,"id":{id},"operationMessages":[]}}"#))
}

#[tokio::test]
async fn envia_headers_e_corpo_json_sem_campos_none() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/agentType"))
        .and(header("AppId", "2"))
        .and(header("AppKey", APP_KEY))
        .and(header("content-type", "application/json"))
        .and(body_json(serde_json::json!({ "description": "Técnico", "alternativeIdentifier": "TEC" })))
        .respond_with(ok_envelope(10))
        .expect(1)
        .mount(&server)
        .await;

    let body = V2AgentType {
        description: Some("Técnico".into()),
        alternative_identifier: Some("TEC".into()),
        ..Default::default()
    };
    let res = v2(&server).agent_types().create(&body).await.unwrap();
    assert_eq!((res.code, res.id), (200, Some(10)));
}

#[tokio::test]
async fn patch_por_alt_id_e_vinculo_sem_corpo_manda_objeto_vazio() {
    let server = MockServer::start().await;
    Mock::given(method("PATCH"))
        .and(path("/agents/alt-id/TEC%201"))
        .respond_with(ok_envelope(1))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/agents/alt-id/TEC-1/activity/alt-id/VISTORIA"))
        .and(body_json(serde_json::json!({})))
        .respond_with(ok_envelope(2))
        .expect(1)
        .mount(&server)
        .await;
    let client = v2(&server);

    client.agents().patch("TEC 1", &V2Agent { active: Some(false), ..Default::default() }).await.unwrap();
    client.agents().activities().add("TEC-1", "VISTORIA").await.unwrap();
}

#[tokio::test]
async fn vinculo_com_refs_de_tipos_diferentes_falha_sem_chamar_a_api() {
    let server = MockServer::start().await;
    let err = v2(&server).agents().activities().add(1, "VISTORIA").await.unwrap_err();
    assert!(matches!(err, Error::InvalidInput(_)), "{err}");
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn http_200_com_code_400_no_envelope_vira_erro_de_validacao() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"code":400,"operationMessages":[{"key":"field_required:description","value":"Descrição obrigatória"}]}"#,
        ))
        .mount(&server)
        .await;

    let err = v2(&server).agent_types().create(&V2AgentType::default()).await.unwrap_err();
    let api = err.as_api().unwrap();
    assert_eq!(api.kind(), ApiErrorKind::Validation);
    assert!(api.has_key("field_required"));
    assert_eq!(api.messages[0].value, "Descrição obrigatória");
}

#[tokio::test]
async fn erro_401_e_tipado_e_redige_a_app_key() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(401).set_body_string(format!("chave {APP_KEY} inválida")))
        .mount(&server)
        .await;

    let err = v2(&server).agent_types().create(&V2AgentType::default()).await.unwrap_err();
    assert_eq!(err.kind(), Some(ApiErrorKind::Auth));
    assert!(!err.as_api().unwrap().response_body.contains(APP_KEY));
    assert!(err.to_string().contains("AppId/AppKey inválidos"));
}

#[tokio::test]
async fn post_nao_e_retentado_em_504_mas_patch_e() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(504)).mount(&server).await;
    Mock::given(method("PATCH")).respond_with(ResponseTemplate::new(504)).mount(&server).await;
    let client = v2(&server);

    client.agent_types().create(&V2AgentType::default()).await.unwrap_err();
    assert_eq!(server.received_requests().await.unwrap().len(), 1);

    client.agent_types().patch(1, &V2AgentType::default()).await.unwrap_err();
    assert_eq!(server.received_requests().await.unwrap().len(), 1 + 4);
}

#[tokio::test]
async fn upsert_de_tarefa_e_put_na_colecao_com_o_alt_id_no_corpo() {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path("/tasks"))
        .and(body_json(serde_json::json!({ "alternativeIdentifier": "OS-1", "priority": 2 })))
        .respond_with(ok_envelope(7))
        .expect(1)
        .mount(&server)
        .await;

    let body = V2Task { alternative_identifier: Some("OS-1".into()), priority: Some(2), ..Default::default() };
    let res = v2(&server).tasks().upsert(&body).await.unwrap();
    assert_eq!(res.id, Some(7));
}

#[tokio::test]
async fn delete_vai_sem_corpo() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/agentType/alt-id/TEC"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    let res = v2(&server).agent_types().remove("TEC").await.unwrap();
    assert_eq!(res.code, 200);
    let req = &server.received_requests().await.unwrap()[0];
    assert!(req.body.is_empty());
}

#[test]
fn cliente_v2_exige_credenciais() {
    assert!(matches!(UmovV2Client::new(2, ""), Err(Error::Config(_))));
    let only_v1 = UmovClient::new("k").unwrap();
    assert!(matches!(only_v1.v2(), Err(Error::Config(_))));
}

#[tokio::test]
async fn nao_segue_redirect_para_outro_host_e_nao_vaza_a_app_key() {
    let api = MockServer::start().await;
    let intruso = MockServer::start().await; // outra porta = outro host para o reqwest
    Mock::given(method("PATCH"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", format!("{}/roubar", intruso.uri())))
        .expect(1)
        .mount(&api)
        .await;
    Mock::given(wiremock::matchers::any()).respond_with(ok_envelope(1)).expect(0).mount(&intruso).await;

    let err = v2(&api).agents().patch("AG", &V2Agent::default()).await.unwrap_err();
    assert_eq!(err.as_api().map(|e| e.status), Some(307), "o 3xx vira erro em vez de ser seguido: {err}");
    // `expect(0)` no intruso: o drop do MockServer falha o teste se algo chegou lá.
}

#[tokio::test]
async fn alt_id_de_ponto_nao_muda_a_rota() {
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::any()).respond_with(ok_envelope(1)).expect(0).mount(&server).await;

    for alt in ["..", "."] {
        let err = v2(&server).agents().patch(alt, &V2Agent::default()).await.unwrap_err();
        assert!(matches!(err, Error::InvalidInput(_)), "{alt}: {err}");
    }
}

#[test]
fn senha_do_agente_nao_aparece_no_debug() {
    let agente = V2Agent { password: Some("s3nh@-v2".into()), ..Default::default() };
    assert!(!format!("{agente:?}").contains("s3nh@-v2"));
    assert_eq!(serde_json::to_value(&agente).unwrap()["password"], "s3nh@-v2");
}
