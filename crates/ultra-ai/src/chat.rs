//! Mensajes de conversación.

/// Quién habla en un mensaje.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// El usuario.
    User,
    /// El asistente.
    Assistant,
}

impl Role {
    /// El nombre que espera la API de OpenAI.
    pub fn as_openai(self) -> &'static str {
        match self {
            Role::User => "user",
            Role::Assistant => "assistant",
        }
    }
}

/// Un mensaje de la conversación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    /// Quién habla.
    pub role: Role,
    /// Qué dice.
    pub content: String,
}

impl ChatMessage {
    /// Un mensaje del usuario.
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: content.into(),
        }
    }

    /// Un mensaje del asistente.
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: Role::Assistant,
            content: content.into(),
        }
    }
}
