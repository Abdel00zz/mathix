//! Vues Admin avancées (compilées strictement sous `--features admin`) :
//! - Centre de commande Élèves & Comptes (`render_admin_users_hub`)
//! - Portfolio & Progression Détaillée Élève en 3 onglets (`render_student_portfolio_modal`)
//! - Configuration de compte & réinitialisation mot de passe (`render_user_config_modal`)
//! - Pilotage de chapitre & Capteurs temps réel de classe (`render_admin_pilot_panel`)
//! - Centre de Notifications & Historique (`render_admin_notifications_panel`)

use std::collections::BTreeMap;
use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::html::{esc, esc_attr, format_class_name, icon};
use crate::store::Store;
use crate::views::admin::AdminState;

fn initials_of(name: &str) -> String {
    let mut out = String::new();
    for part in name.split_whitespace().take(2) {
        if let Some(ch) = part.chars().next() {
            for up in ch.to_uppercase() {
                out.push(up);
            }
        }
    }
    if out.is_empty() {
        "E".into()
    } else {
        out
    }
}

fn auth_badge_html(provider: &str) -> &'static str {
    match provider {
        "phone" => r##"<span class="badge badge--ok">Téléphone</span>"##,
        "google" => r##"<span class="badge badge--accent">Google</span>"##,
        _ => r##"<span class="badge">Local</span>"##,
    }
}

