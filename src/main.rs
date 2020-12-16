use rocket::{routes, get, launch, serde::json::Json};

// Struct representing a sample metric for collection
#[derive(Serialize, Deserialize)]
pub struct Metric {
	name: String,
	value: f64,
	timestamp: u64,
}

// Function to handle GET requests for metrics
#[get("/metrics")]
pub fn get_metrics() -> Json<Vec<Metric>> {
	// Placeholder: return empty list, to be replaced with real data
	Json(vec![])
}

#[launch]
pub fn rocket() -> _ {
	rocket::build()
	    .mount("/api", routes![get_metrics])
}
