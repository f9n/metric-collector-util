use anyhow::{Context, Result};
use reqwest::Client;
use std::collections::HashSet;

use super::types::{ComponentDetail, ComponentsResponse, DiagnosticReport, PeersResponse, Target};

pub struct AlloyClient {
    base_url: String,
    client: Client,
    verbose: bool,
}

impl AlloyClient {
    pub fn new(base_url: String, verbose: bool) -> Self {
        Self {
            base_url,
            client: Client::new(),
            verbose,
        }
    }

    pub async fn get_peers(&self) -> Result<PeersResponse> {
        let url = format!("{}/api/v0/web/peers", self.base_url);
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context(format!("Failed to fetch peers from {}", url))?;

        if !response.status().is_success() {
            anyhow::bail!("API returned error: {}", response.status());
        }

        response
            .json::<PeersResponse>()
            .await
            .context("Failed to parse peers response")
    }

    pub async fn get_components(&self) -> Result<ComponentsResponse> {
        let url = format!("{}/api/v0/web/components", self.base_url);
        let response = self.client.get(&url).send().await.map_err(|e| {
            if e.is_connect() {
                anyhow::anyhow!(
                    "Cannot connect to Grafana Alloy at {}\n  \
                        → Make sure Alloy is running and accessible\n  \
                        → Check if the URL is correct\n  \
                        → Verify firewall and network settings\n\nOriginal error: {}",
                    self.base_url,
                    e
                )
            } else {
                anyhow::anyhow!("Failed to fetch components from {}: {}", url, e)
            }
        })?;

        if !response.status().is_success() {
            anyhow::bail!("API returned error: {}", response.status());
        }

        response
            .json::<ComponentsResponse>()
            .await
            .context("Failed to parse components response")
    }

