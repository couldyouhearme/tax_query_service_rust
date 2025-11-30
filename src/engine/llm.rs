use crate::engine::retriever::RetrievedChunk;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct LlmStubResponse {
    pub answer: String,
    pub sources: Vec<LlmSource>,
    pub note: &'static str,
}

#[derive(Debug, Serialize)]
pub struct LlmSource {
    pub doc_id: String,
    pub page: u32,
}

pub async fn fake_llm_call(question: &str, ctx: &[RetrievedChunk]) -> LlmStubResponse {
    let sources: Vec<LlmSource> = ctx
        .iter()
        .map(|c| LlmSource {
            doc_id: c.doc_id.to_string(),
            page: c.page,
        })
        .collect();

    let answer = format!("Placeholder response for your question: '{}'.", question);

    LlmStubResponse {
        answer,
        sources, // handle empty?
        note: "Stub mode: this is not a real LLM or retrieval yet.",
    }
}
