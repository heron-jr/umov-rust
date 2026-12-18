//! Comportamento HTTP da v1 contra um servidor falso (wiremock): nada aqui toca a API real.

use std::time::Duration;

use umov::prelude::*;
use umov::v1::types::{CustomFieldValues, ServiceLocalCreate};
use umov::{ApiErrorKind, PageSize};
use wiremock::matchers::{body_string_contains, header, method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const KEY: &str = "CHAVE-SECRETA";

fn client(server: &MockServer) -> UmovClient {
    UmovClient::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .requests_per_second(1000.0)
        .retry_base(Duration::from_millis(1))
        .build()
        .unwrap()
}

fn xml(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_string(body)
}

fn list_xml(ids: impl IntoIterator<Item = i64>) -> String {
    let entries: Vec<String> = ids.into_iter().map(|id| format!(r#"<entry id="{id}" link="/x/{id}.xml"/>"#)).collect();
    format!("<result><size>{}</size><entries>{}</entries></result>", entries.len(), entries.join(""))
}

fn agent_xml(id: i64) -> String {
    format!("<agent><id>{id}</id><name>Agente {id}</name><active>true</active></agent>")
}

/// Query string crua (sem decodificar) da primeira requisição recebida.
async fn raw_queries(server: &MockServer) -> Vec<String> {
    server.received_requests().await.unwrap().iter().map(|r: &Request| r.url.query().unwrap_or("").to_owned()).collect()
}

#[tokio::test]
async fn list_encoda_query_como_a_api_exige() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/{KEY}/schedule.xml")))
        .respond_with(xml(&list_xml([1, 2])))
        .mount(&server)
        .await;

    let filters = ScheduleFilters {
        situation: Some(50),
        initial_insert_date_time: Some(umov::jiff::civil::date(2026, 10, 14).at(0, 0, 0, 0)),
        ..Default::default()
    };
    let page = client(&server).schedules().list_page(&filters, 2).await.unwrap();

    assert_eq!(page.entries.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1, 2]);
    // Espaço → %20 e ':' → %3A (nunca '+'), e a página vai em paging.page.
    assert_eq!(
        raw_queries(&server).await,
        vec!["situation=50&initialInsertDateTime=2026-10-14%2000%3A00%3A00&paging.page=2"]
    );
}

#[tokio::test]
async fn get_por_alt_id_e_detalhe_tipado() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/{KEY}/agent/alternativeIdentifier/TEC%20042.xml")))
        .respond_with(xml(&agent_xml(7)))
        .mount(&server)
        .await;

    let agent = client(&server).agents().get("TEC 042").await.unwrap();
    assert_eq!((agent.id, agent.name.as_str(), agent.active), (7, "Agente 7", Some(true)));
}

#[tokio::test]
async fn create_envia_xml_em_data_form_encoded() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/{KEY}/serviceLocal.xml")))
        .and(header("content-type", "application/x-www-form-urlencoded"))
        .and(body_string_contains("data=%3CserviceLocal%3E%3Cdescription%3ELoja%209%3C%2Fdescription%3E"))
        .respond_with(xml("<result><resourceName>serviceLocal</resourceName><resourceId>99</resourceId></result>"))
        .expect(1)
        .mount(&server)
        .await;

    let id = client(&server).service_locals().create(&ServiceLocalCreate::new("Loja 9")).await.unwrap();
    assert_eq!(id, 99);
}

#[tokio::test]
async fn erro_404_e_tipado_e_nao_vaza_a_api_key() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404).set_body_string("<result><errors>notFound</errors></result>"))
        .mount(&server)
        .await;

    let err = client(&server).agents().get(999).await.unwrap_err();
    assert!(err.is_not_found());
    let api = err.as_api().unwrap();
    assert_eq!(api.api_errors.as_deref(), Some("notFound"));
    assert!(!err.to_string().contains(KEY), "a apiKey vazou: {err}");
    assert!(api.url.contains("/***/agent/999.xml"));
}

#[tokio::test]
async fn retenta_429_respeitando_retry_after() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "0.01"))
        .up_to_n_times(2)
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("GET")).respond_with(xml(&list_xml([1]))).mount(&server).await;

    let page = client(&server).agents().list(&AgentFilters::default()).await.unwrap();
    assert_eq!(page.entries.len(), 1);
    assert_eq!(server.received_requests().await.unwrap().len(), 3);
}

