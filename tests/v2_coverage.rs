//! Conformidade da API 2.0: o SDK cobre TODAS as operações da especificação e só elas.
//!
//! Chama cada método público de cada recurso da v2 (por id e por altId quando aceita
//! [`EntityRef`]) contra um servidor falso, grava `(MÉTODO, caminho)` das requisições e compara
//! com `docs/reference/api-v2-openapi.json`. Se a spec ganhar uma rota, este teste falha até o
//! SDK ganhar o método correspondente.

use std::collections::BTreeSet;
use std::time::Duration;

use umov::v2::*;
use umov::{EntityRef, UmovClient, UmovV2Client};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

/// Ids numéricos usados nas chamadas — nenhum segmento literal da spec é numérico.
const IDS: [i64; 3] = [11, 12, 13];
/// AltIds usados nas chamadas — nenhum segmento literal da spec tem essa grafia.
const ALTS: [&str; 3] = ["A1", "A2", "A3"];
/// Outros segmentos livres: `{tipo}` das fórmulas, `{dayOfWeek}` e `{entityName}`.
const TIPO: &str = "TIPO1";
const DAY: &str = "MONDAY";
const ENTITY: &str = "TASK";

/// Operações da spec que o SDK NÃO chama de propósito, por serem apelidos (aliases) de outra
/// operação que ele chama: `(MÉTODO, rota-apelido, rota canônica)`.
///
/// Cada apelido tem na spec o mesmo método, os mesmos parâmetros e o mesmo corpo da rota
/// canônica — não há funcionalidade só dele. O teste confere que o apelido existe na spec, que o
/// SDK NÃO o chama e que a rota canônica É chamada; se a spec remover/alterar um apelido, o teste
/// avisa.
const ALIASES: &[(&str, &str, &str)] = &[
    // Prefixo `/api` (não marcado como deprecated): mesmas operações de política de senha e de
    // informação adicional de item sem o prefixo.
    ("POST", "/api/aditional-info-items", "/aditional-info-items"),
    ("PUT", "/api/aditional-info-items/{id}", "/aditional-info-items/{id}"),
    ("POST", "/api/password-policies", "/password-policies"),
    ("PUT", "/api/password-policies/{id}", "/password-policies/{id}"),
    ("DELETE", "/api/password-policies/{id}", "/password-policies/{id}"),
    // `/task` no singular — `deprecated: true` na spec; o SDK usa `/tasks`.
    ("POST", "/task", "/tasks"),
    ("PATCH", "/task/alt-id/{alternativeIdentifier}", "/tasks/alt-id/{alternativeIdentifier}"),
    ("PUT", "/task/alt-id/{taskAltId}", "/tasks/alt-id/{taskAltId}"),
    (
        "POST",
        "/task/alt-id/{taskAltId}/activity/alt-id/{activityAltId}",
        "/tasks/alt-id/{taskAltId}/activity/alt-id/{activityAltId}",
    ),
    (
        "PATCH",
        "/task/alt-id/{taskAltId}/activity/alt-id/{activityAltId}",
        "/tasks/alt-id/{taskAltId}/activity/alt-id/{activityAltId}",
    ),
    (
        "DELETE",
        "/task/alt-id/{taskAltId}/activity/alt-id/{activityAltId}",
        "/tasks/alt-id/{taskAltId}/activity/alt-id/{activityAltId}",
    ),
    ("POST", "/task/alt-id/{taskAltId}/item/alt-id/{itemAltId}", "/tasks/alt-id/{taskAltId}/item/alt-id/{itemAltId}"),
    ("DELETE", "/task/alt-id/{taskAltId}/item/alt-id/{itemAltId}", "/tasks/alt-id/{taskAltId}/item/alt-id/{itemAltId}"),
    ("POST", "/task/history", "/tasks/history"),
    ("PATCH", "/task/prioritize", "/tasks/prioritize"),
    ("PATCH", "/task/{id}", "/tasks/{id}"),
    ("PUT", "/task/{taskId}", "/tasks/{taskId}"),
    ("POST", "/task/{taskId}/activity/{activityId}", "/tasks/{taskId}/activity/{activityId}"),
    ("PATCH", "/task/{taskId}/activity/{activityId}", "/tasks/{taskId}/activity/{activityId}"),
    ("DELETE", "/task/{taskId}/activity/{activityId}", "/tasks/{taskId}/activity/{activityId}"),
    ("POST", "/task/{taskId}/item/{itemId}", "/tasks/{taskId}/item/{itemId}"),
    ("DELETE", "/task/{taskId}/item/{itemId}", "/tasks/{taskId}/item/{itemId}"),
    // `/local` no singular — `deprecated: true` na spec; o SDK usa `/locals`.
    ("POST", "/local", "/locals"),
    ("PUT", "/local/alt-id/{alternativeIdentifier}", "/locals/alt-id/{alternativeIdentifier}"),
    ("PATCH", "/local/alt-id/{alternativeIdentifier}", "/locals/alt-id/{alternativeIdentifier}"),
    (
        "POST",
        "/local/alt-id/{localAltId}/activity/alt-id/{activityAltId}",
        "/locals/alt-id/{localAltId}/activity/alt-id/{activityAltId}",
    ),
    (
        "DELETE",
        "/local/alt-id/{localAltId}/activity/alt-id/{activityAltId}",
        "/locals/alt-id/{localAltId}/activity/alt-id/{activityAltId}",
    ),
    (
        "POST",
        "/local/alt-id/{localAltId}/item/alt-id/{itemAltId}",
        "/locals/alt-id/{localAltId}/item/alt-id/{itemAltId}",
    ),
    (
        "DELETE",
        "/local/alt-id/{localAltId}/item/alt-id/{itemAltId}",
        "/locals/alt-id/{localAltId}/item/alt-id/{itemAltId}",
    ),
    (
        "PATCH",
        "/local/alt-id/{localAltId}/item/alt-id/{itemAltId}/custom-field/alt-id/{customFieldAltId}",
        "/locals/alt-id/{localAltId}/item/alt-id/{itemAltId}/custom-field/alt-id/{customFieldAltId}",
    ),
    ("POST", "/local/alt-id/{localAltId}/tag/alt-id/{tagAltId}", "/locals/alt-id/{localAltId}/tag/alt-id/{tagAltId}"),
    ("PATCH", "/local/alt-id/{localAltId}/tag/alt-id/{tagAltId}", "/locals/alt-id/{localAltId}/tag/alt-id/{tagAltId}"),
    ("DELETE", "/local/alt-id/{localAltId}/tag/alt-id/{tagAltId}", "/locals/alt-id/{localAltId}/tag/alt-id/{tagAltId}"),
    ("PUT", "/local/{id}", "/locals/{id}"),
    ("PATCH", "/local/{id}", "/locals/{id}"),
    ("POST", "/local/{localId}/activity/{activityId}", "/locals/{localId}/activity/{activityId}"),
    ("DELETE", "/local/{localId}/activity/{activityId}", "/locals/{localId}/activity/{activityId}"),
    ("POST", "/local/{localId}/item/{itemId}", "/locals/{localId}/item/{itemId}"),
    ("DELETE", "/local/{localId}/item/{itemId}", "/locals/{localId}/item/{itemId}"),
    (
        "PATCH",
        "/local/{localId}/item/{itemId}/custom-field/{customFieldId}",
        "/locals/{localId}/item/{itemId}/custom-field/{customFieldId}",
    ),
    ("POST", "/local/{localId}/tag/{tagId}", "/locals/{localId}/tag/{tagId}"),
    ("PATCH", "/local/{localId}/tag/{tagId}", "/locals/{localId}/tag/{tagId}"),
    ("DELETE", "/local/{localId}/tag/{tagId}", "/locals/{localId}/tag/{tagId}"),
];

