//! Conversão entre o XML da API v1 e valores serde.
//!
//! **Escrita**: qualquer struct `Serialize` → `serde_json::Value` → XML. Assim os payloads são
//! structs comuns e o formato do XML fica concentrado aqui:
//! - objeto → elemento com filhos; array → o mesmo elemento repetido; `null` → omitido;
//! - texto com `< > & % \n \r` → CDATA, com `%`→`%25` e `&`→`%26` (exigência da uMov.me);
//! - em `customFields`, espaços no nome viram `__` e listas viram `a|b|c`.
//!
//! **Leitura**: XML → `serde_json::Value` com a mesma forma que o `fast-xml-parser` do SDK TS
//! produzia: valores são strings, atributos ganham prefixo `$`, elementos repetidos viram array e
//! o texto é decodificado (`%26`→`&`, `%25`→`%`).

use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::{Error, Result};

// ---------------------------------------------------------------------------------------------
// Escrita
// ---------------------------------------------------------------------------------------------

/// Espaços em nomes de custom fields viram `__` (doc uMov.me).
pub(crate) fn encode_custom_field_name(name: &str) -> String {
    name.replace(' ', "__")
}

/// Inverso da codificação que o SDK aplica ao enviar (espaço → `__`): `__` → espaço.
///
/// Uso opt-in: o SDK NÃO aplica isto nas respostas, que continuam com a chave crua (`foo__bar`).
/// Um campo cujo nome real contém `__` é indistinguível de um com espaço — limitação da API —,
/// então quem conhece os nomes do seu ambiente decide quando decodificar.
pub fn decode_custom_field_name(name: &str) -> String {
    name.replace("__", " ")
}

/// `%` → `%25`, `&` → `%26`. A ordem importa (`%` primeiro).
fn encode_text(value: &str) -> String {
    value.replace('%', "%25").replace('&', "%26")
}

/// Inverso de [`encode_text`], em ordem inversa.
fn decode_text(value: &str) -> String {
    value.replace("%26", "&").replace("%25", "%")
}

fn scalar_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn push_scalar(out: &mut String, value: &Value) {
    let text = scalar_text(value);
    if !text.contains(['<', '>', '&', '%', '\n', '\r']) {
        out.push_str(&text);
        return;
    }
    // `]]>` fecharia o CDATA antes da hora: divide em seções adjacentes (`]]` + `>`).
    let escaped = encode_text(&text).replace("]]>", "]]]]><![CDATA[>");
    out.push_str("<![CDATA[");
    out.push_str(&escaped);
    out.push_str("]]>");
}

fn write_node(out: &mut String, name: &str, value: &Value) {
    match value {
        Value::Null => {}
        Value::Array(items) => items.iter().for_each(|item| write_node(out, name, item)),
        Value::Object(map) if name == "customFields" => {
            out.push_str("<customFields>");
            for (key, v) in map {
                let joined = match v {
                    Value::Null => continue,
                    Value::Array(values) => Value::String(values.iter().map(scalar_text).collect::<Vec<_>>().join("|")),
                    other => other.clone(),
                };
                write_node(out, &encode_custom_field_name(key), &joined);
            }
            out.push_str("</customFields>");
        }
        Value::Object(map) => {
            out.push_str(&format!("<{name}>"));
            for (key, v) in map {
                write_node(out, key, v);
            }
            out.push_str(&format!("</{name}>"));
        }
        scalar => {
            out.push_str(&format!("<{name}>"));
            push_scalar(out, scalar);
            out.push_str(&format!("</{name}>"));
        }
    }
}

/// Serializa um payload como `<root>...</root>`.
pub(crate) fn serialize_entity<T: Serialize + ?Sized>(root: &str, payload: &T) -> Result<String> {
    let value = serde_json::to_value(payload)
        .map_err(|e| Error::InvalidInput(format!("payload de <{root}> não serializável: {e}")))?;
    let mut out = String::new();
    write_node(&mut out, root, &value);
    Ok(out)
}

// ---------------------------------------------------------------------------------------------
// Leitura
// ---------------------------------------------------------------------------------------------

