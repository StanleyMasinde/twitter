use serde::{Deserialize, Serialize};

use crate::{
    twitter::Response,
    utils::{get_current_user_id, user_auth_header},
};

#[derive(Debug, Deserialize)]
pub struct SendConversationMessageData {
    pub dm_conversation_id: String,
    pub dm_event_id: String,
    /// The API omits the text when posting to an existing conversation, so default it.
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct SendConversationMessageResponse {
    pub data: SendConversationMessageData,
}

#[derive(Debug, Deserialize)]
pub struct SendConversationMessageError {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateConversationData {
    pub dm_conversation_id: String,
    pub dm_event_id: String,
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateConversationResponse {
    pub data: CreateConversationData,
}

#[derive(Debug, Deserialize)]
pub struct CreateConversationError {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct SendWithParticipantMessageData {
    pub dm_conversation_id: String,
    pub dm_event_id: String,
}

#[derive(Debug, Deserialize)]
pub struct SendWithParticipantMessageResponse {
    pub data: SendWithParticipantMessageData,
}

#[derive(Debug, Deserialize)]
pub struct SendWithParticipantMessageError {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct ConversationDmEvent {
    pub dm_conversation_id: Option<String>,
    pub id: String,
    pub event_type: String,
    pub text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ConversationDmEventsMeta {
    #[allow(dead_code)]
    pub result_count: u32,
    #[allow(dead_code)]
    pub next_token: Option<String>,
    #[allow(dead_code)]
    pub previous_token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ConversationDmEventsResponse {
    #[serde(default)]
    pub data: Vec<ConversationDmEvent>,
    #[allow(dead_code)]
    pub meta: Option<ConversationDmEventsMeta>,
}

#[derive(Debug, Deserialize)]
pub struct ConversationDmEventsError {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct UserDmEvent {
    pub dm_conversation_id: Option<String>,
    pub id: String,
    pub event_type: String,
    pub text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UserDmEventsMeta {
    #[allow(dead_code)]
    pub result_count: u32,
    #[allow(dead_code)]
    pub next_token: Option<String>,
    #[allow(dead_code)]
    pub previous_token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UserDmEventsResponse {
    #[serde(default)]
    pub data: Vec<UserDmEvent>,
    #[allow(dead_code)]
    pub meta: Option<UserDmEventsMeta>,
}

#[derive(Debug, Deserialize)]
pub struct UserDmEventsError {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct ParticipantDmEvent {
    pub dm_conversation_id: Option<String>,
    pub id: String,
    pub event_type: String,
    pub text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ParticipantDmEventsMeta {
    #[allow(dead_code)]
    pub result_count: u32,
    #[allow(dead_code)]
    pub next_token: Option<String>,
    #[allow(dead_code)]
    pub previous_token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ParticipantDmEventsResponse {
    #[serde(default)]
    pub data: Vec<ParticipantDmEvent>,
    #[allow(dead_code)]
    pub meta: Option<ParticipantDmEventsMeta>,
}

#[derive(Debug, Deserialize)]
pub struct ParticipantDmEventsError {
    pub message: String,
}

#[derive(Debug)]
pub struct SendConversationMessage {
    conversation_id: String,
    text: String,
}

#[derive(Debug)]
pub struct ConversationDmEvents {
    conversation_id: String,
    max_results: u8,
}

#[derive(Debug)]
pub struct UserDmEvents {
    user_id: String,
    max_results: u8,
}

#[derive(Debug)]
pub struct ParticipantDmEvents {
    participant_id: String,
    max_results: u8,
}

#[derive(Debug)]
pub struct SendWithParticipantMessage {
    participant_id: String,
    text: String,
}

#[derive(Debug)]
pub struct CreateConversation {
    participant_ids: Vec<String>,
    text: String,
}

#[derive(Serialize)]
struct SendConversationMessageBody<'a> {
    text: &'a str,
}

#[derive(Serialize)]
struct CreateConversationBody<'a> {
    conversation_type: &'static str,
    participant_ids: &'a [String],
    text: &'a str,
}

impl SendConversationMessage {
    pub fn new(conversation_id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            conversation_id: conversation_id.into(),
            text: text.into(),
        }
    }

    fn url(&self) -> String {
        format!(
            "https://api.x.com/2/dm_conversations/{}/messages",
            self.conversation_id
        )
    }

    pub fn send(
        &self,
    ) -> Result<Response<SendConversationMessageResponse>, SendConversationMessageError> {
        let url = self.url();
        let auth_header = user_auth_header();
        let body = serde_json::to_string(&SendConversationMessageBody {
            text: self.text.as_str(),
        })
        .map_err(|err| SendConversationMessageError {
            message: err.to_string(),
        })?;

        let response = curl_rest::Client::default()
            .post()
            .header(curl_rest::Header::Authorization(auth_header.into()))
            .body_json(body)
            .send(url.as_str())
            .map_err(|err| SendConversationMessageError {
                message: err.to_string(),
            })?;

        if (200..300).contains(&response.status.as_u16()) {
            let data: SendConversationMessageResponse = serde_json::from_slice(&response.body)
                .map_err(|err| SendConversationMessageError {
                    message: err.to_string(),
                })?;
            Ok(Response {
                status: response.status.as_u16(),
                content: data,
            })
        } else {
            Err(SendConversationMessageError {
                message: String::from_utf8_lossy(&response.body).to_string(),
            })
        }
    }
}

impl ConversationDmEvents {
    pub fn new(conversation_id: impl Into<String>) -> Self {
        Self {
            conversation_id: conversation_id.into(),
            max_results: 10,
        }
    }

    pub fn max_results(mut self, max_results: u8) -> Self {
        self.max_results = max_results.clamp(1, 100);
        self
    }

    fn url(&self) -> String {
        format!(
            "https://api.x.com/2/dm_conversations/{}/dm_events",
            self.conversation_id
        )
    }

    pub fn fetch(
        &self,
    ) -> Result<Response<ConversationDmEventsResponse>, ConversationDmEventsError> {
        let url = self.url();
        let max_results = self.max_results.to_string();
        let auth_header = user_auth_header();

        let response = curl_rest::Client::default()
            .get()
            .query_param_kv("max_results", max_results.as_str())
            .query_param_kv("dm_event.fields", "dm_conversation_id")
            .header(curl_rest::Header::Authorization(auth_header.into()))
            .send(url.as_str())
            .map_err(|err| ConversationDmEventsError {
                message: err.to_string(),
            })?;

        if (200..300).contains(&response.status.as_u16()) {
            let data: ConversationDmEventsResponse = serde_json::from_slice(&response.body)
                .map_err(|err| ConversationDmEventsError {
                    message: err.to_string(),
                })?;
            Ok(Response {
                status: response.status.as_u16(),
                content: data,
            })
        } else {
            Err(ConversationDmEventsError {
                message: String::from_utf8_lossy(&response.body).to_string(),
            })
        }
    }
}

impl UserDmEvents {
    pub fn current_user() -> Result<Self, UserDmEventsError> {
        let user_id = get_current_user_id().map_err(|message| UserDmEventsError { message })?;
        Ok(Self {
            user_id,
            max_results: 10,
        })
    }

    pub fn max_results(mut self, max_results: u8) -> Self {
        self.max_results = max_results.clamp(1, 100);
        self
    }

    fn url(&self) -> String {
        format!("https://api.x.com/2/users/{}/dm_events", self.user_id)
    }

    pub fn fetch(&self) -> Result<Response<UserDmEventsResponse>, UserDmEventsError> {
        let url = self.url();
        let max_results = self.max_results.to_string();
        let auth_header = user_auth_header();

        let response = curl_rest::Client::default()
            .get()
            .query_param_kv("max_results", max_results.as_str())
            .query_param_kv("dm_event.fields", "dm_conversation_id")
            .header(curl_rest::Header::Authorization(auth_header.into()))
            .send(url.as_str())
            .map_err(|err| UserDmEventsError {
                message: err.to_string(),
            })?;

        if (200..300).contains(&response.status.as_u16()) {
            let data: UserDmEventsResponse =
                serde_json::from_slice(&response.body).map_err(|err| UserDmEventsError {
                    message: err.to_string(),
                })?;
            Ok(Response {
                status: response.status.as_u16(),
                content: data,
            })
        } else {
            Err(UserDmEventsError {
                message: String::from_utf8_lossy(&response.body).to_string(),
            })
        }
    }
}

impl ParticipantDmEvents {
    pub fn new(participant_id: impl Into<String>) -> Self {
        Self {
            participant_id: participant_id.into(),
            max_results: 10,
        }
    }

    pub fn max_results(mut self, max_results: u8) -> Self {
        self.max_results = max_results.clamp(1, 100);
        self
    }

    fn url(&self) -> String {
        format!(
            "https://api.x.com/2/dm_conversations/with/{}/dm_events",
            self.participant_id
        )
    }

    pub fn fetch(&self) -> Result<Response<ParticipantDmEventsResponse>, ParticipantDmEventsError> {
        let url = self.url();
        let max_results = self.max_results.to_string();
        let auth_header = user_auth_header();

        let response = curl_rest::Client::default()
            .get()
            .query_param_kv("max_results", max_results.as_str())
            .query_param_kv("dm_event.fields", "dm_conversation_id")
            .header(curl_rest::Header::Authorization(auth_header.into()))
            .send(url.as_str())
            .map_err(|err| ParticipantDmEventsError {
                message: err.to_string(),
            })?;

        if (200..300).contains(&response.status.as_u16()) {
            let data: ParticipantDmEventsResponse = serde_json::from_slice(&response.body)
                .map_err(|err| ParticipantDmEventsError {
                    message: err.to_string(),
                })?;
            Ok(Response {
                status: response.status.as_u16(),
                content: data,
            })
        } else {
            Err(ParticipantDmEventsError {
                message: String::from_utf8_lossy(&response.body).to_string(),
            })
        }
    }
}

impl SendWithParticipantMessage {
    pub fn new(participant_id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            participant_id: participant_id.into(),
            text: text.into(),
        }
    }

    fn url(&self) -> String {
        format!(
            "https://api.x.com/2/dm_conversations/with/{}/messages",
            self.participant_id
        )
    }

    pub fn send(
        &self,
    ) -> Result<Response<SendWithParticipantMessageResponse>, SendWithParticipantMessageError> {
        let url = self.url();
        let auth_header = user_auth_header();
        let body = serde_json::to_string(&SendConversationMessageBody {
            text: self.text.as_str(),
        })
        .map_err(|err| SendWithParticipantMessageError {
            message: err.to_string(),
        })?;

        let response = curl_rest::Client::default()
            .post()
            .header(curl_rest::Header::Authorization(auth_header.into()))
            .body_json(body)
            .send(url.as_str())
            .map_err(|err| SendWithParticipantMessageError {
                message: err.to_string(),
            })?;

        if (200..300).contains(&response.status.as_u16()) {
            let data: SendWithParticipantMessageResponse = serde_json::from_slice(&response.body)
                .map_err(|err| {
                SendWithParticipantMessageError {
                    message: err.to_string(),
                }
            })?;
            Ok(Response {
                status: response.status.as_u16(),
                content: data,
            })
        } else {
            Err(SendWithParticipantMessageError {
                message: String::from_utf8_lossy(&response.body).to_string(),
            })
        }
    }
}

impl CreateConversation {
    pub fn new(participant_ids: Vec<String>, text: impl Into<String>) -> Self {
        Self {
            participant_ids,
            text: text.into(),
        }
    }

    fn url(&self) -> &'static str {
        "https://api.x.com/2/dm_conversations"
    }

    pub fn send(&self) -> Result<Response<CreateConversationResponse>, CreateConversationError> {
        let url = self.url();
        let auth_header = user_auth_header();
        let body = serde_json::to_string(&CreateConversationBody {
            conversation_type: "GroupDM",
            participant_ids: self.participant_ids.as_slice(),
            text: self.text.as_str(),
        })
        .map_err(|err| CreateConversationError {
            message: err.to_string(),
        })?;

        let response = curl_rest::Client::default()
            .post()
            .header(curl_rest::Header::Authorization(auth_header.into()))
            .body_json(body)
            .send(url)
            .map_err(|err| CreateConversationError {
                message: err.to_string(),
            })?;

        if (200..300).contains(&response.status.as_u16()) {
            let data: CreateConversationResponse =
                serde_json::from_slice(&response.body).map_err(|err| CreateConversationError {
                    message: err.to_string(),
                })?;
            Ok(Response {
                status: response.status.as_u16(),
                content: data,
            })
        } else {
            Err(CreateConversationError {
                message: String::from_utf8_lossy(&response.body).to_string(),
            })
        }
    }
}

impl std::fmt::Display for SendConversationMessageResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Conversation Id: {}\nMessage Id: {}\nText: {}",
            self.data.dm_conversation_id, self.data.dm_event_id, self.data.text
        )
    }
}

impl std::fmt::Display for CreateConversationResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Conversation Id: {}\nMessage Id: {}\nText: {}",
            self.data.dm_conversation_id, self.data.dm_event_id, self.data.text
        )
    }
}

impl std::fmt::Display for SendWithParticipantMessageResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Conversation Id: {}\nMessage Id: {}",
            self.data.dm_conversation_id, self.data.dm_event_id
        )
    }
}