/// Pares de referência (id, id, id) e (altId, altId, altId).
fn ref_sets() -> [[EntityRef; 3]; 2] {
    [IDS.map(EntityRef::from), ALTS.map(EntityRef::from)]
}

fn is_placeholder(seg: &str) -> bool {
    seg.bytes().all(|b| b.is_ascii_digit()) || ALTS.contains(&seg) || [TIPO, DAY, ENTITY].contains(&seg)
}

fn normalize_hit(path: &str) -> String {
    path.split('/')
        .map(|seg| if !seg.is_empty() && is_placeholder(seg) { "{}" } else { seg })
        .collect::<Vec<_>>()
        .join("/")
}

fn normalize_spec(path: &str) -> String {
    path.split('/')
        .map(|seg| if seg.starts_with('{') && seg.ends_with('}') { "{}" } else { seg })
        .collect::<Vec<_>>()
        .join("/")
}

fn spec_operations() -> BTreeSet<(String, String)> {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/reference/api-v2-openapi.json"))
        .expect("spec da API 2.0");
    let spec: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let mut ops = BTreeSet::new();
    for (path, item) in spec["paths"].as_object().unwrap() {
        for method in item.as_object().unwrap().keys() {
            if ["get", "post", "put", "patch", "delete", "head", "options"].contains(&method.as_str()) {
                ops.insert((method.to_uppercase(), normalize_spec(path)));
            }
        }
    }
    ops
}

