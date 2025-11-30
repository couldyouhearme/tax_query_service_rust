use crate::engine::{llm, retriever};
use axum::Json;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct QueryRequest {
    question: String,
}

#[derive(Debug, Serialize)]
pub struct QueryResponse {
    pub answer: String,
    pub sources: Vec<llm::LlmSource>,
    pub note: &'static str,
}

pub async fn query_handler(Json(req): Json<QueryRequest>) -> Json<QueryResponse> {
    tracing::info!("Query: {}", req.question);

    let chunks = retriever::fake_retrieve(&req.question).await;

    let llm_res = llm::fake_llm_call(&req.question, &chunks).await;

    Json(QueryResponse {
        answer: llm_res.answer,
        sources: llm_res.sources,
        note: llm_res.note,
    })
}
