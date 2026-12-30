type Filter = Box<dyn Fn(&str) -> String + Send + Sync>;
type Silencer = Box<dyn Fn(&str) -> bool + Send + Sync>;

/// Cleans backtrace lines by applying filters (transforming lines) and
/// silencers (removing noisy lines), mirroring `ActiveSupport::BacktraceCleaner`.
#[derive(Default)]
pub struct BacktraceCleaner {
    filters: Vec<Filter>,
    silencers: Vec<Silencer>,
}

impl BacktraceCleaner {
    /// Create an empty `BacktraceCleaner`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a line transformation filter.
    pub fn add_filter<F>(&mut self, filter: F)
    where
        F: Fn(&str) -> String + Send + Sync + 'static,
    {
        self.filters.push(Box::new(filter));
    }

    /// Add a line silencer (lines returning `true` are omitted by `clean`).
    pub fn add_silencer<F>(&mut self, silencer: F)
    where
        F: Fn(&str) -> bool + Send + Sync + 'static,
    {
        self.silencers.push(Box::new(silencer));
    }

    /// Remove all registered filters, keeping silencers.
    pub fn remove_filters(&mut self) {
        self.filters.clear();
    }

    /// Remove all registered silencers, keeping filters.
    pub fn remove_silencers(&mut self) {
        self.silencers.clear();
    }

    /// Apply all filters to `frame` and return `None` if any silencer matches.
    pub fn clean_frame(&self, frame: &str) -> Option<String> {
        let filtered = self.apply_filters(frame);
        if self.silencers.iter().any(|s| s(&filtered)) {
            None
        } else {
            Some(filtered)
        }
    }

    /// Clean a slice of backtrace lines: apply filters, then exclude silenced lines.
    pub fn clean(&self, backtrace: &[&str]) -> Vec<String> {
        backtrace
            .iter()
            .filter_map(|line| self.clean_frame(line))
            .collect()
    }

    /// Return only the silenced (noise) lines after applying filters.
    pub fn noise(&self, backtrace: &[&str]) -> Vec<String> {
        backtrace
            .iter()
            .map(|line| self.apply_filters(line))
            .filter(|line| self.silencers.iter().any(|s| s(line)))
            .collect()
    }

    fn apply_filters(&self, line: &str) -> String {
        let mut current = line.to_string();
        for filter in &self.filters {
            current = filter(&current);
        }
        current
    }
}