fn client(server: &MockServer) -> UmovV2Client {
    UmovClient::builder()
        .v2(2, "APP-KEY")
        .v2_base_url(server.uri())
        .requests_per_second(100_000.0)
        .retry_base(Duration::from_millis(1))
        .build()
        .unwrap()
        .v2()
        .unwrap()
        .clone()
}

/// Ignora o resultado: só as requisições gravadas importam.
macro_rules! call {
    ($e:expr) => {
        let _ = $e.await;
    };
}

/// Chama todos os métodos públicos da v2.
async fn call_everything(v2: &UmovV2Client) {
    let [id1, i2, i3] = IDS;

    for [a, b, c] in &ref_sets() {
        // ---------- Pessoas ----------
        let ag = v2.agents();
        call!(ag.put(a, &V2Agent::default()));
        call!(ag.patch(a, &V2Agent::default()));
        call!(ag.activities().add(a, b));
        call!(ag.activities().remove(a, b));

        let at = v2.agent_types();
        call!(at.put(a, &V2AgentType::default()));
        call!(at.patch(a, &V2AgentType::default()));
        call!(at.remove(a));

        let ab = v2.absences();
        call!(ab.put(a, &V2Absence::default()));
        call!(ab.patch(a, &V2Absence::default()));

        let wj = v2.work_journeys();
        call!(wj.patch(a, &V2WorkJourney::default()));
        call!(wj.remove(a));

        let tm = v2.teams();
        call!(tm.patch(a, &V2Team::default()));
        call!(tm.agents().add(a, b, None));
        call!(tm.agents().add(a, b, Some(&V2TeamResponsible::default())));
        call!(tm.agents().put(a, b, &V2TeamResponsible::default()));
        call!(tm.agents().patch(a, b, &V2TeamResponsible::default()));
        call!(tm.agents().remove(a, b));
        call!(tm.agents().remove_all(a));
        call!(tm.locals().add(a, b));
        call!(tm.locals().remove(a, b));

        // ---------- Itens ----------
        call!(v2.items().put(a, &V2Item::default()));
        call!(v2.items().patch(a, &V2Item::default()));
        call!(v2.sub_groups().put(a, &V2SubGroup::default()));
        call!(v2.sub_groups().patch(a, &V2SubGroup::default()));

        // ---------- Locais ----------
        let lc = v2.locals();
        call!(lc.put(a, &V2Local::default()));
        call!(lc.patch(a, &V2Local::default()));
        call!(lc.activities().add(a, b, None));
        call!(lc.activities().add(a, b, Some(&V2LocalActivityPatch::default())));
        call!(lc.activities().patch(a, b, &V2LocalActivityPatch::default()));
        call!(lc.activities().remove(a, b));
        call!(lc.items().add(a, b));
        call!(lc.items().remove(a, b));
        call!(lc.items().patch_custom_field(a, b, c, &V2LocalItemCustomField::new(V2CustomField::default())));
        call!(lc.tags().add(a, b, None));
        call!(lc.tags().patch(a, b, &V2LocalTagLink::default()));
        call!(lc.tags().remove(a, b));
        call!(v2.local_types().patch(a, &V2LocalType::default()));
        call!(v2.local_types().remove(a));
        call!(v2.tags().patch(a, &V2Tag::default()));

        // ---------- Tarefas ----------
        let tk = v2.tasks();
        call!(tk.put(a, &V2Task::default()));
        call!(tk.patch(a, &V2Task::default()));
        call!(tk.activities().add(a, b, None));
        call!(tk.activities().add(a, b, Some(&V2TaskActivity::default())));
        call!(tk.activities().patch(a, b, &V2TaskActivity::default()));
        call!(tk.activities().remove(a, b));
        call!(tk.items().add(a, b, None));
        call!(tk.items().put(a, b, &V2TaskItem::default()));
        call!(tk.items().patch(a, b, &V2TaskItem::default()));
        call!(tk.items().remove(a, b));

        let tt = v2.task_types();
        call!(tt.put(a, &V2TaskType::default()));
        call!(tt.patch(a, &V2TaskType::default()));
        call!(tt.activities().add(a, b));
        call!(tt.activities().remove(a, b));
        call!(tt.activities().remove_all(a));

        let ts = v2.task_schedules();
        call!(ts.put(a, &V2TaskSchedule::default()));
        call!(ts.patch(a, &V2TaskSchedule::default()));
        call!(ts.duplicate(a, &V2DuplicateTaskSchedule::new("cópia")));
        call!(ts.activities().add(a, b));
        call!(ts.activities().remove(a, b));
        call!(ts.agents().add(a, b));
        call!(ts.agents().remove(a, b));
        call!(ts.teams().add(a, b));
        call!(ts.teams().remove(a, b));
        call!(ts.service_locals().add(a, b, None));
        call!(ts.service_locals().patch(a, b, &V2ServiceLocalRelation::default()));
        call!(ts.service_locals().remove(a, b));

        // ---------- Formulários ----------
        let ac = v2.activities();
        call!(ac.patch(a, &V2Activity::default()));
        let sec = ac.sections();
        call!(sec.patch(a, b, &V2Section::default()));
        call!(sec.fields().create(a, b, &V2SectionField::default()));
        call!(sec.fields().patch(a, b, c, &V2SectionField::default()));
        call!(sec.items().add(a, b, c));
        call!(sec.items().remove(a, b, c));
        call!(sec.sub_groups().add(a, b, c));
        call!(sec.sub_groups().remove(a, b, c));
        call!(v2.activity_types().patch(a, &V2ActivityType::default()));
        call!(v2.activity_types().remove(a));

        // ---------- Customizáveis ----------
        call!(v2.custom_entities().put(a, &V2CustomEntity::default()));
        call!(v2.custom_entities().patch(a, &V2CustomEntity::default()));
        let ce = v2.custom_entity_entries();
        call!(ce.put(a, &V2CustomEntityEntry::default()));
        call!(ce.patch(a, &V2CustomEntityEntry::default()));
        call!(ce.remove(a));

        // ---------- Rotas ----------
        let it = v2.itineraries();
        call!(it.put(a, &V2Itinerary::default()));
        call!(it.patch(a, &V2Itinerary::default()));
        call!(it.remove(a));
        call!(it.activities().add(a, b));
        call!(it.activities().remove(a, b));
        call!(it.agents().add(a, b));
        call!(it.agents().remove(a, b));
        call!(it.teams().add(a, b));
        call!(it.teams().remove(a, b));
        call!(it.service_locals().add(a, b, None));
        call!(it.service_locals().patch(a, b, &V2ServiceLocalRelation::default()));
        call!(it.service_locals().remove(a, b));
    }

    // ---------- Sem referência, só id ou só altId ----------
    let alt = ALTS[0];
    call!(v2.agents().create(&V2Agent::default()));
    call!(v2.agent_types().create(&V2AgentType::default()));
    call!(v2.absences().create(&V2Absence::default()));
    call!(v2.work_journeys().create(&V2WorkJourney::default()));
    let wd = v2.work_journeys().work_days(alt);
    call!(wd.create(&V2WorkJourney::default()));
    call!(wd.put(&V2WorkJourney::default()));
    call!(wd.remove(V2Weekday::Monday));
    call!(v2.work_day_journeys().create(&V2WorkJourney::default()));
    call!(v2.work_day_journeys().patch(id1, &V2WorkJourney::default()));
    call!(v2.work_day_journeys().remove(id1));
    let policy = V2PasswordPolicy {
        minimum_characters: 8,
        minimum_lower_characters: 1,
        minimum_upper_characters: 1,
        minimum_numeric_characters: 1,
        minimum_special_characters: 1,
        passwords_to_keep: 3,
        prevent_password_reuse: true,
    };
    call!(v2.password_policies().create(&policy));
    call!(v2.password_policies().put(id1, &policy));
    call!(v2.password_policies().remove(id1));
    call!(v2.teams().create(&V2Team::default()));
    call!(v2.teams().agents().add_by_alt_id(alt, &V2TeamAgentRelationship::new(ALTS[1])));

    call!(v2.items().create(&V2Item::default()));
    call!(v2.items().upsert(&V2Item::default()));
    call!(v2.sub_groups().create(&V2SubGroup::default()));
    call!(v2.additional_info_items().create(&V2AdditionalInfoItem::new(true, "x", id1, i2, i3)));
    call!(v2.additional_info_items().put(id1, &V2AdditionalInfoItem::new(true, "x", id1, i2, i3)));

    call!(v2.locals().create(&V2Local::default()));
    call!(v2.local_types().create(&V2LocalType::default()));
    call!(v2.local_groups().remove(id1));
    call!(v2.local_classifications().remove(id1));
    call!(v2.tags().create(&V2Tag::default()));

    let tk = v2.tasks();
    call!(tk.create(&V2Task::default()));
    call!(tk.upsert(&V2Task::default()));
    call!(tk.history(&V2TaskHistory::default()));
    call!(tk.prioritize(&[V2TaskPrioritize::default()]));
    call!(tk.recede(&V2TaskRecede::Id { id: id1 }));
    call!(tk.transfer(&V2TaskTransfer::new(
        V2TaskTransferTasks::Ids { task_ids: vec![id1] },
        V2TaskTransferDestination::Id { destination_agent_id: i2 },
    )));
    call!(tk.copy(&V2TaskCopy::default()));
    let tt = v2.task_types();
    call!(tt.create(&V2TaskType::default()));
    call!(tt.remove(alt));
    call!(tt.link_activity(&V2TaskTypeActivityLink::new(V2Ref::id(id1), V2Ref::id(i2))));
    call!(tt.unlink_activity(id1));
    call!(v2.task_schedules().create(&V2TaskSchedule::default()));
    call!(v2.geocoordinates().create(&V2Geocoordinate::default()));

    let ac = v2.activities();
    call!(ac.create(&V2Activity::default()));
    call!(ac.remove(alt));
    call!(ac.copy(&V2ActivityCopy::new("cópia")));
    call!(ac.set_default(&V2DefaultActivity::default()));
    call!(ac.unset_default(&V2DefaultActivity::default()));
    for rel in [ac.ancestors(), ac.impediments()] {
        call!(rel.replace(id1, &[V2ActivityRelation::default()]));
        call!(rel.add(id1, &V2ActivityRelation::default()));
        call!(rel.remove(id1, i2));
    }
    call!(ac.sections().create(id1, &V2Section::default()));
    call!(v2.activity_types().create(&V2ActivityType::default()));
    for kind in [v2.formulas().value(), v2.formulas().validation()] {
        call!(kind.create(TIPO, &V2Formula::default()));
        call!(kind.patch(TIPO, id1, &V2Formula::default()));
        call!(kind.remove(TIPO, id1));
    }

    call!(v2.custom_entities().create(&V2CustomEntity::default()));
    call!(v2.custom_entities().delete_all(&V2CustomEntityDeletion::new([alt])));
    let ce = v2.custom_entity_entries();
    call!(ce.create(&V2CustomEntityEntry::default()));
    call!(ce.upsert(&V2CustomEntityEntry::default()));
    call!(ce.remove_mix_item(id1, i2));
    call!(v2.custom_fields().create(V2CustomFieldEntity::Task, &V2CustomFieldDefinition::default()));
    call!(v2.custom_fields().patch(V2CustomFieldEntity::Task, alt, &V2CustomFieldDefinition::default()));

    call!(v2.itineraries().create(&V2Itinerary::default()));
    call!(v2.itineraries().duplicate(&V2DuplicateItinerary::new("cópia")));

    // ---------- Plataforma ----------
    call!(v2.media().upload(&V2MediaUpload { file: b"x".to_vec(), ..Default::default() }));
    call!(v2.media().tags(&V2MediaTags::new(id1, V2Document::default())));
    call!(v2.system_parameters().patch(&V2SystemParameters::default()));
    call!(v2.appearances().patch(&V2Appearance::default()));
    let ft = v2.feature_toggles();
    call!(ft.create(&V2FeatureToggle::default()));
    call!(ft.patch(id1, &V2FeatureToggle::default()));
    call!(ft.client().add(id1, i2));
    call!(ft.client().remove(id1, i2));
    call!(ft.agent().add(id1, i2, i3));
    call!(ft.agent().remove(id1, i2, i3));
    call!(ft.global().add(id1));
    call!(ft.global().remove(id1));
    call!(ft.partner().add(id1, i2));
    call!(ft.partner().remove(id1, i2));
}

