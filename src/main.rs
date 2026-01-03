mod api;
mod core;
mod observability;
mod utils;
mod error;

use core::request::{InferenceRequest, Priority};
use core::scheduler::{fifo::run_fifo_scheduler, queue::RequestQueue};

use std::time::Instant;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    println!("Starting LLM Inference Orchestrator (v0)");

    // Create a bounded request queue
    let (queue, receiver) = RequestQueue::new(100);

    // Start the scheduler in the background
    tokio::spawn(async move {
        run_fifo_scheduler(receiver).await;
    });

    // Simulate incoming inference requests
    for i in 0..5 {
        let request = InferenceRequest {
            id: Uuid::new_v4(),
            prompt: format!("Explain Rust ownership (request {})", i),
            max_tokens: 128,
            priority: Priority::Interactive,
            created_at: Instant::now(),
        };

        queue.enqueue(request).await.unwrap();
    }

    // Keep the process alive long enough to see execution
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    println!("Orchestrator shutting down");
}