    pub async fn get_module_components(&self, module_id: &str) -> Result<ComponentsResponse> {
        let url = format!(
            "{}/api/v0/web/modules/{}/components",
            self.base_url, module_id
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context(format!("Failed to fetch module components from {}", url))?;

        if !response.status().is_success() {
            anyhow::bail!("API returned error: {}", response.status());
        }

        response
            .json::<ComponentsResponse>()
            .await
            .context("Failed to parse module components response")
    }

    pub async fn get_component_detail(
        &self,
        module_id: &str,
        local_id: &str,
    ) -> Result<ComponentDetail> {
        let url = format!(
            "{}/api/v0/web/components/{}/{}",
            self.base_url, module_id, local_id
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context(format!("Failed to fetch component detail from {}", url))?;

        if !response.status().is_success() {
            anyhow::bail!("API returned error: {}", response.status());
        }

        response
            .json::<ComponentDetail>()
            .await
            .context("Failed to parse component detail response")
    }

    pub async fn diagnose(&self, filter_component: Option<String>) -> Result<DiagnosticReport> {
        let mut final_report = DiagnosticReport::new();

        eprintln!("🔍 Discovering Alloy cluster peers...");
        let peers = match self.get_peers().await {
            Ok(peers_list) => {
                eprintln!("✓ Found {} peers in the cluster\n", peers_list.len());
                peers_list
            }
            Err(e) => {
                eprintln!(
                    "⚠ Could not fetch peers (will scan only this instance): {}",
                    e
                );
                return self.diagnose_single(filter_component.clone()).await;
            }
        };

        for (idx, peer) in peers.iter().enumerate() {
            let peer_url = format!("http://{}", peer.addr);
            eprintln!(
                "📊 Scanning peer {}/{}: {} ({})",
                idx + 1,
                peers.len(),
                peer.name,
                peer_url
            );

            let peer_client = AlloyClient::new(peer_url, self.verbose);
            match peer_client.diagnose_single(filter_component.clone()).await {
                Ok(report) => {
                    for target in report.targets {
                        final_report.add_target(target);
                    }
                    eprintln!(
                        "  ✓ Found {} targets ({}↑ {}↓)",
                        report.total_targets, report.healthy_targets, report.unhealthy_targets
                    );
                }
                Err(e) => {
                    eprintln!("  ✗ Failed to scan peer {}: {}", peer.name, e);
                }
            }
        }

        eprintln!();
        Ok(final_report)
    }

    async fn diagnose_single(&self, filter_component: Option<String>) -> Result<DiagnosticReport> {
        let mut report = DiagnosticReport::new();
        let mut visited = HashSet::new();
        let mut queue: Vec<String> = Vec::new();

        let root_components = self.get_components().await?;

        for component in root_components {
            if component.module_id.is_empty() {
                if let Some(ref filter) = filter_component
                    && !component.local_id.contains(filter)
                    && !component.name.contains(filter)
                {
                    continue;
                }

                if !visited.contains(&component.local_id) {
                    queue.push(component.local_id.clone());
                }
            }
        }

        while let Some(path) = queue.pop() {
            if visited.contains(&path) {
                continue;
            }
            visited.insert(path.clone());

            if self.verbose {
                eprintln!("  [DEBUG] Processing module: {}", path);
            }

            let module_components = match self.get_module_components(&path).await {
                Ok(comps) => comps,
                Err(e) => {
                    if self.verbose {
                        eprintln!(
                            "  [DEBUG] Failed to get components for module {}: {}",
                            path, e
                        );
                    }
                    continue;
                }
            };

            for component in module_components {
                if self.verbose {
                    eprintln!(
                        "    [DEBUG] Found component: {} ({})",
                        component.local_id, component.name
                    );
                }

                if component.name == "prometheus.scrape" {
                    let detail = match self
                        .get_component_detail(&component.module_id, &component.local_id)
                        .await
                    {
                        Ok(d) => d,
                        Err(_) => continue,
                    };

                    let targets = self.parse_targets_from_debuginfo(
                        &component.module_id,
                        &component.local_id,
                        &detail,
                    );
                    if self.verbose {
                        eprintln!(
                            "    [DEBUG] Found {} targets in prometheus.scrape",
                            targets.len()
                        );
                    }
                    for target in targets {
                        report.add_target(target);
                    }
                }

                let detail = match self
                    .get_component_detail(&component.module_id, &component.local_id)
                    .await
                {
                    Ok(d) => d,
                    Err(_) => continue,
                };

                if let Some(created_modules) = detail.data.get("createdModuleIDs")
                    && let Some(modules_array) = created_modules.as_array()
                {
                    for module_val in modules_array {
                        if let Some(new_module_id) = module_val.as_str()
                            && !visited.contains(new_module_id)
                        {
                            queue.push(new_module_id.to_string());
                            if self.verbose {
                                eprintln!("    [DEBUG] Queued module: {}", new_module_id);
                            }
                        }
                    }
                }
            }
        }

        Ok(report)
    }

    fn parse_targets_from_debuginfo(
        &self,
        module_id: &str,
        local_id: &str,
        detail: &ComponentDetail,
    ) -> Vec<Target> {
        let mut targets = Vec::new();

        if let Some(debug_info) = detail.data.get("debugInfo").and_then(|v| v.as_array()) {
            for item in debug_info {
                if let Some(item_obj) = item.as_object()
                    && item_obj.get("name").and_then(|v| v.as_str()) == Some("target")
                    && let Some(body) = item_obj.get("body").and_then(|v| v.as_array())
                {
                    let mut job = String::from("unknown");
                    let mut health = String::from("unknown");
                    let mut last_error: Option<String> = None;
                    let mut target_url: Option<String> = None;

                    for attr in body {
                        if let Some(attr_obj) = attr.as_object() {
                            let attr_name = attr_obj.get("name").and_then(|v| v.as_str());

                            match attr_name {
                                Some("job") => {
                                    job = attr_obj
                                        .get("value")
                                        .and_then(|v| v.get("value"))
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("unknown")
                                        .to_string();
                                }
                                Some("url") => {
                                    target_url = attr_obj
                                        .get("value")
                                        .and_then(|v| v.get("value"))
                                        .and_then(|v| v.as_str())
                                        .map(|s| s.to_string());
                                }
                                Some("health") => {
                                    health = attr_obj
                                        .get("value")
                                        .and_then(|v| v.get("value"))
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("unknown")
                                        .to_string();
                                }
                                Some("last_error") => {
                                    last_error = attr_obj
                                        .get("value")
                                        .and_then(|v| v.get("value"))
                                        .and_then(|v| v.as_str())
                                        .map(|s| s.to_string())
                                        .filter(|s| !s.is_empty());
                                }
                                _ => {}
                            }
                        }
                    }

                    targets.push(Target {
                        alloy_instance: self.base_url.clone(),
                        component_id: format!("{}/{}", module_id, local_id),
                        job,
                        target_url,
                        last_error,
                        health,
                    });
                }
            }
        }

        targets
    }
}
