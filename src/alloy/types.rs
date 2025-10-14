use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub type PeersResponse = Vec<Peer>;

#[derive(Debug, Deserialize, Serialize)]
pub struct Peer {
    pub name: String,
    pub addr: String,
    pub state: String,
    #[serde(rename = "isSelf")]
    #[serde(default)]
    pub is_self: bool,
}

pub type ComponentsResponse = Vec<Component>;

#[derive(Debug, Deserialize, Serialize)]
pub struct Component {
    #[serde(rename = "moduleID")]
    pub module_id: String,
    #[serde(rename = "localID")]
    pub local_id: String,
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ComponentDetail {
    #[serde(flatten)]
    pub data: serde_json::Value,
}

#[derive(Debug, Clone)]
pub struct Target {
    pub alloy_instance: String,
    pub component_id: String,
    pub job: String,
    pub target_url: Option<String>,
    pub last_error: Option<String>,
    pub health: String,
}

#[derive(Debug)]
pub struct DiagnosticReport {
    pub total_targets: usize,
    pub healthy_targets: usize,
    pub unhealthy_targets: usize,
    pub targets: Vec<Target>,
    pub error_summary: HashMap<String, Vec<String>>,
}

impl DiagnosticReport {
    pub fn new() -> Self {
        Self {
            total_targets: 0,
            healthy_targets: 0,
            unhealthy_targets: 0,
            targets: Vec::new(),
            error_summary: HashMap::new(),
        }
    }

    pub fn add_target(&mut self, target: Target) {
        self.total_targets += 1;

        if target.health == "up" {
            self.healthy_targets += 1;
        } else {
            self.unhealthy_targets += 1;
        }

        if let Some(ref error) = target.last_error {
            let entry = self.error_summary.entry(error.clone()).or_default();
            entry.push(format!("{}/{}", target.component_id, target.job));
        }

        self.targets.push(target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diagnostic_report_new() {
        let report = DiagnosticReport::new();
        assert_eq!(report.total_targets, 0);
        assert_eq!(report.healthy_targets, 0);
        assert_eq!(report.unhealthy_targets, 0);
        assert!(report.targets.is_empty());
        assert!(report.error_summary.is_empty());
    }

    #[test]
    fn test_add_healthy_target() {
        let mut report = DiagnosticReport::new();
        let target = Target {
            alloy_instance: "http://localhost:12345".to_string(),
            component_id: "test/component".to_string(),
            job: "test-job".to_string(),
            target_url: Some("http://target:8080".to_string()),
            last_error: None,
            health: "up".to_string(),
        };

        report.add_target(target);

        assert_eq!(report.total_targets, 1);
        assert_eq!(report.healthy_targets, 1);
        assert_eq!(report.unhealthy_targets, 0);
        assert!(report.error_summary.is_empty());
    }

    #[test]
    fn test_add_unhealthy_target() {
        let mut report = DiagnosticReport::new();
        let target = Target {
            alloy_instance: "http://localhost:12345".to_string(),
            component_id: "test/component".to_string(),
            job: "test-job".to_string(),
            target_url: Some("http://target:8080".to_string()),
            last_error: Some("connection refused".to_string()),
            health: "down".to_string(),
        };

        report.add_target(target);

        assert_eq!(report.total_targets, 1);
        assert_eq!(report.healthy_targets, 0);
        assert_eq!(report.unhealthy_targets, 1);
        assert_eq!(report.error_summary.len(), 1);
        assert!(report.error_summary.contains_key("connection refused"));
    }

    #[test]
    fn test_error_summary_aggregation() {
        let mut report = DiagnosticReport::new();

        let target1 = Target {
            alloy_instance: "http://localhost:12345".to_string(),
            component_id: "test/component1".to_string(),
            job: "job1".to_string(),
            target_url: None,
            last_error: Some("timeout".to_string()),
            health: "down".to_string(),
        };

        let target2 = Target {
            alloy_instance: "http://localhost:12345".to_string(),
            component_id: "test/component2".to_string(),
            job: "job2".to_string(),
            target_url: None,
            last_error: Some("timeout".to_string()),
            health: "down".to_string(),
        };

        report.add_target(target1);
        report.add_target(target2);

        assert_eq!(report.unhealthy_targets, 2);
        assert_eq!(report.error_summary.len(), 1);

        let timeout_errors = report.error_summary.get("timeout").unwrap();
        assert_eq!(timeout_errors.len(), 2);
    }

    #[test]
    fn test_peer_deserialization() {
        let json = r#"{
            "name": "test-peer",
            "addr": "192.168.1.10:12345",
            "state": "participant",
            "isSelf": true
        }"#;

        let peer: Peer = serde_json::from_str(json).unwrap();
        assert_eq!(peer.name, "test-peer");
        assert_eq!(peer.addr, "192.168.1.10:12345");
        assert_eq!(peer.state, "participant");
        assert!(peer.is_self);
    }

    #[test]
    fn test_component_deserialization() {
        let json = r#"{
            "moduleID": "test_module",
            "localID": "test.component",
            "name": "prometheus.scrape"
        }"#;

        let component: Component = serde_json::from_str(json).unwrap();
        assert_eq!(component.module_id, "test_module");
        assert_eq!(component.local_id, "test.component");
        assert_eq!(component.name, "prometheus.scrape");
    }
}
