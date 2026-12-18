//! R5 — nine-section report presentation.

use super::*;

/// Audience of a report presentation.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportAudience {
    /// Full internal version.
    Internal = 1,
    /// Shareable version without internal paths.
    Shareable = 2,
}

/// One report section.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReportSectionView {
    /// Stable section id.
    pub id: &'static str,
    /// Human title.
    pub title: &'static str,
    /// Body lines.
    pub lines: Vec<String>,
}

/// Nine-section report presentation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReportPresentationView {
    /// Audience.
    pub audience: &'static str,
    /// Exactly nine sections.
    pub sections: Vec<ReportSectionView>,
}

impl MissionOrchestrator {
    /// Builds the nine-section presentation.
    #[must_use]
    pub(super) fn report_presentation(&self, audience: ReportAudience) -> ReportPresentationView {
        let coverage = aak_core::compute_global_host_coverage(&self.host_soa);
        let findings = self.current_findings();
        let risk = self
            .stage5
            .perceived_risk
            .map_or("non déclaré".to_owned(), |risk| format!("{risk:?}"));
        let internal = audience == ReportAudience::Internal;
        let actor_label = |actor: Option<u8>| -> String {
            if internal {
                format!("{actor:?}")
            } else {
                match actor {
                    Some(code) => AuthorityContext::role_label(code).to_owned(),
                    None => "rôle non attribué".to_owned(),
                }
            }
        };
        let mut sections = Vec::with_capacity(9);

        sections.push(ReportSectionView {
            id: "synthesis",
            title: "Synthèse et écart de perception",
            lines: vec![
                format!("Ressenti D01 : {risk}."),
                format!(
                    "Résultat de l’audit : couverture {}/{} · seuil {}.",
                    coverage.numerator,
                    coverage.denominator,
                    if coverage.threshold_met {
                        "atteint"
                    } else {
                        "non atteint"
                    }
                ),
                format!(
                    "Constats défavorables prouvés : {}.",
                    coverage.proven_unfavorable_count
                ),
            ],
        });
        sections.push(ReportSectionView {
            id: "identity",
            title: "Identité, périmètre et méthode",
            lines: vec![
                match self.order.recap.as_ref() {
                    Some(recap) if internal => format!(
                        "Commande {} · {} · dirigeant {} · contrat {} · {} document(s) · statut {}.",
                        recap.order_id,
                        recap.company,
                        recap.director,
                        recap.contract_reference,
                        recap.documents,
                        self.order.status.label()
                    ),
                    Some(recap) => format!(
                        "Commande [identifiant opaque] · {} · dirigeant rôle DIRECTOR · contrat {} · {} document(s) · statut {}.",
                        recap.company,
                        recap.contract_reference,
                        recap.documents,
                        self.order.status.label()
                    ),
                    None => format!(
                        "Identité entreprise non disponible (statut commande {}).",
                        self.order.status.label()
                    ),
                },
                if internal {
                    format!(
                        "Mission : {}.",
                        aak_ports::hex_encode(&self.config.audit_id.0)
                    )
                } else {
                    "Mission : [identifiant opaque].".to_owned()
                },
                format!(
                    "Règles : v{} · digest {}.",
                    self.rules.rules_catalog_version(),
                    aak_ports::hex_encode(&self.rules.ruleset_digest())
                ),
                format!(
                    "Qualification EC : {} {} · {} action(s) compilée(s) · preuve {} · build hôte {} · helper {}.",
                    aak_ports::ec_qualification::QUALIFICATION_OS,
                    aak_ports::ec_qualification::QUALIFICATION_BUILD,
                    aak_ports::ec_qualification::QUALIFIED_CODES.len(),
                    self.ec_qualification_digest
                        .map(|digest| aak_ports::hex_encode(&digest))
                        .unwrap_or_else(|| "aucune".to_owned()),
                    if super::lifecycle::host_build_matches_reference() {
                        "concordant"
                    } else {
                        "non concordant"
                    },
                    if self.config.target_os != aak_ports::TargetOs::MacOs
                        || super::lifecycle::macos_helper_path().is_some()
                    {
                        "disponible"
                    } else {
                        "absent"
                    }
                ),
                format!("Build cible : {}.", self.config.target_build),
                "Méthode : collecte locale en lecture seule, règles versionnées, rapport figé."
                    .to_owned(),
            ],
        });
        sections.push(ReportSectionView {
            id: "coverage",
            title: "Couverture et complétude",
            lines: vec![
                format!(
                    "Couverture hôte : {}/{} · seuil atteint={}.",
                    coverage.numerator, coverage.denominator, coverage.threshold_met
                ),
                format!(
                    "Postes inclus : {} · actifs réseau observés : {}.",
                    self.host_soa.included_count, self.network_soa.count
                ),
                "La couverture réseau est calculée séparément et ne compense jamais l’hôte."
                    .to_owned(),
            ],
        });
        sections.push(ReportSectionView {
            id: "parc",
            title: "Parc réseau et cartographie",
            lines: {
                let mut lines = vec![format!(
                    "Pièces : {} · appareils : {}.",
                    self.parc.rooms().len(),
                    self.parc.devices().len()
                )];
                for room in self.parc.rooms() {
                    let devices = self
                        .parc
                        .devices()
                        .iter()
                        .filter(|device| device.room_id == room.id)
                        .count();
                    let room_label = if internal {
                        room.name.clone()
                    } else {
                        format!("Pièce #{}", room.id)
                    };
                    lines.push(format!("{room_label} : {devices} appareil(s)."));
                }
                lines
            },
        });
        sections.push(ReportSectionView {
            id: "hosts",
            title: "Postes audités",
            lines: {
                let mut lines = Vec::new();
                for session in self.host_sessions.sessions() {
                    let host_label = if internal {
                        session.display_name.clone()
                    } else {
                        format!("Poste #{}", session.slot)
                    };
                    lines.push(format!(
                        "{host_label} · état {:?} · statut {:?} · contrôles {}.",
                        self.host_sessions.state(session.slot),
                        session.status,
                        self.host_sessions
                            .record_span(session.slot)
                            .map_or(0, |(_, len)| len)
                    ));
                }
                if lines.is_empty() {
                    lines.push("Aucun poste inclus.".to_owned());
                }
                lines
            },
        });
        sections.push(ReportSectionView {
            id: "findings",
            title: "Constats et priorités",
            lines: {
                let mut lines = Vec::new();
                for finding in &findings {
                    lines.push(format!(
                        "Règle {} · contrôle H{:02} · priorité {} · couvert={} · défavorable={} · hôte {}.",
                        finding.rule_id,
                        finding.control_code,
                        finding.priority_code,
                        finding.covered,
                        finding.unfavorable,
                        if internal {
                            finding
                                .host_asset_id
                                .map_or("non attribué".to_owned(), |host| {
                                    aak_ports::hex_encode(&host)
                                })
                        } else {
                            "hôte attribué".to_owned()
                        }
                    ));
                }
                if lines.is_empty() {
                    lines.push("Aucun constat exploitable.".to_owned());
                }
                lines
            },
        });
        sections.push(ReportSectionView {
            id: "actions",
            title: "Décisions et plan d’action",
            lines: {
                let mut latest_ec: std::collections::BTreeMap<u8, &EcOutcome> =
                    std::collections::BTreeMap::new();
                for outcome in &self.ec_outcomes {
                    latest_ec.insert(u8::from(outcome.remediation), outcome);
                }
                let ec_label = |outcome: &EcOutcome| -> &'static str {
                    if outcome.rolled_back {
                        "retour arrière EC"
                    } else {
                        match outcome.status {
                            RemediationLifecycleStatus::VerifiedSuccess => "EC vérifiée",
                            RemediationLifecycleStatus::AlreadyCompliantNoModification => {
                                "EC déjà conforme"
                            }
                            RemediationLifecycleStatus::VerificationDeferredRebootRequired => {
                                "EC à vérifier après redémarrage"
                            }
                            RemediationLifecycleStatus::CommandSucceededAwaitingVerification => {
                                "EC en attente de vérification"
                            }
                            RemediationLifecycleStatus::RollbackFailed => {
                                "échec de retour arrière EC"
                            }
                            _ => "EC en attente",
                        }
                    }
                };
                let mut lines = Vec::new();
                for action in &self.actions {
                    let justification = if internal {
                        action.decision_justification.as_deref().unwrap_or("")
                    } else {
                        ""
                    };
                    let label = if action.status == ActionBusinessState::Refusee {
                        "non retenue"
                    } else if let Some(code) = action.remediation_id {
                        latest_ec
                            .get(&code)
                            .map_or("EC en attente", |outcome| ec_label(outcome))
                    } else if action.mode == ActionExecutionMode::Am {
                        "AM déclarée"
                    } else if action.mode == ActionExecutionMode::Ec {
                        "EC en attente"
                    } else {
                        "hors V1"
                    };
                    lines.push(format!(
                        "#{} · {:?} · {} · acteur décision {} · justification {}.",
                        action.action_id,
                        action.kind,
                        label,
                        actor_label(action.decided_by),
                        if justification.is_empty() {
                            "non affichée"
                        } else {
                            justification
                        }
                    ));
                }
                for (code, outcome) in &latest_ec {
                    if !self
                        .actions
                        .iter()
                        .any(|action| action.remediation_id == Some(*code))
                    {
                        lines.push(format!(
                            "EC REM{code:02} · {} · preuve {}.",
                            ec_label(outcome),
                            aak_ports::hex_encode(&outcome.evidence_sha)
                        ));
                    }
                }
                if lines.is_empty() {
                    lines.push("Aucune action enregistrée.".to_owned());
                }
                lines
            },
        });
        sections.push(ReportSectionView {
            id: "reserves",
            title: "Réserves, limites et points ouverts",
            lines: {
                let mut lines = vec![
                    "O05 : profil de complétude non arbitré ; les postes restent « À terminer »."
                        .to_owned(),
                    "H23 / CVE : hors produit.".to_owned(),
                    "Les refus, échecs et inconnus restent au dénominateur de couverture."
                        .to_owned(),
                    "Aucune qualification de production n’est revendiquée.".to_owned(),
                ];
                if self.order.status != crate::order::OrderStatus::Verified {
                    lines.push(format!(
                        "Commande non vérifiée : {}.",
                        self.order.status.label()
                    ));
                }
                for action in &self.actions {
                    if matches!(
                        (action.kind, action.status),
                        (
                            aak_core::ActionKind::AcceptationDeRisque,
                            aak_core::ActionBusinessState::Approuvee
                        ) | (
                            aak_core::ActionKind::Report,
                            aak_core::ActionBusinessState::Differee
                        )
                    ) {
                        lines.push(format!(
                            "Réserve action #{} · {:?} · acteur {}.",
                            action.action_id,
                            action.kind,
                            actor_label(action.decided_by)
                        ));
                    }
                }
                lines
            },
        });
        sections.push(ReportSectionView {
            id: "evidence",
            title: "Preuves, journal et validation",
            lines: vec![
                format!(
                    "Candidat : {}.",
                    aak_ports::hex_encode(&self.stage8.view().candidate_digest)
                ),
                match self.order.digest {
                    Some(digest) => format!(
                        "Commande : {} · digest {}.",
                        self.order.status.label(),
                        aak_ports::hex_encode(&digest)
                    ),
                    None => format!("Commande : {}.", self.order.status.label()),
                },
                format!(
                    "Rapport : {:?} · export : {:?} · Backup B : {:?}.",
                    self.stage8.view().report_state,
                    self.stage8.view().export_state,
                    self.stage8.view().backup_b_state
                ),
                "Validation dirigeant requise avant génération du PDF.".to_owned(),
                "Le PDF est statique, sans JavaScript, et signé après publication vérifiée."
                    .to_owned(),
            ],
        });

        ReportPresentationView {
            audience: match audience {
                ReportAudience::Internal => "INTERNAL",
                ReportAudience::Shareable => "SHAREABLE",
            },
            sections,
        }
    }
}
