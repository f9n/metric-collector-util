use anyhow::Result;
use colored::*;
use tabled::{
    Table, Tabled,
    settings::{Modify, Style, Width, object::Columns},
};

use super::AlloyClient;
use crate::cli::{AlloyCommands, PeersCommands};

#[derive(Tabled)]
struct PeerRow {
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Address")]
    addr: String,
    #[tabled(rename = "State")]
    state: String,
    #[tabled(rename = "Self")]
    is_self: String,
}

#[derive(Tabled)]
struct TargetRow {
    #[tabled(rename = "Alloy Instance")]
    alloy_instance: String,
    #[tabled(rename = "Alloy Component")]
    component: String,
    #[tabled(rename = "Target URL")]
    target_url: String,
    #[tabled(rename = "Job")]
    job: String,
    #[tabled(rename = "Health")]
    health: String,
    #[tabled(rename = "Last Error")]
    last_error: String,
}

pub async fn handle_command(command: AlloyCommands) -> Result<()> {
    match command {
        AlloyCommands::Peers { command } => handle_peers_command(command).await,
        AlloyCommands::Diagnose {
            url,
            component,
            errors_only,
            output_format,
            verbose,
        } => handle_diagnose_command(url, component, errors_only, output_format, verbose).await,
    }
}

async fn handle_peers_command(command: PeersCommands) -> Result<()> {
    match command {
        PeersCommands::List { url } => {
            let client = AlloyClient::new(url.clone(), false);
            let peers_response = client.get_peers().await?;

            println!("\n{}", "Alloy Cluster Peers".bold().underline());
            println!("Cluster URL: {}\n", url.cyan());

            if peers_response.is_empty() {
                println!("{}", "No peers found".yellow());
                return Ok(());
            }

            let rows: Vec<PeerRow> = peers_response
                .into_iter()
                .map(|peer| PeerRow {
                    name: peer.name,
                    addr: peer.addr,
                    state: peer.state,
                    is_self: if peer.is_self {
                        "✓".to_string()
                    } else {
                        "".to_string()
                    },
                })
                .collect();

            let mut table = Table::new(rows);
            table.with(Style::rounded());
            println!("{}", table);
        }
    }

    Ok(())
}

async fn handle_diagnose_command(
    url: String,
    component: Option<String>,
    errors_only: bool,
    output_format: String,
    verbose: bool,
) -> Result<()> {
    let client = AlloyClient::new(url.clone(), verbose);

    if output_format.to_lowercase() == "json" {
        let report = client.diagnose(component).await?;
        output_json(&report, errors_only)?;
        return Ok(());
    }

    println!("\n{}", "Diagnosing Alloy Targets".bold().underline());
    println!("Instance URL: {}", url.cyan());
    if let Some(ref comp) = component {
        println!("Component Filter: {}", comp.cyan());
    }
    println!();

    let report = client.diagnose(component).await?;

    println!("{}", "Summary".bold());
    println!("─────────────────────────────────");
    println!(
        "Total Targets:     {}",
        report.total_targets.to_string().bold()
    );
    println!(
        "Healthy Targets:   {}",
        report.healthy_targets.to_string().green().bold()
    );
    println!(
        "Unhealthy Targets: {}",
        if report.unhealthy_targets > 0 {
            report.unhealthy_targets.to_string().red().bold()
        } else {
            report.unhealthy_targets.to_string().normal()
        }
    );
    println!();

    if !report.error_summary.is_empty() {
        println!("{}", "Error Summary".bold().red());
        println!("─────────────────────────────────");
        for (error, targets) in &report.error_summary {
            println!("\n{}: {}", "Error".red().bold(), error.yellow());
            println!("Affected targets ({}):", targets.len());
            for target in targets {
                println!("  • {}", target);
            }
        }
        println!();
    }

    if !report.targets.is_empty() {
        let filtered_targets: Vec<_> = if errors_only {
            report
                .targets
                .iter()
                .filter(|t| t.last_error.is_some())
                .collect()
        } else {
            report.targets.iter().collect()
        };

        if !filtered_targets.is_empty() {
            println!("{}", "Target Details".bold());
            println!("─────────────────────────────────\n");

            let rows: Vec<TargetRow> = filtered_targets
                .into_iter()
                .map(|target| {
                    let error_display =
                        target.last_error.clone().unwrap_or_else(|| "-".to_string());

                    let target_url_display =
                        target.target_url.clone().unwrap_or_else(|| "-".to_string());

                    TargetRow {
                        alloy_instance: target.alloy_instance.clone(),
                        component: target.component_id.clone(),
                        target_url: target_url_display,
                        job: target.job.clone(),
                        health: target.health.clone(),
                        last_error: error_display,
                    }
                })
                .collect();

            let mut table = Table::new(rows);
            table.with(Style::rounded());

            let error_col_width = if let Some(size) = termsize::get() {
                ((size.cols as usize) * 60 / 100).clamp(80, 150)
            } else {
                100
            };

            table.with(Modify::new(Columns::new(5..6)).with(Width::wrap(error_col_width)));
            println!("{}", table);
        } else if errors_only {
            println!("{}", "No targets with errors found!".green());
        }
    } else {
        println!("{}", "No prometheus.scrape components found".yellow());
    }

    Ok(())
}

fn output_json(report: &super::types::DiagnosticReport, errors_only: bool) -> Result<()> {
    use serde_json::json;

    let filtered_targets: Vec<_> = if errors_only {
        report
            .targets
            .iter()
            .filter(|t| t.last_error.is_some())
            .collect()
    } else {
        report.targets.iter().collect()
    };

    let targets_json: Vec<_> = filtered_targets
        .into_iter()
        .map(|target| {
            json!({
                "alloy_instance": target.alloy_instance,
                "component_id": target.component_id,
                "job": target.job,
                "target_url": target.target_url,
                "health": target.health,
                "last_error": target.last_error,
            })
        })
        .collect();

    let output = json!({
        "summary": {
            "total_targets": report.total_targets,
            "healthy_targets": report.healthy_targets,
            "unhealthy_targets": report.unhealthy_targets,
        },
        "error_summary": report.error_summary,
        "targets": targets_json,
    });

    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
