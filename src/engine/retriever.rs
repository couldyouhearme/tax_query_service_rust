#[derive(Debug, Clone)]
pub struct RetrievedChunk {
    pub doc_id: &'static str, // "FTB_PUB_1100_2023"
    pub page: u32,            // PDF page number
    pub snippet: &'static str, // shortened preview
                              // pub text: String,            // full chunk text
                              // pub offset_start: usize,     // where this chunk begins on the page
                              // pub offset_end: usize,       // where it ends
                              // pub section: Option<String>, // "Standard Deduction", "Nonresident Rules", etc.
}

pub async fn fake_retrieve(question: &str) -> Vec<RetrievedChunk> {
    tracing::info!("fake_retrieve: {}", question);

    let q = question.to_lowercase();

    if q.contains("nonresident") {
        vec![
            RetrievedChunk {
                doc_id: "FTB_PUB_1100",
                page: 5,
                snippet: "Nonresidents are taxed only on California-source income.",
            },
            RetrievedChunk {
                doc_id: "FTB_PUB_1031",
                page: 2,
                snippet: "W-2 wages earned while working physically in CA are CA-source.",
            },
        ]
    } else if q.contains("standard deduction") {
        vec![RetrievedChunk {
            doc_id: "FTB_PUB_540",
            page: 10,
            snippet: "For 2023, the standard deduction for single or married/RDP filing separately is ...",
        }]
    } else {
        // default
        vec![RetrievedChunk {
            doc_id: "FTB_PUB_GENERAL",
            page: 1,
            snippet: "See FTB publications for detailed rules on California personal income tax.",
        }]
    }
}