/// Um elemento ainda aberto durante a leitura.
#[derive(Default)]
struct Frame {
    name: String,
    fields: Map<String, Value>,
    text: String,
}

impl Frame {
    fn open(start: &BytesStart<'_>) -> Result<Self> {
        let mut frame = Frame { name: start.name().as_ref().to_owned(), ..Frame::default() };
        for attr in start.attributes() {
            let attr = attr.map_err(xml_error)?;
            let key = format!("${}", attr.key.as_ref());
            let value = attr.normalized_value(XmlVersion::Implicit1_0).map_err(xml_error)?;
            frame.fields.insert(key, Value::String(decode_text(&value)));
        }
        Ok(frame)
    }

    /// Elemento sem filhos nem atributos vira string; com, vira objeto (texto em `#text`).
    fn close(self) -> (String, Value) {
        let text = self.text.trim();
        if self.fields.is_empty() {
            return (self.name, Value::String(decode_text(text)));
        }
        let mut fields = self.fields;
        if !text.is_empty() {
            fields.insert("#text".into(), Value::String(decode_text(text)));
        }
        (self.name, Value::Object(fields))
    }
}

/// Insere um filho; se o nome já existe, converte em array (elementos repetidos).
fn insert_child(parent: &mut Map<String, Value>, name: String, value: Value) {
    match parent.get_mut(&name) {
        None => {
            parent.insert(name, value);
        }
        Some(Value::Array(items)) => items.push(value),
        Some(existing) => {
            let first = existing.take();
            *existing = Value::Array(vec![first, value]);
        }
    }
}

fn xml_error(e: impl std::fmt::Display) -> Error {
    Error::UnexpectedResponse(format!("XML inválido: {e}"))
}

/// Profundidade máxima de aninhamento aceita. Os XMLs reais da uMov.me têm uns 10 níveis.
///
/// O limite existe porque o XML de webhook vem de fora: sem ele, um documento com centenas de
/// milhares de níveis estoura a pilha ao montar e liberar a árvore, e estouro de pilha
/// **aborta o processo inteiro** (não é um pânico que dê para capturar).
const MAX_DEPTH: usize = 256;