impl std::fmt::Display for ConversationDmEventsResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, event) in self.data.iter().enumerate() {
            if index > 0 {
                writeln!(f)?;
                writeln!(f)?;
            }

            if let Some(conversation_id) = &event.dm_conversation_id {
                writeln!(f, "Conversation Id: {conversation_id}")?;
            }
            write!(f, "Message Id: {}", event.id)?;
            if let Some(text) = &event.text {
                write!(f, "\nText: {text}")?;
            } else {
                write!(f, "\nEvent Type: {}", event.event_type)?;
            }
        }

        Ok(())
    }
}

impl std::fmt::Display for UserDmEventsResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, event) in self.data.iter().enumerate() {
            if index > 0 {
                writeln!(f)?;
                writeln!(f)?;
            }

            if let Some(conversation_id) = &event.dm_conversation_id {
                writeln!(f, "Conversation Id: {conversation_id}")?;
            }
            write!(f, "Message Id: {}", event.id)?;
            if let Some(text) = &event.text {
                write!(f, "\nText: {text}")?;
            } else {
                write!(f, "\nEvent Type: {}", event.event_type)?;
            }
        }

        Ok(())
    }
}

impl std::fmt::Display for ParticipantDmEventsResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, event) in self.data.iter().enumerate() {
            if index > 0 {
                writeln!(f)?;
                writeln!(f)?;
            }