fn class_options_html(classes: &[Value], selected: &str, include_all_label: Option<&str>) -> String {
    let mut out = String::new();
    if let Some(all_lbl) = include_all_label {
        let sel = if selected.is_empty() { " selected" } else { "" };
        out.push_str(&format!(r##"<option value=""{sel}>{}</option>"##, esc(all_lbl)));
    }
    for c in classes {
        let cid = c["id"].as_str().unwrap_or("");
        if cid.is_empty() {
            continue;
        }
        let title = c["title"].as_str().unwrap_or(cid);
        let sel = if cid == selected { " selected" } else { "" };
        out.push_str(&format!(
            r##"<option value="{}"{sel}>{}</option>"##,
            esc_attr(cid),
            esc(title)
        ));
    }
    out
}

/* ═══════════════════════════════════════════════════════════════════════════
 * 1. CENTRE DE COMMANDE ÉLÈVES & COMPTES (Command Bar + Table unifiée Rust)
 * ═══════════════════════════════════════════════════════════════════════════ */

pub fn render_admin_users_hub(
    st: &AdminState,
    store: &Store,
    classes: &[Value],
    now_ms: u64,
) -> String {
    let unified = json_engine::portfolio::op_unify_admin_users(&json!({
        "users": &store.users,
        "studentsSummary": &store.students_summary,
        "query": st.user_search,
        "roleFilter": if st.user_role_filter.is_empty() { "all" } else { st.user_role_filter.as_str() },
        "classFilter": st.user_class_filter,
        "sortKey": if st.user_sort_key.is_empty() { "lastActive" } else { st.user_sort_key.as_str() },
        "sortDir": if st.user_sort_dir.is_empty() { "desc" } else { st.user_sort_dir.as_str() },
        "nowMs": now_ms,
    }));

    let counts = &unified["counts"];
    let c_total = counts["total"].as_u64().unwrap_or(0);
    let c_students = counts["students"].as_u64().unwrap_or(0);
    let c_profs = counts["profs"].as_u64().unwrap_or(0);
    let c_pending = counts["pending"].as_u64().unwrap_or(0);
    let c_active7d = counts["active7d"].as_u64().unwrap_or(0);
    let c_cloud = counts["cloud"].as_u64().unwrap_or(0);
    let c_filtered = counts["filtered"].as_u64().unwrap_or(0);

    let rows_arr = unified["rows"].as_array().cloned().unwrap_or_default();
    let rf = if st.user_role_filter.is_empty() { "all" } else { st.user_role_filter.as_str() };
    let sk = if st.user_sort_key.is_empty() { "lastActive" } else { st.user_sort_key.as_str() };

    let render_role_pill = |id: &str, lbl: &str, cnt: u64| -> String {
        let active = rf == id;
        format!(
            r##"<button type="button" class="adm-pill{act}" {act_role} data-role="{id}" aria-pressed="{active}"><span>{lbl}</span><span class="adm-pill__n">{cnt}</span></button>"##,
            act = if active { " is-active" } else { "" },
            act_role = data_action(Action::AdminUsersRole),
        )
    };

    let role_pills = [
        render_role_pill("all", "Tous", c_total),
        render_role_pill("student", "Élèves", c_students),
        render_role_pill("prof", "Profs", c_profs),
        render_role_pill("pending", "En attente", c_pending),
    ]
    .join("");

    let cls_opts = class_options_html(classes, &st.user_class_filter, Some("Toutes les classes"));

    let table_rows: String = if rows_arr.is_empty() {
        r##"<tr><td colspan="6" class="body-muted" style="text-align:center;padding:28px 16px">Aucun compte ne correspond aux filtres sélectionnés.</td></tr>"##.into()
    } else {
        rows_arr
            .iter()
            .map(|u| {
                let id = u["id"].as_str().unwrap_or("");
                let sid = u["studentId"].as_str().unwrap_or(id);
                let name = u["name"].as_str().unwrap_or("Compte");
                let phone = u["phone"].as_str().unwrap_or("");
                let email = u["email"].as_str().unwrap_or("");
                let cid = u["classId"].as_str().unwrap_or("");
                let role = u["role"].as_str().unwrap_or("student");
                let status = u["status"].as_str().unwrap_or("approved");
                let provider = u["authProvider"].as_str().unwrap_or("local");
                let last_lbl = u["lastActiveLabel"].as_str().unwrap_or("Jamais");
                let ch_cnt = u["chaptersCount"].as_u64().unwrap_or(0);
                let qz_cnt = u["quizAttempts"].as_u64().unwrap_or(0);
                let ex_cnt = u["exercisesDone"].as_u64().unwrap_or(0);
                let prog_pct = u["progressPct"].as_u64().unwrap_or(0).min(100);
                let has_cloud = u["hasCloud"].as_bool().unwrap_or(false);

                let contact = if !phone.is_empty() { phone } else { email };
                let contact_h = if contact.is_empty() {
                    String::new()
                } else {
                    format!(r##"<div class="t-mono body-muted" style="font-size:11.5px">{}</div>"##, esc(contact))
                };
                let cls_lbl = if cid.is_empty() {
                    "—".to_string()
                } else {
                    format_class_name(cid)
                };
                let init = initials_of(name);
                let av_cls = if role == "prof" { "adm-avatar adm-avatar--prof" } else { "adm-avatar" };

                let status_badge = match status {
                    "pending" => r##"<span class="badge badge--am">En attente</span>"##,
                    "rejected" => r##"<span class="badge badge--err">Rejeté</span>"##,
                    _ if role == "prof" => r##"<span class="badge badge--accent">Professeur</span>"##,
                    _ => r##"<span class="badge badge--ok">Élève</span>"##,
                };

                let progress_cell = if role == "prof" {
                    r##"<span class="body-muted" style="font-size:12px">Espace enseignant</span>"##.to_string()
                } else {
                    let bar_cls = if prog_pct >= 70 {
                        "is-ok"
                    } else if prog_pct >= 30 {
                        "is-accent"
                    } else {
                        "is-muted"
                    };
                    let meta = if has_cloud || ch_cnt > 0 || qz_cnt > 0 || ex_cnt > 0 {
                        format!("{ch_cnt} ch. · {qz_cnt} quiz · {ex_cnt} ex.")
                    } else {
                        "Aucune activité cloud".into()
                    };
                    format!(
                        r##"<div class="adm-prog-mini">
                          <div class="adm-prog-mini__top">
                            <strong>{prog_pct}%</strong>
                            <span>{meta}</span>
                          </div>
                          <div class="adm-prog-bar"><span class="adm-prog-bar__fill {bar_cls}" style="width:{prog_pct}%"></span></div>
                        </div>"##
                    )
                };

                let mut acts = String::new();
                if role != "prof" {
                    acts.push_str(&format!(
                        r##"<button class="btn primary sm" type="button" {act_pf} data-student="{sid_a}" data-class="{cid_a}" title="Ouvrir le portfolio et la progression détaillée">{ico_ch} Portfolio</button>"##,
                        act_pf = data_action(Action::AdminOpenPortfolio),
                        sid_a = esc_attr(sid),
                        cid_a = esc_attr(cid),
                        ico_ch = icon("chart", 13, ""),
                    ));
                }
                if status == "pending" {
                    let act_st = data_action(Action::AdminUserStatus);
                    acts.push_str(&format!(
                        r##"<button class="btn sm" type="button" {act_st} data-id="{id_a}" data-status="approved" title="Valider">{c}</button>
                           <button class="btn danger sm" type="button" {act_st} data-id="{id_a}" data-status="rejected" title="Rejeter">{x}</button>"##,
                        id_a = esc_attr(id),
                        c = icon("check", 13, ""),
                        x = icon("xmark", 13, ""),
                    ));
                }
                acts.push_str(&format!(
                    r##"<button class="btn sm" type="button" {act_cfg} data-id="{id_a}" title="Configurer classe, rôle, mot de passe">{ico_sl}</button>
                       <button class="btn danger sm" type="button" {act_del} data-id="{id_a}" title="Supprimer le compte">{ico_tr}</button>"##,
                    act_cfg = data_action(Action::AdminOpenUserConfig),
                    act_del = data_action(Action::AdminUserDel),
                    id_a = esc_attr(id),
                    ico_sl = icon("sliders", 13, ""),
                    ico_tr = icon("trash", 13, ""),
                ));

                format!(
                    r##"<tr>
                      <td>
                        <div class="adm-user-cell">
                          <span class="{av_cls}" aria-hidden="true">{init_e}</span>
                          <div class="adm-user-cell__meta">
                            <strong>{name_e}</strong>
                            {contact_h}
                          </div>
                        </div>
                      </td>
                      <td>
                        <div class="adm-user-cls">{cls_e}</div>
                        <div style="margin-top:4px">{auth_b}</div>
                      </td>
                      <td>{status_badge}</td>
                      <td>{progress_cell}</td>
                      <td><span class="adm-last-act">{last_e}</span></td>
                      <td><div class="user-row-actions">{acts}</div></td>
                    </tr>"##,
                    init_e = esc(&init),
                    name_e = esc(name),
                    cls_e = esc(&cls_lbl),
                    auth_b = auth_badge_html(provider),
                    last_e = esc(last_lbl),
                )
            })
            .collect()
    };

    let local_cid = store.class_id().unwrap_or("2eme-bac-sc-math");

    format!(
        r##"<div class="adm-page-intro">
          <div>
            <span class="adm-eyebrow">Accès &amp; Comptes</span>
            <h2>Utilisateurs</h2>
            <p>Gérez les comptes élèves et professeurs, suivez la progression et inspectez les portfolios.</p>
          </div>
          <div class="adm-intro-actions">
            <button class="btn sm" type="button" {act_pf} data-student="__local__" data-class="{lcid_a}" title="Inspecter le portfolio de la session locale de ce navigateur">{ico_loc} Session locale</button>
            <button class="btn primary sm" type="button" {act_add}>{ico_p} Nouveau compte</button>
          </div>
        </div>

        <section class="adm-metric-grid adm-metric-grid--6" aria-label="Synthèse des comptes">
          <div class="adm-metric"><span class="adm-metric__label">Total comptes</span><strong class="adm-metric__value">{c_total}</strong><span class="adm-metric__hint">Répertoire</span></div>
          <div class="adm-metric"><span class="adm-metric__label">Élèves</span><strong class="adm-metric__value">{c_students}</strong><span class="adm-metric__hint">Inscrits</span></div>
          <div class="adm-metric"><span class="adm-metric__label">Professeurs</span><strong class="adm-metric__value">{c_profs}</strong><span class="adm-metric__hint">Équipe</span></div>
          <div class="adm-metric"><span class="adm-metric__label">En attente</span><strong class="adm-metric__value" style="color:{pcol}">{c_pending}</strong><span class="adm-metric__hint">À valider</span></div>
          <div class="adm-metric"><span class="adm-metric__label">Actifs (7 j)</span><strong class="adm-metric__value" style="color:var(--ok)">{c_active7d}</strong><span class="adm-metric__hint">Récents</span></div>
          <div class="adm-metric"><span class="adm-metric__label">Cloud</span><strong class="adm-metric__value" style="color:var(--accent)">{c_cloud}</strong><span class="adm-metric__hint">Synchronisés</span></div>
        </section>

        <div class="adm-cmd-bar">
          <div class="adm-cmd-bar__row">
            <div class="orient-search adm-cmd-search">
              {ico_s}
              <input type="search" id="adm-user-search" {act_srch} value="{q_val}" placeholder="Rechercher élève, téléphone, email, classe…" autocomplete="off" />
            </div>
            <div class="adm-role-pills" role="group" aria-label="Filtrer par rôle">{role_pills}</div>
          </div>
          <div class="adm-cmd-bar__row adm-cmd-bar__row--sub">
            <select class="inp adm-cmd-sel" {act_cls} aria-label="Filtrer par classe">{cls_opts}</select>
            <select class="inp adm-cmd-sel" {act_srt} aria-label="Trier les comptes">
              <option value="lastActive"{s1}>Tri : Dernière activité</option>
              <option value="progress"{s2}>Tri : Progression</option>
              <option value="name"{s3}>Tri : Nom (A→Z)</option>
              <option value="registered"{s4}>Tri : Inscription</option>
            </select>
            <span class="adm-intro-note" style="margin-inline-start:auto">{c_filtered} affiché(s)</span>
          </div>
        </div>

        <div class="table-wrap"><table class="data adm-users-tbl">
          <thead><tr><th>Identité</th><th>Classe &amp; Accès</th><th>Rôle / Statut</th><th>Progression globale</th><th>Activité</th><th>Actions</th></tr></thead>
          <tbody>{table_rows}</tbody>
        </table></div>"##,
        act_pf = data_action(Action::AdminOpenPortfolio),
        act_add = data_action(Action::AdminAddUserModal),
        act_srch = data_action(Action::AdminUsersSearch),
        act_cls = data_action(Action::AdminUsersClass),
        act_srt = data_action(Action::AdminUsersSort),
        pcol = if c_pending > 0 { "var(--am)" } else { "var(--ink)" },
        ico_s = icon("search", 14, ""),
        q_val = esc_attr(&st.user_search),
        s1 = if sk == "lastActive" { " selected" } else { "" },
        s2 = if sk == "progress" { " selected" } else { "" },
        s3 = if sk == "name" { " selected" } else { "" },
        s4 = if sk == "registered" { " selected" } else { "" },
        lcid_a = esc_attr(local_cid),
        ico_loc = icon("graduation", 14, ""),
        ico_p = icon("plus", 14, ""),
    )
}

/* ═══════════════════════════════════════════════════════════════════════════
 * 2. PORTFOLIO & PROGRESSION DÉTAILLÉE ÉLÈVE (Modale 3 onglets 100 % Rust)
 * ═══════════════════════════════════════════════════════════════════════════ */

/// Calcule le payload Portfolio Rust complet pour l'élève actuellement ouvert dans `AdminState`.
pub fn compute_active_portfolio(
    st: &AdminState,
    store: &Store,
    class_cache: &BTreeMap<String, Value>,
    now_ms: u64,
) -> Option<Value> {
    let sid = st.portfolio_student_id.as_deref()?;

    let (student_meta, record) = if sid == "__local__" {
        let first = store.first_name().trim();
        let last = store.profile["lastName"].as_str().unwrap_or("").trim();
        let full = format!("{first} {last}").trim().to_string();
        let name = if full.is_empty() { "Session locale active".into() } else { full };
        let cid = store.class_id().unwrap_or("2eme-bac-sc-math");
        (
            json!({
                "id": "__local__",
                "name": name,
                "classId": cid,
                "phone": store.profile["phone"].as_str().unwrap_or(""),
                "authProvider": "local",
                "role": "student",
                "status": "approved",
            }),
            json!({
                "uid": "__local__",
                "displayName": name,
                "updatedAt": now_ms,
                "profile": &store.profile,
                "progress-revision": &store.revision,
                "progress-quiz": &store.quiz,
                "progress-exercises": &store.exercises,
                "progress-core": &store.core,
            }),
        )
    } else {
        // Cherche les métadonnées depuis users ou students_summary
        let dir_u = store
            .users
            .as_array()
            .and_then(|a| a.iter().find(|u| u["id"].as_str() == Some(sid)));
        let sum_u = store
            .students_summary
            .as_array()
            .and_then(|a| a.iter().find(|s| s["studentId"].as_str() == Some(sid)));
        let meta = json!({
            "id": sid,
            "name": dir_u.and_then(|u| u["name"].as_str())
                .or_else(|| sum_u.and_then(|s| s["name"].as_str()))
                .unwrap_or("Élève"),
            "classId": dir_u.and_then(|u| u["classId"].as_str()).filter(|s| !s.is_empty())
                .or_else(|| sum_u.and_then(|s| s["classId"].as_str()).filter(|s| !s.is_empty()))
                .or(st.portfolio_class_id.as_deref())
                .unwrap_or(""),
            "phone": dir_u.and_then(|u| u["phone"].as_str()).filter(|s| *s != "—")
                .or_else(|| sum_u.and_then(|s| s["phone"].as_str()))
                .unwrap_or(""),
            "email": sum_u.and_then(|s| s["email"].as_str()).unwrap_or(""),
            "role": dir_u.and_then(|u| u["role"].as_str()).unwrap_or("student"),
            "status": dir_u.and_then(|u| u["status"].as_str()).unwrap_or("approved"),
            "profId": dir_u.and_then(|u| u["profId"].as_str()).unwrap_or(""),
            "authProvider": sum_u.and_then(|s| s["authProvider"].as_str())
                .or_else(|| dir_u.and_then(|u| u["authProvider"].as_str()))
                .unwrap_or("local"),
        });
        let rec = st.portfolio_record.clone().unwrap_or_else(|| json!({}));
        (meta, rec)
    };

    let cid = record["profile"]["classId"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| student_meta["classId"].as_str().filter(|s| !s.is_empty()))
        .unwrap_or("");
    let class_doc = class_cache.get(cid).cloned().unwrap_or(Value::Null);
    let unlocked = store
        .config
        .get("unlockedChapters")
        .cloned()
        .unwrap_or_else(|| json!({}));

    Some(json_engine::portfolio::op_student_portfolio(&json!({
        "student": student_meta,
        "record": record,
        "classDoc": class_doc,
        "classmates": &store.students_summary,
        "unlockedChapters": unlocked,
        "nowMs": now_ms,
    })))
}

pub fn render_student_portfolio_modal(
    st: &AdminState,
    store: &Store,
    class_cache: &BTreeMap<String, Value>,
    now_ms: u64,
) -> (String, String, String, String, String) {
    let sid = st.portfolio_student_id.as_deref().unwrap_or("");
    if st.portfolio_loading {
        let body = r##"<div class="adm-pf-loading" aria-busy="true">
          <div class="skeleton" style="height:68px;border-radius:12px;margin-bottom:14px"></div>
          <div style="display:grid;grid-template-columns:240px 1fr;gap:14px">
            <div class="skeleton" style="height:320px;border-radius:12px"></div>
            <div class="skeleton" style="height:320px;border-radius:12px"></div>
          </div>
        </div>"##
            .to_string();
        return (
            "Portfolio élève".into(),
            "Chargement du relevé cloud…".into(),
            body,
            format!(r##"<button type="button" class="btn" {}>Fermer</button>"##, data_action(Action::ModalClose)),
            String::new(),
        );
    }

    let Some(pf) = compute_active_portfolio(st, store, class_cache, now_ms) else {
        return (
            "Portfolio élève".into(),
            "".into(),
            r##"<div class="empty">Aucun élève sélectionné.</div>"##.into(),
            format!(r##"<button type="button" class="btn" {}>Fermer</button>"##, data_action(Action::ModalClose)),
            String::new(),
        );
    };

    let s_name = pf["student"]["name"].as_str().unwrap_or("Élève");
    let s_cid = pf["student"]["classId"].as_str().unwrap_or("");
    let s_phone = pf["student"]["phone"].as_str().unwrap_or("");
    let s_email = pf["student"]["email"].as_str().unwrap_or("");
    let s_school = pf["student"]["school"].as_str().unwrap_or("");
    let s_prov = pf["student"]["authProvider"].as_str().unwrap_or("local");

    let ov = &pf["overview"];
    let g_pct = ov["globalCompletionPct"].as_u64().unwrap_or(0);
    let ch_started = ov["chaptersStarted"].as_u64().unwrap_or(0);
    let ch_total = ov["chaptersTotal"].as_u64().unwrap_or(0);
    let ch_valid = ov["chaptersValidated"].as_u64().unwrap_or(0);
    let study_lbl = ov["estimatedStudyLabel"].as_str().unwrap_or("—");
    let last_lbl = ov["lastActiveLabel"].as_str().unwrap_or("Jamais");

    let comp = &pf["comparison"];
    let cohort_n = comp["cohortSize"].as_u64().unwrap_or(0);
    let rank_opt = comp["studentRank"].as_u64();
    let cls_avg = comp["classAvgCompletionPct"].as_u64().unwrap_or(0);

    let diag = &pf["diagnostic"];
    let diag_code = diag["code"].as_str().unwrap_or("nouveau");
    let diag_lbl = diag["label"].as_str().unwrap_or("");
    let diag_action = diag["priorityAction"].as_str().unwrap_or("");

    let report_text = pf["reportText"].as_str().unwrap_or("").to_string();

    let cls_label = if s_cid.is_empty() {
        "Classe non définie".to_string()
    } else {
        format_class_name(s_cid)
    };
    let contact = if !s_phone.is_empty() { s_phone } else { s_email };
    let subtitle = if contact.is_empty() {
        cls_label.clone()
    } else {
        format!("{cls_label} · {contact}")
    };

    let err_banner = match st.portfolio_error.as_deref() {
        Some(err) if !err.is_empty() => format!(
            r##"<div class="adm-alert" style="margin-bottom:12px"><span class="adm-alert__ico">{}</span><div class="adm-alert__body"><span class="adm-alert__msg">{}</span></div></div>"##,
            icon("warning", 15, ""),
            esc(err)
        ),
        _ => String::new(),
    };

    let rank_badge = if let Some(r) = rank_opt {
        format!(r##"<span class="badge badge--accent">Rang #{r} / {cohort_n} · Moy. classe {cls_avg}%</span>"##)
    } else {
        String::new()
    };

    let diag_badge_cls = match diag_code {
        "actif" => "badge--ok",
        "a_surveiller" => "badge--am",
        "inactif" => "badge--err",
        _ => "",
    };

    let header_html = format!(
        r##"<div class="adm-pf-head">
          <div class="adm-pf-head__id">
            <span class="adm-avatar adm-avatar--lg" aria-hidden="true">{init_e}</span>
            <div class="adm-pf-head__meta">
              <div class="adm-pf-head__badges">
                {auth_b}
                <span class="badge {diag_badge_cls}">{diag_e}</span>
                {rank_badge}
                {school_b}
              </div>
              <div class="adm-pf-head__stats">
                <span><strong>{ch_started}/{ch_total}</strong> chapitres ({ch_valid} validés)</span>
                <span>·</span>
                <span>Temps estimé <strong>{study_e}</strong></span>
                <span>·</span>
                <span>Activité : <strong>{last_e}</strong></span>
              </div>
            </div>
          </div>
          <div class="adm-pf-head__prog">
            <div class="adm-pf-head__pct"><strong>{g_pct}%</strong><span>Global</span></div>
            <div class="adm-prog-bar adm-prog-bar--lg"><span class="adm-prog-bar__fill {g_cls}" style="width:{g_pct}%"></span></div>
          </div>
        </div>"##,
        init_e = esc(&initials_of(s_name)),
        auth_b = auth_badge_html(s_prov),
        diag_e = esc(diag_lbl),
        school_b = if s_school.is_empty() {
            String::new()
        } else {
            format!(r##"<span class="badge">{}</span>"##, esc(s_school))
        },
        study_e = esc(study_lbl),
        last_e = esc(last_lbl),
        g_cls = if g_pct >= 70 { "is-ok" } else if g_pct >= 30 { "is-accent" } else { "is-muted" },
    );

    let active_tab = match st.portfolio_tab.as_str() {
        "diagnostic" | "concours" => st.portfolio_tab.as_str(),
        _ => "cours",
    };

    let tabs_html = format!(
        r##"<div class="adm-pf-tabs" role="tablist">
          <button type="button" class="adm-pf-tab{t1}" role="tab" aria-selected="{a1}" {act_tab} data-tab="cours">{ico_b} Progression des cours</button>
          <button type="button" class="adm-pf-tab{t2}" role="tab" aria-selected="{a2}" {act_tab} data-tab="diagnostic">{ico_t} Diagnostic &amp; Classe</button>
          <button type="button" class="adm-pf-tab{t3}" role="tab" aria-selected="{a3}" {act_tab} data-tab="concours">{ico_c} Concours &amp; Examens</button>
        </div>"##,
        act_tab = data_action(Action::AdminPfTab),
        t1 = if active_tab == "cours" { " is-active" } else { "" },
        t2 = if active_tab == "diagnostic" { " is-active" } else { "" },
        t3 = if active_tab == "concours" { " is-active" } else { "" },
        a1 = active_tab == "cours",
        a2 = active_tab == "diagnostic",
        a3 = active_tab == "concours",
        ico_b = icon("book-open", 14, ""),
        ico_t = icon("target", 14, ""),
        ico_c = icon("trophy", 14, ""),
    );

    let tab_body = match active_tab {
        "diagnostic" => render_pf_diagnostic_tab(&pf, diag_code, diag_lbl, diag_action),
        "concours" => render_pf_concours_tab(&pf),
        _ => render_pf_cours_tab(&pf, st.portfolio_chapter_key.as_deref()),
    };

    let body = format!("{err_banner}{header_html}{tabs_html}<div class=\"adm-pf-panel\">{tab_body}</div>");

    let footer = format!(
        r##"<div class="adm-pf-foot">
          <div class="adm-pf-foot__left">
            <button type="button" class="btn sm" {act_cp}>{ico_cp} Copier le relevé</button>
            <button type="button" class="btn sm" {act_nt} data-student="{sid_a}" data-name="{nm_a}" data-class="{cid_a}">{ico_bl} Notifier</button>
            {ref_btn}
          </div>
          <button type="button" class="btn primary sm" {act_cls}>Fermer</button>
        </div>"##,
        act_cp = data_action(Action::AdminPfCopyReport),
        act_nt = data_action(Action::AdminPfNotify),
        act_cls = data_action(Action::ModalClose),
        ico_cp = icon("copy", 14, ""),
        ico_bl = icon("bell", 14, ""),
        sid_a = esc_attr(sid),
        nm_a = esc_attr(s_name),
        cid_a = esc_attr(s_cid),
        ref_btn = if sid != "__local__" {
            format!(
                r##"<button type="button" class="btn sm" {act_rf}>{ico_r} Actualiser</button>"##,
                act_rf = data_action(Action::AdminPfRefresh),
                ico_r = icon("refresh", 14, ""),
            )
        } else {
            String::new()
        },
    );

    (s_name.to_string(), subtitle, body, footer, report_text)
}

fn render_pf_cours_tab(pf: &Value, selected_key: Option<&str>) -> String {
    let chapters = pf["chapters"].as_array().cloned().unwrap_or_default();
    if chapters.is_empty() {
        return format!(
            r##"<div class="empty">{}<div>Aucun chapitre trouvé pour cette classe. Assignez une classe au compte pour suivre tout le programme.</div></div>"##,
            icon("book-open", 24, "")
        );
    }

    let sel_ch = selected_key
        .and_then(|k| chapters.iter().find(|c| c["key"].as_str() == Some(k)))
        .or_else(|| chapters.iter().find(|c| c["worked"].as_bool() == Some(true)))
        .unwrap_or(&chapters[0]);
    let active_k = sel_ch["key"].as_str().unwrap_or("");

    let act_ch = data_action(Action::AdminPfCh);
    let rail_html: String = chapters
        .iter()
        .map(|ch| {
            let k = ch["key"].as_str().unwrap_or("");
            let title = ch["title"].as_str().unwrap_or(ch["chapterId"].as_str().unwrap_or(""));
            let pct = ch["completionPct"].as_u64().unwrap_or(0);
            let state = ch["state"].as_str().unwrap_or("todo");
            let is_sel = k == active_k;
            let dot_cls = match state {
                "done" => "is-done",
                "active" => "is-active",
                _ => "is-todo",
            };
            format!(
                r##"<button type="button" class="adm-pf-ch{sel_c}" {act_ch} data-key="{k_a}">
                  <span class="adm-pf-ch__dot {dot_cls}" aria-hidden="true"></span>
                  <div class="adm-pf-ch__txt">
                    <span class="adm-pf-ch__title">{t_e}</span>
                    <div class="adm-prog-bar adm-prog-bar--xs"><span class="adm-prog-bar__fill {dot_cls}" style="width:{pct}%"></span></div>
                  </div>
                  <span class="adm-pf-ch__pct">{pct}%</span>
                </button>"##,
                sel_c = if is_sel { " is-selected" } else { "" },
                k_a = esc_attr(k),
                t_e = esc(title),
            )
        })
        .collect();

    // Panneau de détail droit pour le chapitre sélectionné
    let ch_cid = sel_ch["classId"].as_str().unwrap_or("");
    let ch_id = sel_ch["chapterId"].as_str().unwrap_or("");
    let ch_title = sel_ch["title"].as_str().unwrap_or(ch_id);
    let ch_pct = sel_ch["completionPct"].as_u64().unwrap_or(0);
    let m_score = sel_ch["masteryScore"].as_u64().unwrap_or(0);
    let m_lvl = sel_ch["masteryLevel"].as_str().unwrap_or("debutant");
    let m_rec = sel_ch["recommendation"].as_str().unwrap_or("");
    let ch_last = sel_ch["lastActiveLabel"].as_str().unwrap_or("Jamais");
    let unlocked = sel_ch["unlockedByAdmin"].as_bool().unwrap_or(false);
    // Rétention (courbe d'oubli) : portée par le badge « Maîtrise » et la recommandation existants.
    let ret = &sel_ch["retention"];
    let ret_status = ret["status"].as_str().unwrap_or("nouveau");
    let ret_pct = ret["retentionPct"].as_u64().unwrap_or(0);
    let m_tip = if ret_status == "nouveau" {
        String::new()
    } else {
        format!(
            r##" title="{}""##,
            esc_attr(&format!(
                "Rétention estimée aujourd'hui : {ret_pct}% ({}) · stabilité {} j · réussite récente {}%",
                ret["label"].as_str().unwrap_or(""),
                ret["stabilityDays"].as_f64().unwrap_or(0.0),
                ret["masteryPct"].as_u64().unwrap_or(0),
            ))
        )
    };
    let m_rec_owned = if matches!(ret_status, "a-revoir" | "fragile") {
        let lead = if ret_status == "fragile" {
            "Échecs récents répétés".to_string()
        } else {
            format!("Rétention estimée à {ret_pct}%")
        };
        if m_rec.is_empty() {
            format!("{lead} : prescrire une relecture de la fiche puis un nouveau quiz.")
        } else {
            format!("{lead} : prescrire une relecture puis un nouveau quiz. {m_rec}")
        }
    } else {
        m_rec.to_string()
    };
    let m_rec = m_rec_owned.as_str();
    let (m_cls, m_lbl) = match m_lvl {
        "maitrise" => ("badge--ok", "Maîtrisé"),
        "solide" => ("badge--accent", "Solide"),
        "en_cours" => ("badge--am", "En cours"),
        _ => ("", "Débutant"),
    };

    // Volet 1 : Fiches de cours
    let rev_pct = sel_ch["revisionPct"].as_u64().unwrap_or(0);
    let blanks_rev = sel_ch["blanksRevealed"].as_u64().unwrap_or(0);
    let blanks_wk = sel_ch["blanksWorked"].as_u64().unwrap_or(0);
    let blanks_tot = sel_ch["blanksTotal"].as_u64().unwrap_or(0);
    let sheets = sel_ch["sheets"].as_array().cloned().unwrap_or_default();
    let sheets_html: String = if sheets.is_empty() {
        r##"<div class="body-muted" style="font-size:12.5px">Aucune fiche consultée pour l’instant.</div>"##.into()
    } else {
        sheets
            .iter()
            .map(|sh| {
                let st = sh["title"].as_str().unwrap_or("Fiche");
                let sp = sh["pct"].as_u64().unwrap_or(0);
                format!(
                    r##"<div class="adm-pf-sheet-row">
                      <span>{st_e}</span>
                      <div class="adm-prog-bar"><span class="adm-prog-bar__fill is-accent" style="width:{sp}%"></span></div>
                      <strong>{sp}%</strong>
                    </div>"##,
                    st_e = esc(st),
                )
            })
            .collect()
    };

    // Volet 2 : Quiz
    let q_best = sel_ch["quizBestPct"].as_u64();
    let q_last = sel_ch["quizLastPct"].as_u64();
    let q_att = sel_ch["quizAttempts"].as_u64().unwrap_or(0);
    let q_ans = sel_ch["quizAnsweredPct"].as_u64().unwrap_or(0);
    let q_dur = sel_ch["quizAvgDurationLabel"].as_str().unwrap_or("—");
    let q_hist = sel_ch["quizHistory"].as_array().cloned().unwrap_or_default();
    let q_strip: String = if q_hist.is_empty() {
        r##"<div class="body-muted" style="font-size:12.5px">Aucun essai quiz soumis.</div>"##.into()
    } else {
        let pills: String = q_hist
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let sc = h["score"].as_u64().unwrap_or(0);
                let tot = h["total"].as_u64().unwrap_or(0);
                let pct = h["pct"].as_u64().unwrap_or(0);
                let ok = h["passed"].as_bool().unwrap_or(false);
                let dur = json_engine::portfolio::format_duration_sec(
                    h["durationSec"].as_u64().unwrap_or(0),
                );
                let tip = format!("Essai #{} : {sc}/{tot} ({pct}%) · {dur}", i + 1);
                format!(
                    r##"<span class="adm-pf-qpill {cls}" title="{tip_a}">{mark} {pct}%</span>"##,
                    cls = if ok { "is-ok" } else { "is-ko" },
                    tip_a = esc_attr(&tip),
                    mark = if ok { "✓" } else { "✕" },
                )
            })
            .collect();
        format!(r##"<div class="adm-pf-strip">{pills}</div>"##)
    };

    // Volet 3 : Exercices d'application
    let ex_done = sel_ch["exercisesDone"].as_u64().unwrap_or(0);
    let ex_total = sel_ch["exercisesTotal"].as_u64().unwrap_or(0);
    let ex_easy = sel_ch["exercisesEasy"].as_u64().unwrap_or(0);
    let ex_med = sel_ch["exercisesMedium"].as_u64().unwrap_or(0);
    let ex_hard = sel_ch["exercisesHard"].as_u64().unwrap_or(0);
    let ex_auto = sel_ch["exercisesAutonomous"].as_u64().unwrap_or(0);
    // Autonomie : part des exercices évalués réussis sans aucun indice.
    let auto_badge = if ex_done > 0 {
        format!(
            r##" <span class="badge badge--ok" title="Exercices évalués sans consulter d’indice">Autonomie {}/{}</span>"##,
            ex_auto, ex_done
        )
    } else {
        String::new()
    };
    let ex_list = sel_ch["exercises"].as_array().cloned().unwrap_or_default();
    let ex_html: String = if ex_list.is_empty() {
        r##"<div class="body-muted" style="font-size:12.5px">Aucun exercice évalué dans ce chapitre.</div>"##.into()
    } else {
        ex_list
            .iter()
            .enumerate()
            .map(|(idx, ex)| {
                let eid = ex["id"].as_str().unwrap_or("");
                let ev = ex["evaluated"].as_str().unwrap_or("");
                let lbl = ex["label"].as_str().unwrap_or("Non traité");
                let d_lbl = ex["durationLabel"].as_str().unwrap_or("—");
                let h_lbl = ex["hintsLabel"].as_str().unwrap_or("");
                let h_cls = if ex["hintsUsed"].as_u64() == Some(0) && ex["hintsAll"].as_bool() != Some(true) {
                    "adm-pf-hints is-auto"
                } else {
                    "adm-pf-hints"
                };
                let hints_html = if h_lbl.is_empty() {
                    String::new()
                } else {
                    format!(r##"<span class="{h_cls}">{}</span>"##, esc(h_lbl))
                };
                let b_cls = match ev {
                    "easy" | "facile" | "mastered" => "badge--ok",
                    "medium" | "moyen" | "correct" => "badge--accent",
                    "hard" | "difficile" => "badge--err",
                    _ => "",
                };
                format!(
                    r##"<div class="adm-pf-ex-row">
                      <span class="adm-pf-ex-row__id">Ex. {n} <small class="t-mono body-muted">{eid_e}</small></span>
                      <span class="body-muted" style="font-size:12px">{d_e}</span>
                      {hints_html}
                      <span class="badge {b_cls}">{lbl_e}</span>
                    </div>"##,
                    n = idx + 1,
                    eid_e = esc(eid),
                    d_e = esc(d_lbl),
                    lbl_e = esc(lbl),
                )
            })
            .collect()
    };

    let unlock_btn = if unlocked {
        format!(r##"<span class="badge badge--ok">{} Débloqué (Admin)</span>"##, icon("lock-open", 12, ""))
    } else {
        format!(
            r##"<button type="button" class="btn sm" {act} data-class="{c_a}" data-ch="{ch_a}">{ico} Débloquer ce chapitre</button>"##,
            act = data_action(Action::AdminUnlockCh),
            c_a = esc_attr(ch_cid),
            ch_a = esc_attr(ch_id),
            ico = icon("lock-open", 13, ""),
        )
    };

    format!(
        r##"<div class="adm-pf-split">
          <aside class="adm-pf-rail" aria-label="Chapitres de la classe">{rail_html}</aside>
          <div class="adm-pf-detail">
            <div class="adm-pf-ch-head">
              <div>
                <h3 class="adm-pf-ch-head__title">{ch_title_e}</h3>
                <div class="adm-pf-ch-head__sub">
                  <span class="badge {m_cls}"{m_tip}>Maîtrise : {m_lbl} ({m_score}%)</span>
                  <span class="body-muted" style="font-size:12px">Dernière activité : {ch_last_e}</span>
                </div>
              </div>
              <div class="adm-pf-ch-head__right">
                <strong class="adm-pf-big-pct">{ch_pct}%</strong>
                {unlock_btn}
              </div>
            </div>
            {rec_html}

            <section class="adm-pf-card">
              <header class="adm-pf-card__head">
                <strong>{ico_rev} 1. Fiches de cours &amp; Révision</strong>
                <span class="badge">{rev_pct}% · {blanks_lbl}</span>
              </header>
              <div class="adm-pf-card__body">{sheets_html}</div>
            </section>

            <section class="adm-pf-card">
              <header class="adm-pf-card__head">
                <strong>{ico_qz} 2. Quiz du chapitre</strong>
                <span class="badge {q_bcls}">{q_summary}</span>
              </header>
              <div class="adm-pf-card__body">
                <div class="adm-pf-kv-row">
                  <span>Meilleur : <strong>{q_best_s}</strong></span>
                  <span>Dernier : <strong>{q_last_s}</strong></span>
                  <span>Essais : <strong>{q_att}</strong></span>
                  <span>Répondu : <strong>{q_ans}%</strong></span>
                  <span>Durée moy. : <strong>{q_dur_e}</strong></span>
                </div>
                {q_strip}
              </div>
            </section>

            <section class="adm-pf-card">
              <header class="adm-pf-card__head">
                <strong>{ico_ex} 3. Exercices d’application</strong>
                <span class="badge">{ex_done}/{ex_total} évalué(s) · {ex_easy} facile · {ex_med} correct · {ex_hard} difficile</span>{auto_badge}
              </header>
              <div class="adm-pf-card__body">{ex_html}</div>
            </section>
          </div>
        </div>"##,
        ch_title_e = esc(ch_title),
        ch_last_e = esc(ch_last),
        rec_html = if m_rec.is_empty() {
            String::new()
        } else {
            format!(r##"<div class="adm-pf-rec">{}<span>{}</span></div>"##, icon("sparkles", 14, ""), esc(m_rec))
        },
        ico_rev = icon("book-open", 14, ""),
        blanks_lbl = if blanks_tot > 0 {
            format!("{blanks_wk}/{blanks_tot} blancs travaillés")
        } else {
            format!("{blanks_rev} blanc(s) révélé(s)")
        },
        ico_qz = icon("square-root", 14, ""),
        q_bcls = match q_best {
            Some(b) if b >= 70 => "badge--ok",
            Some(_) => "badge--am",
            None => "",
        },
        q_summary = match q_best {
            Some(b) => format!("Meilleur {b}% ({q_att} essai(s))"),
            None => format!("En cours · {q_ans}%"),
        },
        q_best_s = q_best.map(|v| format!("{v}%")).unwrap_or_else(|| "—".into()),
        q_last_s = q_last.map(|v| format!("{v}%")).unwrap_or_else(|| "—".into()),
        q_dur_e = esc(q_dur),
        ico_ex = icon("calculator", 14, ""),
    )
}

fn render_pf_diagnostic_tab(
    pf: &Value,
    diag_code: &str,
    diag_lbl: &str,
    diag_action: &str,
) -> String {
    let comp = &pf["comparison"];
    let cohort_n = comp["cohortSize"].as_u64().unwrap_or(0);
    let metrics = comp["metrics"].as_array().cloned().unwrap_or_default();

    let comp_rows: String = metrics
        .iter()
        .map(|m| {
            let lbl = m["label"].as_str().unwrap_or("");
            let unit = m["unit"].as_str().unwrap_or("");
            let st_v = m["student"].as_u64().unwrap_or(0);
            let avg_v = m["average"].as_u64().unwrap_or(0);
            let max_v = m["max"].as_u64().unwrap_or(1).max(1);
            let rank = m["rank"].as_u64().unwrap_or(1);
            let st_w = ((st_v * 100) / max_v).min(100);
            let avg_w = ((avg_v * 100) / max_v).min(100);
            let tone = if st_v >= avg_v && st_v > 0 { "is-ok" } else { "is-accent" };
            format!(
                r##"<div class="adm-pf-comp-row">
                  <div class="adm-pf-comp-row__head">
                    <strong>{lbl_e}</strong>
                    <span>Élève : <strong>{st_v}{unit}</strong> · Moy. classe : {avg_v}{unit} · Max : {max_v}{unit} {rk}</span>
                  </div>
                  <div class="adm-pf-comp-track">
                    <span class="adm-pf-comp-fill {tone}" style="width:{st_w}%"></span>
                    <span class="adm-pf-comp-avg" style="inset-inline-start:{avg_w}%" title="Moyenne classe : {avg_v}{unit}"></span>
                  </div>
                </div>"##,
                lbl_e = esc(lbl),
                rk = if cohort_n > 1 { format!("· #{rank}/{cohort_n}") } else { String::new() },
            )
        })
        .collect();

    let strengths = pf["diagnostic"]["strengths"].as_array().cloned().unwrap_or_default();
    let weaks = pf["diagnostic"]["weakPoints"].as_array().cloned().unwrap_or_default();

    let str_html: String = if strengths.is_empty() {
        r##"<div class="body-muted" style="font-size:12.5px">Aucun chapitre encore solidement maîtrisé.</div>"##.into()
    } else {
        strengths
            .iter()
            .map(|s| {
                let t = s["title"].as_str().unwrap_or("");
                let ms = s["masteryScore"].as_u64().unwrap_or(0);
                format!(r##"<div class="adm-pf-diag-item is-ok"><span>{}</span><strong>{ms}%</strong></div>"##, esc(t))
            })
            .collect()
    };

    let weak_html: String = if weaks.is_empty() {
        r##"<div class="body-muted" style="font-size:12.5px">Aucun point de blocage détecté.</div>"##.into()
    } else {
        weaks
            .iter()
            .map(|w| {
                let t = w["title"].as_str().unwrap_or("");
                let reasons: String = w["reasons"]
                    .as_array()
                    .map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" · "))
                    .unwrap_or_default();
                format!(
                    r##"<div class="adm-pf-diag-item is-warn"><div><strong>{}</strong><div class="body-muted" style="font-size:12px">{}</div></div></div>"##,
                    esc(t),
                    esc(&reasons)
                )
            })
            .collect()
    };

    let cadre_tot = pf["cadre"]["total"].as_u64().unwrap_or(0);
    let callout_cls = match diag_code {
        "actif" => "is-ok",
        "inactif" => "is-err",
        _ => "is-warn",
    };

    format!(
        r##"<div class="adm-pf-callout {callout_cls}">
          <strong>Diagnostic : {diag_e}</strong>
          <p>{act_e}</p>
        </div>

        <section class="adm-pf-card">
          <header class="adm-pf-card__head">
            <strong>Comparaison avec la classe</strong>
            <span class="badge">{cohort_lbl}</span>
          </header>
          <div class="adm-pf-card__body">{comp_rows}</div>
        </section>

        <div class="adm-pf-two-col">
          <section class="adm-pf-card">
            <header class="adm-pf-card__head"><strong>Points forts</strong><span class="badge badge--ok">{sn}</span></header>
            <div class="adm-pf-card__body">{str_html}</div>
          </section>
          <section class="adm-pf-card">
            <header class="adm-pf-card__head"><strong>À consolider</strong><span class="badge badge--am">{wn}</span></header>
            <div class="adm-pf-card__body">{weak_html}</div>
          </section>
        </div>

        <section class="adm-pf-card">
          <header class="adm-pf-card__head">
            <strong>Cadre Référentiel</strong>
            <span class="badge badge--accent">{cadre_tot} compétence(s) validée(s)</span>
          </header>
        </section>"##,
        diag_e = esc(diag_lbl),
        act_e = esc(diag_action),
        cohort_lbl = if cohort_n > 0 {
            format!("{cohort_n} élève(s) actif(s) dans la classe")
        } else {
            "Cohorte insuffisante".into()
        },
        sn = strengths.len(),
        wn = weaks.len(),
    )
}

fn render_pf_concours_tab(pf: &Value) -> String {
    let conc = &pf["concours"];
    let tot = conc["totalAttempts"].as_u64().unwrap_or(0);
    let cnt = conc["schoolsCount"].as_u64().unwrap_or(0);
    let last = conc["lastLabel"].as_str().unwrap_or("Jamais");
    let schools = conc["schools"].as_array().cloned().unwrap_or_default();

    if schools.is_empty() {
        return format!(
            r##"<div class="empty">{}<div>Aucun entraînement Concours (ENSA, ENSAM, Médecine…) enregistré pour cet élève.</div></div>"##,
            icon("trophy", 26, "")
        );
    }

    let rows: String = schools
        .iter()
        .map(|s| {
            let name = s["school"].as_str().unwrap_or("");
            let best = s["bestPct"].as_u64().unwrap_or(0);
            let att = s["attempts"].as_u64().unwrap_or(0);
            let ll = s["lastLabel"].as_str().unwrap_or("");
            format!(
                r##"<div class="adm-pf-sheet-row">
                  <strong>{n_e}</strong>
                  <div class="adm-prog-bar"><span class="adm-prog-bar__fill {c}" style="width:{best}%"></span></div>
                  <span><strong>{best}%</strong> · {att} essai(s) · {ll_e}</span>
                </div>"##,
                n_e = esc(name),
                c = if best >= 70 { "is-ok" } else { "is-accent" },
                ll_e = esc(ll),
            )
        })
        .collect();

    format!(
        r##"<div class="kpi-grid" style="margin-bottom:14px">
          <div class="kpi"><div class="kpi__value">{tot}</div><div class="kpi__label">Essais concours</div></div>
          <div class="kpi"><div class="kpi__value">{cnt}</div><div class="kpi__label">Écoles pratiquées</div></div>
          <div class="kpi"><div class="kpi__value" style="font-size:18px">{last_e}</div><div class="kpi__label">Dernier essai</div></div>
        </div>
        <section class="adm-pf-card">
          <header class="adm-pf-card__head"><strong>Meilleurs scores par école</strong></header>
          <div class="adm-pf-card__body">{rows}</div>
        </section>"##,
        last_e = esc(last),
    )
}

/* ═══════════════════════════════════════════════════════════════════════════
 * 3. CONFIGURATION COMPTE & MOT DE PASSE (Modale Admin)
 * ═══════════════════════════════════════════════════════════════════════════ */

pub fn render_user_config_modal(
    user: &Value,
    classes: &[Value],
    profs: &[Value],
) -> (String, String, String, String) {
    let uid = user["id"].as_str().unwrap_or("");
    let name = user["name"].as_str().unwrap_or("Compte");
    let phone = user["phone"].as_str().unwrap_or("");
    let email = user["email"].as_str().unwrap_or("");
    let cid = user["classId"].as_str().unwrap_or("");
    let role = user["role"].as_str().unwrap_or("student");
    let status = user["status"].as_str().unwrap_or("approved");
    let prof_id = user["profId"].as_str().unwrap_or("");
    let school = user["school"].as_str().unwrap_or("");
    let prov = user["authProvider"].as_str().unwrap_or("local");

    let cls_opts = class_options_html(classes, cid, Some("Aucune classe assignée"));
    let mut prof_opts = format!(
        r##"<option value=""{}>Aucun professeur référent</option>"##,
        if prof_id.is_empty() { " selected" } else { "" }
    );
    for p in profs {
        let pid = p["id"].as_str().unwrap_or("");
        let pn = p["name"].as_str().unwrap_or(pid);
        let sel = if pid == prof_id { " selected" } else { "" };
        prof_opts.push_str(&format!(
            r##"<option value="{}"{sel}>{}</option>"##,
            esc_attr(pid),
            esc(pn)
        ));
    }

    let pass_section = if prov == "phone" || (!phone.is_empty() && phone != "—") {
        format!(
            r##"<div class="adm-cfg-sep"></div>
            <form {act_pw} class="adm-cfg-form">
              <input type="hidden" name="accountId" value="{uid_a}" />
              <input type="hidden" name="phone" value="{ph_a}" />
              <div class="adm-cfg-title">{ico_k} Réinitialiser le mot de passe (compte téléphone)</div>
              <div style="display:flex;gap:8px;flex-wrap:wrap">
                <input class="inp" style="flex:1;min-width:180px" type="text" name="newPassword" minlength="6" maxlength="128" required placeholder="Nouveau mot de passe (6 car. min.)" autocomplete="new-password" />
                <button class="btn sm" type="submit">Appliquer</button>
              </div>
            </form>"##,
            act_pw = data_action(Action::AdminUserSetPassword),
            uid_a = esc_attr(uid),
            ph_a = esc_attr(phone),
            ico_k = icon("key", 14, ""),
        )
    } else {
        String::new()
    };

    let body = format!(
        r##"<form id="adm-cfg-user-form" {act_sv} class="adm-cfg-form">
          <input type="hidden" name="accountId" value="{uid_a}" />
          <label class="fld">Nom complet<input class="inp" name="name" value="{nm_a}" required /></label>
          <div class="adm-cfg-grid">
            <label class="fld">Classe<select class="inp" name="classId">{cls_opts}</select></label>
            <label class="fld">Rôle
              <select class="inp" name="role">
                <option value="student"{r1}>Élève</option>
                <option value="prof"{r2}>Professeur</option>
              </select>
            </label>
          </div>
          <div class="adm-cfg-grid">
            <label class="fld">Statut
              <select class="inp" name="status">
                <option value="approved"{s1}>Validé</option>
                <option value="pending"{s2}>En attente</option>
                <option value="rejected"{s3}>Rejeté</option>
              </select>
            </label>
            <label class="fld">Professeur référent<select class="inp" name="profId">{prof_opts}</select></label>
          </div>
          <label class="fld">Établissement<input class="inp" name="school" value="{sc_a}" placeholder="Ex. Lycée Mohammed V" /></label>
          <div class="row" style="margin-top:14px">
            <button type="button" class="btn" {act_cls}>Annuler</button>
            <button type="submit" class="btn primary">Enregistrer</button>
          </div>
        </form>
        {pass_section}"##,
        act_sv = data_action(Action::AdminUserConfigSave),
        act_cls = data_action(Action::ModalClose),
        uid_a = esc_attr(uid),
        nm_a = esc_attr(name),
        r1 = if role != "prof" { " selected" } else { "" },
        r2 = if role == "prof" { " selected" } else { "" },
        s1 = if status == "approved" { " selected" } else { "" },
        s2 = if status == "pending" { " selected" } else { "" },
        s3 = if status == "rejected" { " selected" } else { "" },
        sc_a = esc_attr(school),
    );

    let sub = if !phone.is_empty() && phone != "—" {
        format!("{phone} · {uid}")
    } else if !email.is_empty() {
        format!("{email} · {uid}")
    } else {
        uid.to_string()
    };

    (format!("Configurer · {name}"), sub, body, String::new())
}

/* ═══════════════════════════════════════════════════════════════════════════
 * 4. PILOTAGE DE CLASSE & CAPTEURS TEMPS RÉEL DES ÉLÈVES
 * ═══════════════════════════════════════════════════════════════════════════ */

pub fn render_admin_pilot_panel(
    st: &AdminState,
    store: &Store,
    classes: &[Value],
    class_cache: &BTreeMap<String, Value>,
    now_ms: u64,
) -> String {
    let cid = if !st.pilot_class_id.is_empty() {
        st.pilot_class_id.as_str()
    } else {
        classes
            .first()
            .and_then(|c| c["id"].as_str())
            .unwrap_or("2eme-bac-sc-math")
    };

    let cls_opts = class_options_html(classes, cid, None);
    let active_pilot = store.class_pilot(cid);

    let chapters = class_cache
        .get(cid)
        .and_then(|d| d["chapters"].as_array())
        .cloned()
        .unwrap_or_default();

    let sel_chid = if !st.pilot_chapter_id.is_empty() {
        st.pilot_chapter_id.as_str()
    } else {
        active_pilot
            .and_then(|p| p["chapterId"].as_str())
            .or_else(|| chapters.first().and_then(|c| c["id"].as_str()))
            .unwrap_or("")
    };

    let ch_opts: String = if chapters.is_empty() {
        r##"<option value="">Chargement des chapitres…</option>"##.into()
    } else {
        chapters
            .iter()
            .map(|ch| {
                let id = ch["id"].as_str().unwrap_or("");
                let t = ch["title"].as_str().unwrap_or(id);
                let sel = if id == sel_chid { " selected" } else { "" };
                format!(r##"<option value="{}"{sel}>{}</option>"##, esc_attr(id), esc(t))
            })
            .collect()
    };

    let deadline_val = active_pilot
        .and_then(|p| p["deadline"].as_str())
        .unwrap_or("");
    let note_val = active_pilot
        .and_then(|p| p["note"].as_str())
        .unwrap_or("");
    let quiz_asap = active_pilot
        .and_then(|p| p["quizAsap"].as_bool())
        .unwrap_or(true);
    let prescribed_arr = active_pilot
        .and_then(|p| p["exercises"].as_array())
        .cloned()
        .unwrap_or_default();
    let prescribed_ids: Vec<String> = prescribed_arr
        .iter()
        .filter_map(|e| e["id"].as_str().or_else(|| e.as_str()).map(|s| s.to_string()))
        .collect();
    let prescribed_csv = prescribed_ids.join(", ");
    let selected_chapter = chapters.iter().find(|ch| ch["id"].as_str() == Some(sel_chid));
    let has_revision = selected_chapter
        .and_then(|ch| ch["revisions"].as_array())
        .map(|a| !a.is_empty())
        .unwrap_or(false);
    let has_quiz = selected_chapter
        .and_then(|ch| ch["quizzes"].as_array())
        .map(|a| !a.is_empty())
        .unwrap_or(false);
    let exercise_total = selected_chapter
        .and_then(|ch| ch["exercises"].as_array())
        .map(Vec::len)
        .unwrap_or(0);
    let has_exercises = exercise_total > 0 || !prescribed_ids.is_empty();

    // Capteurs calculés côté Rust (utilise les records cloud fraîchement chargés, sinon les summaries locaux)
    let sensor_records: Vec<Value> = if st.pilot_sensors_updated_at.is_some() || st.pilot_sensors_error.is_some() {
        st.pilot_sensors_records.clone()
    } else {
        store
            .students_summary
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|s| s["classId"].as_str() == Some(cid))
            .map(|s| {
                let ch_match = s["chapters"]
                    .as_array()
                    .and_then(|arr| arr.iter().find(|c| c["chapterId"].as_str() == Some(sel_chid)));
                json!({
                    "studentId": s["studentId"],
                    "name": s["name"],
                    "phone": s["phone"],
                    "email": s["email"],
                    "authProvider": s["authProvider"],
                    "revPct": ch_match.and_then(|c| c["revPct"].as_u64()).unwrap_or(0),
                    "quizBest": ch_match.and_then(|c| c["quizBest"].as_u64()),
                    "quizAttempts": ch_match.and_then(|c| c["quizAttempts"].as_u64()).unwrap_or(0),
                    "quizAnsweredPct": ch_match.and_then(|c| c["quizAnsweredPct"].as_u64()).unwrap_or(0),
                    "exercisesDone": ch_match.and_then(|c| c["exercisesDone"].as_u64()).unwrap_or(0),
                    "exercises": {},
                    "lastActiveAt": s["lastActiveAt"],
                })
            })
            .collect()
    };

    let sensors = json_engine::portfolio::op_class_pilotage_sensors(&json!({
        "classId": cid,
        "chapterId": sel_chid,
        "prescribedExercises": prescribed_arr,
        "hasRevision": has_revision,
        "hasQuiz": has_quiz,
        "hasExercises": has_exercises,
        "exerciseTotal": exercise_total,
        "records": sensor_records,
        "nowMs": now_ms,
    }));

    let s_sum = &sensors["summary"];
    let tot_s = s_sum["totalStudents"].as_u64().unwrap_or(0);
    let val_s = s_sum["validatedCount"].as_u64().unwrap_or(0);
    let inp_s = s_sum["inProgressCount"].as_u64().unwrap_or(0);
    let not_s = s_sum["notStartedCount"].as_u64().unwrap_or(0);
    let avg_r = s_sum["avgRevPct"]
        .as_u64()
        .map(|v| format!("{v}%"))
        .unwrap_or_else(|| "—".into());
    let avg_q = s_sum["avgQuizPct"]
        .as_u64()
        .map(|v| format!("{v}%"))
        .unwrap_or_else(|| "—".into());
    let quiz_participants = s_sum["quizParticipants"].as_u64().unwrap_or(0);
    let validated_pct = s_sum["validatedPct"].as_u64().unwrap_or(0);
    let refresh_label = st.pilot_sensors_updated_at
        .map(|at| format!("Données reçues {}", json_engine::portfolio::format_relative_fr(at, now_ms)))
        .unwrap_or_else(|| "Aucune actualisation".into());

    let s_rows = sensors["rows"].as_array().cloned().unwrap_or_default();
    let sensor_tbody: String = if st.pilot_sensors_loading && sensor_records.is_empty() {
        r##"<tr><td colspan="6"><div class="skeleton" style="height:44px;border-radius:8px"></div></td></tr>"##.into()
    } else if s_rows.is_empty() {
        r##"<tr><td colspan="6" class="body-muted" style="text-align:center;padding:22px">Aucun élève synchronisé dans cette classe pour le moment.</td></tr>"##.into()
    } else {
        s_rows
            .iter()
            .map(|r| {
                let sid = r["studentId"].as_str().unwrap_or("");
                let name = r["name"].as_str().unwrap_or("Élève");
                let rev_p = r["revPct"].as_u64().unwrap_or(0);
                let q_best = r["quizBestPct"].as_u64();
                let q_att = r["quizAttempts"].as_u64().unwrap_or(0);
                let q_progress = r["quizAnsweredPct"].as_u64().unwrap_or(0);
                let ex_d = r["exercisesDone"].as_u64().unwrap_or(0);
                let comp_p = r["completionPct"].as_u64().unwrap_or(0);
                let status = r["status"].as_str().unwrap_or("non_commence");
                let last_l = r["lastActiveLabel"].as_str().unwrap_or("Jamais");

                let (st_cls, st_lbl) = match status {
                    "valide" => ("badge--ok", "Validé"),
                    "en_cours" => ("badge--accent", "En cours"),
                    _ => ("", "Non commencé"),
                };
                let q_cell = if !has_quiz {
                    r##"<span class="body-muted">—</span>"##.to_string()
                } else { match q_best {
                    Some(b) => format!(
                        r##"<span class="badge {}" title="Meilleur score sur {q_att} tentative(s)">{b}%</span>"##,
                        if b >= 70 { "badge--ok" } else { "badge--am" }
                    ),
                    None if q_progress > 0 => format!(r##"<span class="badge">En cours · {q_progress}%</span>"##),
                    None => r##"<span class="body-muted">—</span>"##.into(),
                }};
                let presc_pills: String = r["prescribedResults"]
                    .as_array()
                    .filter(|a| !a.is_empty())
                    .map(|arr| {
                        let ps: String = arr
                            .iter()
                            .map(|p| {
                                let pid = p["id"].as_str().unwrap_or("");
                                let ps_c = p["status"].as_str().unwrap_or("todo");
                                let (cls, sym) = match ps_c {
                                    "ok" => ("is-ok", "✓"),
                                    "mid" => ("is-mid", "~"),
                                    "hard" => ("is-ko", "!"),
                                    _ => ("is-todo", "·"),
                                };
                                format!(
                                    r##"<span class="adm-sensor-pill {cls}" title="{pid_a}">{sym}</span>"##,
                                    pid_a = esc_attr(pid)
                                )
                            })
                            .collect();
                        format!(r##"<div class="adm-sensor-pills">{ps}</div>"##)
                    })
                    .unwrap_or_else(|| {
                        if exercise_total > 0 { format!("{}/{}", ex_d.min(exercise_total as u64), exercise_total) }
                        else if has_exercises { format!("{ex_d} réalisé(s)") }
                        else { "—".into() }
                    });
                let rev_cell = if has_revision {
                    format!(
                        r##"<div class="adm-sensor-progress" role="img" aria-label="Cours consulté à {rev_p} pour cent"><div class="adm-prog-bar"><span class="adm-prog-bar__fill is-accent" style="width:{rev_p}%"></span></div><span>{rev_p}%</span></div>"##
                    )
                } else {
                    r##"<span class="body-muted">—</span>"##.into()
                };

                format!(
                    r##"<tr>
                      <td><div class="adm-sensor-student"><strong>{name_e}</strong><span class="body-muted">Dernière activité · {last_e}</span></div></td>
                      <td>{rev_cell}</td>
                      <td>{q_cell}</td>
                      <td>{presc_pills}</td>
                      <td><span class="badge {st_cls}">{st_lbl}</span><span class="adm-sensor-completion">{comp_p}%</span></td>
                      <td><button type="button" class="btn sm" {act_pf} data-student="{sid_a}" data-class="{cid_a}">{ico_c} Dossier</button></td>
                    </tr>"##,
                    act_pf = data_action(Action::AdminOpenPortfolio),
                    name_e = esc(name),
                    last_e = esc(last_l),
                    sid_a = esc_attr(sid),
                    cid_a = esc_attr(cid),
                    ico_c = icon("chart", 13, ""),
                )
            })
            .collect()
    };

    let sensor_error = st.pilot_sensors_error.as_deref().filter(|s| !s.is_empty()).map(|msg| {
        format!(r##"<div class="adm-alert adm-pilot-error" role="status">{}<span>{}</span></div>"##, icon("warning", 15, ""), esc(msg))
    }).unwrap_or_default();

    let active_banner = if let Some(p) = active_pilot {
        let pt = p["chapterTitle"].as_str().unwrap_or(p["chapterId"].as_str().unwrap_or(""));
        let dl = p["deadline"].as_str().unwrap_or("");
        format!(
            r##"<div class="adm-pilot-active">
              <div>
                <span class="badge badge--ok">Pilotage actif</span>
                <strong style="margin-inline-start:8px">{pt_e}</strong>
                {dl_h}
              </div>
              <button type="button" class="btn danger sm" {act_rm} data-class="{cid_a}">{ico_tr} Retirer</button>
            </div>"##,
            act_rm = data_action(Action::AdminPilotRemove),
            pt_e = esc(pt),
            dl_h = if dl.is_empty() {
                String::new()
            } else {
                format!(r##"<span class="body-muted" style="margin-inline-start:8px;font-size:12.5px">Échéance : {}</span>"##, esc(dl))
            },
            cid_a = esc_attr(cid),
            ico_tr = icon("trash", 13, ""),
        )
    } else {
        String::new()
    };

    format!(
        r##"<section class="adm-page-intro adm-pilot-intro">
          <div><span class="adm-page-eyebrow">Suivi pédagogique</span><h2>Progression de la classe</h2>
            <p>Les indicateurs décrivent les progrès enregistrés dans le chapitre sélectionné. Ils ne signalent pas une présence en ligne.</p></div>
          <div class="adm-pilot-controls"><label for="adm-pilot-class">Classe</label><select id="adm-pilot-class" class="inp adm-cmd-sel" {act_pcls}>{cls_opts}</select>
            <button type="button" class="btn sm" {act_prf}>{ico_rf} Actualiser</button></div>
        </section>
        <div class="adm-pilot-top">
          {active_banner}
        </div>

        <div class="adm-pilot-layout">
          <section class="card adm-pilot-card">
            <div class="adm-section-head"><div><h2>Chapitre à suivre</h2><p>Définissez le travail attendu pour la classe.</p></div></div>
            <form {act_psv} class="adm-cfg-form">
              <input type="hidden" name="classId" value="{cid_a}" />
              <label class="fld">Chapitre actif
                <select class="inp" name="chapterId" {act_pch}>{ch_opts}</select>
              </label>
              <label class="fld">Échéance (optionnel)
                <input class="inp" type="date" name="deadline" value="{dl_a}" />
              </label>
              <label class="fld">Consigne / objectif pour la classe
                <textarea class="inp" name="note" rows="3" maxlength="400" placeholder="Ex. Lire la fiche 1 et valider le quiz avant vendredi.">{note_e}</textarea>
              </label>
              <label class="fld">Exercices prescrits <span class="body-muted">(IDs séparés par des virgules)</span>
                <input class="inp" type="text" name="exercisesCsv" value="{ex_csv_a}" placeholder="ex-1, ex-2, ex-3" />
              </label>
              <label class="adm-pilot-check">
                <input type="checkbox" name="quizAsap" value="1"{qa_chk} />
                <span>Recommander le quiz dès la fin du cours</span>
              </label>
              <button class="btn primary adm-pilot-save" type="submit">{ico_sv} Enregistrer le suivi</button>
            </form>
          </section>

          <section class="adm-pilot-sensors">
            <div class="adm-sensor-summary">
              <article class="adm-metric"><span class="adm-metric__label">Effectif</span><strong class="adm-metric__value">{tot_s}</strong><span class="adm-metric__hint">élèves de la classe</span></article>
              <article class="adm-metric"><span class="adm-metric__label">Validés</span><strong class="adm-metric__value is-ok">{val_s}</strong><span class="adm-metric__hint">{validated_pct}% de l’effectif</span></article>
              <article class="adm-metric"><span class="adm-metric__label">En cours</span><strong class="adm-metric__value is-accent">{inp_s}</strong><span class="adm-metric__hint">activité enregistrée</span></article>
              <article class="adm-metric"><span class="adm-metric__label">À démarrer</span><strong class="adm-metric__value">{not_s}</strong><span class="adm-metric__hint">aucune activité au chapitre</span></article>
              <article class="adm-metric"><span class="adm-metric__label">Cours</span><strong class="adm-metric__value">{avg_r}</strong><span class="adm-metric__hint">moyenne de la classe</span></article>
              <article class="adm-metric"><span class="adm-metric__label">Quiz</span><strong class="adm-metric__value">{avg_q}</strong><span class="adm-metric__hint">{quiz_participants} participant(s)</span></article>
            </div>
            {sensor_error}
            <div class="adm-sensor-table-head"><div><h2>Activité par élève</h2><p>La dernière activité correspond aux données de progression reçues.</p></div><span class="adm-section-count">{refresh_label}</span></div>
            <div class="table-wrap"><table class="data adm-sensor-table">
              <thead><tr><th>Élève · Activité</th><th>Révision</th><th>Quiz</th><th>{exercise_heading}</th><th title="Moyenne des volets disponibles : cours, quiz et exercices">Progression</th><th>Dossier</th></tr></thead>
              <tbody>{sensor_tbody}</tbody>
            </table></div>
            <div class="adm-sensor-legend"><span><i class="is-ok">✓</i> Maîtrisé</span><span><i class="is-mid">~</i> Correct</span><span><i class="is-ko">!</i> À revoir</span><span><i class="is-todo">·</i> À faire</span></div>
          </section>
        </div>"##,
        act_pcls = data_action(Action::AdminPilotClass),
        act_prf = data_action(Action::AdminPilotRefreshSensors),
        act_psv = data_action(Action::AdminPilotSave),
        act_pch = data_action(Action::AdminPilotChapter),
        ico_rf = icon("refresh", 14, ""),
        cid_a = esc_attr(cid),
        dl_a = esc_attr(deadline_val),
        note_e = esc(note_val),
        ex_csv_a = esc_attr(&prescribed_csv),
        exercise_heading = if prescribed_ids.is_empty() { "Exercices" } else { "Exercices prescrits" },
        qa_chk = if quiz_asap { " checked" } else { "" },
        ico_sv = icon("save", 15, ""),
    )
}

/* ═══════════════════════════════════════════════════════════════════════════
 * 5. CENTRE DE NOTIFICATIONS & HISTORIQUE (Admin → Élèves In-App + PWA)
 * ═══════════════════════════════════════════════════════════════════════════ */

pub fn render_admin_notifications_panel(
    st: &AdminState,
    store: &Store,
    classes: &[Value],
    now_ms: u64,
) -> String {
    let sub = if st.notif_subtab == "history" { "history" } else { "send" };
    let history = store.announcement_history();

    let intro = format!(
        r##"<div class="adm-page-intro">
          <div>
            <span class="adm-eyebrow">Communication</span>
            <h2>Notifications &amp; Annonces</h2>
            <p>Diffusez des messages ciblés dans l’espace élève et sur les appareils ayant activé les alertes PWA.</p>
          </div>
          <div class="adm-pf-tabs adm-pf-tabs--compact">
            <button type="button" class="adm-pf-tab{t1}" {act_sub} data-sub="send">{ico_b} Diffuser</button>
            <button type="button" class="adm-pf-tab{t2}" {act_sub} data-sub="history">{ico_h} Historique ({hn})</button>
          </div>
        </div>"##,
        act_sub = data_action(Action::AdminNotifSubtab),
        t1 = if sub == "send" { " is-active" } else { "" },
        t2 = if sub == "history" { " is-active" } else { "" },
        ico_b = icon("bell", 14, ""),
        ico_h = icon("history", 14, ""),
        hn = history.len(),
    );

    if sub == "history" {
        let act_reuse = data_action(Action::AdminNotifReuse);
        let rows: String = if history.is_empty() {
            format!(
                r##"<div class="empty">{}<div>Aucune notification envoyée pour l’instant.</div></div>"##,
                icon("bell", 24, "")
            )
        } else {
            history
                .iter()
                .enumerate()
                .map(|(idx, item)| {
                    let t = item["title"].as_str().unwrap_or("Annonce");
                    let b = item["body"].as_str().unwrap_or("");
                    let cid = item["classId"].as_str().unwrap_or("");
                    let prio = item["priority"].as_str().unwrap_or("high");
                    let at = item["sentAt"].as_u64().unwrap_or(0);
                    let rel = json_engine::portfolio::format_relative_fr(at, now_ms);
                    let scope = if cid.is_empty() {
                        "Toutes les classes".to_string()
                    } else {
                        format_class_name(cid)
                    };
                    format!(
                        r##"<div class="pub-row">
                          {ico}
                          <div style="flex:1;min-width:0">
                            <div class="pub-row__title">
                              {t_e}
                              <span class="badge badge--accent" style="margin-inline-start:6px">{sc_e}</span>
                              <span class="badge {p_cls}" style="margin-inline-start:4px">{p_lbl}</span>
                            </div>
                            <div class="pub-row__body">{b_e}</div>
                            <div class="body-muted" style="font-size:11.5px;margin-top:4px">{rel_e}</div>
                          </div>
                          <button type="button" class="btn sm" {act_reuse} data-idx="{idx}">Réutiliser</button>
                        </div>"##,
                        ico = icon("bell", 16, ""),
                        t_e = esc(t),
                        sc_e = esc(&scope),
                        p_cls = if prio == "high" { "badge--am" } else { "" },
                        p_lbl = if prio == "high" { "Prioritaire" } else { "Normale" },
                        b_e = esc(b),
                        rel_e = esc(&rel),
                    )
                })
                .collect()
        };
        return format!(r##"{intro}<div class="adm-pub-list">{rows}</div>"##);
    }

    let cls_opts = class_options_html(classes, &st.notif_prefill_class, Some("Toutes les classes"));
    let target_student_banner = if !st.notif_target_student.is_empty() {
        format!(
            r##"<div class="adm-pilot-active" style="margin-bottom:14px">
              <span>Destinataire ciblé : <strong>{}</strong></span>
              <button type="button" class="btn sm" {act_ct}>Cibler toute la classe</button>
            </div>"##,
            esc(if st.notif_target_student_name.is_empty() {
                &st.notif_target_student
            } else {
                &st.notif_target_student_name
            }),
            act_ct = data_action(Action::AdminNotifClearTarget),
        )
    } else {
        String::new()
    };

    let active_ann = store
        .config
        .get("announcement")
        .filter(|v| v.is_object())
        .map(|ann| {
            let at = ann["title"].as_str().unwrap_or("Annonce");
            let ab = ann["body"].as_str().unwrap_or("");
            let ac = ann["classId"].as_str().unwrap_or("");
            let sc = if ac.is_empty() { "Toutes les classes".into() } else { format_class_name(ac) };
            format!(
                r##"<div class="adm-notif-live">
                  <div class="adm-notif-live__head">
                    <span class="badge badge--accent">{sc_e}</span>
                    <button class="btn sm danger" type="button" {act_cn}>{ico_tr} Retirer</button>
                  </div>
                  <div class="pub-row__title">{at_e}</div>
                  <div class="pub-row__body">{ab_e}</div>
                </div>"##,
                act_cn = data_action(Action::AdminClearNotif),
                at_e = esc(at),
                sc_e = esc(&sc),
                ab_e = esc(ab),
                ico_tr = icon("trash", 13, ""),
            )
        })
        .unwrap_or_else(|| {
            format!(
                r##"<div class="adm-notif-empty">{ico}<span>Aucune annonce active actuellement diffusée.</span></div>"##,
                ico = icon("bell", 18, ""),
            )
        });

    format!(
        r##"{intro}
        {target_student_banner}
        <div class="adm-notif-grid">
          <section class="adm-notif-card">
            <form {act_sn} class="adm-cfg-form">
              <input type="hidden" name="targetStudent" value="{ts_a}" />
              <div class="adm-cfg-grid">
                <label class="fld"><span>Titre</span>
                  <input class="inp" type="text" name="title" maxlength="90" required value="{pt_a}" placeholder="Ex. Nouvelle série d’exercices" />
                </label>
                <label class="fld"><span>Classe cible</span>
                  <select class="inp" name="classId">{cls_opts}</select>
                </label>
              </div>
              <label class="fld"><span>Message</span>
                <textarea class="inp" name="body" rows="4" maxlength="260" required placeholder="Ex. La fiche sur les suites et le quiz sont en ligne pour vendredi.">{pb_e}</textarea>
              </label>
              <div class="adm-notif-foot">
                <label class="adm-notif-prio">
                  <span>Priorité</span>
                  <select class="inp" name="priority">
                    <option value="high">Haute (alerte téléphone)</option>
                    <option value="normal">Normale</option>
                  </select>
                </label>
                <button class="btn primary" type="submit">{ico_b} Diffuser maintenant</button>
              </div>
            </form>
          </section>
          <aside class="adm-notif-side">
            <div class="adm-notif-side__title">Annonce en cours</div>
            {active_ann}
            <div class="adm-notif-meta">
              <span>{hn_cnt} diffusion(s) enregistrée(s) dans l’historique.</span>
              <span>Réception instantanée dans l’espace élève et par alerte PWA.</span>
            </div>
          </aside>
        </div>"##,
        act_sn = data_action(Action::AdminSendNotif),
        ts_a = esc_attr(&st.notif_target_student),
        pt_a = esc_attr(&st.notif_prefill_title),
        pb_e = esc(&st.notif_prefill_body),
        ico_b = icon("bell", 15, ""),
        hn_cnt = history.len(),
    )
}
