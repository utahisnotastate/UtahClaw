//! Single-process assistant shell: persona updates + holographic recall hook.

use crate::memory::holographic::{BrainError, HolographicBrain};

pub struct AmbientAssistant {
    brain: HolographicBrain,
    persona_directive: String,
}

impl AmbientAssistant {
    pub fn spawn(brain_path: &str) -> Result<Self, BrainError> {
        let brain = HolographicBrain::ignite(brain_path)?;
        Ok(Self {
            brain,
            persona_directive: String::from(
                "I am UtahClaw. I am sovereign, instant, and absolute.",
            ),
        })
    }

    /// Natural-language directive updates plus conversational turn-taking.
    pub fn process_intent(&mut self, user_input: &str) -> Result<String, BrainError> {
        let trimmed = user_input.trim();
        if let Some(rest) = trimmed.strip_prefix("Core Directive Update:") {
            self.persona_directive = rest.trim().to_string();
            let note = format!("Directive updated to: {}", self.persona_directive);
            self.brain.absorb_memory(&note)?;
            return Ok("Sovereignty updated. New persona locked.".to_string());
        }

        let response = self.generate_inference(trimmed);
        self.brain.absorb_memory(trimmed)?;
        Ok(response)
    }

    pub fn persona(&self) -> &str {
        &self.persona_directive
    }

    /// Placeholder generation: wire Candle `Model` + weights here for true local LLM.
    fn generate_inference(&self, input: &str) -> String {
        let ctx_hint = match self.brain.active_slice() {
            Ok(v) if !v.is_empty() => {
                let s: f32 = v.iter().take(8).sum();
                format!("holographic_state_sum8={s:.4}")
            }
            _ => "holographic_state=unavailable".to_string(),
        };
        format!(
            "[UtahClaw / ambient]\nPersona: {}\nYou said: {}\n{}\n\n(Local Candle inference not loaded — hook `candle_transformers` model weights in `generate_inference`.)",
            self.persona_directive, input, ctx_hint
        )
    }
}