            if let Some(conversation_id) = &event.dm_conversation_id {
                writeln!(f, "Conversation Id: {conversation_id}")?;
            }
            write!(f, "Message Id: {}", event.id)?;
            if let Some(text) = &event.text {
                write!(f, "\nText: {text}")?;
            } else {
                write!(f, "\nEvent Type: {}", event.event_type)?;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! lookup_response_tests {
        ($name:ident, $response:ty) => {
            #[test]
            fn $name() {
                let default_fields: $response = serde_json::from_str(
                    r#"{"data":[{"id":"123","event_type":"MessageCreate","text":"hello"}]}"#,
                )
                .unwrap();
                assert_eq!(default_fields.data[0].id, "123");
                assert_eq!(default_fields.data[0].dm_conversation_id, None);
                assert_eq!(default_fields.to_string(), "Message Id: 123\nText: hello");

                let expanded_fields: $response = serde_json::from_str(
                    r#"{"data":[
                        {"id":"123","event_type":"MessageCreate","text":"hello","dm_conversation_id":"456"},
                        {"id":"124","event_type":"ParticipantsJoin","participant_ids":["789"],"dm_conversation_id":"456"},
                        {"id":"125","event_type":"ParticipantsLeave","participant_ids":["789"],"dm_conversation_id":"456"}
                    ],"meta":{"result_count":3,"next_token":"next"}}"#,
                )
                .unwrap();
                assert_eq!(expanded_fields.data[1].text, None);
                assert_eq!(expanded_fields.to_string(), concat!(
                    "Conversation Id: 456\nMessage Id: 123\nText: hello\n\n",
                    "Conversation Id: 456\nMessage Id: 124\nEvent Type: ParticipantsJoin\n\n",
                    "Conversation Id: 456\nMessage Id: 125\nEvent Type: ParticipantsLeave"
                ));

                let empty: $response = serde_json::from_str(r#"{"meta":{"result_count":0}}"#).unwrap();
                assert!(empty.data.is_empty());
                assert_eq!(empty.to_string(), "");
            }
        };
    }

