//! Mensageria: mensagens para o app, push notifications e SMS.

use std::sync::Arc;

use serde_json::json;

use crate::v1::transport::Transport;
use crate::v1::xml::serialize_entity;
use crate::{Error, Result};

/// Limite da uMov.me para o corpo de uma mensagem.
const MAX_MESSAGE_CHARS: usize = 500;

/// Mensagem para usuários mobile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageSend {
    /// alternativeIdentifier do remetente.
    pub sender: Option<String>,
    /// alternativeIdentifiers dos destinatários.
    pub recipients: Vec<String>,
    /// Máx. 500 caracteres.
    pub description: String,
    /// Push imediato; sem isso a entrega ocorre no próximo sync do device.
    pub send_notification: Option<bool>,
    pub hide_answer: Option<bool>,
}

impl MessageSend {
    pub fn new(recipients: Vec<String>, description: impl Into<String>) -> Self {
        Self { sender: None, recipients, description: description.into(), send_notification: None, hide_answer: None }
    }
}

/// Notificação unidirecional, efêmera no device (apagada após visualização).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushNotificationSend {
    pub message: String,
    /// alternativeIdentifiers dos agentes.
    pub agents: Vec<String>,
}

/// Destino de um SMS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SmsTarget {
    AgentId(i64),
    AgentAltId(String),
    ServiceLocalAltId(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmsSend {
    pub to: SmsTarget,
    pub message: String,
    /// Inclui o link de download do app.
    pub send_download_link: bool,
}

/// `POST message.xml`
#[derive(Debug, Clone)]
pub struct Messages(pub(crate) Arc<Transport>);

impl Messages {
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se não houver destinatários ou se a mensagem passar de 500 caracteres.
    pub async fn send(&self, msg: &MessageSend) -> Result<()> {
        if msg.recipients.is_empty() {
            return Err(Error::InvalidInput("informe ao menos um destinatário".into()));
        }
        let len = msg.description.chars().count();
        if len > MAX_MESSAGE_CHARS {
            return Err(Error::InvalidInput(format!(
                "mensagem excede {MAX_MESSAGE_CHARS} caracteres ({len}) — limite da uMov.me"
            )));
        }
        let recipients: Vec<_> = msg.recipients.iter().map(|r| json!({ "alternativeIdentifier": r })).collect();
        let body = json!({
            "sender": msg.sender.as_ref().map(|s| json!({ "alternativeIdentifier": s })),
            "recipients": { "recipient": recipients },
            "description": msg.description,
            "sendNotification": msg.send_notification,
            "hideAnswer": msg.hide_answer,
        });
        self.0.post("message.xml", &serialize_entity("message", &body)?).await?;
        Ok(())
    }
}

/// `POST scheduleNotification.xml` — a entrega pode atrasar.
#[derive(Debug, Clone)]
pub struct PushNotifications(pub(crate) Arc<Transport>);

impl PushNotifications {
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se não houver agentes destinatários.
    pub async fn send(&self, notification: &PushNotificationSend) -> Result<()> {
        if notification.agents.is_empty() {
            return Err(Error::InvalidInput("informe ao menos um agente destinatário".into()));
        }
        let agents: Vec<_> = notification.agents.iter().map(|a| json!({ "alternativeIdentifier": a })).collect();
        let body = json!({ "message": notification.message, "agents": { "agent": agents } });
        self.0.post("scheduleNotification.xml", &serialize_entity("scheduleNotification", &body)?).await?;
        Ok(())
    }
}

/// `POST smsRequest.xml` — requer conta Zenvia configurada via Help Desk da uMov.me.
/// Por altId, o SMS só é enviado se exatamente um agente corresponder.
#[derive(Debug, Clone)]
pub struct Sms(pub(crate) Arc<Transport>);

impl Sms {
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn send(&self, sms: &SmsSend) -> Result<()> {
        let (key, target) = match &sms.to {
            SmsTarget::AgentId(id) => ("agent", json!({ "id": id })),
            SmsTarget::AgentAltId(alt) => ("agent", json!({ "alternativeIdentifier": alt })),
            SmsTarget::ServiceLocalAltId(alt) => ("serviceLocal", json!({ "alternativeIdentifier": alt })),
        };
        let body = json!({ key: target, "message": sms.message, "sendDownloadLink": sms.send_download_link });
        self.0.post("smsRequest.xml", &serialize_entity("smsRequest", &body)?).await?;
        Ok(())
    }
}
