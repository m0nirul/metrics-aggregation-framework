use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum MetricFilter {
    LabelEquals { label: String, value: String },
    ValueGreaterThan { threshold: f64 },
    ValueLessThan { threshold: f64 },
}

pub fn apply_filters(data: &mut Vec<super::collection::MetricRecord>, filters: &[MetricFilter]) {
    data.retain(|record| {
        filters.iter().all(|filter| match filter {
            MetricFilter::LabelEquals { label, value } => {
                record.labels.get(label).map_or(false, |v| v == value)
            },
            MetricFilter::ValueGreaterThan { threshold } => {
                record.value > *threshold
            },
            MetricFilter::ValueLessThan { threshold } => {
                record.value < *threshold
            },
        })
    });
}

// Defines the MetricRecord structure used for filters
#[derive(Debug, Clone)]
pub struct MetricRecord {
    pub name: String,
    pub labels: std::collections::HashMap<String, String>,
    pub value: f64,
    pub timestamp: u64,
}