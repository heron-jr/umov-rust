//! Conformidade da cobertura da API v1.
//!
//! `tests/fixtures/v1_operations.json` é a lista curada das operações documentadas da v1
//! (extraída de `docs/reference/api-map.json`, sem duplicatas, exemplos e filtros de query).
//! Este teste chama TODOS os métodos públicos v1 de todos os acessores do [`UmovClient`] contra
//! um servidor falso, registra `(MÉTODO, rota)` de cada requisição e confere nos dois sentidos:
//!
//! 1. toda operação curada é alcançável por algum método do SDK;
//! 2. toda requisição que o SDK faz é uma operação curada (ou está na lista explícita
//!    [`EXTRAS_PERMITIDOS`], com o motivo).
//!
//! Ids e altIds usados nas chamadas são valores "sentinela" (ver [`is_placeholder`]) que viram
//! `{}` na rota registrada, sem risco de colidir com segmentos literais.
//!
//! `EntityRef` aceita altId em qualquer recurso (convenção geral da API). Aqui a forma altId só é
//! exercitada onde a página da doc a documenta; nos demais recursos o teste usa o id interno.

use std::collections::BTreeSet;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use umov::prelude::*;
use umov::v1::Resource;
use umov::v1::resources::{CustomFieldOwner, LinkResource, MessageSend, PushNotificationSend, SmsSend, SmsTarget};
use wiremock::matchers::{any, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "CHAVE-COBERTURA";
/// Ids sentinela: 4240..=4249.
const ID: i64 = 4242;
const ID2: i64 = 4243;
/// AltIds e nomes sentinela: começam com `ZZ`.
const ALT: &str = "ZZ-ALT-1";
const ALT2: &str = "ZZ-ALT-2";
const OWNER: &str = "ZZowner";

/// Requisições que o SDK faz mas que a doc não lista na página do recurso — com o motivo.
const EXTRAS_PERMITIDOS: &[(&str, &str)] = &[
    // A página de agentActivity só documenta a listagem e o batch, mas as respostas da própria
    // API trazem `link="/agentActivity/{id}.xml"` em cada entrada: o detalhe existe.
    ("GET", "agentActivity/{}.xml"),
    // Idem para serviceLocalActivity (a resposta do batch traz `id` + `link` de cada vínculo).
    ("GET", "serviceLocalActivity/{}.xml"),
];

/// Operações curadas que o SDK deliberadamente NÃO expõe — com o motivo. Hoje: nenhuma.
const NAO_EXPOSTAS: &[(&str, &str)] = &[];

fn is_placeholder(segment: &str) -> bool {
    segment.starts_with("ZZ") || matches!(segment.parse::<i64>(), Ok(4240..=4249))
}

/// `/{KEY}/agent/4242.xml` → `agent/{}.xml`; `/token.xml` → `token.xml`.
fn normalize(raw: &str) -> String {
    let p = raw.trim_start_matches('/');
    let p = p.strip_prefix(&format!("{KEY}/")).unwrap_or(p);
    let segments: Vec<&str> = p.split('/').collect();
    let last = segments.len() - 1;
    segments
        .iter()
        .enumerate()
        .map(|(i, seg)| {
            let (stem, ext) = match seg.strip_suffix(".xml") {
                Some(stem) if i == last => (stem, ".xml"),
                _ => (*seg, ""),
            };
            if is_placeholder(stem) { format!("{{}}{ext}") } else { (*seg).to_owned() }
        })
        .collect::<Vec<_>>()
        .join("/")
}

type Op = (String, String);

fn curated() -> BTreeSet<Op> {
    #[derive(serde::Deserialize)]
    struct Entry {
        method: String,
        path: String,
        #[allow(dead_code)]
        doc: String,
    }
    let raw = include_str!("fixtures/v1_operations.json");
    let entries: Vec<Entry> = serde_json::from_str(raw).expect("fixture v1_operations.json inválida");
    let set: BTreeSet<Op> = entries.into_iter().map(|e| (e.method, e.path)).collect();
    assert!(set.len() > 100, "fixture suspeita: só {} operações", set.len());
    set
}

fn client(server: &MockServer) -> UmovClient {
    UmovClient::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .requests_per_second(1000.0)
        .max_retries(0)
        .retry_base(Duration::from_millis(1))
        .build()
        .unwrap()
}

fn xml(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_string(body)
}

/// Lista, paginação, `exists` e detalhe por id (e por altId, quando a doc documenta).
async fn read<D, C, U, F>(r: &Resource<D, C, U, F>, alt: bool)
where
    D: DeserializeOwned + Send + 'static,
    C: 'static,
    U: 'static,
    F: Serialize + Default + Send + Sync + 'static,
{
    let _ = r.list(&F::default()).await;
    let _ = r.list_page(&F::default(), 2).await;
    let _ = r.exists(&F::default()).await;
    let _ = r.get(ID).await;
    if alt {
        let _ = r.get(ALT).await;
    }
}

/// `create` e `update` por id (e por altId, quando a doc documenta).
async fn write<D, C: Serialize, U: Serialize, F>(r: &Resource<D, C, U, F>, create: &C, update: &U, alt: bool) {
    let _ = r.create(create).await;
    let _ = r.update(ID, update).await;
    if alt {
        let _ = r.update(ALT, update).await;
    }
}

async fn link<C: Serialize>(r: &LinkResource<C>, item: C) {
    let _ = r.list(&LinkFilters::default()).await;
    let _ = r.list_page(&LinkFilters::default(), 2).await;
    let _ = r.get(ID).await;
    let items = [item];
    let _ = r.upsert_batch(&items).await;
    let _ = r.upsert_batch_chunked(&items).await;
}

async fn exercise_everything(umov: &UmovClient, server: &MockServer) {
    let simple = SimpleEntityCreate::new("x");
    let simple_up = SimpleEntityUpdate::default();
    let date = umov::jiff::civil::date(2026, 12, 18);

    // ---------- Pessoas ----------
    let agents = umov.agents();
    read(&agents, true).await;
    write(&agents, &AgentCreate::new("Ana", "ana", "senha", ALT), &AgentUpdate::default(), true).await;

    read(&umov.agent_types(), true).await;
    write(&umov.agent_types(), &simple, &simple_up, false).await;

    let teams = umov.teams();
    read(&teams, false).await;
    write(&teams, &TeamCreate::new("Equipe", ID), &TeamUpdate::default(), false).await;
    let _ = teams.add_member(ID, ID2, Some(true)).await;
    let _ = teams.get_member(ID, ID2).await;
    let _ = teams.remove_member(ID, ID2).await;

    read(&umov.team_types(), false).await;
    write(&umov.team_types(), &simple, &simple_up, false).await;

    // ---------- Formulários ----------
    read(&umov.activities(), true).await;
    read(&umov.sections(), true).await;
    read(&umov.section_fields(), true).await;
    read(&umov.math_expressions(), false).await;
    read(&umov.logical_expressions(), false).await;

    // ---------- Itens ----------
    let items = umov.items();
    read(&items, true).await;
    let item = ItemCreate::new("Item", ALT);
    write(&items, &item, &ItemUpdate::default(), true).await;
    let _ = items.upsert_batch(std::slice::from_ref(&item)).await;
    let _ = items.upsert_batch_chunked(std::slice::from_ref(&item)).await;

    read(&umov.groups(), true).await;
    write(&umov.groups(), &simple, &simple_up, false).await;
    read(&umov.sub_groups(), true).await;
    write(&umov.sub_groups(), &SubGroupCreate::new("Sub"), &SubGroupUpdate::default(), false).await;
    read(&umov.item_categories(), true).await;
    write(&umov.item_categories(), &simple, &simple_up, false).await;
    read(&umov.additional_info_items(), false).await;
    write(
        &umov.additional_info_items(),
        &AdditionalInfoItemCreate::new("Destaque"),
        &AdditionalInfoItemUpdate::default(),
        false,
    )
    .await;
    read(&umov.section_items(), false).await;
    write(&umov.section_items(), &SectionItemCreate::new(ID, ID2), &SectionItemUpdate::default(), false).await;

    // ---------- Locais ----------
    let locals = umov.service_locals();
    read(&locals, true).await;
    let local = ServiceLocalCreate::new("Loja");
    write(&locals, &local, &ServiceLocalUpdate::default(), true).await;
    let _ = locals.upsert_batch(std::slice::from_ref(&local)).await;
    let _ = locals.upsert_batch_chunked(std::slice::from_ref(&local)).await;
    for r in [umov.service_local_types(), umov.service_local_classifications(), umov.local_3_dimensions()] {
        read(&r, true).await;
        write(&r, &simple, &simple_up, true).await;
    }

    // ---------- Tarefas e execução ----------
    let schedules = umov.schedules();
    read(&schedules, true).await;
    let schedule = ScheduleCreate::new(ALT, ALT2, date, "08:00");
    write(&schedules, &schedule, &ScheduleUpdate::default(), true).await;
    let _ = schedules.cancel(ID).await;
    let _ = schedules.cancel(ALT).await;
    let _ = schedules.upsert_batch(std::slice::from_ref(&schedule)).await;
    let _ = schedules.upsert_batch_chunked(std::slice::from_ref(&schedule)).await;
    let origin = RoutingOrigin::Agent { agent: RelationRef::alt(ALT), transport_mode: None };
    let _ = schedules.route(&ScheduleRoutingRequest::new(origin, vec![RelationRef::id(ID).into()])).await;

    let histories = umov.activity_histories();
    read(&histories, false).await;
    let _ = histories.hierarchical(ID).await;
    let _ = histories.item(ID).await;
    let history = umov::v1::resources::ActivityHistoryCreate::new(ALT);
    let _ = histories.create_for_schedule(ID, &history).await;
    let _ = histories.create_for_schedule(ALT, &history).await;
    let _ = histories.set_approval(ID, ApprovalStatus::Approved).await;
    let export = ExportStatusUpdate { execution_export_status: "true".into(), export_file_name: None };
    let _ = histories.set_export_status(ID, &export).await;

    read(&umov.geo_coordinates(), false).await;

    let auditing = umov.auditing();
    read(&auditing, false).await;
    read(&auditing.values(), false).await;
    let _ = auditing.hierarchical(ID, &["IMEI"]).await;

    // ---------- Rotas ----------
    read(&umov.itineraries(), true).await;
    write(&umov.itineraries(), &ItineraryCreate::new("Rota"), &ItineraryUpdate::default(), true).await;

    // ---------- Vínculos ----------
    link(&umov.agent_activities(), AgentActivityCreate::new(ALT, ALT2)).await;

    let schedule_items = umov.schedule_items();
    link(&schedule_items, ScheduleItemCreate::new(ALT, ALT2)).await;
    let _ = schedule_items.delete(ID).await;
    let _ = schedule_items.delete_by_pair(ALT, ALT2).await;

    let section_sub_groups = umov.section_sub_groups();
    link(&section_sub_groups, SectionSubGroupCreate::new(ALT, ALT2)).await;
    let _ = section_sub_groups.create(&SectionSubGroupCreate::new(ID, ID2)).await;
    let _ = section_sub_groups.update_by_pair(ALT, ALT2, &SectionSubGroupUpdate::default()).await;
    let _ = section_sub_groups.delete_by_pair(ID, ID2).await;

    let local_activities = umov.service_local_activities();
    link(&local_activities, ServiceLocalActivityCreate::new(ALT, ALT2)).await;
    let _ = local_activities.delete(ID).await;

    let it_activities = umov.itinerary_activities();
    link(
        &it_activities,
        ItineraryActivityCreate { itinerary: ALT.into(), activity: ALT2.into(), comunication_type: None },
    )
    .await;
    let _ = it_activities.delete(ID).await;
    let _ = it_activities.delete_by_pair(ALT, ALT2).await;

    let it_agents = umov.itinerary_agents();
    link(&it_agents, ItineraryAgentCreate { itinerary: ALT.into(), agent: ALT2.into() }).await;
    let _ = it_agents.delete(ID).await;
    let _ = it_agents.delete_by_pair(ALT, ALT2).await;

    let it_locals = umov.itinerary_service_locals();
    link(
        &it_locals,
        ItineraryServiceLocalCreate { itinerary: ALT.into(), service_local: ALT2.into(), treatment_order: 1 },
    )
    .await;
    let _ = it_locals.delete(ID).await;
    let _ = it_locals.delete_by_pair(ALT, ALT2).await;

    // ---------- Customizáveis ----------
    let owner = || CustomFieldOwner::Other(OWNER.into());
    let fields = umov.custom_fields(owner(), ID);
    read(&fields, true).await;
    let values = CustomFieldValues::new().with("regiao", "sul");
    let _ = fields.set_values(&values).await;
    let _ = umov.custom_fields(owner(), ALT).set_values(&values).await;
    let _ = fields.set_value(ID2, "sul").await;
    let _ = fields.set_value(ALT2, ["a", "b"]).await;

    let entities = umov.custom_entities();
    read(&entities, false).await;
    let entry = CustomEntityEntryCreate::new("Entrada", CustomFieldValues::new().with("campo", "v"));
    let by_id = entities.entries(ID);
    let by_alt = entities.entries(ALT);
    let _ = by_id.list(&SimpleEntityFilters::default()).await;
    let _ = by_id.list_page(&SimpleEntityFilters::default(), 2).await;
    let _ = by_id.get(ID2).await;
    let _ = by_alt.get(ALT2).await;
    let _ = by_id.create(&entry).await;
    let _ = by_alt.create(&entry).await;
    let _ = by_id.update(ID2, &CustomEntityEntryUpdate::default()).await;
    let _ = by_id.update(ALT2, &CustomEntityEntryUpdate::default()).await;
    let _ = by_id.upsert_batch(std::slice::from_ref(&entry)).await; // InvalidInput, sem requisição
    let _ = by_alt.upsert_batch(std::slice::from_ref(&entry)).await;
    let _ = by_alt.upsert_batch_chunked(std::slice::from_ref(&entry)).await;

    // Mix: a descoberta precisa de respostas de verdade para chegar às entries.
    mount_mix(server).await;
    let mix = umov.mix();
    for entries in [mix.types().await, mix.mixes().await, mix.items().await] {
        let _ = entries.expect("descoberta do Mix").list(&SimpleEntityFilters::default()).await;
    }
    let _ = mix.items_of_mix(ID).await;

    // ---------- Mensageria ----------
    let _ = umov.messages().send(&MessageSend::new(vec![ALT.into()], "olá")).await;
    let push = PushNotificationSend { message: "olá".into(), agents: vec![ALT.into()] };
    let _ = umov.push_notifications().send(&push).await;
    let sms = SmsSend { to: SmsTarget::AgentAltId(ALT.into()), message: "olá".into(), send_download_link: false };
    let _ = umov.sms().send(&sms).await;

    // ---------- Arquivos ----------
    let _ = umov.import_files().schedule(&["ZZ.csv"]).await;
    let layouts = umov.import_layouts();
    let _ = layouts.list(&SimpleEntityFilters::default()).await;
    let _ = layouts.get(ID).await;
    let _ = layouts.by_entity(OWNER).await;
    read(&umov.export_layouts(), false).await;

    // ---------- Token (fora do path da apiKey) ----------
    let creds = umov::v1::Credentials::new("ana", "senha", "ambiente");
    let _ = UmovClient::builder().base_url(server.uri()).build_with_credentials(&creds).await;
}

/// Três custom entities com `structuralFunction=mix` (sem altId, para as entries irem por id).
async fn mount_mix(server: &MockServer) {
    let list = r#"<result><size>3</size><entries><entry id="4244" link=""/><entry id="4245" link=""/><entry id="4246" link=""/></entries></result>"#;
    Mock::given(method("GET"))
        .and(path(format!("/{KEY}/customEntity.xml")))
        .and(query_param("structuralFunction", "mix"))
        .respond_with(xml(list))
        .with_priority(1)
        .mount(server)
        .await;
    for (id, description) in [(4244, "Tipo de Mix"), (4245, "Mix"), (4246, "Itens do Mix")] {
        Mock::given(method("GET"))
            .and(path(format!("/{KEY}/customEntity/{id}.xml")))
            .respond_with(xml(&format!(
                "<customEntity><id>{id}</id><description>{description}</description></customEntity>"
            )))
            .with_priority(1)
            .mount(server)
            .await;
    }
}

#[tokio::test]
async fn toda_operacao_documentada_da_v1_e_alcancavel_e_nada_alem_disso() {
    let server = MockServer::start().await;
    // Serve tanto listas quanto escritas; detalhes falham no parse — só as requisições importam.
    let catch_all =
        "<result><resourceName>x</resourceName><resourceId>4242</resourceId><size>0</size><entries/></result>";
    Mock::given(any()).respond_with(xml(catch_all)).with_priority(10).mount(&server).await;

    exercise_everything(&client(&server), &server).await;

    let requests = server.received_requests().await.expect("gravação de requisições ligada");
    let made: BTreeSet<Op> = requests.iter().map(|r| (r.method.to_string(), normalize(r.url.path()))).collect();
    let curated = curated();
    let extras: BTreeSet<Op> = EXTRAS_PERMITIDOS.iter().map(|(m, p)| ((*m).to_owned(), (*p).to_owned())).collect();
    let skipped: BTreeSet<Op> = NAO_EXPOSTAS.iter().map(|(m, p)| ((*m).to_owned(), (*p).to_owned())).collect();

    let fmt = |ops: Vec<&Op>| ops.iter().map(|(m, p)| format!("  {m} {p}")).collect::<Vec<_>>().join("\n");
    let missing: Vec<&Op> = curated.iter().filter(|op| !made.contains(*op) && !skipped.contains(*op)).collect();
    let extra: Vec<&Op> = made.iter().filter(|op| !curated.contains(*op) && !extras.contains(*op)).collect();
    let stale: Vec<&Op> = extras.iter().filter(|op| !made.contains(*op) || curated.contains(*op)).collect();

    assert!(
        missing.is_empty() && extra.is_empty() && stale.is_empty(),
        "cobertura v1 divergente da doc\n\
         operações documentadas que o SDK não alcança ({}):\n{}\n\
         requisições do SDK fora da doc ({}):\n{}\n\
         itens de EXTRAS_PERMITIDOS obsoletos ({}):\n{}",
        missing.len(),
        fmt(missing.clone()),
        extra.len(),
        fmt(extra.clone()),
        stale.len(),
        fmt(stale.clone()),
    );
}

#[test]
fn normalizacao_das_rotas() {
    assert_eq!(normalize(&format!("/{KEY}/agent/4242.xml")), "agent/{}.xml");
    assert_eq!(
        normalize(&format!("/{KEY}/agent/alternativeIdentifier/ZZ-ALT-1.xml")),
        "agent/alternativeIdentifier/{}.xml"
    );
    assert_eq!(normalize(&format!("/{KEY}/ZZowner/4242/customField.xml")), "{}/{}/customField.xml");
    assert_eq!(normalize(&format!("/{KEY}/local3Dimension.xml")), "local3Dimension.xml");
    assert_eq!(normalize("/token.xml"), "token.xml");
}
