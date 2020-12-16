use rocket::{get, serde::json::Json};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Metric {
    name: String,
    value: f64,
    timestamp: u64,
}

#[get("/metrics")]
pub fn get_metrics() -> Json<Vec<Metric>> {
    // Return an empty list as placeholder
    Json(vec![])
}

// In the main.rs, this module would be included with `mod routes;` and mounted accordingly.