    lookup_response_tests!(
        participant_lookup_parses_api_events,
        ParticipantDmEventsResponse
    );
    lookup_response_tests!(
        conversation_lookup_parses_api_events,
        ConversationDmEventsResponse
    );
    lookup_response_tests!(user_lookup_parses_api_events, UserDmEventsResponse);

    #[test]
    fn test_send_conversation_message_url_uses_conversation_id() {
        let endpoint = SendConversationMessage::new("123", "hello");

        assert_eq!(
            endpoint.url(),
            "https://api.x.com/2/dm_conversations/123/messages"
        );
    }

    #[test]
    fn test_create_conversation_uses_collection_url() {
        let endpoint = CreateConversation::new(vec!["1".to_string(), "2".to_string()], "hello");

        assert_eq!(endpoint.url(), "https://api.x.com/2/dm_conversations");
    }

    #[test]
    fn test_send_with_participant_message_url_uses_participant_id() {
        let endpoint = SendWithParticipantMessage::new("123", "hello");

        assert_eq!(
            endpoint.url(),
            "https://api.x.com/2/dm_conversations/with/123/messages"
        );
    }

    #[test]
    fn test_conversation_dm_events_url_uses_conversation_id() {
        let endpoint = ConversationDmEvents::new("123");

        assert_eq!(
            endpoint.url(),
            "https://api.x.com/2/dm_conversations/123/dm_events"
        );
    }

