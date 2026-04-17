use metrics_exporter_prometheus::PrometheusBuilder;

/// Initialize Prometheus metrics exporter and register application metrics.
pub fn init_metrics() -> metrics_exporter_prometheus::PrometheusHandle {
    PrometheusBuilder::new()
        .install_recorder()
        .expect("Failed to install Prometheus recorder")
}
