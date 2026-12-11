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
    class_cache: &BTreeMap<String, Value>,
    now_ms: u64,
) -> String {
    let unified = json_engine::portfolio::op_unify_admin_users(&json!({
        "users": &store.users,
        "studentsSummary": &store.students_summary,
        "classDocs": class_cache,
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

    let rows_arr = unified["rows"].as_array().map(Vec::as_slice).unwrap_or_default();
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
                let ch_cnt = u["programmeStarted"].as_u64().unwrap_or(0);
                let ch_tot = u["programmeChapters"].as_u64().unwrap_or(0);
                let exact = u["progressExact"].as_bool().unwrap_or(false);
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
                    let ch_lbl = if ch_tot > 0 { format!("{ch_cnt}/{ch_tot} ch.") } else { format!("{ch_cnt} ch.") };
                    let meta = if has_cloud || ch_cnt > 0 || qz_cnt > 0 || ex_cnt > 0 {
                        format!("{ch_lbl} · {qz_cnt} quiz · {ex_cnt} ex.")
                    } else {
                        "Aucune activité cloud".into()
                    };
                    // Même calcul que le portfolio : moyenne de tous les chapitres du programme.
                    let tip = if exact {
                        format!("Moyenne des {ch_tot} chapitres du programme (fiche lue, meilleur quiz, exercices évalués / exercices du chapitre). Un chapitre non commencé compte 0 %.")
                    } else {
                        "Programme de la classe non chargé : moyenne des seuls chapitres travaillés.".to_string()
                    };
                    format!(
                        r##"<div class="adm-prog-mini" title="{tip_a}">
                          <div class="adm-prog-mini__top">
                            <strong>{prog_pct}%{approx}</strong>
                            <span>{meta}</span>
                          </div>
                          <div class="adm-prog-bar"><span class="adm-prog-bar__fill {bar_cls}" style="width:{prog_pct}%"></span></div>
                        </div>"##,
                        tip_a = esc_attr(&tip),
                        approx = if exact || prog_pct == 0 { "" } else { "<small> ≈</small>" },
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
    extra: &Value,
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
            "createdAt": dir_u.and_then(|u| u["createdAt"].as_u64()).unwrap_or(0),
            "authProvider": sum_u.and_then(|s| s["authProvider"].as_str())
                .or_else(|| dir_u.and_then(|u| u["authProvider"].as_str()))
                .unwrap_or(""),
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
        "exerciseMeta": extra.get("exerciseMeta").cloned().unwrap_or_else(|| json!({})),
        "tzOffsetMin": extra.get("tzOffsetMin").and_then(Value::as_i64).unwrap_or(60),
        "nowMs": now_ms,
    })))
}