#[tokio::test]
async fn sdk_cobre_exatamente_as_operacoes_da_spec() {
    assert_eq!(ENTITY, V2CustomFieldEntity::Task.as_str());
    assert_eq!(DAY, V2Weekday::Monday.as_str());

    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"code":200,"id":1,"operationMessages":[]}"#))
        .mount(&server)
        .await;
    call_everything(&client(&server)).await;

    let hits: BTreeSet<(String, String)> = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|r| (r.method.to_string().to_uppercase(), normalize_hit(r.url.path())))
        .collect();
    let spec = spec_operations();
    let op = |m: &str, p: &str| (m.to_owned(), normalize_spec(p));
    let aliases: BTreeSet<_> = ALIASES.iter().map(|(m, alias, _)| op(m, alias)).collect();
    assert_eq!(aliases.len(), ALIASES.len(), "apelido repetido em ALIASES");

    let missing: Vec<_> = spec.difference(&hits).filter(|o| !aliases.contains(*o)).collect();
    let extra: Vec<_> = hits.difference(&spec).collect();
    // Apelido que sumiu da spec, que o SDK passou a chamar ou cuja rota canônica não é chamada.
    let bad_aliases: Vec<_> = ALIASES
        .iter()
        .filter(|(m, alias, canonical)| {
            let (a, c) = (op(m, alias), op(m, canonical));
            !spec.contains(&a) || hits.contains(&a) || !hits.contains(&c)
        })
        .map(|(m, alias, _)| op(m, alias))
        .collect();

    let covered = spec.intersection(&hits).count();
    assert!(
        missing.is_empty() && extra.is_empty() && bad_aliases.is_empty(),
        "cobertura da API 2.0: {covered} chamadas + {} apelidos de {} operações\n\n\
         na spec, sem método no SDK ({}):\n{}\n\n\
         no SDK, fora da spec ({}):\n{}\n\n\
         apelidos inválidos em ALIASES ({}):\n{}",
        aliases.len(),
        spec.len(),
        missing.len(),
        fmt_ops(&missing),
        extra.len(),
        fmt_ops(&extra),
        bad_aliases.len(),
        fmt_ops(&bad_aliases.iter().collect::<Vec<_>>()),
    );
    assert_eq!(covered + aliases.len(), spec.len());
}

fn fmt_ops(ops: &[&(String, String)]) -> String {
    ops.iter().map(|(m, p)| format!("  {m} {p}")).collect::<Vec<_>>().join("\n")
}
