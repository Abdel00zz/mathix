//! `json_engine::pedagogy` — Cerveau pédagogique avancé pour la progression réelle en lecture de fiche.
//!
//! Combine quatre piliers cognitifs pondérés adaptativement selon la topologie de la fiche :
//! 1. **Rappel actif (`active_recall`)** : blancs (`\blank{…}`) pondérés par niveau cognitif
//!    (preuve/méthode > théorème/définition > application selon difficulté > texte), avec
//!    détection de cadence anti-clic-spam et bonus d'étendue multi-sections.
//! 2. **Exploration socratique (`exploration`)** : blocs révélables (`<details>`), applications
//!    guidées et explorations en Mode Focus.
//! 3. **Parcours de lecture (`reading`)** : profondeur de défilement + couverture réelle des
//!    sections, amortis contre le défilement précipité sans attention.
//! 4. **Engagement actif (`engagement`)** : courbe asymptotique de temps actif non-inactif,
//!    accélérée naturellement si l'élève démontre une maîtrise rapide par les blancs et blocs.

use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

const BLANK_CMDS: &[&str] = &["\\blank", "\\blanck", "\\balck", "\\reveal", "\\hide"];

/// Hash déterministe FNV-1a 32 bits du chemin canonique de la fiche (8 caractères hex).
/// Évite toute collision d'identifiants de blancs entre plusieurs fiches d'un même chapitre.
pub fn sheet_hash(path: &str) -> String {
    let clean = path.trim().trim_start_matches('/');
    let mut h: u32 = 0x811c_9dc5;
    for b in clean.as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    format!("{h:08x}")
}

/// Construit l'identifiant stable d'un blanc dans une fiche (`b:<hash>:<blkIdx>:<localIdx>`).
pub fn blank_id(sheet_h: &str, blk_idx: usize, local_idx: usize) -> String {
    format!("b:{sheet_h}:{blk_idx}:{local_idx}")
}

/// Préfixe de tous les blancs appartenant à une fiche donnée.
pub fn blank_prefix(sheet_h: &str) -> String {
    format!("b:{sheet_h}:")
}

/// Catégorie cognitive d'un blanc (détermine son poids pédagogique).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlankKind {
    MethodProof,
    CoreConcept,
    Application(u8),
    General,
}

impl BlankKind {
    pub fn weight(self) -> f64 {
        match self {
            BlankKind::MethodProof => 1.35,
            BlankKind::CoreConcept => 1.25,
            BlankKind::Application(diff) => 1.0 + 0.15 * (diff.saturating_sub(1).min(2) as f64),
            BlankKind::General => 0.90,
        }
    }
}

#[derive(Clone, Debug)]
pub struct BlankNode {
    pub bid: String,
    pub blk_idx: usize,
    pub sec_idx: usize,
    pub weight: f64,
    pub kind: BlankKind,
}

#[derive(Clone, Debug)]
pub struct InteractiveBlock {
    pub blk_idx: usize,
    pub sec_idx: usize,
    pub weight: f64,
    pub is_application: bool,
}

#[derive(Clone, Debug)]
pub struct SheetTopology {
    pub sheet_hash: String,
    pub estimated_minutes: u32,
    pub total_sections: usize,
    pub blank_sections: usize,
    pub blanks: Vec<BlankNode>,
    pub interactive_blocks: Vec<InteractiveBlock>,
}

/// Signaux pédagogiques persistés par fiche (compatibles fusion CRDT monotone).
#[derive(Clone, Debug, Default)]
pub struct RevisionSignals {
    pub scroll_pct: u32,
    pub active_sec: u32,
    pub opened_blocks: BTreeSet<usize>,
    pub focus_blocks: BTreeSet<usize>,
    pub visited_sections: BTreeSet<usize>,
    /// Qualité pédagogique par blanc travaillé (`0.45..=1.0`), monotone.
    pub blank_quality: BTreeMap<String, f64>,
    pub manual_done: bool,
}

impl RevisionSignals {
    pub fn from_value(v: Option<&Value>) -> Self {
        let Some(obj) = v.and_then(Value::as_object) else {
            return Self::default();
        };
        let scroll_pct = obj
            .get("scrollPct")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .min(100) as u32;
        let active_sec = obj
            .get("activeSec")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .min(86_400) as u32;
        let opened_blocks = parse_usize_set(obj.get("openedBlocks"));
        let focus_blocks = parse_usize_set(obj.get("focusBlocks"));
        let visited_sections = parse_usize_set(obj.get("visitedSections"));
        let mut blank_quality = BTreeMap::new();
        if let Some(bq) = obj.get("blankQuality").and_then(Value::as_object) {
            for (bid, qv) in bq {
                if let Some(q) = qv.as_f64()
                    && q.is_finite() && q > 0.0 {
                        blank_quality.insert(bid.clone(), q.clamp(0.45, 1.0));
                    }
            }
        }
        let manual_done = obj
            .get("manualDone")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Self {
            scroll_pct,
            active_sec,
            opened_blocks,
            focus_blocks,
            visited_sections,
            blank_quality,
            manual_done,
        }
    }

