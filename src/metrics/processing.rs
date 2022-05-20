use std::error::Error;

pub fn process_metric_data(data: &str) -> Result<(), Box<dyn Error>> {
    // Existing processing logic
    if data.is_empty() {
        // Previously unhandled case
        Err("Received empty data".into())
    } else {
        // Process data
        Ok(())
    }
}

// Debug: ensure proper error handling for invalid data inputs