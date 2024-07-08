pub fn generate_dashboard(metrics: &[Metric], filters: &FilterCriteria) -> Dashboard {
    let filtered_metrics = metrics.iter()
        .filter(|metric| filters.matches(&metric))
        .cloned()
        .collect::<Vec<Metric>>();
    Dashboard::new(filtered_metrics)
}

// Existing code for dashboard generation
pub struct Dashboard {
    pub metrics: Vec<Metric>,
}

impl Dashboard {
    pub fn new(metrics: Vec<Metric>) -> Self {
        Dashboard { metrics }
    }
}

// Additional filtering logic
pub struct FilterCriteria {
    pub name_contains: Option<String>,
    pub min_value: Option<f64>,
}

impl FilterCriteria {
    pub fn matches(&self, metric: &Metric) -> bool {
        if let Some(ref substr) = self.name_contains {
            if !metric.name.contains(substr) {
                return false;
            }
        }
        if let Some(min) = self.min_value {
            if metric.value < min {
                return false;
            }
        }
        true
    }
}

// Assuming Metric is defined elsewhere
#[derive(Clone)]
pub struct Metric {
    pub name: String,
    pub value: f64,
}