    pub fn to_value(&self) -> Value {
        let mut bq = Map::new();
        for (bid, q) in &self.blank_quality {
            // Arrondi au centième pour JSON compact et déterministe
            let rounded = (q.clamp(0.45, 1.0) * 100.0).round() / 100.0;
            bq.insert(bid.clone(), json!(rounded));
        }
        json!({
            "scrollPct": self.scroll_pct.min(100),
            "activeSec": self.active_sec.min(86_400),
            "openedBlocks": self.opened_blocks.iter().copied().collect::<Vec<_>>(),
            "focusBlocks": self.focus_blocks.iter().copied().collect::<Vec<_>>(),
            "visitedSections": self.visited_sections.iter().copied().collect::<Vec<_>>(),
            "blankQuality": Value::Object(bq),
            "manualDone": self.manual_done,
        })
    }

    /// Enregistre le dévoilement d'un blanc avec analyse de cadence anti-spam.
    /// Retourne la qualité retenue (`0.45..=1.0`).
    pub fn record_blank_reveal(&mut self, bid: &str, dt_ms: Option<u64>) -> f64 {
        let cadence_q = cadence_quality(dt_ms);
        let entry = self.blank_quality.entry(bid.to_string()).or_insert(0.0);
        if *entry == 0.0 {
            *entry = cadence_q;
        } else if dt_ms.map(|d| d >= 800).unwrap_or(true) {
            // Re-test délibéré : renforce la qualité de mémorisation jusqu'à 1.0
            *entry = (*entry + 0.25).min(1.0).max(cadence_q);
        } else {
            *entry = entry.max(cadence_q);
        }
        *entry
    }

    /// Enregistre la lecture d'une durée active (en secondes) et fait mûrir doucement
    /// les blancs cliqués vite lorsque l'élève passe réellement du temps à lire la fiche.
    pub fn add_active_seconds(&mut self, delta_sec: u32) {
        if delta_sec == 0 {
            return;
        }
        self.active_sec = self.active_sec.saturating_add(delta_sec).min(86_400);
        if self.active_sec >= 25 && delta_sec >= 5 {
            for q in self.blank_quality.values_mut() {
                if *q < 1.0 {
                    *q = (*q + 0.08).min(1.0);
                }
            }
        }
    }
}

/// Qualité cognitive d'un dévoilement de blanc selon l'intervalle depuis le clic précédent.
pub fn cadence_quality(dt_ms: Option<u64>) -> f64 {
    match dt_ms {
        None => 1.0,
        Some(dt) if dt >= 450 => 1.0,
        Some(dt) if dt >= 200 => 0.72,
        Some(_) => 0.45,
    }
}

#[derive(Clone, Debug)]
pub struct PedagogicalAssessment {
    pub pct: u64,
    pub blanks_worked: usize,
    pub blanks_total: usize,
    pub blanks_weighted_pct: u32,
    pub blocks_explored: usize,
    pub blocks_total: usize,
    pub exploration_pct: u32,
    pub reading_pct: u32,
    pub engagement_pct: u32,
    pub mastery_stage: &'static str,
    pub summary_tooltip: String,
}

impl PedagogicalAssessment {
    pub fn to_value(&self) -> Value {
        json!({
            "pct": self.pct,
            "blanksWorked": self.blanks_worked,
            "blanksTotal": self.blanks_total,
            "blanksWeightedPct": self.blanks_weighted_pct,
            "blocksExplored": self.blocks_explored,
            "blocksTotal": self.blocks_total,
            "explorationPct": self.exploration_pct,
            "readingPct": self.reading_pct,
            "engagementPct": self.engagement_pct,
            "masteryStage": self.mastery_stage,
            "tooltip": self.summary_tooltip,
        })
    }
}

fn canonical_block_type(raw: &str) -> String {
    let k = raw.trim().to_lowercase();
    match k.as_str() {
        "définition" | "def" | "vocabulaire" | "notation" => "definition",
        "théorème" | "thm" => "theorem",
        "propriété" | "prop" => "property",
        "proposition" => "proposition",
        "lemme" => "lemma",
        "corollaire" => "corollary",
        "méthode" | "methode" | "technique" | "algorithme" => "method",
        "démonstration" | "preuve" => "proof",
        "exemple" | "exemples" => "example",
        "exercice" | "application" | "exercice_application" | "exercice-application" => "application",
        "remarque" | "remarques" | "observation" => "remark",
        "attention" | "piège" | "piege" | "erreur" | "mise_en_garde" => "warning",
        "astuce" | "conseil" | "intuition" => "tip",
        "rappel" | "prerequis" | "prérequis" => "recall",
        "résumé" | "resume" | "synthese" | "synthèse" | "bilan" => "summary",
        "formule" | "formulaire" => "formula",
        "histoire" | "historique" | "contexte" | "culture" => "history",
        "objectif" | "objectifs" => "objective",
        "cela_permet_de" => "cela_permet_de",
        "indice" | "indication" => "hint",
        "solution" | "corrige" | "corrigé" | "correction" => "solution",
        "probleme" | "problème" | "enonce" | "énoncé" => "problem",
        "intro" | "introduction" => "intro",
        "explanation" | "text" | "paragraph" => "text",
        _ => return k,
    }
    .to_string()
}

