//! Studio éditorial (`#[cfg(feature = "admin")]`) : édition de fiches, quiz, exercices, médiathèque & import par lot.

use serde_json::{json, Value};

use crate::actions::Action;
use crate::views::admin::render_media_modal;
use crate::views::studio::{
    empty_quiz_question, empty_revision_block, extract_media_list, pack_media_list,
    render_block_media_footer, render_block_media_modal, render_history_modal,
    render_live_preview_ext, render_new_chapter_modal, render_resource_manager_modal,
    revision_ar_coverage, StudioMediaTarget, LATEX_MACROS,
};
use crate::views::studio_express::{err_id, lint_html, render_express_preview, XpStudioCtx};
use crate::views::studio_problemes::{render_new_problem_modal, render_problemes_preview};
use crate::App;
use json_engine::routing::{figures_du_chapitre, index_des_problemes};

/// Ancre de synchronisation éditeur ↔ aperçu pour un pointeur de liste express.
fn xp_sync_key(list_ptr: &str, idx: usize) -> Option<String> {
    let seg: Vec<&str> = list_ptr.trim_start_matches('/').split('/').collect();
    match seg.as_slice() {
        ["sections"] => Some(format!("s-{idx}")),
        ["sections", si, "blocks"] => Some(format!("b-{si}-{idx}")),
        ["sections", si, "blocks", bi, ..] => Some(format!("b-{si}-{bi}")),
        ["sections", si, ..] => Some(format!("s-{si}")),
        ["accueil", ..] => Some("acc".into()),
        _ => None,
    }
}

impl App {
    /// Contexte de l'éditeur express : chapitre, figures du manifeste, consignes partagées.
    pub(crate) fn xp_studio_ctx(&self) -> XpStudioCtx {
        let mut ctx = XpStudioCtx::from_path(self.studio_state.current_path.as_deref().unwrap_or("")).unwrap_or_default();
        if !ctx.class_id.is_empty() {
            let man = self.get_doc(&ctx.manifest_path());
            ctx.read_manifest(man.as_ref());
        }
        ctx.consignes = self.get_doc("data/consignes.json");
        ctx.indices = self.exo_state.open_hints.clone();
        ctx
    }

    /// Contenu ouvert : charge le manifeste du chapitre (ses figures), et les consignes partagées pour une fiche express.
    pub(crate) fn studio_xp_prefetch(&mut self, effs: &mut Vec<Value>) {
        if let Some(c) = XpStudioCtx::from_path(self.studio_state.current_path.as_deref().unwrap_or("")) {
            self.queue_fetch(effs, &c.manifest_path(), true);
        }
        if self.studio_state.kind == "express" {
            self.queue_fetch(effs, "data/consignes.json", true);
        }
    }

    /// Aperçu élève du document en cours (page express réelle pour le format express).
    pub(crate) fn studio_preview_html(&self, doc: &Value) -> String {
        if self.studio_state.kind == "express" {
            let path = self.studio_state.current_path.as_deref().unwrap_or("");
            return render_express_preview(doc, path, &self.xp_studio_ctx(), &self.root_prefix);
        }
        if self.studio_state.kind == "problemes" {
            return render_problemes_preview(doc, &self.studio_state.class_id, &self.store);
        }
        render_live_preview_ext(doc, &self.studio_state.kind, &self.studio_state.base_dir(), &self.root_prefix)
    }

    pub(crate) fn push_studio_media_editor_modal(&self, effs: &mut Vec<Value>) {
        let subj = if self.studio_state.media_subject.is_empty() {
            "Images et figures du contenu".to_string()
        } else {
            format!("Images et figures — {}", self.studio_state.media_subject)
        };
        effs.push(json!({
            "type": "modal",
            "open": true,
            "wide": true,
            "portfolio": false,
            "title": subj,
            "subtitle": "Un fichier de votre ordinateur, la médiathèque, une URL ou une figure TikZ ; puis sa place dans le contenu",
            "body": render_block_media_modal(&self.studio_state, &self.admin_state.media_items, &self.xp_studio_ctx(), &self.root_prefix),
            "footer": render_block_media_footer(self.studio_state.media_draft.len())
        }));
    }