    #[test]
    fn test_user_dm_events_url_uses_current_user_id() {
        let endpoint = UserDmEvents {
            user_id: "123".to_string(),
            max_results: 10,
        };

        assert_eq!(endpoint.url(), "https://api.x.com/2/users/123/dm_events");
    }

    #[test]
    fn test_participant_dm_events_url_uses_participant_id() {
        let endpoint = ParticipantDmEvents::new("123");

        assert_eq!(
            endpoint.url(),
            "https://api.x.com/2/dm_conversations/with/123/dm_events"
        );
    }

    #[test]
    fn send_conversation_message_response_without_text_parses() {
        // The API response for posting to an existing conversation only carries the ids.
        let body = r#"{"data":{"dm_conversation_id":"123-456","dm_event_id":"789"}}"#;
        let parsed: SendConversationMessageResponse =
            serde_json::from_str(body).expect("response without text should parse");
        assert_eq!(parsed.data.dm_conversation_id, "123-456");
        assert_eq!(parsed.data.dm_event_id, "789");
    }

    #[test]
    fn send_conversation_message_response_with_text_parses() {
        let body =
            r#"{"data":{"dm_conversation_id":"123-456","dm_event_id":"789","text":"hello"}}"#;
        let parsed: SendConversationMessageResponse = serde_json::from_str(body).unwrap();
        assert_eq!(parsed.data.text, "hello");
    }
}