fn blank_kind_for(ctype: &str, difficulty: u8) -> BlankKind {
    match ctype {
        "method" | "proof" | "summary" | "solution" | "hint" => BlankKind::MethodProof,
        "definition" | "theorem" | "property" | "proposition" | "lemma" | "corollary" | "formula" => {
            BlankKind::CoreConcept
        }
        "application" | "example" => BlankKind::Application(difficulty.clamp(1, 3)),
        _ => BlankKind::General,
    }
}

fn is_socratic_block(ctype: &str) -> bool {
    matches!(
        ctype,
        "definition"
            | "theorem"
            | "property"
            | "proposition"
            | "lemma"
            | "corollary"
            | "method"
            | "formula"
            | "proof"
            | "recall"
            | "summary"
            | "hint"
            | "solution"
    )
}

fn has_question_split(ctype: &str, content: &str) -> bool {
    matches!(ctype, "application" | "example")
        && (content.contains("\\qst{") || content.contains("\\question{"))
}

fn content_to_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// Compte exactement le nombre d'occurrences de `\blank{…}` (et alias `\blanck`, `\balck`, `\reveal`, `\hide`)
/// dans une chaîne LaTeX/texte sans confondre avec d'autres macros partageant le même préfixe.
/// Nombre de mots, identique à `split_whitespace().count()` (espaces Unicode
/// compris), mais sans décoder les caractères ASCII un à un.
pub fn count_words(text: &str) -> usize {
    let mut count = 0usize;
    let mut in_word = false;
    let mut rest = text;
    while let Some(&b) = rest.as_bytes().first() {
        let (is_space, len) = if b < 0x80 {
            (matches!(b, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r'), 1)
        } else {
            let c = rest.chars().next().unwrap_or(' ');
            (c.is_whitespace(), c.len_utf8())
        };
        if is_space {
            in_word = false;
        } else if !in_word {
            in_word = true;
            count += 1;
        }
        rest = &rest[len..];
    }
    count
}

pub fn count_blanks_in_text(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut count = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            let rest = &text[i..];
            let mut matched_len = 0usize;
            for cmd in BLANK_CMDS {
                if let Some(after) = rest.strip_prefix(cmd) {
                    let trimmed = after.trim_start();
                    if trimmed.starts_with('{') {
                        matched_len = cmd.len();
                        break;
                    }
                }
            }
            if matched_len > 0 {
                count += 1;
                i += matched_len;
                continue;
            }
        }
        i += 1;
    }
    count
}

/// Analyse la topologie pédagogique complète d'une fiche de révision JSON.
/// Si `dom_blank_counts` est fourni (carte `blk_idx -> nombre réel de .math-blank rendus`),
/// il prévaut bloc par bloc pour garantir une correspondance 100 % exacte avec le DOM.
pub fn extract_sheet_topology(
    doc: &Value,
    sheet_path: &str,
    dom_blank_counts: Option<&BTreeMap<usize, usize>>,
) -> SheetTopology {
    if crate::express::is_express(doc) {
        return extract_express_topology(doc, sheet_path);
    }
    let sh = sheet_hash(sheet_path);
    let sections = doc
        .get("sections")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();

    let mut blanks = Vec::new();
    let mut interactive_blocks = Vec::new();
    let mut blank_sec_set = BTreeSet::new();
    let mut total_words = 0usize;
    let mut total_formulas = 0usize;
    let mut global_blk_idx = 0usize;
    let mut non_empty_sections = 0usize;

    let is_problem = sheet_path.contains("/problemes/")
        || doc
            .get("header")
            .and_then(|h| h.get("category"))
            .and_then(Value::as_str)
            == Some("probleme");

    for (sec_idx, sec) in sections.iter().enumerate() {
        let blocks = sec
            .get("blocks")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let sec_intro = sec.get("intro").and_then(Value::as_str).unwrap_or("");
        if !blocks.is_empty() || !sec_intro.is_empty() {
            non_empty_sections += 1;
        }
        total_words += count_words(sec_intro);

        // Blancs éventuels dans sec_intro (index bloc 0)
        let intro_blanks = dom_blank_counts
            .and_then(|m| m.get(&0))
            .copied()
            .unwrap_or_else(|| if sec_idx == 0 { count_blanks_in_text(sec_intro) } else { 0 });
        if sec_idx == 0 && intro_blanks > 0 {
            blank_sec_set.insert(sec_idx);
            for li in 0..intro_blanks {
                blanks.push(BlankNode {
                    bid: blank_id(&sh, 0, li),
                    blk_idx: 0,
                    sec_idx,
                    weight: BlankKind::General.weight(),
                    kind: BlankKind::General,
                });
            }
        }

        for blk in blocks {
            global_blk_idx += 1;
            let raw_type = blk.get("type").and_then(Value::as_str).unwrap_or("text");
            let ctype = canonical_block_type(raw_type);
            let difficulty = blk
                .get("difficulty")
                .and_then(Value::as_u64)
                .unwrap_or(1)
                .clamp(1, 3) as u8;
            let content = content_to_text(blk.get("content").unwrap_or(&Value::Null));

            total_words += count_words(&content);
            total_formulas += content.matches("$$").count() / 2 + content.matches("\\begin{align").count();

            let is_plain_problem = is_problem && matches!(ctype.as_str(), "problem" | "text" | "intro");
            if !is_plain_problem {
                if has_question_split(&ctype, &content) {
                    interactive_blocks.push(InteractiveBlock {
                        blk_idx: global_blk_idx,
                        sec_idx,
                        weight: 1.30,
                        is_application: true,
                    });
                } else if is_socratic_block(&ctype) {
                    interactive_blocks.push(InteractiveBlock {
                        blk_idx: global_blk_idx,
                        sec_idx,
                        weight: 1.00,
                        is_application: false,
                    });
                } else if ctype == "warning" {
                    interactive_blocks.push(InteractiveBlock {
                        blk_idx: global_blk_idx,
                        sec_idx,
                        weight: 1.10,
                        is_application: false,
                    });
                }
            }

            let blk_blanks = dom_blank_counts
                .and_then(|m| m.get(&global_blk_idx))
                .copied()
                .unwrap_or_else(|| count_blanks_in_text(&content));

            if blk_blanks > 0 {
                blank_sec_set.insert(sec_idx);
                let kind = blank_kind_for(&ctype, difficulty);
                let w = kind.weight();
                for li in 0..blk_blanks {
                    blanks.push(BlankNode {
                        bid: blank_id(&sh, global_blk_idx, li),
                        blk_idx: global_blk_idx,
                        sec_idx,
                        weight: w,
                        kind,
                    });
                }
            }
        }
    }

    // Estimation réaliste de lecture (en minutes, alignée sur socratic::compute_reading_metrics)
    let est_sec = (total_words as f64 / 3.2)
        + (total_formulas as f64) * 14.0
        + (blanks.len() as f64) * 5.0;
    let estimated_minutes = ((est_sec / 60.0).ceil() as u32).clamp(1, 45);

    SheetTopology {
        sheet_hash: sh,
        estimated_minutes,
        total_sections: non_empty_sections,
        blank_sections: blank_sec_set.len(),
        blanks,
        interactive_blocks,
    }
}