    pub(crate) fn push_studio_resource_manager_modal(&self, effs: &mut Vec<Value>) {
        let Some(ref ch_id) = self.studio_state.res_modal_ch_id else { return };
        let mp = self.class_manifest_path(&self.studio_state.class_id);
        let cdoc = self.get_doc(&mp);
        let ch = cdoc
            .as_ref()
            .and_then(|d| d["chapters"].as_array())
            .and_then(|arr| arr.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str())))
            .cloned();
        let ex_man_path = format!("data/{}/{ch_id}/manifest.json", self.studio_state.class_id);
        let ex_list = self
            .get_doc(&ex_man_path)
            .and_then(|d| d["exercises"].as_array().cloned())
            .or_else(|| self.studio_state.chapter_exercises.get(ch_id).cloned())
            .unwrap_or_default();
        let ch_title = ch
            .as_ref()
            .and_then(|c| c["title"].as_str())
            .unwrap_or(ch_id.as_str());
        effs.push(json!({
            "type": "modal",
            "open": true,
            "wide": true,
            "portfolio": false,
            "title": "Ressources & import JSON du chapitre",
            "subtitle": ch_title,
            "body": render_resource_manager_modal(&self.studio_state, ch.as_ref(), &ex_list),
            "footer": ""
        }));
    }

    pub(crate) fn sync_studio_preview(&mut self, effs: &mut Vec<Value>) {
        if let Some(doc) = self.studio_state.draft_doc.clone() {
            let doc = &doc;
            self.studio_state.raw_json = serde_json::to_string_pretty(doc).unwrap_or_else(|_| doc.to_string());
            let prev_html = self.studio_preview_html(doc);
            if self.studio_state.kind == "express" {
                let msgs = self.xp_studio_ctx().lint(doc);
                effs.push(json!({ "type": "patch", "selector": "#st-xp-lint", "html": lint_html(&msgs) }));
            }
            let ar_cov = if self.studio_state.kind == "revision" {
                Some(revision_ar_coverage(doc))
            } else {
                None
            };
            self.studio_state.recompute_dirty();
            effs.push(json!({ "type": "patch", "selector": "#st-live-preview", "html": prev_html }));
            if let Some((ar_done, ar_total)) = ar_cov {
                let cov_cls = if ar_total > 0 && ar_done == ar_total {
                    " is-done"
                } else if ar_done > 0 {
                    " is-part"
                } else {
                    ""
                };
                effs.push(json!({
                    "type": "patch",
                    "selector": "#st-ar-cov",
                    "html": format!(r#"<span class="st-ar-cov{cov_cls}">AR {ar_done}/{ar_total}</span>"#)
                }));
            }
        }
    }

    pub(crate) fn sync_studio_quiz_count_for_path(&mut self, quiz_path: &str, question_count: usize, effs: &mut Vec<Value>) {
        let clean = Self::canonical_path(quiz_path);
        let parts: Vec<&str> = clean.split('/').collect();
        if parts.len() < 4 || parts[0] != "data" || parts[3] != "quiz" {
            return;
        }
        let cid = parts[1];
        let ch_id = parts[2];
        let class_mp = self.class_manifest_path(cid);
        let Some(mut cdoc) = self.get_doc(&class_mp) else { return };
        let mut changed = false;
        if let Some(ch) = cdoc
            .get_mut("chapters")
            .and_then(Value::as_array_mut)
            .and_then(|arr| arr.iter_mut().find(|c| c["id"].as_str() == Some(ch_id)))
            .and_then(Value::as_object_mut)
        {
            let is_primary = ch
                .get("quizzes")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(|q| q["path"].as_str())
                .map(|p| Self::canonical_path(p) == clean)
                .unwrap_or(false);
            if is_primary && ch.get("quizCount").and_then(Value::as_u64) != Some(question_count as u64) {
                ch.insert("quizCount".into(), json!(question_count));
                changed = true;
            }
        }
        if changed {
            let raw = serde_json::to_string_pretty(&cdoc).unwrap_or_else(|_| cdoc.to_string());
            let mut pe = self.store.publish_override(&class_mp, &raw, "Maj quizCount", self.now_ms);
            effs.append(&mut pe);
            self.data_cache.insert(class_mp, cdoc);
        }
    }

    /// Le titre d'un problème ne s'écrit que dans le problème : la liste le reprend à la publication.
    fn sync_problem_title(&mut self, path: &str, title: &str, effs: &mut Vec<Value>) {
        let Some((dir, _)) = path.rsplit_once('/').filter(|(d, _)| d.ends_with("/problemes")) else { return };
        let index = format!("{dir}/index.json");
        let Some(mut doc) = self.get_doc(&index).filter(|_| index != path) else { return };
        let Some(p) = doc["problemes"].as_array_mut().and_then(|a| a.iter_mut().find(|p| p["path"].as_str() == Some(path))) else { return };
        if p["title"].as_str() == Some(title) {
            return;
        }
        p["title"] = json!(title);
        self.publish_doc(&index, doc, title, effs);
    }

    /// Publie `doc` et le garde en mémoire : l'écran suivant lit la nouvelle version.
    fn publish_doc(&mut self, path: &str, doc: Value, title: &str, effs: &mut Vec<Value>) {
        let raw = serde_json::to_string_pretty(&doc).unwrap_or_default();
        effs.append(&mut self.store.publish_override(path, &raw, title, self.now_ms));
        self.data_cache.insert(path.to_string(), doc);
    }

    pub(crate) fn op_media_result(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        self.admin_state.media_loading = false;
        if req["ok"].as_bool().unwrap_or(false) {
            self.admin_state.media_items = req["files"].as_array().cloned().unwrap_or_default();
            if self.studio_state.media_target.is_some() {
                if self.studio_state.media_pick_gallery {
                    self.push_studio_media_editor_modal(&mut effs);
                }
            } else {
                effs.push(json!({
                    "type": "modal",
                    "open": true,
                    "wide": true,
                    "title": "Médiathèque",
                    "subtitle": "Importez des images (stockage cloud Firestore + compression automatique) ou copiez leur JSON",
                    "body": render_media_modal(&self.admin_state.media_items, false, &self.root_prefix),
                    "footer": ""
                }));
            }
        } else if self.studio_state.media_target.is_none() {
            let err = req["error"].as_str().unwrap_or("Impossible de charger la médiathèque.");
            effs.push(json!({ "type": "toast", "message": err, "tone": "err" }));
        }
        json!({ "ok": true, "effects": effs })
    }

    pub(crate) fn op_media_uploaded(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        if !req["ok"].as_bool().unwrap_or(false) {
            return json!({ "ok": true, "effects": effs });
        }
        let items = req["items"].as_array().map(Vec::as_slice).unwrap_or_default();
        let is_blk = req["target"]["mode"].as_str() == Some("block-editor")
            && self.studio_state.media_target.is_some();
        if is_blk {
            for it in items {
                let url = it["url"].as_str().unwrap_or("");
                if url.is_empty() {
                    continue;
                }
                let name = it["name"].as_str().unwrap_or("Figure");
                let stem = name.rsplit_once('.').map(|(a, _)| a).unwrap_or(name);
                let mut m = serde_json::Map::new();
                m.insert("src".into(), json!(url));
                m.insert("alt".into(), json!(stem));
                m.insert("position".into(), json!("bottom"));
                m.insert("width".into(), json!("68%"));
                m.insert("autoFit".into(), json!(true));
                if let Some(w) = it["width"].as_u64().filter(|&n| n > 0) {
                    m.insert("naturalWidth".into(), json!(w));
                }
                if let Some(h) = it["height"].as_u64().filter(|&n| n > 0) {
                    m.insert("naturalHeight".into(), json!(h));
                }
                self.studio_state.media_draft.push(Value::Object(m));
            }
            self.push_studio_media_editor_modal(&mut effs);
        }
        json!({ "ok": true, "effects": effs })
    }

    pub(crate) fn op_studio_import_files_loaded(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        let files = req["files"].as_array().map(Vec::as_slice).unwrap_or_default();
        self.studio_state.import_entries.clear();
        self.studio_state.import_message = None;
        for f in files {
            let name = f["name"].as_str().unwrap_or("import.json");
            let text = f["text"].as_str().unwrap_or("");
            let parsed = json_engine::studio::op_studio_parse_import(&json!({
                "source": name,
                "text": text
            }));
            if let Some(arr) = parsed["entries"].as_array() {
                self.studio_state.import_entries.extend(arr.iter().cloned());
            }
        }
        self.push_studio_resource_manager_modal(&mut effs);
        json!({ "ok": true, "effects": effs })
    }

    pub(crate) fn handle_studio_action(
        &mut self,
        action: Action,
        data: &Value,
        value: &str,
        effs: &mut Vec<Value>,
    ) {
        match action {
            // === Editorial Studio ===
            Action::StudioClass => {
                self.studio_state.class_id = value.to_string();
                self.studio_state.open_chapters.clear();
                let mp = self.class_manifest_path(value);
                self.queue_fetch(effs, &mp, false);
                self.render_current_route(effs, "none");
            }
            Action::StudioFilter => {
                self.studio_state.filter_text = value.to_string();
                self.render_current_route(effs, "none");
            }
            Action::StudioToggleRail => {
                self.studio_state.rail_collapsed = !self.studio_state.rail_collapsed;
                self.render_current_route(effs, "none");
            }
            Action::StudioToggleCh => {
                let ch = data["ch"].as_str().unwrap_or("").to_string();
                if self.studio_state.open_chapters.contains(&ch) {
                    self.studio_state.open_chapters.remove(&ch);
                } else {
                    self.studio_state.open_chapters.insert(ch.clone());
                    let mp = figures_du_chapitre(&self.studio_state.class_id, &ch);
                    self.queue_fetch(effs, &mp, true);
                }
                self.render_current_route(effs, "none");
            }
            Action::StudioOpen => {
                let p = Self::canonical_path(data["path"].as_str().unwrap_or(""));
                if let Some(doc) = self.get_doc(&p) {
                    self.studio_state.open_doc(&p, doc);
                    self.studio_pending_open = None;
                    self.studio_xp_prefetch(effs);
                } else {
                    self.studio_pending_open = Some(p.clone());
                    self.queue_fetch(effs, &p, false);
                }
                self.render_current_route(effs, "none");
            }
            Action::StudioMode => {
                self.studio_state.mode = data["m"].as_str().unwrap_or("split").to_string();
                self.render_current_route(effs, "none");
            }
            Action::StudioJsonInput => {
                self.studio_state.update_raw_json(value);
                if let Some(ref doc) = self.studio_state.draft_doc {
                    effs.push(json!({
                        "type": "patch",
                        "selector": "#st-live-preview",
                        "html": self.studio_preview_html(doc)
                    }));
                }
            }
            Action::StudioDocSearch => {
                self.studio_state.doc_search = value.to_string();
                self.render_current_route(effs, "none");
            }
            Action::StudioJumpSec => {
                let si = data["si"].as_str().unwrap_or("0");
                // Défilement limité aux panneaux du Studio (éditeur et aperçu ensemble),
                // sans déplacer la page autour.
                effs.push(json!({ "type": "studio-sync-to", "key": format!("s-{si}") }));
            }
            Action::StudioUndo => {
                if self.studio_state.undo() {
                    effs.push(json!({ "type": "toast", "message": "Modification annulée (Undo)", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            Action::StudioRedo => {
                if self.studio_state.redo() {
                    effs.push(json!({ "type": "toast", "message": "Modification rétablie (Redo)", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            Action::StudioLatexFmt => {
                let fmt_id = data["fmt"].as_str().unwrap_or("");
                if let Some(&(_, _, before, after, placeholder)) = LATEX_MACROS.iter().find(|&&(id, _, _, _, _)| id == fmt_id) {
                    effs.push(json!({
                        "type": "studio-insert-latex",
                        "before": before,
                        "after": after,
                        "placeholder": placeholder
                    }));
                }
            }
            Action::StudioAddBlkTypePick => {
                self.studio_state.add_block_type = value.to_string();
            }
            Action::StudioAddQuizTypePick => {
                self.studio_state.add_quiz_type = value.to_string();
            }
            Action::StudioRevTitle | Action::StudioRevTitleAr | Action::StudioRevSub | Action::StudioRevCtx | Action::StudioRevSecTitle | Action::StudioRevSecTitleAr | Action::StudioRevBlkTitle | Action::StudioRevBlkContent => {
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    match action {
                        Action::StudioRevTitle => {
                            if let Some(root) = doc.as_object_mut() {
                                let hdr = root.entry("header".to_string()).or_insert_with(|| json!({}));
                                if let Some(h) = hdr.as_object_mut() { h.insert("title".into(), json!(value)); }
                            }
                        }
                        Action::StudioRevTitleAr => {
                            if let Some(root) = doc.as_object_mut() {
                                let hdr = root.entry("header".to_string()).or_insert_with(|| json!({}));
                                if let Some(h) = hdr.as_object_mut() {
                                    if value.trim().is_empty() {
                                        h.remove("titleAr");
                                        h.remove("title_ar");
                                    } else {
                                        h.insert("titleAr".into(), json!(value));
                                        h.remove("title_ar");
                                    }
                                }
                            }
                        }
                        Action::StudioRevSub => {
                            if let Some(root) = doc.as_object_mut() {
                                let hdr = root.entry("header".to_string()).or_insert_with(|| json!({}));
                                if let Some(h) = hdr.as_object_mut() { h.insert("subtitle".into(), json!(value)); }
                            }
                        }
                        Action::StudioRevCtx => {
                            if let Some(root) = doc.as_object_mut() {
                                let hdr = root.entry("header".to_string()).or_insert_with(|| json!({}));
                                if let Some(h) = hdr.as_object_mut() { h.insert("context".into(), json!(value)); }
                            }
                        }
                        Action::StudioRevSecTitle => {
                            let si = data["si"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(sec) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(Value::as_object_mut) {
                                sec.insert("title".into(), json!(value));
                            }
                        }
                        Action::StudioRevSecTitleAr => {
                            let si = data["si"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(sec) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(Value::as_object_mut) {
                                if value.trim().is_empty() {
                                    sec.remove("titleAr");
                                    sec.remove("title_ar");
                                } else {
                                    sec.insert("titleAr".into(), json!(value));
                                    sec.remove("title_ar");
                                }
                            }
                        }
                        Action::StudioRevBlkTitle => {
                            let si = data["si"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            let bi = data["bi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(blk) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut).and_then(|b| b.get_mut(bi)).and_then(Value::as_object_mut) {
                                if value.trim().is_empty() {
                                    blk.remove("title");
                                } else {
                                    blk.insert("title".into(), json!(value));
                                }
                            }
                        }
                        Action::StudioRevBlkContent => {
                            let si = data["si"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            let bi = data["bi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(blk) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut).and_then(|b| b.get_mut(bi)).and_then(Value::as_object_mut) {
                                let keep_array = blk.get("content").map(Value::is_array).unwrap_or(false)
                                    || blk.get("type").and_then(Value::as_str) == Some("cela_permet_de");
                                if keep_array {
                                    let items: Vec<Value> = value
                                        .lines()
                                        .map(str::trim)
                                        .filter(|l| !l.is_empty())
                                        .map(|l| json!(l))
                                        .collect();
                                    blk.insert("content".into(), Value::Array(items));
                                } else {
                                    blk.insert("content".into(), json!(value));
                                }
                            }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
            }
            Action::StudioRevBlkType | Action::StudioRevBlkMove | Action::StudioRevBlkInsert | Action::StudioRevBlkAdd | Action::StudioRevBlkDel | Action::StudioRevBlkAddItem | Action::StudioRevSecAdd | Action::StudioRevSecMove | Action::StudioRevSecDel => {
                self.studio_state.push_undo();
                let add_t = self.studio_state.add_block_type.clone();
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    let si = data["si"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let bi = data["bi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                    match action {
                        Action::StudioRevBlkType => {
                            if let Some(blk) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut).and_then(|b| b.get_mut(bi)).and_then(Value::as_object_mut) {
                                let nt = json_engine::studio::canonical_block_type(value);
                                blk.insert("type".into(), json!(nt));
                                if nt == "cela_permet_de" && !blk.get("content").map(Value::is_array).unwrap_or(false) {
                                    let s = blk.get("content").and_then(Value::as_str).unwrap_or("").to_string();
                                    let arr: Vec<Value> = if s.trim().is_empty() { vec![json!("")] } else { s.lines().map(|l| json!(l.trim())).collect() };
                                    blk.insert("content".into(), Value::Array(arr));
                                }
                            }
                        }
                        Action::StudioRevBlkMove => {
                            if let Some(blocks) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut) {
                                let target = if dir < 0 { bi.checked_sub(1) } else if bi + 1 < blocks.len() { Some(bi + 1) } else { None };
                                if let Some(t) = target { blocks.swap(bi, t); }
                            }
                        }
                        Action::StudioRevBlkInsert => {
                            if let Some(blocks) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut) {
                                let at = (bi + 1).min(blocks.len());
                                blocks.insert(at, empty_revision_block(&add_t));
                            }
                        }
                        Action::StudioRevBlkAdd => {
                            if let Some(sec) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(Value::as_object_mut) {
                                let blocks = sec.entry("blocks".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = blocks.as_array_mut() {
                                    arr.push(empty_revision_block(&add_t));
                                }
                            }
                        }
                        Action::StudioRevBlkDel => {
                            if let Some(blocks) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut)
                                && bi < blocks.len() { blocks.remove(bi); }
                        }
                        Action::StudioRevBlkAddItem => {
                            if let Some(blk) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut).and_then(|b| b.get_mut(bi)).and_then(Value::as_object_mut) {
                                let arr = blk.entry("content".to_string()).or_insert_with(|| json!([]));
                                if let Some(items) = arr.as_array_mut() {
                                    items.push(json!("Nouvelle compétence…"));
                                }
                            }
                        }
                        Action::StudioRevSecAdd => {
                            if let Some(root) = doc.as_object_mut() {
                                let secs = root.entry("sections".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = secs.as_array_mut() {
                                    let n = arr.len() + 1;
                                    arr.push(json!({
                                        "id": format!("section-{n}"),
                                        "title": format!("Nouvelle section {n}"),
                                        "blocks": [empty_revision_block("text")]
                                    }));
                                }
                            }
                        }
                        Action::StudioRevSecMove => {
                            if let Some(secs) = doc.get_mut("sections").and_then(Value::as_array_mut) {
                                let target = if dir < 0 { si.checked_sub(1) } else if si + 1 < secs.len() { Some(si + 1) } else { None };
                                if let Some(t) = target { secs.swap(si, t); }
                            }
                        }
                        Action::StudioRevSecDel => {
                            if let Some(secs) = doc.get_mut("sections").and_then(Value::as_array_mut)
                                && secs.len() > 1 && si < secs.len() { secs.remove(si); }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
                self.render_current_route(effs, "none");
            }
            Action::StudioQuizTitle | Action::StudioQuizPrompt | Action::StudioQuizExp | Action::StudioQuizHint | Action::StudioQuizOptText | Action::StudioQuizOptCorrect | Action::StudioQuizBool | Action::StudioQuizAnswer => {
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    match action {
                        Action::StudioQuizTitle => {
                            if let Some(m) = doc.as_object_mut() { m.insert("title".into(), json!(value)); }
                        }
                        Action::StudioQuizPrompt => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("prompt".into(), json!(value));
                                q.remove("question");
                            }
                        }
                        Action::StudioQuizExp => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("explanation".into(), json!(value));
                            }
                        }
                        Action::StudioQuizHint => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                if value.trim().is_empty() { q.remove("hint"); } else { q.insert("hint".into(), json!(value)); }
                            }
                        }
                        Action::StudioQuizOptText => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            let oi = data["oi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(opt) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(|q| q.get_mut("options")).and_then(Value::as_array_mut).and_then(|o| o.get_mut(oi)) {
                                if let Some(om) = opt.as_object_mut() { om.insert("text".into(), json!(value)); } else { *opt = json!(value); }
                            }
                        }
                        Action::StudioQuizOptCorrect => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            let oi = data["oi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                let mut has_obj_opts = false;
                                if let Some(opts) = q.get_mut("options").and_then(Value::as_array_mut) {
                                    for (idx, opt) in opts.iter_mut().enumerate() {
                                        if let Some(om) = opt.as_object_mut() {
                                            has_obj_opts = true;
                                            om.insert("isCorrect".into(), json!(idx == oi));
                                        }
                                    }
                                }
                                if !has_obj_opts || q.contains_key("correctIndex") {
                                    q.insert("correctIndex".into(), json!(oi));
                                }
                            }
                        }
                        Action::StudioQuizBool => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("isTrue".into(), json!(value == "true"));
                            }
                        }
                        Action::StudioQuizAnswer => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("answer".into(), json!(value));
                            }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
            }
            Action::StudioQuizAdd
            | Action::StudioQuizType
            | Action::StudioQuizMove
            | Action::StudioQuizDel
            | Action::StudioQuizOptAdd
            | Action::StudioQuizOptDel => {
                self.studio_state.push_undo();
                let add_qt = self.studio_state.add_quiz_type.clone();
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let oi = data["oi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                    match action {
                        Action::StudioQuizAdd => {
                            if let Some(root) = doc.as_object_mut() {
                                let qs = root.entry("questions".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = qs.as_array_mut() {
                                    let idx = arr.len();
                                    arr.push(empty_quiz_question(&add_qt, idx));
                                }
                            }
                        }
                        Action::StudioQuizType => {
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("type".into(), json!(value));
                                if matches!(value, "mcq" | "error") && !q.contains_key("options") {
                                    q.insert("options".into(), json!([
                                        { "id": "a", "text": "Choix A", "isCorrect": true },
                                        { "id": "b", "text": "Choix B", "isCorrect": false }
                                    ]));
                                } else if value == "boolean" && !q.contains_key("isTrue") {
                                    q.insert("isTrue".into(), json!(true));
                                    q.remove("options");
                                } else if value == "input" {
                                    q.remove("options");
                                    if !q.contains_key("answer") { q.insert("answer".into(), json!("")); }
                                }
                            }
                        }
                        Action::StudioQuizMove => {
                            if let Some(arr) = doc.get_mut("questions").and_then(Value::as_array_mut) {
                                let target = if dir < 0 { qi.checked_sub(1) } else if qi + 1 < arr.len() { Some(qi + 1) } else { None };
                                if let Some(t) = target { arr.swap(qi, t); }
                            }
                        }
                        Action::StudioQuizDel => {
                            if let Some(arr) = doc.get_mut("questions").and_then(Value::as_array_mut)
                                && qi < arr.len() { arr.remove(qi); }
                        }
                        Action::StudioQuizOptAdd => {
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                let opts = q.entry("options".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = opts.as_array_mut() {
                                    let n = arr.len();
                                    let id = format!("opt-{n}");
                                    arr.push(json!({ "id": id, "text": format!("Choix {}", (b'A' + (n % 26) as u8) as char), "isCorrect": false }));
                                }
                            }
                        }
                        Action::StudioQuizOptDel => {
                            if let Some(opts) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(|q| q.get_mut("options")).and_then(Value::as_array_mut)
                                && opts.len() > 2 && oi < opts.len() { opts.remove(oi); }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
                self.render_current_route(effs, "none");
            }
            Action::StudioExoTopic
            | Action::StudioExoDiff
            | Action::StudioExoCtx
            | Action::StudioExoQContent
            | Action::StudioExoQHint
            | Action::StudioExoSqContent
            | Action::StudioExoSqHint
            | Action::StudioExoSqBareme => {
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    match action {
                        Action::StudioExoTopic => { if let Some(m) = doc.as_object_mut() { m.insert("topic".into(), json!(value)); } }
                        Action::StudioExoDiff => { if let Some(m) = doc.as_object_mut() { m.insert("difficulty".into(), json!(value)); m.remove("difficultyAuto"); } }
                        Action::StudioExoCtx => { if let Some(m) = doc.as_object_mut() { m.insert("context".into(), json!(value)); } }
                        Action::StudioExoQContent => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                let key = if q.contains_key("content") || !q.contains_key("question") { "content" } else { "question" };
                                q.insert(key.into(), json!(value));
                            }
                        }
                        Action::StudioExoQHint => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("hint".into(), json!(value));
                            }
                        }
                        Action::StudioExoSqContent
                        | Action::StudioExoSqHint
                        | Action::StudioExoSqBareme => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            let sqi = data["sqi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(sq) = doc
                                .get_mut("questions")
                                .and_then(Value::as_array_mut)
                                .and_then(|a| a.get_mut(qi))
                                .and_then(|q| q.get_mut("subQuestions"))
                                .and_then(Value::as_array_mut)
                                .and_then(|s| s.get_mut(sqi))
                                .and_then(Value::as_object_mut)
                            {
                                match action {
                                    Action::StudioExoSqContent => { sq.insert("content".into(), json!(value)); sq.remove("question"); }
                                    Action::StudioExoSqHint => { sq.insert("hint".into(), json!(value)); }
                                    Action::StudioExoSqBareme => {
                                        if let Ok(n) = value.trim().replace(',', ".").parse::<f64>() {
                                            sq.insert("bareme".into(), json!(n));
                                        } else if value.trim().is_empty() {
                                            sq.remove("bareme");
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
            }
            Action::StudioExoQAdd
            | Action::StudioExoQMove
            | Action::StudioExoQDel
            | Action::StudioExoSqAdd
            | Action::StudioExoSqDel => {
                self.studio_state.push_undo();
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let sqi = data["sqi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                    match action {
                        Action::StudioExoQAdd => {
                            if let Some(root) = doc.as_object_mut() {
                                let qs = root.entry("questions".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = qs.as_array_mut() {
                                    let n = arr.len() + 1;
                                    arr.push(json!({ "id": format!("q{n}"), "content": "", "hint": "" }));
                                }
                            }
                        }
                        Action::StudioExoQMove => {
                            if let Some(arr) = doc.get_mut("questions").and_then(Value::as_array_mut) {
                                let target = if dir < 0 { qi.checked_sub(1) } else if qi + 1 < arr.len() { Some(qi + 1) } else { None };
                                if let Some(t) = target { arr.swap(qi, t); }
                            }
                        }
                        Action::StudioExoQDel => {
                            if let Some(arr) = doc.get_mut("questions").and_then(Value::as_array_mut)
                                && qi < arr.len() { arr.remove(qi); }
                        }
                        Action::StudioExoSqAdd => {
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                let sqs = q.entry("subQuestions".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = sqs.as_array_mut() {
                                    let sid = format!("{}", (b'a' + (arr.len() % 26) as u8) as char);
                                    arr.push(json!({ "id": sid, "content": "", "hint": "" }));
                                }
                            }
                        }
                        Action::StudioExoSqDel => {
                            if let Some(sqs) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(|q| q.get_mut("subQuestions")).and_then(Value::as_array_mut)
                                && sqi < sqs.len() { sqs.remove(sqi); }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
                self.render_current_route(effs, "none");
            }
            // === Contextual per-block / question Media Editor ===
            Action::StudioOpenMediaEditor => {
                let kind = data["kind"].as_str().unwrap_or("");
                let si = data["si"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let bi = data["bi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let sqi = data["sqi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let (target, btype, subj, existing) = match (kind, &self.studio_state.draft_doc) {
                    ("rev-block", Some(doc)) => {
                        let blk = doc["sections"].as_array().and_then(|a| a.get(si))
                            .and_then(|s| s["blocks"].as_array().and_then(|b| b.get(bi)));
                        let bt = blk.and_then(|b| b["type"].as_str()).unwrap_or("text").to_string();
                        let (lbl, _) = crate::views::studio::revision_block_meta(&bt);
                        (
                            StudioMediaTarget::RevBlock { si, bi },
                            bt,
                            format!("{lbl} #{}", bi + 1),
                            extract_media_list(blk.and_then(|b| b.get("media"))),
                        )
                    }
                    ("quiz-q", Some(doc)) => {
                        let q = doc["questions"].as_array().and_then(|a| a.get(qi));
                        (
                            StudioMediaTarget::QuizQ { qi },
                            "quiz".to_string(),
                            format!("Question Q{}", qi + 1),
                            extract_media_list(q.and_then(|x| x.get("media"))),
                        )
                    }
                    ("exo-lead", Some(doc)) => (
                        StudioMediaTarget::ExoLead,
                        "exercise-lead".to_string(),
                        "Énoncé de l’exercice".to_string(),
                        extract_media_list(doc.get("media")),
                    ),
                    ("exo-q", Some(doc)) => {
                        let q = doc["questions"].as_array().and_then(|a| a.get(qi));
                        (
                            StudioMediaTarget::ExoQ { qi },
                            "exercise-question".to_string(),
                            format!("Question {}", qi + 1),
                            extract_media_list(q.and_then(|x| x.get("media"))),
                        )
                    }
                    ("exo-sq", Some(doc)) => {
                        let sq = doc["questions"].as_array().and_then(|a| a.get(qi))
                            .and_then(|q| q["subQuestions"].as_array().and_then(|b| b.get(sqi)));
                        (
                            StudioMediaTarget::ExoSubQ { qi, sqi },
                            "exercise-subquestion".to_string(),
                            format!("Question {} › Sous-question {}", qi + 1, (b'a' + (sqi % 26) as u8) as char),
                            extract_media_list(sq.and_then(|x| x.get("media"))),
                        )
                    }
                    _ => return,
                };
                self.studio_state.media_target = Some(target);
                self.studio_state.media_block_type = btype;
                self.studio_state.media_subject = subj;
                self.studio_state.media_draft = existing;
                self.studio_state.media_pick_gallery = false;
                if self.admin_state.media_items.is_empty() {
                    effs.push(json!({ "type": "media-list" }));
                }
                self.push_studio_media_editor_modal(effs);
            }
            Action::StudioBlkMediaToggleGal => {
                self.studio_state.media_pick_gallery = !self.studio_state.media_pick_gallery;
                if self.studio_state.media_pick_gallery {
                    effs.push(json!({ "type": "media-list" }));
                }
                self.push_studio_media_editor_modal(effs);
            }
            Action::StudioBlkMediaPick => {
                let url = data["url"].as_str().unwrap_or("");
                let name = data["name"].as_str().unwrap_or("");
                if !url.is_empty() {
                    let stem = name.rsplit_once('.').map(|(a, _)| a).unwrap_or(name);
                    self.studio_state.media_draft.push(json!({
                        "src": url,
                        "alt": stem,
                        "position": "bottom",
                        "width": "68%"
                    }));
                    self.studio_state.media_pick_gallery = false;
                    self.push_studio_media_editor_modal(effs);
                }
            }
            Action::StudioBlkMediaAddUrl => {
                self.studio_state.media_draft.push(json!({
                    "src": "",
                    "position": "bottom",
                    "width": "68%",
                    "autoFit": true
                }));
                self.push_studio_media_editor_modal(effs);
            }
            // L'atelier, ou un fichier .tikz importé : ajoute une figure, ou remplace celle du rang `mi`.
            Action::StudioBlkMediaTikz => {
                let Ok(Value::Object(f)) = serde_json::from_str::<Value>(data["val"].as_str().unwrap_or("")) else { return };
                let mi = data["mi"].as_str().and_then(|s| s.parse::<usize>().ok());
                let draft = &mut self.studio_state.media_draft;
                let i = mi.filter(|&i| i < draft.len()).unwrap_or_else(|| {
                    draft.push(json!({ "position": "bottom", "width": "68%" }));
                    draft.len() - 1
                });
                if let Some(m) = draft[i].as_object_mut() {
                    // Une figure remplace une image : les mesures de l'ancienne ne valent plus.
                    for k in ["naturalWidth", "naturalHeight", "autoFit", "height", "kind"] {
                        m.remove(k);
                    }
                    for k in ["src", "code", "alt", "aspect", "recit"] {
                        match f.get(k) {
                            Some(v) if !v.is_null() => m.insert(k.into(), v.clone()),
                            _ => m.remove(k),
                        };
                    }
                }
                self.push_studio_media_editor_modal(effs);
            }
            Action::StudioBlkMediaField => {
                let mi = data["mi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let field = data["f"].as_str().unwrap_or("");
                if let Some(obj) = self.studio_state.media_draft.get_mut(mi).and_then(Value::as_object_mut) {
                    if field == "targetItem" {
                        let n = value.trim().parse::<u64>().unwrap_or(1).max(1);
                        obj.insert("targetItem".into(), json!(n));
                    } else if field == "autoFit" {
                        // Case à cocher : le brouillon fait foi, chaque changement inverse l'état.
                        let on = obj.get("autoFit").and_then(Value::as_bool) != Some(true);
                        obj.insert("autoFit".into(), json!(on));
                    } else if field == "width" || field == "height" {
                        // « 65 % », « 360 », « 12,5rem » → forme CSS sûre ; saisie invalide écartée.
                        match crate::math_html::sanitize_css_len(value) {
                            Some(v) => { obj.insert(field.to_string(), json!(v)); }
                            None => { obj.remove(field); }
                        }
                    } else if !field.is_empty() {
                        obj.insert(field.to_string(), json!(value));
                    }
                }
                // L'ancre et le mode d'ajustement changent les libellés du formulaire.
                if field == "anchor" || field == "autoFit" || field == "position" {
                    self.push_studio_media_editor_modal(effs);
                }
            }
            Action::StudioBlkMediaMove => {
                let mi = data["mi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                let len = self.studio_state.media_draft.len();
                let target = if dir < 0 { mi.checked_sub(1) } else if mi + 1 < len { Some(mi + 1) } else { None };
                if let Some(t) = target {
                    self.studio_state.media_draft.swap(mi, t);
                    self.push_studio_media_editor_modal(effs);
                }
            }
            Action::StudioBlkMediaDel => {
                let mi = data["mi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                if mi < self.studio_state.media_draft.len() {
                    self.studio_state.media_draft.remove(mi);
                    self.push_studio_media_editor_modal(effs);
                }
            }
            Action::StudioBlkMediaSave => {
                if let Some(target) = self.studio_state.media_target.clone() {
                    self.studio_state.push_undo();
                    let packed = pack_media_list(&self.studio_state.media_draft);
                    if let Some(ref mut doc) = self.studio_state.draft_doc {
                        let node_opt = match target {
                            StudioMediaTarget::RevBlock { si, bi } => doc
                                .get_mut("sections").and_then(Value::as_array_mut)
                                .and_then(|a| a.get_mut(si))
                                .and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut)
                                .and_then(|b| b.get_mut(bi))
                                .and_then(Value::as_object_mut),
                            StudioMediaTarget::QuizQ { qi } => doc
                                .get_mut("questions").and_then(Value::as_array_mut)
                                .and_then(|a| a.get_mut(qi))
                                .and_then(Value::as_object_mut),
                            StudioMediaTarget::ExoLead => doc.as_object_mut(),
                            StudioMediaTarget::ExoQ { qi } => doc
                                .get_mut("questions").and_then(Value::as_array_mut)
                                .and_then(|a| a.get_mut(qi))
                                .and_then(Value::as_object_mut),
                            StudioMediaTarget::ExoSubQ { qi, sqi } => doc
                                .get_mut("questions").and_then(Value::as_array_mut)
                                .and_then(|a| a.get_mut(qi))
                                .and_then(|q| q.get_mut("subQuestions")).and_then(Value::as_array_mut)
                                .and_then(|s| s.get_mut(sqi))
                                .and_then(Value::as_object_mut),
                        };
                        if let Some(obj) = node_opt {
                            match packed {
                                Some(m) => { obj.insert("media".into(), m); }
                                None => { obj.remove("media"); }
                            }
                            obj.remove("image");
                        }
                    }
                    self.studio_state.media_target = None;
                    self.studio_state.media_pick_gallery = false;
                    self.sync_studio_preview(effs);
                    effs.push(json!({ "type": "modal", "open": false }));
                    effs.push(json!({ "type": "toast", "message": "Images enregistrées sur le bloc (pensez à Publier)", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            // === Chapter & Resource Manager + Batch JSON Import ===
            Action::StudioNewChapterModal => {
                effs.push(json!({
                    "type": "modal",
                    "open": true,
                    "wide": false,
                    "portfolio": false,
                    "title": "Nouveau chapitre",
                    "subtitle": self.studio_state.class_id,
                    "body": render_new_chapter_modal(),
                    "footer": ""
                }));
            }
            Action::StudioChCreate => {
                let title = data["title"].as_str().unwrap_or("").trim();
                if title.is_empty() { return; }
                let slug_res = json_engine::studio::op_studio_slugify(&json!({ "text": title }));
                let ch_id = slug_res["slug"].as_str().unwrap_or("nouveau").to_string();
                let cid = self.studio_state.class_id.clone();
                let class_mp = self.class_manifest_path(&cid);
                let Some(mut cdoc) = self.get_doc(&class_mp) else {
                    effs.push(json!({ "type": "toast", "message": "Manifeste de classe non chargé", "tone": "err" }));
                    return;
                };
                let exists = cdoc["chapters"].as_array().map(|a| a.iter().any(|c| c["id"].as_str() == Some(ch_id.as_str()))).unwrap_or(false);
                if exists {
                    effs.push(json!({ "type": "toast", "message": "Un chapitre avec cet identifiant existe déjà", "tone": "err" }));
                    return;
                }
                let ch_mp = format!("data/{cid}/{ch_id}/manifest.json");
                let ch_man = json!({ "id": ch_id, "title": title, "exercises": [] });
                if let Some(root) = cdoc.as_object_mut() {
                    let chs = root.entry("chapters".to_string()).or_insert_with(|| json!([]));
                    if let Some(arr) = chs.as_array_mut() {
                        arr.push(json!({ "id": ch_id, "title": title, "manifestPath": ch_mp, "quizzes": [], "revisions": [] }));
                    }
                }
                let ch_raw = serde_json::to_string_pretty(&ch_man).unwrap_or_default();
                let cls_raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                let mut e1 = self.store.publish_override(&ch_mp, &ch_raw, title, self.now_ms);
                let mut e2 = self.store.publish_override(&class_mp, &cls_raw, title, self.now_ms);
                effs.append(&mut e1);
                effs.append(&mut e2);
                self.data_cache.insert(ch_mp, ch_man);
                self.data_cache.insert(class_mp, cdoc);
                self.studio_state.open_chapters.insert(ch_id);
                effs.push(json!({ "type": "cloud-push-now", "reason": "chapter-create" }));
                effs.push(json!({ "type": "modal", "open": false }));
                effs.push(json!({ "type": "toast", "message": format!("Chapitre « {title} » créé et publié"), "tone": "ok" }));
                self.render_current_route(effs, "none");
            }
            Action::StudioNewProbModal => {
                let index = index_des_problemes(&self.studio_state.class_id);
                if self.get_doc(&index).is_none() {
                    self.queue_fetch(effs, &index, true);
                }
                effs.push(json!({
                    "type": "modal", "open": true, "wide": false, "portfolio": false,
                    "title": "Nouveau problème", "subtitle": self.studio_state.class_id,
                    "body": render_new_problem_modal(self.get_doc(&index).as_ref()), "footer": ""
                }));
            }
            Action::StudioProbCreate => {
                let title = data["title"].as_str().unwrap_or("").trim().to_string();
                let cid = self.studio_state.class_id.clone();
                let index = index_des_problemes(&cid);
                let Some(mut list) = self.get_doc(&index).filter(|_| !title.is_empty()) else {
                    effs.push(json!({ "type": "toast", "message": "Liste des problèmes non chargée, ou titre vide", "tone": "err" }));
                    return;
                };
                let slug = json_engine::studio::op_studio_slugify(&json!({ "text": title }))["slug"].as_str().unwrap_or("probleme").to_string();
                let path = format!("data/{cid}/problemes/prob_{}.json", slug.replace('-', "_"));
                let Some(entries) = list["problemes"].as_array_mut() else { return };
                if entries.iter().any(|p| p["path"].as_str() == Some(path.as_str())) {
                    effs.push(json!({ "type": "toast", "message": "Un problème porte déjà ce titre", "tone": "err" }));
                    return;
                }
                entries.push(json!({
                    "id": format!("prob-{slug}"), "title": title, "subtitle": "",
                    "theme": data["theme"].as_str().unwrap_or(""), "difficulty": data["difficulty"].as_str().unwrap_or("facile"), "path": path
                }));
                let mut doc = json_engine::express_edit::template("probleme", &json!({})).unwrap_or_default();
                doc["header"]["title"] = json!(title);
                self.publish_doc(&path, doc.clone(), &title, effs);
                self.publish_doc(&index, list, &title, effs);
                self.studio_state.open_chapters.insert("problemes".into());
                self.studio_state.open_doc(&path, doc);
                self.studio_xp_prefetch(effs);
                effs.push(json!({ "type": "cloud-push-now", "reason": "problem-create" }));
                effs.push(json!({ "type": "modal", "open": false }));
                effs.push(json!({ "type": "toast", "message": format!("Problème « {title} » créé et publié"), "tone": "ok" }));
                self.render_current_route(effs, "none");
            }
            Action::StudioOpenResManager => {
                let ch_id = data["ch"].as_str().unwrap_or("").to_string();
                if ch_id.is_empty() { return; }
                let ex_mp = format!("data/{}/{ch_id}/manifest.json", self.studio_state.class_id);
                if self.get_doc(&ex_mp).is_none() {
                    self.queue_fetch(effs, &ex_mp, true);
                }
                self.studio_state.res_modal_ch_id = Some(ch_id);
                self.studio_state.import_entries.clear();
                self.studio_state.import_message = None;
                self.push_studio_resource_manager_modal(effs);
            }
            Action::StudioResTab => {
                self.studio_state.res_modal_tab = data["tab"].as_str().unwrap_or("exercise").to_string();
                self.push_studio_resource_manager_modal(effs);
            }
            Action::StudioChRename => {
                let new_title = data["title"].as_str().unwrap_or("").trim();
                let Some(ch_id) = self.studio_state.res_modal_ch_id.clone() else { return };
                if new_title.is_empty() { return; }
                let cid = self.studio_state.class_id.clone();
                let class_mp = self.class_manifest_path(&cid);
                if let Some(mut cdoc) = self.get_doc(&class_mp) {
                    if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                        ch.insert("title".into(), json!(new_title));
                    }
                    let raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                    let mut pe = self.store.publish_override(&class_mp, &raw, new_title, self.now_ms);
                    effs.append(&mut pe);
                    self.data_cache.insert(class_mp, cdoc);
                    effs.push(json!({ "type": "cloud-push-now", "reason": "chapter-rename" }));
                    effs.push(json!({ "type": "toast", "message": "Chapitre renommé", "tone": "ok" }));
                    self.push_studio_resource_manager_modal(effs);
                    self.render_current_route(effs, "none");
                }
            }
            Action::StudioChDelete => {
                let ch_id = data["ch"].as_str().unwrap_or("").to_string();
                if ch_id.is_empty() { return; }
                let cid = self.studio_state.class_id.clone();
                let class_mp = self.class_manifest_path(&cid);
                if let Some(mut cdoc) = self.get_doc(&class_mp) {
                    if let Some(chs) = cdoc.get_mut("chapters").and_then(Value::as_array_mut) {
                        chs.retain(|c| c["id"].as_str() != Some(ch_id.as_str()));
                    }
                    let raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                    let mut pe = self.store.publish_override(&class_mp, &raw, "Suppression chapitre", self.now_ms);
                    effs.append(&mut pe);
                    self.data_cache.insert(class_mp, cdoc);
                    self.studio_state.res_modal_ch_id = None;
                    effs.push(json!({ "type": "cloud-push-now", "reason": "chapter-delete" }));
                    effs.push(json!({ "type": "modal", "open": false }));
                    effs.push(json!({ "type": "toast", "message": "Chapitre retiré du catalogue", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            Action::StudioResOpen => {
                let p = Self::canonical_path(data["path"].as_str().unwrap_or(""));
                self.studio_state.res_modal_ch_id = None;
                effs.push(json!({ "type": "modal", "open": false }));
                if let Some(doc) = self.get_doc(&p) {
                    self.studio_state.open_doc(&p, doc);
                    self.studio_pending_open = None;
                } else {
                    self.studio_pending_open = Some(p.clone());
                    self.queue_fetch(effs, &p, false);
                }
                self.render_current_route(effs, "none");
            }
            Action::StudioResCreate => {
                let Some(ch_id) = self.studio_state.res_modal_ch_id.clone() else { return };
                let cid = self.studio_state.class_id.clone();
                let kind = self.studio_state.res_modal_tab.clone();
                let class_mp = self.class_manifest_path(&cid);
                let Some(mut cdoc) = self.get_doc(&class_mp) else { return };
                let ch_title = cdoc["chapters"]
                    .as_array()
                    .and_then(|a| a.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str())))
                    .and_then(|c| c["title"].as_str())
                    .unwrap_or(&ch_id)
                    .to_string();

                let (new_path, template) = if kind == "exercise" {
                    let ex_mp = format!("data/{cid}/{ch_id}/manifest.json");
                    let mut ex_man = self.get_doc(&ex_mp).unwrap_or_else(|| json!({ "id": ch_id, "title": ch_title, "exercises": [] }));
                    let cur_ex = ex_man["exercises"].as_array().map(Vec::as_slice).unwrap_or_default();
                    let next_info = json_engine::studio::op_studio_next_number(&json!({
                        "exercises": cur_ex,
                        "classId": cid,
                        "chapterId": ch_id
                    }));
                    let sid = next_info["suggestedId"].as_str().unwrap_or("exercice-1").to_string();
                    let stopic = next_info["suggestedTopic"].as_str().unwrap_or("Exercice 1").to_string();
                    let spath = next_info["suggestedPath"].as_str().unwrap_or("exercises/exercice-1.json").to_string();
                    let tpl = json!({
                        "id": sid,
                        "topic": stopic,
                        "difficulty": "moyen",
                        "context": "",
                        "questions": [{ "id": "q1", "content": "Énoncé de la question 1.", "hint": "" }]
                    });
                    if let Some(arr) = ex_man.as_object_mut().and_then(|m| m.entry("exercises".to_string()).or_insert_with(|| json!([])).as_array_mut()) {
                        arr.push(json!({ "id": sid, "path": spath }));
                    }
                    let tpl_raw = serde_json::to_string_pretty(&tpl).unwrap_or_default();
                    let man_raw = serde_json::to_string_pretty(&ex_man).unwrap_or_default();
                    let mut e1 = self.store.publish_override(&spath, &tpl_raw, &stopic, self.now_ms);
                    let mut e2 = self.store.publish_override(&ex_mp, &man_raw, &ch_title, self.now_ms);
                    effs.append(&mut e1);
                    effs.append(&mut e2);
                    if let Some(arr) = ex_man["exercises"].as_array() {
                        self.studio_state.chapter_exercises.insert(ch_id.clone(), arr.clone());
                    }
                    self.data_cache.insert(ex_mp, ex_man);
                    self.data_cache.insert(spath.clone(), tpl.clone());
                    (spath, tpl)
                } else if kind == "quiz" {
                    let existing_n = cdoc["chapters"].as_array().and_then(|a| a.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(|c| c["quizzes"].as_array()).map(|a| a.len()).unwrap_or(0);
                    let spath = format!("data/{cid}/{ch_id}/quiz/{ch_id}-quiz-{}.json", existing_n + 1);
                    let tpl = json!({
                        "title": format!("Quiz — {ch_title}"),
                        "questions": [empty_quiz_question("mcq", 0)]
                    });
                    if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                        let qs = ch.entry("quizzes".to_string()).or_insert_with(|| json!([]));
                        if let Some(arr) = qs.as_array_mut() {
                            arr.insert(0, json!({ "id": format!("quiz-{}", existing_n + 1), "path": spath }));
                        }
                        ch.insert("quizCount".into(), json!(1));
                    }
                    let tpl_raw = serde_json::to_string_pretty(&tpl).unwrap_or_default();
                    let cls_raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                    let mut e1 = self.store.publish_override(&spath, &tpl_raw, &ch_title, self.now_ms);
                    let mut e2 = self.store.publish_override(&class_mp, &cls_raw, &ch_title, self.now_ms);
                    effs.append(&mut e1);
                    effs.append(&mut e2);
                    self.data_cache.insert(class_mp, cdoc);
                    self.data_cache.insert(spath.clone(), tpl.clone());
                    (spath, tpl)
                } else {
                    let existing_n = cdoc["chapters"].as_array().and_then(|a| a.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(|c| c["revisions"].as_array()).map(|a| a.len()).unwrap_or(0);
                    let spath = format!("data/{cid}/{ch_id}/revisions/{ch_id}-revision-{}.json", existing_n + 1);
                    // Nouvelle fiche : format « Révision express » (doc/guides/FORMAT_EXPRESS.md).
                    let mut tpl = json_engine::express_edit::template("fiche", &json!({})).unwrap_or_default();
                    tpl["header"]["title"] = json!(ch_title);
                    if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                        let revs = ch.entry("revisions".to_string()).or_insert_with(|| json!([]));
                        if let Some(arr) = revs.as_array_mut() {
                            arr.push(json!({ "path": spath }));
                        }
                    }
                    let tpl_raw = serde_json::to_string_pretty(&tpl).unwrap_or_default();
                    let cls_raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                    let mut e1 = self.store.publish_override(&spath, &tpl_raw, &ch_title, self.now_ms);
                    let mut e2 = self.store.publish_override(&class_mp, &cls_raw, &ch_title, self.now_ms);
                    effs.append(&mut e1);
                    effs.append(&mut e2);
                    self.data_cache.insert(class_mp, cdoc);
                    self.data_cache.insert(spath.clone(), tpl.clone());
                    (spath, tpl)
                };

                self.studio_state.open_chapters.insert(ch_id);
                self.studio_state.res_modal_ch_id = None;
                self.studio_state.open_doc(&new_path, template);
                effs.push(json!({ "type": "cloud-push-now", "reason": "res-create" }));
                effs.push(json!({ "type": "modal", "open": false }));
                effs.push(json!({ "type": "toast", "message": "Ressource créée, publiée et ouverte dans le Studio", "tone": "ok" }));
                self.render_current_route(effs, "none");
            }
            Action::StudioResMove => {
                let Some(ch_id) = self.studio_state.res_modal_ch_id.clone() else { return };
                let idx = data["idx"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                let ex_mp = format!("data/{}/{ch_id}/manifest.json", self.studio_state.class_id);
                if let Some(mut ex_man) = self.get_doc(&ex_mp)
                    && let Some(arr) = ex_man.get_mut("exercises").and_then(Value::as_array_mut) {
                        let target = if dir < 0 { idx.checked_sub(1) } else if idx + 1 < arr.len() { Some(idx + 1) } else { None };
                        if let Some(t) = target {
                            arr.swap(idx, t);
                            let arr_clone = arr.clone();
                            let raw = serde_json::to_string_pretty(&ex_man).unwrap_or_default();
                            let mut pe = self.store.publish_override(&ex_mp, &raw, "Réorganisation exercices", self.now_ms);
                            effs.append(&mut pe);
                            self.studio_state.chapter_exercises.insert(ch_id, arr_clone);
                            self.data_cache.insert(ex_mp, ex_man);
                            effs.push(json!({ "type": "cloud-push-now", "reason": "res-reorder" }));
                            self.push_studio_resource_manager_modal(effs);
                            self.render_current_route(effs, "none");
                        }
                    }
            }
            Action::StudioResDelete => {
                let Some(ch_id) = self.studio_state.res_modal_ch_id.clone() else { return };
                let path = Self::canonical_path(data["path"].as_str().unwrap_or(""));
                let kind = data["kind"].as_str().unwrap_or("exercise");
                if path.is_empty() { return; }
                let mut rm_e = self.store.remove_override(&path, self.now_ms);
                effs.append(&mut rm_e);
                if kind == "exercise" {
                    let ex_mp = format!("data/{}/{ch_id}/manifest.json", self.studio_state.class_id);
                    if let Some(mut ex_man) = self.get_doc(&ex_mp) {
                        if let Some(arr) = ex_man.get_mut("exercises").and_then(Value::as_array_mut) {
                            arr.retain(|e| Self::canonical_path(e["path"].as_str().unwrap_or("")) != path);
                            self.studio_state.chapter_exercises.insert(ch_id.clone(), arr.clone());
                        }
                        let raw = serde_json::to_string_pretty(&ex_man).unwrap_or_default();
                        let mut pe = self.store.publish_override(&ex_mp, &raw, "Retrait exercice", self.now_ms);
                        effs.append(&mut pe);
                        self.data_cache.insert(ex_mp, ex_man);
                    }
                } else {
                    let class_mp = self.class_manifest_path(&self.studio_state.class_id);
                    if let Some(mut cdoc) = self.get_doc(&class_mp) {
                        if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                            let key = if kind == "quiz" { "quizzes" } else { "revisions" };
                            if let Some(arr) = ch.get_mut(key).and_then(Value::as_array_mut) {
                                arr.retain(|e| Self::canonical_path(e["path"].as_str().unwrap_or("")) != path);
                            }
                            if kind == "quiz" && ch.get("quizzes").and_then(Value::as_array).map(|a| a.is_empty()).unwrap_or(true) {
                                ch.insert("quizCount".into(), json!(0));
                            }
                        }
                        let raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                        let mut pe = self.store.publish_override(&class_mp, &raw, "Retrait ressource", self.now_ms);
                        effs.append(&mut pe);
                        self.data_cache.insert(class_mp, cdoc);
                    }
                }
                effs.push(json!({ "type": "cloud-push-now", "reason": "res-delete" }));
                effs.push(json!({ "type": "toast", "message": "Ressource retirée du catalogue", "tone": "ok" }));
                self.push_studio_resource_manager_modal(effs);
                self.render_current_route(effs, "none");
            }
            Action::StudioImportTogglePaste => {
                self.studio_state.import_paste_mode = !self.studio_state.import_paste_mode;
                self.studio_state.import_message = None;
                self.push_studio_resource_manager_modal(effs);
            }
            Action::StudioImportPasteInput => {
                self.studio_state.import_paste_text = value.to_string();
            }
            Action::StudioImportAnalyze => {
                let parsed = json_engine::studio::op_studio_parse_import(&json!({
                    "source": "collé.json",
                    "text": self.studio_state.import_paste_text
                }));
                self.studio_state.import_entries = parsed["entries"].as_array().cloned().unwrap_or_default();
                self.studio_state.import_message = None;
                self.push_studio_resource_manager_modal(effs);
            }
            Action::StudioImportCommit => {
                let Some(ch_id) = self.studio_state.res_modal_ch_id.clone() else { return };
                let cid = self.studio_state.class_id.clone();
                let valid: Vec<Value> = self
                    .studio_state
                    .import_entries
                    .iter()
                    .filter(|e| e["kind"].is_string() && e["error"].is_null())
                    .cloned()
                    .collect();
                if valid.is_empty() { return; }

                let class_mp = self.class_manifest_path(&cid);
                let ex_mp = format!("data/{cid}/{ch_id}/manifest.json");
                let mut cdoc = self.get_doc(&class_mp).unwrap_or_else(|| json!({ "chapters": [] }));
                let mut ex_man = self.get_doc(&ex_mp).unwrap_or_else(|| json!({ "id": ch_id, "title": ch_id, "exercises": [] }));

                let mut ex_next = json_engine::studio::op_studio_next_number(&json!({
                    "exercises": ex_man["exercises"].as_array().map(Vec::as_slice).unwrap_or_default(),
                    "classId": cid,
                    "chapterId": ch_id
                }))["nextNumber"].as_u64().unwrap_or(1);

                let mut quiz_cnt = cdoc["chapters"]
                    .as_array()
                    .and_then(|a| a.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str())))
                    .and_then(|c| c["quizzes"].as_array())
                    .map(|a| a.len() as u64)
                    .unwrap_or(0);
                let mut rev_cnt = cdoc["chapters"]
                    .as_array()
                    .and_then(|a| a.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str())))
                    .and_then(|c| c["revisions"].as_array())
                    .map(|a| a.len() as u64)
                    .unwrap_or(0);

                let mut ex_added = 0usize;
                let mut cls_changed = false;
                let mut imported_n = 0usize;

                for entry in valid {
                    let kind = entry["kind"].as_str().unwrap_or("");
                    let mut content = entry["content"].clone();
                    match kind {
                        "exercise" => {
                            let n = ex_next;
                            ex_next += 1;
                            let base = format!("exercice-{n}");
                            let path = format!("data/{cid}/{ch_id}/exercises/{base}.json");
                            if let Some(m) = content.as_object_mut() {
                                if m.get("id").and_then(Value::as_str).unwrap_or("").is_empty() {
                                    m.insert("id".into(), json!(base));
                                }
                                if m.get("topic").and_then(Value::as_str).unwrap_or("").is_empty() {
                                    m.insert("topic".into(), json!(format!("Exercice {n}")));
                                }
                            }
                            let raw = serde_json::to_string_pretty(&content).unwrap_or_default();
                            let mut pe = self.store.publish_override(&path, &raw, &base, self.now_ms);
                            effs.append(&mut pe);
                            self.data_cache.insert(path.clone(), content);
                            if let Some(arr) = ex_man.as_object_mut().and_then(|m| m.entry("exercises".to_string()).or_insert_with(|| json!([])).as_array_mut()) {
                                arr.push(json!({ "id": base, "path": path }));
                            }
                            ex_added += 1;
                            imported_n += 1;
                        }
                        "quiz" => {
                            quiz_cnt += 1;
                            let base = format!("quiz-{quiz_cnt}");
                            let path = format!("data/{cid}/{ch_id}/quiz/{base}.json");
                            let q_len = content["questions"].as_array().map(|a| a.len()).unwrap_or(0);
                            let raw = serde_json::to_string_pretty(&content).unwrap_or_default();
                            let mut pe = self.store.publish_override(&path, &raw, &base, self.now_ms);
                            effs.append(&mut pe);
                            self.data_cache.insert(path.clone(), content);
                            if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                                let qs = ch.entry("quizzes".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = qs.as_array_mut() {
                                    arr.insert(0, json!({ "id": base, "path": path }));
                                }
                                ch.insert("quizCount".into(), json!(q_len));
                                cls_changed = true;
                            }
                            imported_n += 1;
                        }
                        "revision" => {
                            rev_cnt += 1;
                            let base = format!("revision-{rev_cnt}");
                            let path = format!("data/{cid}/{ch_id}/revisions/{base}.json");
                            let raw = serde_json::to_string_pretty(&content).unwrap_or_default();
                            let mut pe = self.store.publish_override(&path, &raw, &base, self.now_ms);
                            effs.append(&mut pe);
                            self.data_cache.insert(path.clone(), content);
                            if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                                let revs = ch.entry("revisions".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = revs.as_array_mut() {
                                    arr.push(json!({ "path": path }));
                                }
                                cls_changed = true;
                            }
                            imported_n += 1;
                        }
                        _ => {}
                    }
                }
                if ex_added > 0 {
                    let raw = serde_json::to_string_pretty(&ex_man).unwrap_or_default();
                    let mut pe = self.store.publish_override(&ex_mp, &raw, "Import exercices", self.now_ms);
                    effs.append(&mut pe);
                    if let Some(arr) = ex_man["exercises"].as_array() {
                        self.studio_state.chapter_exercises.insert(ch_id.clone(), arr.clone());
                    }
                    self.data_cache.insert(ex_mp, ex_man);
                }
                if cls_changed {
                    let raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                    let mut pe = self.store.publish_override(&class_mp, &raw, "Import ressources", self.now_ms);
                    effs.append(&mut pe);
                    self.data_cache.insert(class_mp, cdoc);
                }
                self.studio_state.import_entries.clear();
                self.studio_state.import_paste_text.clear();
                self.studio_state.import_message = Some(format!("{imported_n} ressource(s) importée(s) et publiée(s) avec succès !"));
                effs.push(json!({ "type": "cloud-push-now", "reason": "batch-import" }));
                effs.push(json!({ "type": "toast", "message": format!("{imported_n} ressource(s) JSON importée(s)"), "tone": "ok" }));
                self.push_studio_resource_manager_modal(effs);
                self.render_current_route(effs, "none");
            }
            // === Version History ===
            Action::StudioHistoryModal => {
                if let Some(ref p) = self.studio_state.current_path {
                    let canon = Self::canonical_path(p);
                    let entries = self.store.history.get(&canon).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
                    effs.push(json!({
                        "type": "modal",
                        "open": true,
                        "wide": false,
                        "portfolio": false,
                        "title": "Historique des versions",
                        "subtitle": canon,
                        "body": render_history_modal(&canon, &entries),
                        "footer": ""
                    }));
                }
            }
            Action::StudioHistoryLoad => {
                let hi = data["hi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let path = Self::canonical_path(data["path"].as_str().unwrap_or(""));
                if let Some(raw) = self
                    .store
                    .history
                    .get(&path)
                    .and_then(Value::as_array)
                    .and_then(|a| a.get(hi))
                    .and_then(|e| e["json"].as_str())
                    .map(str::to_string)
                {
                    self.studio_state.push_undo();
                    self.studio_state.update_raw_json(&raw);
                    effs.push(json!({ "type": "modal", "open": false }));
                    effs.push(json!({ "type": "toast", "message": "Ancienne version chargée (cliquez sur Publier pour l’activer)", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            // === Global Media Gallery ===
            Action::StudioMediaModal => {
                self.studio_state.media_target = None;
                self.admin_state.media_loading = true;
                effs.push(json!({ "type": "media-list" }));
                effs.push(json!({
                    "type": "modal",
                    "open": true,
                    "wide": true,
                    "title": "Médiathèque",
                    "subtitle": "Importez des images (stockage cloud Firestore + compression automatique) ou copiez leur JSON",
                    "body": render_media_modal(&self.admin_state.media_items, true, &self.root_prefix),
                    "footer": ""
                }));
            }
            Action::StudioMediaUpload => {
                effs.push(json!({ "type": "media-upload", "inputId": "st-media-file" }));
            }
            Action::StudioMediaDelete => {
                let id = data["id"].as_str().unwrap_or("");
                if !id.is_empty() {
                    effs.push(json!({ "type": "media-delete", "id": id }));
                }
            }
            Action::StudioCopyMedia => {
                let url = data["url"].as_str().unwrap_or("");
                if !url.is_empty() {
                    let snippet = serde_json::to_string_pretty(&json!({
                        "src": url,
                        "position": "bottom",
                        "width": "68%",
                        "alt": "",
                        "caption": ""
                    }))
                    .unwrap_or_default();
                    effs.push(json!({ "type": "copy-text", "text": snippet }));
                    effs.push(json!({ "type": "toast", "message": "Extrait JSON média copié", "tone": "ok" }));
                }
            }
            Action::StudioFormat => {
                if let Some(doc) = self.studio_state.draft_doc.clone() {
                    let res = json_engine::studio::op_studio_format(&doc);
                    if let Some(txt) = res["formatted"].as_str() {
                        self.studio_state.push_undo();
                        self.studio_state.update_raw_json(txt);
                        effs.push(json!({ "type": "toast", "message": "JSON formaté et normalisé", "tone": "ok" }));
                        self.render_current_route(effs, "none");
                    }
                }
            }
            Action::StudioDownload => {
                if let Some(ref p) = self.studio_state.current_path {
                    let fname = p.rsplit('/').next().unwrap_or("document.json");
                    effs.push(json!({
                        "type": "download",
                        "filename": fname,
                        "content": self.studio_state.raw_json
                    }));
                }
            }
            Action::StudioRevert => {
                if let Some(orig) = self.studio_state.original_doc.clone()
                    && let Some(p) = self.studio_state.current_path.clone() {
                        self.studio_state.open_doc(&p, orig);
                        effs.push(json!({ "type": "toast", "message": "Modifications annulées", "tone": "ok" }));
                        self.render_current_route(effs, "none");
                    }
            }
            Action::StudioXpSet => {
                let ptr = data["ptr"].as_str().unwrap_or("").to_string();
                let fmt = data["fmt"].as_str().unwrap_or("str").to_string();
                // Boutons : la valeur est portée par `data-val` ; champs : par la saisie.
                let val = data["val"].as_str().map(str::to_string).unwrap_or_else(|| value.to_string());
                let rerender = data["rr"].as_str() == Some("1") || matches!(fmt.as_str(), "tpl" | "del");
                if rerender {
                    self.studio_state.push_undo();
                }
                let Some(doc) = self.studio_state.draft_doc.as_mut() else { return };
                let err_sel = format!("#{}", err_id(&ptr));
                match json_engine::express_edit::set(doc, &ptr, &val, &fmt) {
                    Ok(changed) => {
                        effs.push(json!({ "type": "patch", "selector": err_sel, "html": "" }));
                        if !changed {
                            return;
                        }
                        if rerender {
                            self.studio_state.raw_json = serde_json::to_string_pretty(&*doc).unwrap_or_default();
                            self.studio_state.recompute_dirty();
                            self.render_current_route(effs, "none");
                            if let Some(key) = ptr.rsplit_once('/').and_then(|(p, _)| xp_sync_key(p, 0)) {
                                effs.push(json!({ "type": "studio-sync-to", "key": key }));
                            }
                        } else {
                            self.sync_studio_preview(effs);
                        }
                    }
                    Err(e) => effs.push(json!({ "type": "patch", "selector": err_sel, "html": e })),
                }
            }
            Action::StudioXpArr => {
                let ptr = data["ptr"].as_str().unwrap_or("").to_string();
                let op = data["op"].as_str().unwrap_or("").to_string();
                let idx = data["idx"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let tpl = data["tpl"].as_str().unwrap_or("").to_string();
                let val = data["val"].as_str().unwrap_or("").to_string();
                self.studio_state.push_undo();
                let Some(doc) = self.studio_state.draft_doc.as_mut() else { return };
                match json_engine::express_edit::arr_with(doc, &ptr, &op, idx, &tpl, &val) {
                    Ok(at) => {
                        self.studio_state.raw_json = serde_json::to_string_pretty(&*doc).unwrap_or_default();
                        self.studio_state.recompute_dirty();
                        self.render_current_route(effs, "none");
                        if let Some(key) = xp_sync_key(&ptr, at) {
                            effs.push(json!({ "type": "studio-sync-to", "key": key }));
                        }
                    }
                    Err(e) => effs.push(json!({ "type": "toast", "message": format!("Modification impossible : {e}"), "tone": "err" })),
                }
            }
            Action::StudioPublish => {
                if let Some(ref err) = self.studio_state.parse_error {
                    effs.push(json!({
                        "type": "toast",
                        "message": format!("Publication impossible : JSON invalide ({err})"),
                        "tone": "err"
                    }));
                    return;
                }
                if let (Some(p), Some(doc)) = (self.studio_state.current_path.clone(), self.studio_state.draft_doc.clone()) {
                    let canon = Self::canonical_path(&p);
                    let title = doc["header"]["title"]
                        .as_str()
                        .or_else(|| doc["title"].as_str())
                        .or_else(|| doc["topic"].as_str())
                        .unwrap_or("Publication Studio")
                        .to_string();
                    let raw = serde_json::to_string_pretty(&doc).unwrap_or_else(|_| doc.to_string());
                    let mut pe = self.store.publish_override(&canon, &raw, &title, self.now_ms);
                    effs.append(&mut pe);
                    if self.studio_state.kind == "quiz" {
                        let q_len = doc["questions"].as_array().map(|a| a.len()).unwrap_or(0);
                        self.sync_studio_quiz_count_for_path(&canon, q_len, effs);
                    }
                    self.sync_problem_title(&canon, &title, effs);
                    effs.push(json!({ "type": "cloud-push-now", "reason": "publish" }));
                    self.studio_state.original_doc = Some(doc);
                    self.studio_state.dirty = false;
                    effs.push(json!({ "type": "toast", "message": "Publié et synchronisé côté élève !", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            Action::StudioPrint
                if self.studio_state.draft_doc.is_some() && self.studio_state.kind == "exercise" => {
                    let key = self.studio_state.current_path.clone().unwrap_or_default();
                    self.print_state.open_for("studio", &key);
                    self.print_state.scope = "current".into();
                    self.push_print_modal_effects(effs, true);
                }
            _ => {}
        }
    }
}
