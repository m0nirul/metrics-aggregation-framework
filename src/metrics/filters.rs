pub mod filters {
    
    /// Defines different types of filters for metrics
    pub enum FilterType {
        Threshold(f64),
        RateLimit(u32),
    }

    /// Represents a filter with a name and its type
    pub struct MetricFilter {
        pub name: String,
        pub filter_type: FilterType,
    }

    impl MetricFilter {
        /// Creates a new filter based on the provided parameters
        pub fn new(name: String, filter_type: FilterType) -> Self {
            Self { name, filter_type }
        }
    }
}