/// Identifiant de progression d'un trou nommé d'une fiche express (`b:<hash>:<bloc>:<nom>`) :
/// même préfixe que les fiches classiques, le rang du bloc reste lisible par les signaux.
pub fn express_blank_id(sheet_h: &str, blk_idx: usize, name: &str) -> String {
    format!("b:{sheet_h}:{blk_idx}:{name}")
}

/// Topologie d'une fiche express : les trous du cours (hors corrections) portent la
/// progression ; chaque application corrigée pas à pas est un bloc interactif.
fn extract_express_topology(doc: &Value, sheet_path: &str) -> SheetTopology {
    let sh = sheet_hash(sheet_path);
    let named = crate::express::assign_blank_ids(doc);
    let sections = named["sections"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut kinds: BTreeMap<usize, BlankKind> = BTreeMap::new();
    let mut interactive_blocks = Vec::new();
    let mut total_words = 0usize;
    let mut total_formulas = 0usize;
    let mut g = 0usize;
    let mut non_empty_sections = 0usize;
    for (si, sec) in sections.iter().enumerate() {
        let blocks = sec["blocks"].as_array().map(Vec::as_slice).unwrap_or_default();
        if !blocks.is_empty() {
            non_empty_sections += 1;
        }
        for blk in blocks {
            g += 1;
            let kind = match blk["type"].as_str().unwrap_or("") {
                "idee" => BlankKind::CoreConcept,
                "cadre" => BlankKind::MethodProof,
                _ => BlankKind::Application(2),
            };
            let rang = crate::express::rang(blk, g);
            kinds.insert(rang, kind);
            if crate::express_types::a_solution(blk["type"].as_str().unwrap_or("")) {
                interactive_blocks.push(InteractiveBlock { blk_idx: rang, sec_idx: si, weight: 1.30, is_application: true });
            }
            for (text, _) in crate::express::block_texts(blk) {
                total_words += count_words(text);
                total_formulas += text.matches('$').count() / 6;
            }
        }
    }
    let mut blank_sec_set = BTreeSet::new();
    let blanks: Vec<BlankNode> = crate::express::all_blanks(&named)
        .into_iter()
        .filter(|b| !b.in_solution)
        .map(|b| {
            blank_sec_set.insert(b.sec_idx);
            let kind = kinds.get(&b.blk_idx).copied().unwrap_or(BlankKind::General);
            BlankNode { bid: express_blank_id(&sh, b.blk_idx, &b.id), blk_idx: b.blk_idx, sec_idx: b.sec_idx, weight: kind.weight(), kind }
        })
        .collect();
    let est_sec = (total_words as f64 / 3.2) + (total_formulas as f64) * 14.0 + (blanks.len() as f64) * 5.0;
    SheetTopology {
        sheet_hash: sh,
        estimated_minutes: ((est_sec / 60.0).ceil() as u32).clamp(1, 60),
        total_sections: non_empty_sections,
        blank_sections: blank_sec_set.len(),
        blanks,
        interactive_blocks,
    }
}

/// Évalue la progression réelle et pédagogique d'une fiche de révision.
///
/// - `revealed_blanks`: blancs actuellement révélés dans le store (`blanks` map) pour compatibilité
///   avec les anciens enregistrements ou la synchronisation cloud.
/// - `legacy_floor_pct`: pourcentage déjà enregistré (`sheets[path]`) afin de préserver la
///   monotonie stricte des progressions historiques.
pub fn evaluate_revision_progress(
    topo: &SheetTopology,
    signals: &RevisionSignals,
    revealed_blanks: &BTreeSet<String>,
    legacy_floor_pct: u64,
) -> PedagogicalAssessment {
    let blanks_total = topo.blanks.len();
    let blocks_total = topo.interactive_blocks.len();

    // 1. Pilier Rappel Actif (fill-in-the-blanks pondérés + étendue multi-sections)
    let mut total_blank_w = 0.0f64;
    let mut earned_blank_w = 0.0f64;
    let mut blanks_worked = 0usize;
    let mut worked_blank_secs = BTreeSet::new();

    for b in &topo.blanks {
        total_blank_w += b.weight;
        let q_sig = signals.blank_quality.get(&b.bid).copied().unwrap_or(0.0);
        let q_rev = if revealed_blanks.contains(&b.bid) { 1.0 } else { 0.0 };
        let q = q_sig.max(q_rev);
        if q > 0.0 {
            blanks_worked += 1;
            earned_blank_w += b.weight * q.clamp(0.45, 1.0);
            worked_blank_secs.insert(b.sec_idx);
        }
    }

    let raw_blank_ratio = if total_blank_w > 0.0 {
        (earned_blank_w / total_blank_w).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let s_blanks = if blanks_total == 0 {
        0.0
    } else if topo.blank_sections >= 2 {
        let sec_cov = (worked_blank_secs.len() as f64 / topo.blank_sections as f64).clamp(0.0, 1.0);
        (0.90 * raw_blank_ratio + 0.10 * raw_blank_ratio * sec_cov).clamp(0.0, 1.0)
    } else {
        raw_blank_ratio
    };

    // 2. Pilier Exploration Socratique & Applications
    let mut total_blk_w = 0.0f64;
    let mut earned_blk_w = 0.0f64;
    let mut blocks_explored = 0usize;
    for blk in &topo.interactive_blocks {
        total_blk_w += blk.weight;
        let in_focus = signals.focus_blocks.contains(&blk.blk_idx);
        let in_open = signals.opened_blocks.contains(&blk.blk_idx);
        if in_focus {
            blocks_explored += 1;
            earned_blk_w += blk.weight * 1.15;
        } else if in_open {
            blocks_explored += 1;
            earned_blk_w += blk.weight;
        }
    }
    let s_explore = if total_blk_w > 0.0 {
        (earned_blk_w / total_blk_w).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // 3. Pilier Parcours de Lecture (scroll + sections visitées + amortisseur anti-défilement éclair)
    let scroll_ratio = (signals.scroll_pct as f64 / 100.0).clamp(0.0, 1.0);
    let base_read = if topo.total_sections >= 2 {
        let sec_ratio = (signals.visited_sections.len() as f64 / topo.total_sections as f64).clamp(0.0, 1.0);
        // Si l'élève a déjà scrolé (ex: ancien état sans visitedSections), scroll_ratio soutient sec_ratio
        let eff_sec = sec_ratio.max(scroll_ratio * 0.75);
        (0.62 * scroll_ratio + 0.38 * eff_sec).clamp(0.0, 1.0)
    } else {
        scroll_ratio
    };
    let s_read = if signals.scroll_pct >= 65
        && signals.active_sec < 8
        && blanks_worked == 0
        && blocks_explored == 0
    {
        let pace = 0.55 + 0.45 * (signals.active_sec as f64 / 8.0);
        (base_read * pace).clamp(0.0, 1.0)
    } else {
        base_read
    };

    // 4. Pilier Engagement Actif (courbe asymptotique + synergie d'activité + accélération maîtrise)
    let expected_sec = ((topo.estimated_minutes as f64) * 60.0 * 0.40).clamp(30.0, 360.0);
    let time_curve = 1.0 - (-(signals.active_sec as f64) / (0.42 * expected_sec)).exp();
    let interaction_evidence = s_blanks.max(s_explore).max(scroll_ratio);
    let passive_cap = if interaction_evidence < 0.08 {
        0.25
    } else {
        (0.25 + 0.75 * (interaction_evidence / 0.35).min(1.0)).min(1.0)
    };
    let mut s_engage = (time_curve * passive_cap).clamp(0.0, 1.0);
    // Un élève rapide qui résout réellement les blancs et explore la fiche n'est pas freiné par l'horloge
    let mastery_evidence = if blanks_total > 0 && blocks_total > 0 {
        0.55 * s_blanks + 0.25 * s_explore + 0.20 * s_read
    } else if blanks_total > 0 {
        0.72 * s_blanks + 0.28 * s_read
    } else if blocks_total > 0 {
        0.58 * s_explore + 0.42 * s_read
    } else {
        s_read
    };
    if mastery_evidence >= 0.45 {
        let fast_track = (0.85 * mastery_evidence + 0.15 * time_curve).clamp(0.0, 1.0);
        s_engage = s_engage.max(fast_track);
    }

    // 5. Matrice de pondération adaptative selon la richesse en blancs et blocs interactifs
    let w_blanks = if blanks_total == 0 {
        0.0
    } else {
        let b = blanks_total as f64;
        (0.48 * (b / (b + 3.0)) * 1.12).clamp(0.24, 0.48)
    };
    let rem = 1.0 - w_blanks;
    let (w_explore, w_read, w_engage) = if blocks_total > 0 {
        (0.42 * rem, 0.38 * rem, 0.20 * rem)
    } else {
        (0.0, 0.68 * rem, 0.32 * rem)
    };

    let mut raw_score = 100.0
        * (w_blanks * s_blanks + w_explore * s_explore + w_read * s_read + w_engage * s_engage);

    // 6. Garde-fous pédagogiques anti-triche (plafonds si les blancs n'ont pas été travaillés)
    if blanks_total >= 4 {
        if blanks_worked == 0 {
            raw_score = raw_score.min(36.0);
        } else if s_blanks < 0.50 {
            raw_score = raw_score.min(74.0);
        }
    }

    // Arrondi vers 100 % si l'élève a réellement complété l'essentiel de la fiche
    let organic_complete = if blanks_total > 0 {
        blanks_worked == blanks_total
            && signals.scroll_pct >= 85
            && (blocks_total == 0 || s_explore >= 0.75)
            && raw_score >= 94.0
    } else if blocks_total > 0 {
        s_explore >= 0.90 && signals.scroll_pct >= 85 && raw_score >= 94.0
    } else {
        signals.scroll_pct >= 95 && s_engage >= 0.65 && raw_score >= 94.0
    };

    let computed_pct = if signals.manual_done || organic_complete {
        100
    } else {
        // Plancher minimal de 3 % dès l'ouverture (évite l'ancien 15 % gratuit)
        (raw_score.round() as u64).clamp(3, 99)
    };

    let pct = computed_pct.max(legacy_floor_pct.min(100)).min(100);

    let blanks_weighted_pct = (s_blanks * 100.0).round().clamp(0.0, 100.0) as u32;
    let exploration_pct = (s_explore * 100.0).round().clamp(0.0, 100.0) as u32;
    let reading_pct = (s_read * 100.0).round().clamp(0.0, 100.0) as u32;
    let engagement_pct = (s_engage * 100.0).round().clamp(0.0, 100.0) as u32;

    let mastery_stage = match pct {
        0..=14 => "decouverte",
        15..=44 => "exploration",
        45..=74 => "pratique",
        75..=94 => "consolide",
        _ => "maitrise",
    };

    let summary_tooltip = build_tooltip(
        pct,
        blanks_worked,
        blanks_total,
        blocks_explored,
        blocks_total,
        reading_pct,
    );

    PedagogicalAssessment {
        pct,
        blanks_worked,
        blanks_total,
        blanks_weighted_pct,
        blocks_explored,
        blocks_total,
        exploration_pct,
        reading_pct,
        engagement_pct,
        mastery_stage,
        summary_tooltip,
    }
}

fn build_tooltip(
    pct: u64,
    blanks_worked: usize,
    blanks_total: usize,
    blocks_explored: usize,
    blocks_total: usize,
    reading_pct: u32,
) -> String {
    let mut parts = vec![format!("Progression réelle : {pct} %")];
    if blanks_total > 0 {
        parts.push(format!("Blancs travaillés : {blanks_worked}/{blanks_total}"));
    }
    if blocks_total > 0 {
        parts.push(format!("Blocs explorés : {blocks_explored}/{blocks_total}"));
    }
    parts.push(format!("Lecture : {reading_pct} %"));
    parts.join(" · ")
}

fn parse_usize_set(v: Option<&Value>) -> BTreeSet<usize> {
    let mut set = BTreeSet::new();
    if let Some(arr) = v.and_then(Value::as_array) {
        for item in arr {
            if let Some(n) = item.as_u64() {
                set.insert(n as usize);
            }
        }
    }
    set
}

/// Fusion CRDT monotone de deux objets `signals` par fiche.
pub fn merge_signals_value(local: Option<&Value>, remote: Option<&Value>) -> Value {
    let a = RevisionSignals::from_value(local);
    let b = RevisionSignals::from_value(remote);
    let mut out = RevisionSignals {
        scroll_pct: a.scroll_pct.max(b.scroll_pct),
        active_sec: a.active_sec.max(b.active_sec),
        opened_blocks: a.opened_blocks.union(&b.opened_blocks).copied().collect(),
        focus_blocks: a.focus_blocks.union(&b.focus_blocks).copied().collect(),
        visited_sections: a.visited_sections.union(&b.visited_sections).copied().collect(),
        blank_quality: a.blank_quality,
        manual_done: a.manual_done || b.manual_done,
    };
    for (bid, q) in b.blank_quality {
        let entry = out.blank_quality.entry(bid).or_insert(0.0);
        if q > *entry {
            *entry = q;
        }
    }
    let mut val = out.to_value();
    let local_bt = local.and_then(|v| v.get("blanksTotal")).and_then(Value::as_u64);
    let remote_bt = remote.and_then(|v| v.get("blanksTotal")).and_then(Value::as_u64);
    if let Some(bt) = match (local_bt, remote_bt) {
        (Some(x), Some(y)) => Some(x.max(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
        && let Some(m) = val.as_object_mut() {
            m.insert("blanksTotal".into(), json!(bt));
        }
    val
}

/// Opération JSON `revision-brain` dispatchée depuis `json_engine::dispatch`.
pub fn op_revision_brain(req: &Value) -> Value {
    let doc = req.get("doc").or_else(|| req.get("json")).unwrap_or(&Value::Null);
    let path = req.get("path").and_then(Value::as_str).unwrap_or("");
    let signals = RevisionSignals::from_value(req.get("signals"));
    let legacy_floor = req.get("legacyFloorPct").and_then(Value::as_u64).unwrap_or(0);

    let mut revealed = BTreeSet::new();
    if let Some(arr) = req.get("revealedBlanks").and_then(Value::as_array) {
        for v in arr {
            if let Some(s) = v.as_str() {
                revealed.insert(s.to_string());
            }
        }
    } else if let Some(obj) = req.get("revealedBlanks").and_then(Value::as_object) {
        for (k, v) in obj {
            if v.as_bool() == Some(true) {
                revealed.insert(k.clone());
            }
        }
    }

    let dom_counts: Option<BTreeMap<usize, usize>> = req
        .get("domBlankCounts")
        .and_then(Value::as_object)
        .map(|m| {
            m.iter()
                .filter_map(|(k, v)| Some((k.parse::<usize>().ok()?, v.as_u64()? as usize)))
                .collect()
        });

    let topo = extract_sheet_topology(doc, path, dom_counts.as_ref());
    let assessment = evaluate_revision_progress(&topo, &signals, &revealed, legacy_floor);
    json!({
        "ok": true,
        "engine": "json",
        "sheetHash": topo.sheet_hash,
        "estimatedMinutes": topo.estimated_minutes,
        "assessment": assessment.to_value(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_words_matches_split_whitespace() {
        for t in ["", "  ", "un", " deux  mots ", "a\tb\nc\u{0B}d", "Soit\u{00A0}f définie sur ℝ\u{2009}: x ↦ x²", "é è  ê\r\n"] {
            assert_eq!(count_words(t), t.split_whitespace().count(), "{t:?}");
        }
    }

    fn sample_rich_sheet() -> Value {
        json!({
            "header": { "title": "Nombres complexes · Révision Express" },
            "sections": [
                {
                    "title": "Forme algébrique",
                    "blocks": [
                        {
                            "type": "definition",
                            "title": "Définition",
                            "content": "Tout complexe s'écrit $z = \\blank{a+ib}$ avec $i^2 = \\blank{-1}$."
                        },
                        {
                            "type": "application",
                            "difficulty": 1,
                            "content": "\\qst{Calculer $z_1$.} On obtient $\\blank{-5-i}$ et $\\blank{i}$."
                        }
                    ]
                },
                {
                    "title": "Conjugué et module",
                    "blocks": [
                        {
                            "type": "theorem",
                            "title": "Module",
                            "content": "$|z| = \\blank{\\sqrt{x^2+y^2}}$ et $|zz'| = \\blank{|z||z'|}$."
                        },
                        {
                            "type": "proof",
                            "title": "Démonstration",
                            "content": "Comme $z\\overline{z} = \\blank{x^2+y^2}$, on déduit $\\blank{|z|^2}$."
                        },
                        {
                            "type": "application",
                            "difficulty": 3,
                            "content": "\\qst{Montrer que $u+v$ est réel.} $\\overline{u} = \\blank{v}$ donc $\\blank{2\\operatorname{Re}(u)}$."
                        }
                    ]
                }
            ]
        })
    }

    #[test]
    fn extracts_topology_and_cognitive_weights_accurately() {
        let doc = sample_rich_sheet();
        let topo = extract_sheet_topology(&doc, "data/2bac/cplx/rev.json", None);
        assert_eq!(topo.blanks.len(), 10);
        assert_eq!(topo.total_sections, 2);
        assert_eq!(topo.blank_sections, 2);
        assert_eq!(topo.interactive_blocks.len(), 5);
        // Proof blanks (1.35) > Definition/Theorem blanks (1.25) > Diff-1 App blanks (1.0)
        assert_eq!(topo.blanks[0].kind, BlankKind::CoreConcept);
        assert!((topo.blanks[0].weight - 1.25).abs() < 1e-9);
        assert_eq!(topo.blanks[2].kind, BlankKind::Application(1));
        assert!((topo.blanks[2].weight - 1.0).abs() < 1e-9);
        assert_eq!(topo.blanks[6].kind, BlankKind::MethodProof);
        assert!((topo.blanks[6].weight - 1.35).abs() < 1e-9);
        assert_eq!(topo.blanks[8].kind, BlankKind::Application(3));
        assert!((topo.blanks[8].weight - 1.30).abs() < 1e-9);
    }

    #[test]
    fn scroll_only_is_strictly_capped_when_blanks_exist() {
        let doc = sample_rich_sheet();
        let topo = extract_sheet_topology(&doc, "data/2bac/cplx/rev.json", None);

        // Ouverture simple = 3 % (pas 15 % gratuits)
        let init = evaluate_revision_progress(&topo, &RevisionSignals::default(), &BTreeSet::new(), 0);
        assert_eq!(init.pct, 3);

        // Scroll éclair à 100 % sans aucun blanc ni bloc ouvert
        let mut fast_scroll = RevisionSignals::default();
        fast_scroll.scroll_pct = 100;
        fast_scroll.visited_sections.extend([0, 1]);
        let r_fast = evaluate_revision_progress(&topo, &fast_scroll, &BTreeSet::new(), 0);
        assert!(r_fast.pct <= 22, "scroll éclair trop généreux : {}", r_fast.pct);

        // Même après 120s et tous les blocs ouverts, 0 blanc travaillé reste plafonné <= 36 %
        let mut no_blanks = fast_scroll.clone();
        no_blanks.active_sec = 120;
        no_blanks.opened_blocks.extend([1, 2, 3, 4, 5]);
        let r_cap = evaluate_revision_progress(&topo, &no_blanks, &BTreeSet::new(), 0);
        assert!(r_cap.pct <= 36, "plafond 0-blanc non respecté : {}", r_cap.pct);
    }

    #[test]
    fn deliberate_blanks_increase_score_more_than_spam_clicks() {
        let doc = sample_rich_sheet();
        let topo = extract_sheet_topology(&doc, "data/2bac/cplx/rev.json", None);

        let mut deliberate = RevisionSignals::default();
        deliberate.scroll_pct = 50;
        let mut spam = RevisionSignals::default();
        spam.scroll_pct = 50;

        for b in topo.blanks.iter().take(5) {
            deliberate.record_blank_reveal(&b.bid, Some(1500));
            spam.record_blank_reveal(&b.bid, Some(80));
        }
        let a_delib = evaluate_revision_progress(&topo, &deliberate, &BTreeSet::new(), 0);
        let a_spam = evaluate_revision_progress(&topo, &spam, &BTreeSet::new(), 0);
        assert!(
            a_delib.pct > a_spam.pct + 5,
            "rappel délibéré ({}) devrait nettement dépasser le clic spam ({})",
            a_delib.pct,
            a_spam.pct
        );

        // Re-tester un blanc spammé renforce sa qualité
        let first_bid = &topo.blanks[0].bid;
        let before_q = spam.blank_quality[first_bid];
        let after_q = spam.record_blank_reveal(first_bid, Some(1200));
        assert!(after_q > before_q);
    }

    #[test]
    fn full_engagement_with_all_blanks_reaches_100_organically() {
        let doc = sample_rich_sheet();
        let topo = extract_sheet_topology(&doc, "data/2bac/cplx/rev.json", None);
        let mut sig = RevisionSignals::default();
        sig.scroll_pct = 100;
        sig.visited_sections.extend([0, 1]);
        sig.opened_blocks.extend([1, 2, 3, 4, 5]);
        sig.active_sec = 90;
        for b in &topo.blanks {
            sig.record_blank_reveal(&b.bid, Some(1200));
        }
        let res = evaluate_revision_progress(&topo, &sig, &BTreeSet::new(), 0);
        assert_eq!(res.pct, 100);
        assert_eq!(res.blanks_worked, 10);
        assert_eq!(res.blanks_total, 10);
        assert_eq!(res.mastery_stage, "maitrise");
        assert!(res.summary_tooltip.contains("Blancs travaillés : 10/10"));
    }

    #[test]
    fn zero_blank_sheet_adapts_weights_cleanly() {
        let doc = json!({
            "header": { "title": "Mise à niveau" },
            "sections": [{
                "title": "Rappels",
                "blocks": [
                    { "type": "definition", "content": "Un ensemble fini possède un cardinal." },
                    { "type": "text", "content": "Texte explicatif sans blancs." }
                ]
            }]
        });
        let topo = extract_sheet_topology(&doc, "data/1bac/man/rev.json", None);
        assert_eq!(topo.blanks.len(), 0);
        assert_eq!(topo.interactive_blocks.len(), 1);

        let mut sig = RevisionSignals::default();
        sig.scroll_pct = 100;
        sig.visited_sections.insert(0);
        sig.opened_blocks.insert(1);
        sig.active_sec = 45;
        let res = evaluate_revision_progress(&topo, &sig, &BTreeSet::new(), 0);
        assert_eq!(res.pct, 100);
        assert!(!res.summary_tooltip.contains("Blancs"));
    }

    #[test]
    fn crdt_signals_merge_is_monotonic_and_lossless() {
        let mut a = RevisionSignals::default();
        a.scroll_pct = 40;
        a.active_sec = 30;
        a.opened_blocks.insert(1);
        a.record_blank_reveal("b:12345678:1:0", Some(100)); // 0.45

        let mut b = RevisionSignals::default();
        b.scroll_pct = 85;
        b.active_sec = 15;
        b.opened_blocks.insert(2);
        b.focus_blocks.insert(2);
        b.record_blank_reveal("b:12345678:1:0", Some(1000)); // 1.0
        b.record_blank_reveal("b:12345678:2:0", Some(900)); // 1.0

        let merged_val = merge_signals_value(Some(&a.to_value()), Some(&b.to_value()));
        let merged = RevisionSignals::from_value(Some(&merged_val));
        assert_eq!(merged.scroll_pct, 85);
        assert_eq!(merged.active_sec, 30);
        assert!(merged.opened_blocks.contains(&1) && merged.opened_blocks.contains(&2));
        assert!(merged.focus_blocks.contains(&2));
        assert!((merged.blank_quality["b:12345678:1:0"] - 1.0).abs() < 1e-6);
        assert!((merged.blank_quality["b:12345678:2:0"] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn count_blanks_ignores_unrelated_macros() {
        let txt = r"Soit $\blank{x^2} + \blankspace{3} + \blanck{1} + \reveal{2}$.";
        assert_eq!(count_blanks_in_text(txt), 3);
    }
}