#[tokio::test]
async fn post_nunca_e_retentado_em_504_mas_get_e() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(504)).mount(&server).await;
    Mock::given(method("GET")).respond_with(ResponseTemplate::new(504)).mount(&server).await;
    let umov = client(&server);

    let err = umov.agent_types().create(&SimpleEntityCreate::new("x")).await.unwrap_err();
    assert_eq!(err.kind(), Some(ApiErrorKind::Timeout));
    assert_eq!(server.received_requests().await.unwrap().len(), 1, "POST não pode ser repetido");

    server.reset().await;
    Mock::given(method("GET")).respond_with(ResponseTemplate::new(504)).mount(&server).await;
    let err = umov.agent_types().get(1).await.unwrap_err();
    assert_eq!(err.kind(), Some(ApiErrorKind::Timeout));
    assert_eq!(server.received_requests().await.unwrap().len(), 4, "1 tentativa + 3 retries");
}

#[tokio::test]
async fn stream_pagina_ate_a_ultima_e_hidrata_em_ordem() {
    let server = MockServer::start().await;
    let base = format!("/{KEY}/agent.xml");
    Mock::given(method("GET"))
        .and(path(&base))
        .and(query_param("paging.page", "1"))
        .respond_with(xml(&list_xml(1..=25)))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(&base))
        .and(query_param("paging.page", "2"))
        .respond_with(xml(&list_xml(26..=28)))
        .mount(&server)
        .await;
    for id in 1..=28 {
        Mock::given(method("GET"))
            .and(path(format!("/{KEY}/agent/{id}.xml")))
            .respond_with(xml(&agent_xml(id)))
            .mount(&server)
            .await;
    }
    let umov = client(&server);

    let ids: Vec<i64> = umov.agents().stream(AgentFilters::default()).map_ok(|s| s.id).try_collect().await.unwrap();
    assert_eq!(ids, (1..=28).collect::<Vec<_>>());

    let agents: Vec<_> = umov.agents().stream_hydrated(AgentFilters::default()).try_collect().await.unwrap();
    assert_eq!(agents.iter().map(|a| a.id).collect::<Vec<_>>(), (1..=28).collect::<Vec<_>>());
}

#[tokio::test]
async fn page_size_configurado_evita_requisicao_extra() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(query_param("paging.page", "1"))
        .respond_with(xml(&list_xml(1..=25)))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(query_param("paging.page", "2"))
        .respond_with(xml(&list_xml([])))
        .expect(0)
        .mount(&server)
        .await;

    let umov = UmovClient::builder().api_key(KEY).base_url(server.uri()).page_size(PageSize::P50).build().unwrap();
    let n = umov.agents().stream(AgentFilters::default()).try_collect::<Vec<_>>().await.unwrap().len();
    assert_eq!(n, 25, "25 < 50 ⇒ última página, sem pedir a página 2");
}

#[tokio::test]
async fn cancelar_tarefa_envia_situacao_70_por_alt_id() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/{KEY}/schedule/alternativeIdentifier/OS-1.xml")))
        .and(body_string_contains("%3Csituation%3E%3Cid%3E70%3C%2Fid%3E%3C%2Fsituation%3E"))
        .respond_with(xml("<result><resourceAlternativeId>OS-1</resourceAlternativeId></result>"))
        .expect(1)
        .mount(&server)
        .await;
    client(&server).schedules().cancel("OS-1").await.unwrap();
}

#[tokio::test]
async fn custom_fields_grava_em_lote_no_path_do_registro() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/{KEY}/batch/agent/alternativeIdentifier/TEC-1/customFields.xml")))
        .and(body_string_contains("%3Cregioes%3E0%7C1%3C%2Fregioes%3E"))
        .respond_with(xml("<result><resourceId>1</resourceId></result>"))
        .expect(1)
        .mount(&server)
        .await;
    client(&server)
        .custom_fields(umov::v1::resources::CustomFieldOwner::Agent, "TEC-1")
        .set_values(&CustomFieldValues::new().with("regioes", ["0", "1"]))
        .await
        .unwrap();
}

#[tokio::test]
async fn custom_field_avulso_vai_no_path_do_campo() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/{KEY}/agent/7/customField/alternativeIdentifier/regioes.xml")))
        .and(body_string_contains("data=%3CcustomField%3E%3Cvalue%3E0%7C1%3C%2Fvalue%3E%3C%2FcustomField%3E"))
        .respond_with(xml("<result><resourceId>1</resourceId></result>"))
        .expect(1)
        .mount(&server)
        .await;
    client(&server)
        .custom_fields(umov::v1::resources::CustomFieldOwner::Agent, 7)
        .set_value("regioes", ["0", "1"])
        .await
        .unwrap();
}