pub fn render_student_portfolio_modal(
    st: &AdminState,
    store: &Store,
    class_cache: &BTreeMap<String, Value>,
    extra: &Value,
    now_ms: u64,
) -> (String, String, String, String, String) {
    let sid = st.portfolio_student_id.as_deref().unwrap_or("");
    if st.portfolio_loading {
        let body = r##"<div class="adm-pf adm-pf-loading" aria-busy="true">
          <div class="skeleton" style="height:84px;border-radius:12px"></div>
          <div class="skeleton" style="height:38px;border-radius:10px"></div>
          <div class="adm-pf-loading__split">
            <div class="skeleton" style="height:300px;border-radius:12px"></div>
            <div class="skeleton" style="height:300px;border-radius:12px"></div>
          </div>
        </div>"##
            .to_string();
        return ("Portfolio élève".into(), "Chargement du relevé…".into(), body, String::new(), String::new());
    }

    let Some(pf) = compute_active_portfolio(st, store, class_cache, extra, now_ms) else {
        return (
            "Portfolio élève".into(),
            String::new(),
            r##"<div class="adm-pf-empty">Aucun élève sélectionné.</div>"##.into(),
            String::new(),
            String::new(),
        );
    };

    let s_name = pf["student"]["name"].as_str().unwrap_or("Élève");
    let s_cid = pf["student"]["classId"].as_str().unwrap_or("");
    let s_phone = pf["student"]["phone"].as_str().unwrap_or("");
    let s_email = pf["student"]["email"].as_str().unwrap_or("");
    let s_school = pf["student"]["school"].as_str().unwrap_or("");
    let s_prov = pf["student"]["authProvider"].as_str().unwrap_or("local");
    let report_text = pf["reportText"].as_str().unwrap_or("").to_string();

    let subtitle = if s_cid.is_empty() {
        "Classe non définie".to_string()
    } else {
        format_class_name(s_cid)
    };

    let err_banner = match st.portfolio_error.as_deref() {
        Some(err) if !err.is_empty() => format!(
            r##"<div class="adm-pf-alert" role="status">{}</div>"##,
            esc(err)
        ),
        _ => String::new(),
    };

    let next = &pf["nextStep"];
    let chapters: Vec<Value> = pf["chapters"].as_array().cloned().unwrap_or_default();
    let programme: Vec<&Value> = chapters.iter().filter(|c| c["isExam"].as_bool() != Some(true)).collect();
    let exams: Vec<&Value> = chapters.iter().filter(|c| c["isExam"].as_bool() == Some(true)).collect();
    let n_exams = exams.len() + pf["concours"]["schools"].as_array().map(|a| a.len()).unwrap_or(0);

    let summary = render_pf_summary(&pf, s_prov, s_phone, s_email, s_school);

    let active_tab = match st.portfolio_tab.as_str() {
        "diagnostic" | "concours" | "exercices" | "activite" => st.portfolio_tab.as_str(),
        _ => "cours",
    };
    let next_key = next["key"].as_str().unwrap_or("");
    let selected_key = st.portfolio_chapter_key.as_deref().or(Some(next_key).filter(|k| !k.is_empty()));

    // Prochaine étape : une ligne, la même logique que les rappels envoyés à l'élève.
    let next_html = match next["action"].as_str() {
        Some(action) if !action.is_empty() => {
            let title = next["title"].as_str().unwrap_or("");
            let open = if !next_key.is_empty() && (active_tab != "cours" || selected_key != Some(next_key)) {
                format!(
                    r##"<button type="button" class="adm-pf-link" {} data-key="{}">Voir le chapitre</button>"##,
                    data_action(Action::AdminPfCh),
                    esc_attr(next_key)
                )
            } else {
                String::new()
            };
            format!(
                r##"<div class="adm-pf-next adm-pf-next--{kind}">
                  <span class="adm-pf-next__k">Prochaine étape</span>
                  <p class="adm-pf-next__v">{title_html}<span>{action_e}</span></p>
                  {open}
                </div>"##,
                kind = esc_attr(next["kind"].as_str().unwrap_or("continue")),
                title_html = if title.is_empty() {
                    String::new()
                } else {
                    format!(r##"<strong>{}</strong>"##, esc(title))
                },
                action_e = esc(action),
            )
        }
        _ => String::new(),
    };

    let tab = |id: &str, label: &str, count: Option<usize>| {
        let on = active_tab == id;
        format!(
            r##"<button type="button" class="adm-pf-tab{c}" role="tab" aria-selected="{on}" {act} data-tab="{id}">{label}{n}</button>"##,
            c = if on { " is-active" } else { "" },
            act = data_action(Action::AdminPfTab),
            n = count
                .filter(|n| *n > 0)
                .map(|n| format!(r##"<span class="adm-pf-tab__n">{n}</span>"##))
                .unwrap_or_default(),
        )
    };
    let tabs_html = format!(
        r##"<div class="adm-pf-tabs" role="tablist" aria-label="Sections du portfolio">{}{}{}{}{}</div>"##,
        tab("cours", "Programme", None),
        tab("exercices", "Exercices", pf["exercisesOverview"]["done"].as_u64().map(|n| n as usize)),
        tab("activite", "Activité", None),
        tab("diagnostic", "Bilan", None),
        tab("concours", "Examens", Some(n_exams)),
    );

    let tab_body = match active_tab {
        "diagnostic" => render_pf_diagnostic_tab(&pf),
        "concours" => render_pf_concours_tab(&pf, &exams),
        "exercices" => render_pf_exercises_tab(&pf),
        "activite" => render_pf_activity_tab(&pf),
        _ => render_pf_cours_tab(&programme, selected_key),
    };

    let body = format!(
        r##"<div class="adm-pf">{err_banner}{summary}{next_html}{tabs_html}<div class="adm-pf-panel" role="tabpanel">{tab_body}</div></div>"##
    );

    let footer = format!(
        r##"<div class="adm-pf-foot">
          <div class="adm-pf-foot__left">
            <button type="button" class="btn sm ghost" {act_cp}>Copier le relevé</button>
            {ref_btn}
          </div>
          <button type="button" class="btn sm primary" {act_nt} data-student="{sid_a}" data-name="{nm_a}" data-class="{cid_a}">Écrire à l’élève</button>
        </div>"##,
        act_cp = data_action(Action::AdminPfCopyReport),
        act_nt = data_action(Action::AdminPfNotify),
        sid_a = esc_attr(sid),
        nm_a = esc_attr(s_name),
        cid_a = esc_attr(s_cid),
        ref_btn = if sid != "__local__" {
            format!(
                r##"<button type="button" class="btn sm ghost" {}>Actualiser</button>"##,
                data_action(Action::AdminPfRefresh)
            )
        } else {
            String::new()
        },
    );

    (s_name.to_string(), subtitle, body, footer, report_text)
}

/// Barre de progression fine (piste + remplissage), purement décorative.
fn pf_bar(pct: u64, tone: &str) -> String {
    format!(
        r##"<span class="adm-pf-bar" aria-hidden="true"><span class="{tone}" style="width:{}%"></span></span>"##,
        pct.min(100)
    )
}

/// Tonalité d'un score (quiz, maîtrise) : réussite, fragile, échec.
fn pf_score_tone(pct: u64) -> &'static str {
    if pct >= 70 {
        "is-ok"
    } else if pct >= 50 {
        "is-mid"
    } else {
        "is-ko"
    }
}

fn render_pf_summary(pf: &Value, prov: &str, phone: &str, email: &str, school: &str) -> String {
    let ov = &pf["overview"];
    let g_pct = ov["globalCompletionPct"].as_u64().unwrap_or(0);
    let ch_total = ov["chaptersTotal"].as_u64().unwrap_or(0);
    let ch_started = ov["chaptersStarted"].as_u64().unwrap_or(0);
    let ch_valid = ov["chaptersValidated"].as_u64().unwrap_or(0);
    let study_at = ov["lastActiveAt"].as_u64().unwrap_or(0);
    let study_lbl = ov["lastActiveLabel"].as_str().unwrap_or("Jamais");
    let seen_at = ov["lastSeenAt"].as_u64().unwrap_or(0);
    let seen_lbl = ov["lastSeenLabel"].as_str().unwrap_or("");
    let created_at = ov["createdAt"].as_u64().unwrap_or(0);
    let created_lbl = ov["createdLabel"].as_str().unwrap_or("");
    let days30 = ov["activeDays30"].as_u64().unwrap_or(0);
    let days_all = ov["activeDays"].as_u64().unwrap_or(0);
    let inactive = ov["inactiveDays"].as_u64().unwrap_or(0);

    let comp = &pf["comparison"];
    let cohort = comp["cohortSize"].as_u64().unwrap_or(0);
    let rank = comp["studentRank"].as_u64();
    let cls_avg = comp["classAvgCompletionPct"].as_u64().unwrap_or(0);

    let (st_cls, st_lbl) = match pf["diagnostic"]["code"].as_str().unwrap_or("nouveau") {
        "actif" => ("is-ok", "Régulier".to_string()),
        "a_surveiller" => ("is-mid", "À surveiller".to_string()),
        "inactif" => ("is-ko", format!("Inactif depuis {inactive} j")),
        _ => ("is-new", "Pas encore commencé".to_string()),
    };
    let prov_lbl = match prov {
        "phone" => "Compte téléphone",
        "google" => "Compte Google",
        _ => "Compte local",
    };
    let mut facts = vec![format!(r##"<span class="adm-pf-status {st_cls}">{}</span>"##, esc(&st_lbl))];
    if created_at > 0 {
        facts.push(format!("<span>Inscrit {}</span>", esc(&created_lbl.to_lowercase())));
    }
    facts.push(format!("<span>{prov_lbl}</span>"));

    let mut contact: Vec<String> = Vec::new();
    if !phone.is_empty() {
        let tel: String = phone.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
        contact.push(format!(r##"<a href="tel:{}" dir="ltr">{}</a>"##, esc_attr(&tel), esc(phone)));
    }
    if !email.is_empty() {
        contact.push(format!(r##"<a href="mailto:{}">{}</a>"##, esc_attr(email), esc(email)));
    }
    if !school.is_empty() {
        contact.push(format!("<span>{}</span>", esc(school)));
    }
    let contact_html = if contact.is_empty() {
        r##"<p class="adm-pf-who__contact is-empty">Aucun contact renseigné</p>"##.to_string()
    } else {
        format!(r##"<p class="adm-pf-who__contact">{}</p>"##, contact.join(""))
    };

    let study_sub = if seen_at > 0 && seen_at > study_at.saturating_add(3_600_000) {
        format!("Connecté {}", seen_lbl.to_lowercase())
    } else if study_at > 0 {
        "Fiche, quiz ou exercice".to_string()
    } else {
        "Aucune trace d’étude".to_string()
    };
    let kpi = |label: &str, value: String, sub: String, extra: String| {
        format!(
            r##"<div class="adm-pf-kpi"><dt>{label}</dt><dd>{value}</dd>{extra}<span class="adm-pf-kpi__sub">{sub}</span></div>"##
        )
    };
    let kpis = [
        kpi(
            "Progression",
            format!("{g_pct}<small> %</small>"),
            if cohort > 1 { format!("Moyenne de la classe {cls_avg} %") } else { "Sur le programme de la classe".into() },
            pf_bar(g_pct, if g_pct >= 80 { "is-ok" } else { "is-accent" }),
        ),
        kpi(
            "Chapitres",
            format!("{ch_started}<small>/{ch_total}</small>"),
            if ch_valid > 0 { format!("{ch_valid} validé{}", if ch_valid > 1 { "s" } else { "" }) } else { "Aucun validé".into() },
            String::new(),
        ),
        kpi("Dernière étude", esc(study_lbl), esc(&study_sub), String::new()),
        kpi(
            "Régularité",
            format!("{days30}<small> j</small>"),
            if days_all > days30 { format!("sur 30 jours · {days_all} j au total") } else { "d’étude sur 30 jours".into() },
            String::new(),
        ),
        kpi(
            "Rang",
            match rank {
                Some(r) => format!("{r}<small>/{cohort}</small>"),
                None => "—".into(),
            },
            if rank.is_some() { "Dans la classe".into() } else { "Pas encore classé".into() },
            String::new(),
        ),
    ]
    .concat();

    format!(
        r##"<section class="adm-pf-sum">
          <div class="adm-pf-who">
            <p class="adm-pf-who__facts">{facts}</p>
            {contact_html}
          </div>
          <dl class="adm-pf-kpis">{kpis}</dl>
        </section>"##,
        facts = facts.join(""),
    )
}

fn render_pf_cours_tab(chapters: &[&Value], selected_key: Option<&str>) -> String {
    if chapters.is_empty() {
        return r##"<div class="adm-pf-empty"><strong>Aucun chapitre</strong><span>Assignez une classe à ce compte pour suivre son programme.</span></div>"##.into();
    }

    let sel_ch: &Value = selected_key
        .and_then(|k| chapters.iter().find(|c| c["key"].as_str() == Some(k)))
        .or_else(|| chapters.iter().find(|c| c["worked"].as_bool() == Some(true)))
        .copied()
        .unwrap_or(chapters[0]);
    let active_k = sel_ch["key"].as_str().unwrap_or("");

    let act_ch = data_action(Action::AdminPfCh);
    let rail_html: String = chapters
        .iter()
        .enumerate()
        .map(|(i, ch)| {
            let k = ch["key"].as_str().unwrap_or("");
            let title = ch["title"].as_str().unwrap_or(ch["chapterId"].as_str().unwrap_or(""));
            let pct = ch["completionPct"].as_u64().unwrap_or(0);
            let state = ch["state"].as_str().unwrap_or("todo");
            let flag = if ch["needsReview"].as_bool() == Some(true) {
                r##"<span class="adm-pf-ch__flag" title="À réviser">À revoir</span>"##
            } else {
                ""
            };
            format!(
                r##"<button type="button" class="adm-pf-ch is-{state}{sel}" {act_ch} data-key="{k_a}"{cur}>
                  <span class="adm-pf-ch__n">{n:02}</span>
                  <span class="adm-pf-ch__title">{t_e}</span>
                  {flag}<span class="adm-pf-ch__pct">{pct_lbl}</span>
                </button>"##,
                sel = if k == active_k { " is-selected" } else { "" },
                cur = if k == active_k { r##" aria-current="true""## } else { "" },
                n = i + 1,
                k_a = esc_attr(k),
                t_e = esc(title),
                pct_lbl = if state == "todo" { "—".to_string() } else { format!("{pct} %") },
            )
        })
        .collect();

    format!(
        r##"<div class="adm-pf-split">
          <nav class="adm-pf-rail" aria-label="Chapitres du programme">{rail_html}</nav>
          <article class="adm-pf-detail">{}</article>
        </div>"##,
        render_pf_chapter_detail(sel_ch)
    )
}

fn render_pf_chapter_detail(ch: &Value) -> String {
    let ch_cid = ch["classId"].as_str().unwrap_or("");
    let ch_id = ch["chapterId"].as_str().unwrap_or("");
    let title = ch["title"].as_str().unwrap_or(ch_id);
    let worked = ch["worked"].as_bool().unwrap_or(false);
    let pct = ch["completionPct"].as_u64().unwrap_or(0);
    let last = ch["lastActiveLabel"].as_str().unwrap_or("Jamais");
    let unlocked = ch["unlockedByAdmin"].as_bool().unwrap_or(false);

    let unlock = if unlocked {
        r##"<span class="adm-pf-unlocked">Débloqué par l’admin</span>"##.to_string()
    } else {
        format!(
            r##"<button type="button" class="adm-pf-link" {} data-class="{}" data-ch="{}" title="Ouvre le quiz et les exercices sans attendre la fiche">Débloquer</button>"##,
            data_action(Action::AdminUnlockCh),
            esc_attr(ch_cid),
            esc_attr(ch_id),
        )
    };

    let (m_lbl, m_cls) = match ch["masteryLevel"].as_str().unwrap_or("debutant") {
        "maitrise" => ("Maîtrisé", "is-ok"),
        "solide" => ("Solide", "is-ok"),
        "en_cours" => ("En cours", "is-mid"),
        _ => ("Débutant", "is-new"),
    };
    let meta = if worked {
        format!(
            r##"<span class="adm-pf-status {m_cls}">{m_lbl} · {}&nbsp;%</span><span>Étudié {}</span>"##,
            ch["masteryScore"].as_u64().unwrap_or(0),
            esc(&last.to_lowercase())
        )
    } else {
        r##"<span class="adm-pf-status is-new">Pas encore commencé</span>"##.to_string()
    };

    let head = format!(
        r##"<header class="adm-pf-dh">
          <div class="adm-pf-dh__main">
            <h3>{t_e}</h3>
            <p class="adm-pf-dh__meta">{meta}</p>
          </div>
          <div class="adm-pf-dh__side">
            {pct_html}
            {unlock}
          </div>
        </header>"##,
        t_e = esc(title),
        pct_html = if worked { format!(r##"<strong class="adm-pf-dh__pct">{pct}<small> %</small></strong>"##) } else { String::new() },
    );

    if !worked {
        return format!(
            r##"{head}<div class="adm-pf-empty adm-pf-empty--soft"><span>Aucune fiche, aucun quiz ni exercice pour l’instant. Le détail apparaîtra dès sa première séance.</span></div>"##
        );
    }

    // Note de remédiation : rétention en baisse ou recommandation du moteur.
    let ret = &ch["retention"];
    let ret_status = if ch["needsReview"].as_bool() == Some(true) {
        ret["status"].as_str().unwrap_or("nouveau")
    } else {
        "ok"
    };
    let note = match ret_status {
        "fragile" => Some("Échecs récents répétés : faire relire la fiche puis repasser le quiz.".to_string()),
        "a-revoir" => Some(format!(
            "Rétention estimée à {} % : une relecture puis un quiz court suffisent.",
            ret["retentionPct"].as_u64().unwrap_or(0)
        )),
        _ => ch["recommendation"].as_str().filter(|s| !s.is_empty()).map(str::to_string),
    };
    let note_html = note
        .map(|n| format!(r##"<p class="adm-pf-note is-{}">{}</p>"##, if ret_status == "fragile" || ret_status == "a-revoir" { "warn" } else { "info" }, esc(&n)))
        .unwrap_or_default();

    // 1. Fiche
    let rev_pct = ch["revisionPct"].as_u64().unwrap_or(0);
    let has_rev = ch["hasRevision"].as_bool().unwrap_or(true);
    let sheets = ch["sheets"].as_array().map(Vec::as_slice).unwrap_or_default();
    let blanks_wk = ch["blanksWorked"].as_u64().unwrap_or(0);
    let blanks_tot = ch["blanksTotal"].as_u64().unwrap_or(0);
    let rev_value = if !has_rev {
        r##"<span class="adm-pf-row__none">Pas de fiche pour ce chapitre</span>"##.to_string()
    } else if rev_pct == 0 {
        r##"<span class="adm-pf-row__none">Pas encore ouverte</span>"##.to_string()
    } else {
        format!(r##"<strong>{rev_pct} %</strong> lus{}"##, pf_bar(rev_pct, if rev_pct >= 80 { "is-ok" } else { "is-accent" }))
    };
    let mut rev_detail: Vec<String> = Vec::new();
    if sheets.len() > 1 {
        for sh in sheets {
            rev_detail.push(format!(
                "<span>{} <b>{} %</b></span>",
                esc(sh["title"].as_str().unwrap_or("Fiche")),
                sh["pct"].as_u64().unwrap_or(0)
            ));
        }
    }
    if blanks_tot > 0 {
        rev_detail.push(format!("<span>Textes à trous <b>{blanks_wk}/{blanks_tot}</b></span>"));
    }

    // 2. Quiz
    let q_best = ch["quizBestPct"].as_u64();
    let q_last = ch["quizLastPct"].as_u64();
    let q_att = ch["quizAttempts"].as_u64().unwrap_or(0);
    let q_ans = ch["quizAnsweredPct"].as_u64().unwrap_or(0);
    let has_quiz = ch["hasQuiz"].as_bool().unwrap_or(true);
    let q_hist = ch["quizHistory"].as_array().map(Vec::as_slice).unwrap_or_default();
    let quiz_value = match q_best {
        Some(b) => format!(
            r##"<strong class="{}">{b} %</strong> meilleur score{}"##,
            pf_score_tone(b),
            q_last.filter(|l| *l != b).map(|l| format!(r##"<span class="adm-pf-row__sep">dernier {l} %</span>"##)).unwrap_or_default()
        ),
        None if q_ans > 0 => format!(r##"<span class="adm-pf-row__none">Commencé, non soumis ({q_ans} % répondu)</span>"##),
        None if has_quiz => r##"<span class="adm-pf-row__none">Pas encore passé</span>"##.to_string(),
        None => r##"<span class="adm-pf-row__none">Pas de quiz</span>"##.to_string(),
    };
    let mut quiz_detail: Vec<String> = Vec::new();
    if q_att > 0 {
        let bars: String = q_hist
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let p = h["pct"].as_u64().unwrap_or(0);
                let tip = format!(
                    "Essai {} : {}/{} ({p} %) · {}",
                    i + 1,
                    h["score"].as_u64().unwrap_or(0),
                    h["total"].as_u64().unwrap_or(0),
                    json_engine::portfolio::format_duration_sec(h["durationSec"].as_u64().unwrap_or(0))
                );
                format!(
                    r##"<i class="{}" style="--h:{}%" title="{}"></i>"##,
                    pf_score_tone(p),
                    p.max(6),
                    esc_attr(&tip)
                )
            })
            .collect();
        quiz_detail.push(format!(
            r##"<span class="adm-pf-spark" role="img" aria-label="Historique des essais">{bars}</span>"##
        ));
        quiz_detail.push(format!(
            "<span>{q_att} essai{} · durée moyenne <b>{}</b></span>",
            if q_att > 1 { "s" } else { "" },
            esc(ch["quizAvgDurationLabel"].as_str().unwrap_or("—"))
        ));
    }

    // 3. Exercices
    let ex_done = ch["exercisesDone"].as_u64().unwrap_or(0);
    let ex_total = ch["exercisesTotal"].as_u64().unwrap_or(0);
    let ex_known = ch["exercisesTotalKnown"].as_bool().unwrap_or(false);
    let ex_auto = ch["exercisesAutonomous"].as_u64().unwrap_or(0);
    let counts = [
        (ch["exercisesEasy"].as_u64().unwrap_or(0), "facile", "is-ok"),
        (ch["exercisesMedium"].as_u64().unwrap_or(0), "correct", "is-mid"),
        (ch["exercisesHard"].as_u64().unwrap_or(0), "difficile", "is-ko"),
    ];
    let ex_value = if ex_done == 0 {
        r##"<span class="adm-pf-row__none">Aucun exercice évalué</span>"##.to_string()
    } else if ex_known {
        format!(
            r##"<strong>{ex_done}<small>/{ex_total}</small></strong> évalués{}"##,
            pf_bar((ex_done * 100).checked_div(ex_total).unwrap_or(0), "is-accent")
        )
    } else {
        format!(r##"<strong>{ex_done}</strong> évalué{}"##, if ex_done > 1 { "s" } else { "" })
    };
    let mut ex_detail: Vec<String> = counts
        .iter()
        .filter(|(n, _, _)| *n > 0)
        .map(|(n, l, c)| format!(r##"<span class="adm-pf-dot {c}">{n} {l}</span>"##))
        .collect();
    if ex_done > 0 {
        ex_detail.push(format!("<span>Sans indice <b>{ex_auto}/{ex_done}</b></span>"));
    }
    // Catalogue complet du chapitre : exercices faits, ouverts et non commencés.
    let catalog = ch["exerciseCatalog"].as_array().map(Vec::as_slice).unwrap_or_default();
    let todo_n = catalog.iter().filter(|e| e["status"] == "todo").count();
    let started_n = ch["exercisesStartedOnly"].as_u64().unwrap_or(0);
    if started_n > 0 {
        ex_detail.push(format!("<span>Ouverts sans évaluation <b>{started_n}</b></span>"));
    }
    if todo_n > 0 && ex_known {
        ex_detail.push(format!("<span>Non commencés <b>{todo_n}</b></span>"));
    }
    let ex_list_html = if catalog.is_empty() {
        String::new()
    } else {
        let rows: String = catalog.iter().map(render_pf_catalog_row).collect();
        format!(
            r##"<details class="adm-pf-exl"{open}><summary>Catalogue du chapitre · {n} exercice{s}</summary><ul class="adm-pf-cat">{rows}</ul></details>"##,
            open = if catalog.len() <= 8 { " open" } else { "" },
            n = catalog.len(),
            s = if catalog.len() > 1 { "s" } else { "" },
        )
    };

    let row = |label: &str, value: String, detail: Vec<String>, extra: String| {
        format!(
            r##"<div class="adm-pf-row">
              <span class="adm-pf-row__k">{label}</span>
              <div class="adm-pf-row__v">
                <div class="adm-pf-row__main">{value}</div>
                {d}{extra}
              </div>
            </div>"##,
            d = if detail.is_empty() {
                String::new()
            } else {
                format!(r##"<div class="adm-pf-row__detail">{}</div>"##, detail.join(""))
            },
        )
    };

    format!(
        r##"{head}{note_html}<div class="adm-pf-rows">{}{}{}</div>"##,
        row("Fiche", rev_value, rev_detail, String::new()),
        row("Quiz", quiz_value, quiz_detail, String::new()),
        row("Exercices", ex_value, ex_detail, ex_list_html),
    )
}

fn pf_eval_tone(code: &str) -> &'static str {
    match code {
        "easy" | "facile" | "mastered" => "is-ok",
        "hard" | "difficile" | "review" => "is-ko",
        "" => "is-new",
        _ => "is-mid",
    }
}

/// Une ligne du catalogue d'exercices : numéro, énoncé abrégé, difficulté, statut, trace.
fn render_pf_catalog_row(ex: &Value) -> String {
    let status = ex["status"].as_str().unwrap_or("todo");
    let tone = if status == "started" { "is-accent" } else { pf_eval_tone(ex["evaluated"].as_str().unwrap_or("")) };
    let summary = ex["summary"].as_str().unwrap_or("");
    let diff = ex["difficultyLabel"].as_str().unwrap_or("");
    let mut trace: Vec<String> = Vec::new();
    for k in ["durationLabel", "hintsLabel", "lastActiveLabel"] {
        let v = ex[k].as_str().unwrap_or("");
        if !v.is_empty() && v != "—" && status != "todo" {
            trace.push(esc(v));
        }
    }
    format!(
        r##"<li class="is-{status}" title="{id_a}">
          <span class="adm-pf-cat__n">{title}</span>
          <span class="adm-pf-cat__s">{sum}</span>
          <span class="adm-pf-cat__d">{diff_e}</span>
          <span class="adm-pf-dot {tone}">{label}</span>
          <span class="adm-pf-cat__t">{trace}</span>
        </li>"##,
        id_a = esc_attr(ex["id"].as_str().unwrap_or("")),
        title = esc(ex["title"].as_str().unwrap_or("")),
        sum = if summary.is_empty() { String::new() } else { esc(summary) },
        diff_e = esc(diff),
        label = esc(ex["label"].as_str().unwrap_or("")),
        trace = trace.join(" · "),
    )
}

/// Onglet Exercices : couverture du catalogue, autonomie, temps, exercices à reprendre.
fn render_pf_exercises_tab(pf: &Value) -> String {
    let xo = &pf["exercisesOverview"];
    let total = xo["catalogTotal"].as_u64().unwrap_or(0);
    let done = xo["done"].as_u64().unwrap_or(0);
    if done == 0 && xo["startedNotEvaluated"].as_u64().unwrap_or(0) == 0 {
        return format!(
            r##"<div class="adm-pf-empty adm-pf-empty--soft"><strong>Aucun exercice évalué</strong><span>{} exercice{} au programme de la classe.</span></div>"##,
            total,
            if total > 1 { "s" } else { "" }
        );
    }
    let cov = xo["coveragePct"].as_u64().unwrap_or(0);
    let (e, m, h) = (
        xo["easy"].as_u64().unwrap_or(0),
        xo["medium"].as_u64().unwrap_or(0),
        xo["hard"].as_u64().unwrap_or(0),
    );
    let ev = (e + m + h).max(1);
    let stat = |k: &str, v: String, sub: String| {
        format!(r##"<div class="adm-pf-stat"><span>{k}</span><strong>{v}</strong><small>{sub}</small></div>"##)
    };
    let stats = [
        stat(
            "Couverture",
            format!("{cov} %"),
            if total > 0 { format!("{done} évalués sur {total}") } else { format!("{done} évalués") },
        ),
        stat(
            "Autonomie",
            format!("{} %", xo["autonomyPct"].as_u64().unwrap_or(0)),
            format!("{} sans indice", xo["autonomous"].as_u64().unwrap_or(0)),
        ),
        stat(
            "Temps moyen",
            esc(xo["avgDurationLabel"].as_str().unwrap_or("—")),
            "par exercice évalué".into(),
        ),
        stat(
            "Indices",
            xo["hintsUsed"].as_u64().unwrap_or(0).to_string(),
            format!("{} ouverts sans évaluation", xo["startedNotEvaluated"].as_u64().unwrap_or(0)),
        ),
    ]
    .concat();
    let stack = format!(
        r##"<div class="adm-pf-stack" role="img" aria-label="{e} maîtrisés, {m} corrects, {h} à revoir"><span class="is-ok" style="flex:{e}"></span><span class="is-mid" style="flex:{m}"></span><span class="is-ko" style="flex:{h}"></span></div>
        <p class="adm-pf-legend"><span class="adm-pf-dot is-ok">{e} maîtrisé{se}</span><span class="adm-pf-dot is-mid">{m} correct{sm}</span><span class="adm-pf-dot is-ko">{h} à revoir</span><span class="adm-pf-muted">{pe} % de réussite nette</span></p>"##,
        se = if e > 1 { "s" } else { "" },
        sm = if m > 1 { "s" } else { "" },
        pe = (e * 100 + ev / 2) / ev,
    );

    let act_ch = data_action(Action::AdminPfCh);
    let retry: String = xo["toRetry"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|r| {
            let ct = math_engine::analyze::plain_title(r["chapterTitle"].as_str().unwrap_or(""));
            format!(
                r##"<li><button type="button" class="adm-pf-link" {act_ch} data-key="{k}">{t}</button><span>{ct}</span><em>{d}{when}</em></li>"##,
                k = esc_attr(r["key"].as_str().unwrap_or("")),
                t = esc(r["title"].as_str().unwrap_or("")),
                ct = esc(&ct),
                d = esc(r["difficultyLabel"].as_str().unwrap_or("")),
                when = r["lastActiveLabel"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map(|s| format!(" · {}", esc(&s.to_lowercase())))
                    .unwrap_or_default(),
            )
        })
        .collect();
    let retry_html = if retry.is_empty() {
        r##"<p class="adm-pf-muted">Aucun exercice signalé difficile.</p>"##.to_string()
    } else {
        format!(r##"<ul class="adm-pf-list adm-pf-retry">{retry}</ul>"##)
    };

    let rows: String = xo["byChapter"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|c| {
            let d = c["done"].as_u64().unwrap_or(0);
            let t = c["total"].as_u64().unwrap_or(0);
            let known = c["known"].as_bool().unwrap_or(false);
            let pct = if t > 0 { (d * 100 / t).min(100) } else { 0 };
            let hard = c["hard"].as_u64().unwrap_or(0);
            format!(
                r##"<tr><th scope="row"><button type="button" class="adm-pf-link" {act_ch} data-key="{k}">{title}</button></th><td>{bar}</td><td class="num">{d}<small>/{tl}</small></td><td class="num{hc}">{hard}</td></tr>"##,
                k = esc_attr(c["key"].as_str().unwrap_or("")),
                title = esc(&math_engine::analyze::plain_title(c["title"].as_str().unwrap_or(""))),
                bar = pf_bar(pct, if pct >= 80 { "is-ok" } else { "is-accent" }),
                tl = if known { t.to_string() } else { "?".into() },
                hc = if hard > 0 { " is-ko" } else { " is-muted" },
            )
        })
        .collect();

    format!(
        r##"<div class="adm-pf-stats">{stats}</div>
        <section class="adm-pf-sec"><h4>Évaluations de l’élève</h4>{stack}</section>
        <div class="adm-pf-cols">
          <section class="adm-pf-sec"><h4>À reprendre <span>{nr}</span></h4>{retry_html}</section>
          <section class="adm-pf-sec"><h4>Par chapitre</h4><table class="adm-pf-table adm-pf-table--ex"><thead><tr><th></th><th></th><th class="num">Évalués</th><th class="num">À revoir</th></tr></thead><tbody>{rows}</tbody></table></section>
        </div>"##,
        nr = xo["toRetry"].as_array().map(|a| a.len()).unwrap_or(0),
    )
}

/// Onglet Activité : 28 derniers jours, séries, moments d'étude, journal détaillé.
fn render_pf_activity_tab(pf: &Value) -> String {
    let a = &pf["activity"];
    let total = a["totalEvents"].as_u64().unwrap_or(0);
    if total == 0 {
        return r##"<div class="adm-pf-empty adm-pf-empty--soft"><strong>Aucune séance enregistrée</strong><span>Les fiches lues, quiz passés et exercices évalués apparaîtront ici, jour par jour.</span></div>"##.into();
    }
    let days = a["days28"].as_array().map(Vec::as_slice).unwrap_or_default();
    let max = days.iter().filter_map(|d| d["count"].as_u64()).max().unwrap_or(1).max(1);
    let cells: String = days
        .iter()
        .map(|d| {
            let n = d["count"].as_u64().unwrap_or(0);
            let off = d["offset"].as_u64().unwrap_or(0);
            let lvl = if n == 0 { 0 } else { 1 + (n * 3 / max).min(3) };
            let when = match off {
                0 => "Aujourd’hui".to_string(),
                1 => "Hier".to_string(),
                k => format!("Il y a {k} jours"),
            };
            format!(
                r##"<i class="l{lvl}" title="{} : {n} trace{}"></i>"##,
                esc_attr(&when),
                if n > 1 { "s" } else { "" }
            )
        })
        .collect();
    let (l7, p7) = (a["last7"].as_u64().unwrap_or(0), a["prev7"].as_u64().unwrap_or(0));
    let trend = match a["trend"].as_str().unwrap_or("flat") {
        "up" => format!("En hausse : {l7} traces contre {p7} la semaine précédente"),
        "down" => format!("En baisse : {l7} traces contre {p7} la semaine précédente"),
        _ => format!("Stable : {l7} traces cette semaine, {p7} la précédente"),
    };
    let stat = |k: &str, v: String, sub: String| {
        format!(r##"<div class="adm-pf-stat"><span>{k}</span><strong>{v}</strong><small>{sub}</small></div>"##)
    };
    let cur = a["streakCurrent"].as_u64().unwrap_or(0);
    let stats = [
        stat("Jours actifs", format!("{}<small>/28</small>", a["activeDays28"].as_u64().unwrap_or(0)), "sur 4 semaines".into()),
        stat("Série en cours", format!("{cur} j"), format!("record {} j", a["streakBest"].as_u64().unwrap_or(0))),
        stat("Intensité", format!("{}", a["eventsPerActiveDay"].as_f64().unwrap_or(0.0)), "traces par jour actif".into()),
        stat(
            "Moment préféré",
            esc(a["peakSlot"].as_str().unwrap_or("—")),
            "heure locale".into(),
        ),
    ]
    .concat();
    let hours = a["hours"].as_array().map(Vec::as_slice).unwrap_or_default();
    let hmax = hours.iter().filter_map(|h| h["count"].as_u64()).max().unwrap_or(1).max(1);
    let hours_html: String = hours
        .iter()
        .map(|h| {
            let n = h["count"].as_u64().unwrap_or(0);
            format!(
                r##"<li><span>{}</span>{}<b>{n}</b></li>"##,
                esc(h["label"].as_str().unwrap_or("")),
                pf_bar(n * 100 / hmax, "is-accent")
            )
        })
        .collect();
    let k = &a["kinds"];
    let kinds = format!(
        r##"<p class="adm-pf-totals"><span><b>{}</b> fiche{}</span><span><b>{}</b> essai{} de quiz</span><span><b>{}</b> exercice{} évalué{}</span></p>"##,
        k["sheet"].as_u64().unwrap_or(0),
        if k["sheet"].as_u64().unwrap_or(0) > 1 { "s" } else { "" },
        k["quiz"].as_u64().unwrap_or(0),
        if k["quiz"].as_u64().unwrap_or(0) > 1 { "s" } else { "" },
        k["exercise"].as_u64().unwrap_or(0),
        if k["exercise"].as_u64().unwrap_or(0) > 1 { "s" } else { "" },
        if k["exercise"].as_u64().unwrap_or(0) > 1 { "s" } else { "" },
    );
    let journal: String = pf["journal"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|e| {
            let tone = match e["kind"].as_str().unwrap_or("") {
                "quiz" => pf_score_tone(e["pct"].as_u64().unwrap_or(0)),
                "exercise" => pf_eval_tone(e["evaluated"].as_str().unwrap_or("")),
                _ => "is-accent",
            };
            format!(
                r##"<li><time>{}</time><span class="adm-pf-dot {tone}">{}</span><span class="adm-pf-tl__t">{}</span></li>"##,
                esc(e["when"].as_str().unwrap_or("")),
                esc(e["label"].as_str().unwrap_or("")),
                esc(&math_engine::analyze::plain_title(e["title"].as_str().unwrap_or(""))),
            )
        })
        .collect();
    format!(
        r##"<div class="adm-pf-stats">{stats}</div>
        <section class="adm-pf-sec"><h4>28 derniers jours <span>{trend_e}</span></h4><div class="adm-pf-heat" role="img" aria-label="Activité des 28 derniers jours">{cells}</div></section>
        <div class="adm-pf-cols">
          <section class="adm-pf-sec"><h4>Moments d’étude</h4><ul class="adm-pf-hours">{hours_html}</ul>{kinds}</section>
          <section class="adm-pf-sec"><h4>Journal <span>{nj} dernières traces</span></h4><ol class="adm-pf-tl adm-pf-tl--scroll">{journal}</ol></section>
        </div>"##,
        trend_e = esc(&trend),
        nj = pf["journal"].as_array().map(|j| j.len()).unwrap_or(0),
    )
}

fn render_pf_diagnostic_tab(pf: &Value) -> String {
    let diag = &pf["diagnostic"];
    let code = diag["code"].as_str().unwrap_or("nouveau");
    let action = diag["priorityAction"].as_str().unwrap_or("");
    let lead_cls = match code {
        "actif" => "is-ok",
        "inactif" => "is-ko",
        "a_surveiller" => "is-mid",
        _ => "is-new",
    };
    let lead = format!(
        r##"<p class="adm-pf-lead {lead_cls}"><strong>{}</strong> {}</p>"##,
        esc(diag["label"].as_str().unwrap_or("")),
        esc(action)
    );

    // À revoir : rétention en baisse d'abord, puis points de blocage.
    let mut todo: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for r in pf["reviewQueue"].as_array().map(Vec::as_slice).unwrap_or_default() {
        let t = r["title"].as_str().unwrap_or("").to_string();
        todo.push(format!(
            r##"<li><span>{}</span><em>{} · {} %</em></li>"##,
            esc(&t),
            esc(r["label"].as_str().unwrap_or("À revoir")),
            r["retentionPct"].as_u64().unwrap_or(0)
        ));
        seen.push(t);
    }
    for w in diag["weakPoints"].as_array().map(Vec::as_slice).unwrap_or_default() {
        let t = w["title"].as_str().unwrap_or("").to_string();
        if seen.contains(&t) {
            continue;
        }
        let reasons = w["reasons"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" · "))
            .unwrap_or_default();
        todo.push(format!(r##"<li><span>{}</span><em>{}</em></li>"##, esc(&t), esc(&reasons)));
    }
    let strengths: Vec<String> = diag["strengths"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|s| {
            format!(
                r##"<li><span>{}</span><em>{} %</em></li>"##,
                esc(s["title"].as_str().unwrap_or("")),
                s["masteryScore"].as_u64().unwrap_or(0)
            )
        })
        .collect();
    let list = |items: &[String], empty: &str| {
        if items.is_empty() {
            format!(r##"<p class="adm-pf-muted">{empty}</p>"##)
        } else {
            format!(r##"<ul class="adm-pf-list">{}</ul>"##, items.concat())
        }
    };
    let two = format!(
        r##"<div class="adm-pf-cols">
          <section class="adm-pf-sec"><h4>À reprendre <span>{}</span></h4>{}</section>
          <section class="adm-pf-sec"><h4>Acquis <span>{}</span></h4>{}</section>
        </div>"##,
        todo.len(),
        list(&todo, "Rien à reprendre pour l’instant."),
        strengths.len(),
        list(&strengths, "Aucun chapitre encore solidement acquis."),
    );

    // Activité récente : les vraies traces horodatées.
    let tl: Vec<Value> = pf["timeline"].as_array().cloned().unwrap_or_default();
    let tl_html = if tl.is_empty() {
        r##"<p class="adm-pf-muted">Aucune séance enregistrée.</p>"##.to_string()
    } else {
        let items: String = tl
            .iter()
            .map(|e| {
                let tone = match e["kind"].as_str().unwrap_or("") {
                    "quiz" => pf_score_tone(e["pct"].as_u64().unwrap_or(0)),
                    "exercise" => match e["evaluated"].as_str().unwrap_or("") {
                        "easy" | "facile" | "mastered" => "is-ok",
                        "hard" | "difficile" | "review" => "is-ko",
                        _ => "is-mid",
                    },
                    _ => "is-accent",
                };
                format!(
                    r##"<li><time>{}</time><span class="adm-pf-dot {tone}">{}</span><span class="adm-pf-tl__t">{}</span></li>"##,
                    esc(e["when"].as_str().unwrap_or("")),
                    esc(e["label"].as_str().unwrap_or("")),
                    esc(e["title"].as_str().unwrap_or("")),
                )
            })
            .collect();
        format!(r##"<ol class="adm-pf-tl">{items}</ol>"##)
    };

    // Comparaison : tableau compact élève / classe.
    let comp = &pf["comparison"];
    let cohort = comp["cohortSize"].as_u64().unwrap_or(0);
    let comp_html = if cohort < 2 {
        r##"<p class="adm-pf-muted">Pas assez d’élèves actifs dans la classe pour comparer.</p>"##.to_string()
    } else {
        let rows: String = comp["metrics"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .map(|m| {
                let unit = m["unit"].as_str().unwrap_or("");
                let sv = m["student"].as_u64().unwrap_or(0);
                let av = m["average"].as_u64().unwrap_or(0);
                let mx = m["max"].as_u64().unwrap_or(1).max(1);
                format!(
                    r##"<tr><th scope="row">{}</th><td><span class="adm-pf-cmp"><span class="{}" style="width:{}%"></span><i style="inset-inline-start:{}%"></i></span></td><td class="num">{sv}{unit}</td><td class="num is-muted">{av}{unit}</td><td class="num is-muted">{}<small>/{cohort}</small></td></tr>"##,
                    esc(m["label"].as_str().unwrap_or("")),
                    if sv >= av && sv > 0 { "is-ok" } else { "is-accent" },
                    ((sv * 100) / mx).min(100),
                    ((av * 100) / mx).min(100),
                    m["rank"].as_u64().unwrap_or(1),
                )
            })
            .collect();
        format!(
            r##"<table class="adm-pf-table"><thead><tr><th></th><th></th><th class="num">Élève</th><th class="num">Classe</th><th class="num">Rang</th></tr></thead><tbody>{rows}</tbody></table>"##
        )
    };

    let ov = &pf["overview"];
    let totals = format!(
        r##"<p class="adm-pf-totals"><span><b>{}</b> essais de quiz</span><span><b>{}</b> exercices évalués</span><span><b>{}</b> compétences du cadre</span><span>≈ <b>{}</b> d’étude</span></p>"##,
        ov["totalQuizAttempts"].as_u64().unwrap_or(0),
        ov["totalExercisesDone"].as_u64().unwrap_or(0),
        ov["cadreMastered"].as_u64().unwrap_or(0),
        esc(ov["estimatedStudyLabel"].as_str().unwrap_or("—")),
    );

    format!(
        r##"{lead}{two}
        <section class="adm-pf-sec"><h4>Activité récente</h4>{tl_html}</section>
        <section class="adm-pf-sec"><h4>Par rapport à la classe <span>{cohort} élève{s}</span></h4>{comp_html}{totals}</section>"##,
        s = if cohort > 1 { "s" } else { "" },
    )
}

fn render_pf_concours_tab(pf: &Value, exams: &[&Value]) -> String {
    let exam_rows: String = exams
        .iter()
        .map(|e| {
            let done = e["exercisesDone"].as_u64().unwrap_or(0);
            let best = e["quizBestPct"].as_u64();
            format!(
                r##"<tr><th scope="row">{}</th><td class="num">{done}</td><td class="num">{}</td><td class="num is-muted">{}</td></tr>"##,
                esc(e["title"].as_str().unwrap_or("")),
                best.map(|b| format!(r##"<span class="{}">{b} %</span>"##, pf_score_tone(b))).unwrap_or_else(|| "—".into()),
                esc(e["lastActiveLabel"].as_str().unwrap_or("")),
            )
        })
        .collect();
    let exams_html = if exam_rows.is_empty() {
        r##"<p class="adm-pf-muted">Aucune épreuve d’examen travaillée.</p>"##.to_string()
    } else {
        format!(
            r##"<table class="adm-pf-table"><thead><tr><th>Épreuve</th><th class="num">Exercices</th><th class="num">Quiz</th><th class="num">Dernière fois</th></tr></thead><tbody>{exam_rows}</tbody></table>"##
        )
    };

    let conc = &pf["concours"];
    let schools = conc["schools"].as_array().map(Vec::as_slice).unwrap_or_default();
    let conc_html = if schools.is_empty() {
        r##"<p class="adm-pf-muted">Aucun entraînement aux concours (ENSA, ENSAM, Médecine…).</p>"##.to_string()
    } else {
        let rows: String = schools
            .iter()
            .map(|s| {
                let best = s["bestPct"].as_u64().unwrap_or(0);
                format!(
                    r##"<tr><th scope="row">{}</th><td><span class="adm-pf-cmp"><span class="{}" style="width:{best}%"></span></span></td><td class="num"><span class="{}">{best} %</span></td><td class="num">{}</td><td class="num is-muted">{}</td></tr>"##,
                    esc(s["school"].as_str().unwrap_or("")),
                    if best >= 70 { "is-ok" } else { "is-accent" },
                    pf_score_tone(best),
                    s["attempts"].as_u64().unwrap_or(0),
                    esc(s["lastLabel"].as_str().unwrap_or("")),
                )
            })
            .collect();
        format!(
            r##"<table class="adm-pf-table"><thead><tr><th>École</th><th></th><th class="num">Meilleur</th><th class="num">Essais</th><th class="num">Dernier</th></tr></thead><tbody>{rows}</tbody></table>"##
        )
    };

    format!(
        r##"<section class="adm-pf-sec"><h4>Examens nationaux <span>{}</span></h4>{exams_html}</section>
        <section class="adm-pf-sec"><h4>Concours <span>{}</span></h4>{conc_html}</section>"##,
        exams.len(),
        schools.len(),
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
        .map(Vec::as_slice)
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
                // <option> n'affiche pas de formules : titre en texte brut (ℕ, ℝ…).
                let t = math_engine::analyze::plain_title(ch["title"].as_str().unwrap_or(id));
                let sel = if id == sel_chid { " selected" } else { "" };
                format!(r##"<option value="{}"{sel}>{}</option>"##, esc_attr(id), esc(&t))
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
        .map(Vec::as_slice)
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
            .map(Vec::as_slice)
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

    let s_rows = sensors["rows"].as_array().map(Vec::as_slice).unwrap_or_default();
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

#[cfg(test)]
mod portfolio_modal_tests {
    use super::*;

    const DAY: u64 = 86_400_000;
    const NOW: u64 = 1_765_000_000_000;

    fn fixture(record: Value) -> (AdminState, Store, BTreeMap<String, Value>) {
        let mut st = AdminState::default();
        st.portfolio_student_id = Some("st-1".into());
        st.portfolio_record = Some(record);
        let mut store = Store::default();
        store.users = json!([{ "id": "st-1", "name": "Samia Dahmach", "classId": "2eme-bac-sc-ex",
            "phone": "0612345678", "createdAt": NOW - 40 * DAY }]);
        store.students_summary = json!([
            { "studentId": "a", "classId": "2eme-bac-sc-ex", "chaptersCount": 4, "quizAttempts": 6, "exercisesDone": 9 },
            { "studentId": "b", "classId": "2eme-bac-sc-ex", "chaptersCount": 1, "quizAttempts": 1, "exercisesDone": 0 }
        ]);
        let mut cache = BTreeMap::new();
        cache.insert("2eme-bac-sc-ex".to_string(), json!({ "id": "2eme-bac-sc-ex", "chapters": [
            { "id": "limites", "title": "Limites et continuité", "revisions": [{ "path": "lim.json", "title": "Cours" }], "exercises": [1, 2, 3, 4, 5, 6] },
            { "id": "derivation", "title": "Dérivation", "revisions": [{ "path": "der.json", "title": "Cours" }] },
            { "id": "logarithmes", "title": "Fonction logarithme", "revisions": [{ "path": "log.json", "title": "Cours" }] }
        ]}));
        (st, store, cache)
    }

    fn active_record() -> Value {
        json!({
            "uid": "st-1",
            "updatedAt": NOW - 3_600_000,
            "profile": { "firstName": "Samia", "lastName": "Dahmach", "classId": "2eme-bac-sc-ex" },
            "progress-revision": {
                "2eme-bac-sc-ex::limites": { "sheets": { "lim.json": 100 }, "lastActiveAt": NOW - 6 * DAY },
                "2eme-bac-sc-ex::derivation": { "sheets": { "der.json": 55 }, "lastActiveAt": NOW - 2 * DAY }
            },
            "progress-quiz": { "2eme-bac-sc-ex::limites": { "history": [
                { "at": NOW - 6 * DAY, "pct": 55, "score": 11, "total": 20, "durationSec": 420 },
                { "at": NOW - 5 * DAY, "pct": 80, "score": 16, "total": 20, "durationSec": 380 }
            ], "lastActiveAt": NOW - 5 * DAY } },
            "progress-exercises": {
                "2eme-bac-sc-ex::limites": { "exercises": {
                    "ex1": { "evaluated": "easy", "durationSec": 600, "hintsUsed": 0, "lastActiveAt": NOW - 4 * DAY },
                    "ex2": { "evaluated": "medium", "durationSec": 900, "hintsUsed": 2, "lastActiveAt": NOW - DAY }
                }, "lastActiveAt": NOW - 4 * DAY },
                "2eme-bac-sc-ex::exam-nat_2023_normale": { "exercises": {
                    "ex1": { "evaluated": "medium", "durationSec": 1500, "lastActiveAt": NOW - DAY }
                } }
            }
        })
    }

    fn render(st: &AdminState, store: &Store, cache: &BTreeMap<String, Value>) -> String {
        let (title, sub, body, foot, _) = render_student_portfolio_modal(st, store, cache, &Value::Null, NOW);
        let page = format!(
            r##"<header class="modal__header"><div><h2 class="modal__title" id="mp-modal-t">{title}</h2><p class="body-muted" id="mp-modal-s" style="margin:2px 0 0;font-size:12.5px">{sub}</p></div><button type="button" class="ib close-x" aria-label="Fermer">×</button></header><div class="modal__body" id="mp-modal-b">{body}</div><footer class="modal__footer" id="mp-modal-f">{foot}</footer>"##
        );
        page
    }

    fn dump(name: &str, html: &str) {
        if let Ok(dir) = std::env::var("PF_PREVIEW_DIR") {
            let _ = std::fs::write(format!("{dir}/{name}.html"), html);
        }
    }

    #[test]
    fn modal_shows_essentials_without_fake_activity() {
        // Compte neuf : synchronisé il y a 1 h, jamais étudié.
        let (st, store, cache) = fixture(json!({ "uid": "st-1", "updatedAt": NOW - 3_600_000,
            "profile": { "classId": "2eme-bac-sc-ex" } }));
        let html = render(&st, &store, &cache);
        dump("pf-new", &html);
        assert!(html.contains("Pas encore commencé"));
        assert!(html.contains("Jamais"), "no study yet");
        assert!(html.contains("Connecté il y a 1 h"), "sync time is shown as a connection, not study");
        assert!(html.contains("Inscrit il y a 1 mois"));
        assert!(html.contains("Commencer le chapitre"));
        assert!(!html.contains("Fermer</button>"), "the header × closes the modal");
        assert!(!html.contains("Fiche 1"));
    }

    #[test]
    fn modal_programme_bilan_and_exams_tabs() {
        let (mut st, store, cache) = fixture(active_record());
        st.portfolio_chapter_key = Some("2eme-bac-sc-ex::limites".into());
        let prog = render(&st, &store, &cache);
        dump("pf-prog", &prog);
        assert!(prog.contains("Prochaine étape"));
        assert!(prog.contains("Terminer la fiche (55 % lue)"), "next step follows the chapter in progress: {prog}");
        assert!(prog.contains(r#"<strong>2<small>/6</small></strong> évalués"#), "known exercise total");
        assert!(!prog.contains("Examen national"), "exam sessions stay out of the programme rail");

        st.portfolio_tab = "diagnostic".into();
        let bilan = render(&st, &store, &cache);
        dump("pf-bilan", &bilan);
        assert!(bilan.contains("Activité récente"));
        assert!(bilan.contains("Quiz · 80 %"));

        st.portfolio_tab = "concours".into();
        let ex = render(&st, &store, &cache);
        dump("pf-exams", &ex);
        assert!(ex.contains("Examen national 2023 — normale"));
    }
}