/// Converte o XML da API num mapa `nome do elemento raiz → conteúdo`.
pub(crate) fn parse_xml(xml: &str) -> Result<Map<String, Value>> {
    let mut reader = Reader::from_str(xml);
    let mut stack: Vec<Frame> = vec![Frame::default()]; // frame 0 = documento

    loop {
        let event = reader.read_event().map_err(xml_error)?;
        // Lido antes do `last_mut()`: enquanto `current` empresta a pilha, nem `len()` é permitido.
        let depth = stack.len();
        // `stack` nunca fica vazio: o frame do documento só sai no fim.
        let current = stack.last_mut().expect("frame do documento");
        match event {
            Event::Start(_) if depth > MAX_DEPTH => {
                return Err(xml_error(format!("aninhamento acima de {MAX_DEPTH} níveis")));
            }
            Event::Start(start) => stack.push(Frame::open(&start)?),
            Event::Empty(start) => {
                let (name, value) = Frame::open(&start)?.close();
                insert_child(&mut current.fields, name, value);
            }
            Event::End(_) => {
                if stack.len() == 1 {
                    return Err(xml_error("tag de fechamento sem abertura"));
                }
                let (name, value) = stack.pop().expect("checado acima").close();
                let parent = stack.last_mut().expect("checado acima");
                insert_child(&mut parent.fields, name, value);
            }
            Event::Text(text) => current.text.push_str(&text.xml10_content()),
            Event::CData(cdata) => current.text.push_str(&cdata.xml10_content()),
            Event::GeneralRef(entity) => {
                if let Some(ch) = entity.resolve_char_ref().map_err(xml_error)? {
                    current.text.push(ch);
                } else {
                    let name = entity.xml10_content();
                    let resolved = resolve_predefined_entity(&name)
                        .ok_or_else(|| xml_error(format!("entidade desconhecida &{name};")))?;
                    current.text.push_str(resolved);
                }
            }
            Event::Eof => break,
            Event::Decl(_) | Event::PI(_) | Event::Comment(_) | Event::DocType(_) => {}
        }
    }

    if stack.len() != 1 {
        return Err(xml_error("documento truncado (tags não fechadas)"));
    }
    Ok(stack.pop().expect("frame do documento").fields)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn serializa_objetos_arrays_e_nulls() {
        let payload = json!({
            "description": "Loja 9",
            "active": true,
            "agent": { "alternativeIdentifier": "TEC-1" },
            "skip": null,
            "tag": ["a", "b"],
        });
        assert_eq!(
            serialize_entity("serviceLocal", &payload).unwrap(),
            "<serviceLocal><description>Loja 9</description><active>true</active>\
             <agent><alternativeIdentifier>TEC-1</alternativeIdentifier></agent><tag>a</tag><tag>b</tag></serviceLocal>"
        );
    }

    #[test]
    fn usa_cdata_com_encoding_da_umov() {
        let xml = serialize_entity("x", &json!({ "obs": "50% & <b>\nfim ]]> ok" })).unwrap();
        assert_eq!(xml, "<x><obs><![CDATA[50%25 %26 <b>\nfim ]]]]><![CDATA[> ok]]></obs></x>");
    }

    #[test]
    fn custom_fields_tem_nome_e_multivalor_especiais() {
        let xml = serialize_entity(
            "agent",
            &json!({ "customFields": { "minha regiao": "sul", "tags": ["0", "1"], "vazio": null } }),
        )
        .unwrap();
        assert_eq!(
            xml,
            "<agent><customFields><minha__regiao>sul</minha__regiao><tags>0|1</tags></customFields></agent>"
        );
    }

    #[test]
    fn le_atributos_repeticao_e_texto() {
        let doc = parse_xml(
            r#"<?xml version="1.0"?><result><size>2</size><entries>
               <entry id="1" link="/a/1.xml"/><entry id="2" link="/a/2.xml"/></entries>
               <obs><![CDATA[a %26 b]]></obs><nome>Jo&#227;o &amp; Cia</nome><vazio/></result>"#,
        )
        .unwrap();
        assert_eq!(
            Value::Object(doc),
            json!({ "result": {
                "size": "2",
                "entries": { "entry": [ { "$id": "1", "$link": "/a/1.xml" }, { "$id": "2", "$link": "/a/2.xml" } ] },
                "obs": "a & b",
                "nome": "João & Cia",
                "vazio": ""
            }})
        );
    }

    #[test]
    fn texto_com_atributo_vai_para_hash_text() {
        let doc = parse_xml(r#"<a><b id="7">valor</b></a>"#).unwrap();
        assert_eq!(Value::Object(doc), json!({ "a": { "b": { "$id": "7", "#text": "valor" } } }));
    }

    #[test]
    fn rejeita_xml_quebrado() {
        assert!(parse_xml("<a><b></a>").is_err());
        assert!(parse_xml("<a>").is_err());
    }

    #[test]
    fn decodifica_nome_de_custom_field() {
        assert_eq!(decode_custom_field_name("minha__regiao"), "minha regiao");
    }

    fn aninhado(niveis: usize) -> String {
        format!("{}{}", "<a>".repeat(niveis), "</a>".repeat(niveis))
    }

    #[test]
    fn aceita_aninhamento_ate_o_limite() {
        assert!(parse_xml(&aninhado(MAX_DEPTH)).is_ok());
        assert!(matches!(parse_xml(&aninhado(MAX_DEPTH + 1)), Err(Error::UnexpectedResponse(_))));
    }

    #[test]
    fn aninhamento_gigante_vira_erro_e_nao_derruba_o_processo() {
        // Antes do limite, 100 mil níveis estouravam a pilha e abortavam o processo.
        // Roda numa thread com 2 MiB de pilha, o mesmo de uma thread worker do tokio.
        let resultado = std::thread::Builder::new()
            .stack_size(2 << 20)
            .spawn(|| parse_xml(&aninhado(100_000)).is_err())
            .expect("thread de teste")
            .join()
            .expect("não pode estourar a pilha");
        assert!(resultado);
    }
}