#[tokio::test]
async fn section_sub_group_avulso_cria_e_atualiza_pelo_par() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/{KEY}/sectionSubGroup.xml")))
        .and(body_string_contains("data=%3CsectionSubGroup%3E%3CsubGroup%3E%3Cid%3E1%3C%2Fid%3E"))
        .respond_with(xml("<result><resourceId>55</resourceId></result>"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/{KEY}/sectionSubGroup/SG%201/SEC-1.xml")))
        .respond_with(xml("<result><resourceAlternativeId>x</resourceAlternativeId></result>"))
        .expect(1)
        .mount(&server)
        .await;
    let links = client(&server).section_sub_groups();
    assert_eq!(links.create(&SectionSubGroupCreate::new(1, "SEC-1")).await.unwrap(), 55);
    let update = SectionSubGroupUpdate { section: Some(RelationRef::alt("SEC-2")), ..Default::default() };
    links.update_by_pair("SG 1", "SEC-1", &update).await.unwrap();
}

#[tokio::test]
async fn batch_acima_do_limite_falha_antes_de_chamar_a_api() {
    let server = MockServer::start().await;
    let items: Vec<_> = (0..101).map(|i| ServiceLocalCreate::new(format!("L{i}"))).collect();
    let err = client(&server).service_locals().upsert_batch(&items).await.unwrap_err();
    assert!(matches!(err, Error::InvalidInput(_)));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn batch_chunked_divide_em_lotes() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/{KEY}/batch/serviceLocals.xml")))
        .respond_with(xml(&list_xml([1])))
        .expect(2)
        .mount(&server)
        .await;
    let items: Vec<_> = (0..101).map(|i| ServiceLocalCreate::new(format!("L{i}"))).collect();
    let stubs = client(&server).service_locals().upsert_batch_chunked(&items).await.unwrap();
    assert_eq!(stubs.len(), 2);
}

#[tokio::test]
async fn sem_api_key_os_recursos_v1_dao_erro_de_configuracao() {
    let umov = UmovClient::builder().v2(2, "app-key").build().unwrap();
    let err = umov.agents().list(&AgentFilters::default()).await.unwrap_err();
    assert!(matches!(err, Error::Config(_)));
    assert!(UmovClient::builder().build().is_err(), "sem nenhuma credencial o builder falha");
}

#[tokio::test]
async fn token_por_credenciais() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token.xml"))
        .and(body_string_contains("data=%3CapiToken%3E%3Clogin%3Eana%3C%2Flogin%3E"))
        .respond_with(xml("<result><message> TOKEN-NOVO </message></result>"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/TOKEN-NOVO/agent.xml"))
        .respond_with(xml(&list_xml([5])))
        .mount(&server)
        .await;

    let creds = umov::v1::Credentials::new("ana", "senha", "ambiente");
    let umov = UmovClient::builder().base_url(server.uri()).build_with_credentials(&creds).await.unwrap();
    assert_eq!(umov.agents().list(&AgentFilters::default()).await.unwrap().entries[0].id, 5);
}

#[tokio::test]
async fn alt_id_de_ponto_nao_muda_a_rota_na_v1() {
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::any()).respond_with(xml("<result/>")).expect(0).mount(&server).await;

    // Sem a checagem, `schedule/..` sumiria do caminho e o DELETE iria para outra rota.
    let err = client(&server).schedule_items().delete_by_pair("..", "ITEM").await.unwrap_err();
    assert!(matches!(err, umov::Error::InvalidInput(_)), "{err}");
}

#[test]
fn senha_do_agente_nao_aparece_no_debug_na_v1() {
    let novo = umov::v1::types::AgentCreate::new("Ana", "ana", "s3nh@-v1", 7);
    assert!(!format!("{novo:?}").contains("s3nh@-v1"));
    assert_eq!(novo.password.expose(), "s3nh@-v1");
}

#[tokio::test]
async fn set_value_recusa_registro_por_alt_id() {
    // Validado na API real: `{dono}/alternativeIdentifier/{alt}/customField/{campo}.xml` não existe (404).
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::any()).respond_with(xml("<result/>")).expect(0).mount(&server).await;

    let campos = client(&server).custom_fields(umov::v1::resources::CustomFieldOwner::ServiceLocal, "LOJA-1");
    let err = campos.set_value("regiao", "sul").await.unwrap_err();
    assert!(matches!(err, umov::Error::InvalidInput(_)), "{err}");
}
