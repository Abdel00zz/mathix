//! Admin Console views (strictly compiled only with `--features admin`).

use std::collections::BTreeMap;
use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::html::{brand_art_badge, brand_logo_html, esc, esc_attr, icon, search_matches, theme_toggle_button, url_encode};
use crate::router::build_student_href_for_path;
use crate::store::Store;

#[derive(Clone, Debug, Default)]
pub struct AdminState {
    pub collapsed: bool,
    pub drawer_open: bool,
    pub tab: String,
    pub tree_search: String,
    pub open_classes: Vec<String>,
    pub selected_chapter: Option<(String, String)>,
    pub selected_manifest: Option<Value>,
    pub audit_running: bool,
    pub audit_pending: bool,
    pub audit_reports: Vec<Value>,
    pub journal_filter: String,
    pub ov_path_input: String,
    pub ov_title_input: String,
    pub login_error: Option<String>,
    pub auth_mode: String,
    pub auth_loading: bool,
    pub remaining_attempts: Option<u64>,
    pub retry_after_sec: Option<u64>,
    pub session_expires_at: Option<u64>,
    pub backend_kind: String,
    pub persistence_kind: String,
    pub server_health: Option<Value>,
    pub last_sync_at: Option<u64>,
    pub media_items: Vec<Value>,
    pub media_loading: bool,
    // Admin analytics and student portfolio state.
    pub user_search: String,
    pub user_role_filter: String,
    pub user_class_filter: String,
    pub user_sort_key: String,
    pub user_sort_dir: String,
    pub portfolio_student_id: Option<String>,
    pub portfolio_class_id: Option<String>,
    pub portfolio_loading: bool,
    pub portfolio_record: Option<Value>,
    pub portfolio_error: Option<String>,
    pub portfolio_tab: String,
    pub portfolio_chapter_key: Option<String>,
    pub portfolio_report_text: String,
    pub pilot_class_id: String,
    pub pilot_chapter_id: String,
    pub pilot_sensors_records: Vec<Value>,
    pub pilot_sensors_loading: bool,
    pub pilot_sensors_error: Option<String>,
    pub pilot_sensors_updated_at: Option<u64>,
    pub notif_subtab: String,
    pub notif_prefill_class: String,
    pub notif_prefill_title: String,
    pub notif_prefill_body: String,
    pub notif_target_student: String,
    pub notif_target_student_name: String,
}

fn fmt_session_remaining(expires_at: u64, now_ms: u64) -> String {
    if expires_at <= now_ms {
        return "Expirée".into();
    }
    let rem_min = (expires_at - now_ms) / 60_000;
    if rem_min >= 60 {
        format!("{}h{:02}", rem_min / 60, rem_min % 60)
    } else {
        format!("{} min", rem_min.max(1))
    }
}

pub fn render_admin_login(st: &AdminState, is_dark: bool) -> String {
    let locked = st.retry_after_sec.filter(|&s| s > 0);
    let err_html = match st.login_error.as_deref() {
        Some(msg) => {
            let extra = if let Some(sec) = locked {
                let mins = sec.div_ceil(60);
                format!(r##"<span class="adm-alert__meta">Verrouillage actif · {mins} min</span>"##)
            } else if let Some(rem) = st.remaining_attempts.filter(|&r| r > 0 && r <= 3) {
                let plur = if rem > 1 { "tentatives restantes" } else { "tentative restante" };
                format!(r##"<span class="adm-alert__meta">{rem} {plur}</span>"##)
            } else {
                String::new()
            };
            format!(
                r##"<div class="adm-alert" role="alert">
                  <span class="adm-alert__ico">{ico_warn}</span>
                  <div class="adm-alert__body">
                    <span class="adm-alert__msg">{msg_esc}</span>
                    {extra}
                  </div>
                </div>"##,
                ico_warn = icon("warning", 16, ""),
                msg_esc = esc(msg),
            )
        }
        None => String::new(),
    };

    let is_disabled = st.auth_loading || locked.is_some();
    let disabled = if is_disabled { " disabled" } else { "" };
    let ico_eye = icon("eye", 17, "");
    let ico_eye_off = icon("eye-off", 17, "");
    let ico_shield = icon("shield", 16, "");
    let ico_lock = icon("lock", 16, "");
    let theme_lbl = if is_dark { "Mode clair" } else { "Mode sombre" };
    let theme_btn = theme_toggle_button(is_dark, theme_lbl, "adm-login-theme");

    let form_html = if st.auth_mode == "checking" {
        r##"<div class="adm-login-loading" aria-busy="true">
          <div class="skeleton" style="height:44px;border-radius:10px"></div>
          <div class="skeleton" style="height:42px;border-radius:10px;margin-top:12px"></div>
        </div>"##
            .to_string()
    } else {
        format!(
            r##"<p class="adm-login-sub">Saisissez le code d’accès exclusif pour ouvrir la console.</p>
            <form id="adm-login-form" class="adm-login-form" {act_login} novalidate>
              <div class="adm-fld-grp">
                <label class="adm-fld-lbl" for="adm-pass">Code d’accès</label>
                <div class="adm-pass-wrap">
                  <input id="adm-pass" class="adm-pass-inp" name="pass" type="password" inputmode="numeric" maxlength="128" autocomplete="current-password" placeholder="Code d’accès…" required autofocus{disabled} />
                  <button type="button" class="adm-pass-eye" data-toggle-pass="adm-pass" aria-label="Afficher le code" aria-pressed="false" title="Afficher / Masquer">
                    <span class="adm-eye-show">{ico_eye}</span>
                    <span class="adm-eye-hide" hidden>{ico_eye_off}</span>
                  </button>
                </div>
              </div>
              <p class="adm-caps" id="adm-caps-warn" hidden role="status">Verr. Maj activé</p>
              {err_html}
              <button class="adm-submit" type="submit"{disabled}>{ico_lock}<span>{btn_lbl}</span></button>
            </form>"##,
            act_login = data_action(Action::AdminLogin),
            btn_lbl = if st.auth_loading {
                "Vérification…"
            } else if locked.is_some() {
                "Accès temporairement verrouillé"
            } else {
                "Se connecter"
            },
        )
    };

    let adm_login_badge = brand_art_badge(
        &format!(r##"<div class="adm-login-wordmark">{}</div>"##, brand_logo_html(88, "mx-logo--hero")),
        "mx-art-badge--hero",
    );

    format!(
        r##"<main class="page-main adm-login-stage">
          <div class="adm-login-top-tools">{theme_btn}</div>
          <header class="adm-login-hero">
            <div class="adm-login-brand">
              {adm_login_badge}
            </div>
            <p class="adm-login-tag">Administration · Console sécurisée</p>
          </header>
          <section class="admin-login" aria-labelledby="adm-login-title">
            <h1 id="adm-login-title" class="adm-login-title">Connexion sécurisée</h1>
            {form_html}

            <footer class="adm-login-foot">
              <div class="adm-sec-strip">
                <span class="adm-sec-item"><span class="adm-sec-ico">{ico_shield}</span><span>Accès chiffré</span></span>
                <span class="adm-sec-item">Session mémoire</span>
                <span class="adm-sec-item">Anti&#8209;force&#8209;brute</span>
              </div>
              <a class="adm-back-link" href="/">← Retour à l’espace élève</a>
            </footer>
          </section>
        </main>"##,
    )
}

/// L'onglet des leçons animées. La page n'est qu'un cadre : `assets/js/lecons/atelier.js` le remplit, avec le moteur des scènes.
pub fn render_admin_animations() -> String {
    format!(
        r##"<section id="adm-lecons" class="lec" aria-busy="true" aria-label="Animations et voix">
          <p class="lec-attente" role="status">{} Ouverture des leçons animées…</p>
        </section>"##,
        icon("film", 18, ""),
    )
}

pub fn render_admin_shell(
    st: &AdminState,
    store: &Store,
    panel_html: &str,
    is_dark: bool,
    now_ms: u64,
) -> String {
    let cid = st
        .selected_chapter
        .as_ref()
        .map(|(c, _)| c.as_str())
        .or_else(|| store.class_id())
        .unwrap_or("2eme-bac-sc-math");
    let student_href = format!("/#/eleve/{}", url_encode(cid));
    let pending_users = store
        .users
        .as_array()
        .map(|a| a.iter().filter(|u| u["status"].as_str() == Some("pending")).count())
        .unwrap_or(0);
    let ov_count = store.live_override_count();

    let render_item = |id: &str, label: &str, ico: &str, badge: usize| -> String {
        let active = st.tab == id;
        let badge_h = if badge > 0 {
            format!(r##"<span class="adm-sb__cnt">{badge}</span>"##)
        } else {
            String::new()
        };
        format!(
            r##"<button type="button" class="adm-sb__item{act}" {act_tab} data-tab="{id}" data-tip="{label}" aria-current="{cur}">
              <span class="adm-sb__ico">{i}</span>
              <span class="adm-sb__lbl">{label}</span>
              {badge_h}
            </button>"##,
            act = if active { " is-active" } else { "" },
            act_tab = data_action(Action::AdminTab),
            cur = if active { "page" } else { "false" },
            i = icon(ico, 17, ""),
        )
    };

    let grp_pilotage = [
        render_item("dashboard", "Tableau de bord", "chart", 0),
        render_item("stats", "Suivi élèves", "target", 0),
        render_item("notifications", "Notifications", "bell", 0),
        render_item("journal", "Journal", "history", 0),
    ]
    .join("");
    let grp_edition = [
        render_item("studio", "Studio éditorial", "edit", 0),
        render_item("animations", "Animations & voix", "film", 0),
        render_item("pilotage", "Catalogue & Audit", "database", 0),
        render_item("contenu", "Publications", "upload", ov_count),
    ]
    .join("");
    let grp_acces = render_item("users", "Utilisateurs", "users", pending_users);

    let page_title = match st.tab.as_str() {
        "studio" => "Studio éditorial",
        "animations" => "Animations & voix",
        "pilotage" => "Catalogue & Audit",
        "contenu" => "Publications actives",
        "stats" => "Suivi élèves",
        "notifications" => "Notifications & Annonces",
        "users" => "Utilisateurs",
        "journal" => "Journal d’activité",
        _ => "Tableau de bord",
    };

    let is_studio = matches!(st.tab.as_str(), "studio" | "animations");

    let session_btn = match st.session_expires_at {
        Some(exp) if exp > 0 => {
            let rem = if now_ms > 0 { fmt_session_remaining(exp, now_ms) } else { "4h00".into() };
            format!(
                r##"<button type="button" class="btn sm" id="adm-session-btn" {act_sess} title="Cliquer pour prolonger la session de 4 heures">{ico_sh} Session · {rem}</button>"##,
                act_sess = data_action(Action::AdminRefreshSession),
                ico_sh = icon("shield", 14, ""),
            )
        }
        _ => String::new(),
    };

    let adm_sb_badge = brand_art_badge(
        &format!(r##"{}<strong class="sb-brand-name">Admin</strong>"##, brand_logo_html(32, "mx-logo--sb")),
        "mx-art-badge--sb",
    );

    format!(
        r##"<div class="adm-shell{col_cls}" id="adm-shell">
          <div class="adm-backdrop" id="adm-backdrop" {act_cdrw}{bd_hid}></div>
          <aside class="adm-sb{drw_cls}" id="adm-sb" aria-label="Navigation administration">
            <div class="adm-sb__head">
              <div class="adm-sb__brand">
                {adm_sb_badge}
              </div>
              <button type="button" class="ib adm-sb__toggle" id="adm-sb-toggle" {act_tsb} aria-controls="adm-sb" aria-expanded="{exp}" aria-label="{sb_lbl}" title="{sb_tip}" data-tip="{sb_tip}">{ico_sb}</button>
            </div>

            <nav class="adm-sb__nav">
              <div class="adm-sb__group">
                <div class="adm-sb__glabel">Pilotage</div>
                {grp_pilotage}
              </div>
              <div class="adm-sb__group">
                <div class="adm-sb__glabel">Édition</div>
                {grp_edition}
              </div>
              <div class="adm-sb__group">
                <div class="adm-sb__glabel">Accès</div>
                {grp_acces}
              </div>
            </nav>

            <div class="adm-sb__foot">
              <a class="adm-sb__item" id="adm-student-link" href="{student_href}" data-tip="Vue élève">
                <span class="adm-sb__ico">{ico_ext}</span>
                <span class="adm-sb__lbl">Vue élève</span>
              </a>
              <button type="button" class="adm-sb__item" {act_th} data-theme-toggle="1" data-dark="{is_dark}" aria-pressed="{is_dark}" data-tip="{th_lbl}" title="{th_lbl}" aria-label="{th_lbl}">
                <span class="adm-sb__ico" data-theme-icon="1">{ico_th}</span>
                <span class="adm-sb__lbl">{th_lbl}</span>
              </button>
              <button type="button" class="adm-sb__item adm-sb__item--danger" id="admin-logout" {act_out} data-tip="Déconnexion">
                <span class="adm-sb__ico">{ico_out}</span>
                <span class="adm-sb__lbl">Déconnexion</span>
              </button>
            </div>
          </aside>

          <div class="adm-main">
            <header class="adm-topbar">
              <div class="adm-topbar__left">
                <button type="button" class="ib adm-mobile-btn" {act_tdrw} aria-label="Menu">{ico_menu}</button>
                <div class="adm-crumb">
                  <span class="adm-crumb__root">Mathix</span>
                  <span class="adm-crumb__sep">/</span>
                  <h1 class="adm-crumb__cur">{page_title}</h1>
                </div>
              </div>
              <div class="adm-topbar__right">
                {session_btn}
                <button type="button" class="btn sm" id="adm-cloud-sync" {act_csync} title="Synchroniser avec Redis / Cloud">{ico_sync} Synchroniser</button>
                <a class="btn sm" id="adm-top-student" href="{student_href}">{ico_ext} Espace élève</a>
              </div>
            </header>
            <div class="adm-content{st_c}">
              <div class="admin-panel{st_p}" id="admin-panel">{panel_html}</div>
            </div>
          </div>
        </div>"##,
        act_cdrw = data_action(Action::AdminCloseDrawer),
        act_tsb = data_action(Action::AdminToggleSb),
        act_th = data_action(Action::AdminTheme),
        act_out = data_action(Action::AdminLogout),
        act_tdrw = data_action(Action::AdminToggleDrawer),
        act_csync = data_action(Action::CloudSync),
        col_cls = if st.collapsed { " is-collapsed" } else { "" },
        bd_hid = if st.drawer_open { "" } else { " hidden" },
        drw_cls = if st.drawer_open { " is-open" } else { "" },
        exp = !st.collapsed,
        sb_lbl = if st.collapsed { "Déplier la barre latérale" } else { "Replier la barre latérale" },
        sb_tip = if st.collapsed { "Déplier (Ctrl+B)" } else { "Replier (Ctrl+B)" },
        ico_sb = icon(if st.collapsed { "panel-left-open" } else { "panel-left-close" }, 20, ""),
        ico_ext = icon("external", 15, ""),
        ico_th = icon(if is_dark { "sun" } else { "moon" }, 17, ""),
        th_lbl = if is_dark { "Thème clair" } else { "Thème sombre" },
        ico_out = icon("logout", 16, ""),
        ico_menu = icon("menu", 18, ""),
        ico_sync = icon("refresh", 14, ""),
        st_c = if is_studio { " is-studio" } else { "" },
        st_p = if is_studio { " admin-panel--studio" } else { "" },
    )
}

pub fn render_admin_dashboard(
    classes: &[Value],
    class_cache: &BTreeMap<String, Value>,
    store: &Store,
    st: &AdminState,
    now_ms: u64,
) -> String {
    let mut tot_ch = 0usize;
    let mut tot_rev = 0usize;
    let mut tot_qz = 0usize;
    let mut tot_ex = 0usize;
    let mut loaded_classes = 0usize;
    let mut rows = String::new();

    for c in classes {
        let cid = c["id"].as_str().unwrap_or("");
        let title = c["title"].as_str().unwrap_or(cid);
        let (ch_n, rev_n, qz_n, ex_n, loaded) = if let Some(doc) = class_cache.get(cid) {
            let chs = doc["chapters"].as_array().map(Vec::as_slice).unwrap_or_default();
            let rn: usize = chs.iter().map(|ch| ch["revisions"].as_array().map(|a| a.len()).unwrap_or(0)).sum();
            let qn: usize = chs.iter().map(|ch| ch["quizzes"].as_array().map(|a| a.len()).unwrap_or(0)).sum();
            let en: usize = chs.iter().map(|ch| ch["exercises"].as_array().map(|a| a.len()).unwrap_or(0)).sum();
            (chs.len(), rn, qn, en, true)
        } else {
            (0, 0, 0, 0, false)
        };
        if loaded { loaded_classes += 1; }
        tot_ch += ch_n;
        tot_rev += rev_n;
        tot_qz += qz_n;
        tot_ex += ex_n;

        rows.push_str(&format!(
            r##"<tr>
              <td><strong>{title_esc}</strong><div class="t-mono body-muted" style="font-size:11.5px">{cid_esc}</div></td>
              <td>{ch_count}</td>
              <td>{rev_count}</td>
              <td>{qz_count}</td>
              <td>{ex_count}</td>
              <td>
                <div class="user-row-actions">
                  <a class="btn sm" href="../#/eleve/{cid_enc}">{ico_ext} Élève</a>
                  <button type="button" class="btn sm" {act_oc} data-class="{cid_attr}">{ico_db} Catalogue</button>
                </div>
              </td>
            </tr>"##,
            act_oc = data_action(Action::AdminOpenClass),
            title_esc = esc(title),
            cid_esc = esc(cid),
            ch_count = if loaded { ch_n.to_string() } else { "—".into() },
            rev_count = if loaded { rev_n.to_string() } else { "—".into() },
            qz_count = if loaded { qz_n.to_string() } else { "—".into() },
            ex_count = if loaded { ex_n.to_string() } else { "—".into() },
            cid_enc = url_encode(cid),
            cid_attr = esc_attr(cid),
            ico_ext = icon("external", 13, ""),
            ico_db = icon("database", 13, ""),
        ));
    }

    let ov_count = store.live_override_count();
    let pending = store
        .users
        .as_array()
        .map(|a| a.iter().filter(|u| u["status"].as_str() == Some("pending")).count())
        .unwrap_or(0);

    let health_strip = if let Some(ref h) = st.server_health {
        let backend = h["backend"].as_str().unwrap_or(if st.backend_kind.is_empty() { "serveur" } else { &st.backend_kind });
        let persistence = h["persistence"].as_str().unwrap_or(if st.persistence_kind.is_empty() { "local" } else { &st.persistence_kind });
        let rev = h["rev"].as_u64().unwrap_or(0);
        let pub_rev = h["pubRev"].as_u64().unwrap_or(0);
        let math_v = h["engines"]["math"]
            .as_str()
            .unwrap_or("math")
            .split('(')
            .next()
            .unwrap_or("math")
            .trim();
        let json_v = h["engines"]["json"]
            .as_str()
            .unwrap_or("json")
            .split('(')
            .next()
            .unwrap_or("json")
            .trim();
        let sync_lbl = match st.last_sync_at {
            Some(ts) if now_ms >= ts => {
                let sec = (now_ms - ts) / 1000;
                if sec < 60 { format!("Synchro il y a {sec}s") } else { format!("Synchro il y a {} min", sec / 60) }
            }
            _ => "Synchro active".into(),
        };
        format!(
            r##"<div class="adm-health-strip">
              <span class="adm-health-item"><i class="adm-health-dot" aria-hidden="true"></i>Backend <strong>{b_e}</strong></span>
              <span class="adm-health-sep" aria-hidden="true">·</span>
              <span class="adm-health-item">Stockage <strong>{p_e}</strong></span>
              <span class="adm-health-sep" aria-hidden="true">·</span>
              <span class="adm-health-item">{m_e} · {j_e}</span>
              <span class="adm-health-sep" aria-hidden="true">·</span>
              <span class="adm-health-item">Rév. <strong>#{rev}</strong> · Pub <strong>#{pub_rev}</strong></span>
              <span class="adm-health-sync">{sync_lbl}</span>
            </div>"##,
            b_e = esc(backend),
            p_e = esc(persistence),
            m_e = esc(math_v),
            j_e = esc(json_v),
        )
    } else {
        String::new()
    };

    format!(
        r##"<section class="adm-page-intro">
          <div>
            <span class="adm-page-eyebrow">Vue générale</span>
            <h2>État de la plateforme</h2>
            <p>Un aperçu des classes, des ressources pédagogiques et des éléments qui demandent votre attention.</p>
          </div>
          <span class="adm-intro-note">{loaded_classes} programme(s) chargé(s) sur {cls_n}</span>
        </section>
        <div class="adm-metric-grid">
          <article class="adm-metric"><span class="adm-metric__label">Classes</span><strong class="adm-metric__value">{cls_n}</strong><span class="adm-metric__hint">dans le catalogue</span></article>
          <article class="adm-metric"><span class="adm-metric__label">Chapitres</span><strong class="adm-metric__value">{tot_ch}</strong><span class="adm-metric__hint">programmes chargés</span></article>
          <article class="adm-metric"><span class="adm-metric__label">Ressources</span><strong class="adm-metric__value">{resource_total}</strong><span class="adm-metric__hint">{tot_rev} cours · {tot_qz} quiz · {tot_ex} exercices</span></article>
          <article class="adm-metric"><span class="adm-metric__label">Publications</span><strong class="adm-metric__value">{ov_count}</strong><span class="adm-metric__hint">contenus actifs</span></article>
          <article class="adm-metric adm-metric--attention"><span class="adm-metric__label">À valider</span><strong class="adm-metric__value" style="color:{pcol}">{pending}</strong><span class="adm-metric__hint">comptes en attente</span></article>
        </div>
        {health_strip}
        <section class="adm-section-block">
          <div class="adm-section-head"><div><h2>Programmes par classe</h2><p>Volumes calculés à partir des manifestes chargés.</p></div><span class="adm-section-count">{cls_n} classes</span></div>
          <div class="table-wrap"><table class="data">
          <thead><tr><th>Classe</th><th>Chapitres</th><th>Cours</th><th>Quiz</th><th>Exercices</th><th>Accès</th></tr></thead>
          <tbody>{rows}</tbody>
        </table></div>
        </section>"##,
        cls_n = classes.len(),
        resource_total = tot_rev + tot_qz + tot_ex,
        pcol = if pending > 0 { "var(--am)" } else { "var(--ink)" },
    )
}

pub fn render_admin_pilotage(
    classes: &[Value],
    class_cache: &BTreeMap<String, Value>,
    st: &AdminState,
) -> String {
    let q = st.tree_search.trim();
    let mut tree_html = String::new();
    for c in classes {
        let cid = c["id"].as_str().unwrap_or("");
        let ctitle = c["title"].as_str().unwrap_or(cid);
        let chs = class_cache
            .get(cid)
            .and_then(|d| d["chapters"].as_array())
            .map(Vec::as_slice)
            .unwrap_or_default();
        let matched = q.is_empty()
            || search_matches(ctitle, q)
            || search_matches(cid, q)
            || chs.iter().any(|ch| search_matches(ch["title"].as_str().unwrap_or(""), q));
        if !matched {
            continue;
        }
        // Recherche active : toutes les classes concernées s'ouvrent ; sinon accordéon.
        let is_open = st.open_classes.iter().any(|x| x == cid) || (!q.is_empty() && !chs.is_empty());
        let loaded = class_cache.contains_key(cid);
        let count = if loaded {
            format!(r##"<span class="tree-count">{}</span>"##, chs.len())
        } else {
            String::new()
        };
        tree_html.push_str(&format!(
            r##"<button class="tree-row tree-row--class{open_c}" type="button" {act_tc} data-class="{cid_a}" aria-expanded="{open}">{ico}<span class="tree-label">{title_e}</span>{count}{chev}</button>"##,
            act_tc = data_action(Action::AdminTreeClass),
            cid_a = esc_attr(cid),
            ico = icon("folder", 15, ""),
            title_e = esc(ctitle),
            open = is_open,
            open_c = if is_open { " is-open" } else { "" },
            chev = icon("chevron-down", 13, "tree-chev"),
        ));
        if is_open {
            let mut ch_rows = String::new();
            let act_tch = data_action(Action::AdminTreeCh);
            let sel = st.selected_chapter.as_ref();
            for ch in chs {
                let chid = ch["id"].as_str().unwrap_or("");
                let cht_raw = ch["title"].as_str().unwrap_or(chid);
                if !q.is_empty() && !search_matches(cht_raw, q) && !search_matches(ctitle, q) {
                    continue;
                }
                let cht = math_engine::analyze::plain_title(cht_raw);
                let r_n = ch["revisions"].as_array().map(|a| a.len()).unwrap_or(0);
                let q_n = ch["quizzes"].as_array().map(|a| a.len()).unwrap_or(0);
                let is_sel = sel.is_some_and(|(c, h)| c == cid && h == chid);
                ch_rows.push_str(&format!(
                    r##"<button class="tree-row tree-row--depth1{sel_c}" type="button" {act_tch} data-class="{cid_a}" data-ch="{chid_a}" aria-current="{cur}" title="{cht_a}">
                      {ico}<span class="tree-label">{cht_e}</span><span class="tree-count" title="{r_n} fiche(s) · {q_n} quiz">{r_n}·{q_n}</span>
                    </button>"##,
                    cid_a = esc_attr(cid),
                    chid_a = esc_attr(chid),
                    ico = icon("book-open", 14, ""),
                    cht_e = esc(&cht),
                    cht_a = esc_attr(&cht),
                    sel_c = if is_sel { " is-current" } else { "" },
                    cur = if is_sel { "true" } else { "false" },
                ));
            }
            if ch_rows.is_empty() {
                let msg = if loaded { "Aucun chapitre pour cette classe" } else { "Chargement des chapitres…" };
                ch_rows = format!(r##"<div class="tree-empty">{msg}</div>"##);
            }
            tree_html.push_str(&format!(r##"<div class="tree-children" role="group">{ch_rows}</div>"##));
        }
    }

    if tree_html.is_empty() {
        tree_html = format!(r##"<div class="tree-empty">Aucun résultat pour « {} »</div>"##, esc(q));
    }

    let detail_html = if let Some((ref cid, ref chid)) = st.selected_chapter {
        if let Some(man) = &st.selected_manifest {
            let revs = man["revisions"].as_array().map(Vec::as_slice).unwrap_or_default();
            let qzs = man["quizzes"].as_array().map(Vec::as_slice).unwrap_or_default();
            let exs = man["exercises"].as_array().map(Vec::as_slice).unwrap_or_default();
            let render_row = |r: &Value, ico: &str| -> String {
                let p = r["path"].as_str().unwrap_or("");
                let st_href = build_student_href_for_path(p, "../");
                let st_btn = st_href
                    .map(|h| format!(r##"<a class="btn sm" href="{h}">{} Élève</a>"##, icon("external", 13, "")))
                    .unwrap_or_default();
                format!(
                    r##"<div class="valid-row is-ok">
                      {ic}
                      <span class="file-path">{p_e}</span>
                      <div class="user-row-actions" style="margin-inline-start:auto;flex:none">
                        <a class="btn sm" href="#/studio?path={p_enc}">{ed} Studio</a>
                        {st_btn}
                      </div>
                    </div>"##,
                    ic = icon(ico, 15, ""),
                    p_e = esc(p),
                    p_enc = url_encode(p),
                    ed = icon("edit", 13, ""),
                )
            };
            let mut rows = String::new();
            for r in revs { rows.push_str(&render_row(r, "file")); }
            for r in qzs { rows.push_str(&render_row(r, "square-root")); }
            for r in exs { rows.push_str(&render_row(r, "calculator")); }
            let ctitle = classes
                .iter()
                .find(|c| c["id"].as_str() == Some(cid.as_str()))
                .and_then(|c| c["title"].as_str())
                .unwrap_or(cid);
            let chtitle = math_engine::analyze::plain_title(man["title"].as_str().unwrap_or(chid));
            let n = revs.len() + qzs.len() + exs.len();
            if rows.is_empty() {
                rows = r##"<div class="tree-empty">Aucune ressource publiée dans ce chapitre.</div>"##.into();
            }
            format!(
                r##"<div class="sec"><h2>{} · {}</h2><span>{n} fichier(s) · {} fiche(s) · {} quiz · {} exercice(s)</span></div><div class="valid-report">{rows}</div>"##,
                esc(ctitle),
                esc(&chtitle),
                revs.len(),
                qzs.len(),
                exs.len(),
            )
        } else {
            r##"<div class="skeleton" style="height:80px"></div>"##.into()
        }
    } else {
        format!(r##"<div class="empty">{}<div>Sélectionnez une classe puis un chapitre pour inspecter ses ressources et les ouvrir dans le Studio ou côté élève.</div></div>"##, icon("folder", 24, ""))
    };

    let audit_rows: String = st
        .audit_reports
        .iter()
        .map(|r| {
            let ok = r["valid"].as_bool().unwrap_or(false);
            let path = r["path"].as_str().unwrap_or("");
            let kind = r["kind"].as_str().unwrap_or("class");
            let ch = r["chapters"].as_u64().unwrap_or(0);
            let errs = r["errors"].as_u64().unwrap_or(0);
            let meta = if kind == "override" {
                format!("Publication · {errs} err.")
            } else {
                format!("{ch} ch. · {errs} err.")
            };
            let details: String = r["messages"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .take(3)
                        .filter_map(Value::as_str)
                        .map(|m| format!(r##"<div class="body-muted" style="font-size:12px;margin-top:3px">• {}</div>"##, esc(m)))
                        .collect()
                })
                .unwrap_or_default();
            format!(
                r##"<div class="valid-row {cls}" style="flex-wrap:wrap">
                  {ico}
                  <span class="file-path">{path_e}</span>
                  <span class="valid-meta">{meta}</span>
                  {det_wrap}
                </div>"##,
                cls = if ok { "is-ok" } else { "is-ko" },
                ico = icon(if ok { "circle-check" } else { "warning" }, 15, ""),
                path_e = esc(path),
                det_wrap = if details.is_empty() {
                    String::new()
                } else {
                    format!(r##"<div style="flex-basis:100%;padding-left:22px">{details}</div>"##)
                },
            )
        })
        .collect();

    let status_txt = if st.audit_running || st.audit_pending {
        "Audit en cours (chargement du catalogue)…".into()
    } else if !st.audit_reports.is_empty() {
        let ko = st.audit_reports.iter().filter(|r| !r["valid"].as_bool().unwrap_or(false)).count();
        format!("{} élément(s) audité(s) · {ko} anomalie(s)", st.audit_reports.len())
    } else {
        "Schémas + Fiches + LaTeX + Publications actives".into()
    };

    format!(
        r##"<div class="adm-page-intro">
          <div>
            <span class="adm-eyebrow">Édition &amp; Qualité</span>
            <h2>Catalogue &amp; Audit</h2>
            <p>Explorez les classes et chapitres, contrôlez les schémas JSON et vérifiez les formules LaTeX.</p>
          </div>
          <div class="adm-intro-actions">
            <span class="adm-intro-note" id="audit-status">{status_txt}</span>
            <button class="btn primary sm" id="btn-audit" type="button" {act_aud}>{ico_sh} Audit complet</button>
          </div>
        </div>
        <div class="adm-pilotage-bar">
          <div class="orient-search adm-pilotage-search">
            {ico_s}
            <input type="search" id="tree-search" {act_ts} value="{q_val}" placeholder="Filtrer les classes et chapitres…" autocomplete="off" />
          </div>
        </div>
        <div class="valid-report" id="audit-report">{audit_rows}</div>
        <div class="pilotage-grid">
          <div class="content-tree" id="content-tree">{tree_html}</div>
          <div id="tree-detail">{detail_html}</div>
        </div>"##,
        act_aud = data_action(Action::AdminRunAudit),
        act_ts = data_action(Action::AdminTreeSearch),
        ico_sh = icon("shield", 15, ""),
        ico_s = icon("search", 14, ""),
        q_val = esc_attr(&st.tree_search),
    )
}

pub fn render_admin_content(store: &Store, _st: &AdminState) -> String {
    let live = store.live_overrides();
    let ovs = live.as_object();
    let count = ovs.map(|m| m.len()).unwrap_or(0);
    let act_ov_del = data_action(Action::AdminOvDel);
    let rows: String = ovs
        .map(|m| {
            m.iter()
                .map(|(p, v)| {
                    let st_href = build_student_href_for_path(p, "../");
                    let st_btn = st_href
                        .map(|h| format!(r##"<a class="btn sm" href="{h}">{} Élève</a>"##, icon("external", 13, "")))
                        .unwrap_or_default();
                    let t = v["title"].as_str().unwrap_or("");
                    // Dérive : le fichier déployé a changé depuis la publication (texte de la ligne existante).
                    let source = store.override_source_state(p);
                    let drifted = source == Some(crate::store::OverrideSource::Drifted);
                    let merged = source == Some(crate::store::OverrideSource::Merged);
                    format!(
                        r##"<div class="pub-row">
                          {ico_f}
                          <div style="flex:1;min-width:0">
                            <div class="pub-row__title">{p_e}</div>
                            <div class="pub-row__body">{t_e}</div>
                          </div>
                          <div class="user-row-actions">
                            <a class="btn sm" href="#/studio?path={p_enc}">{ico_ed} Studio</a>
                            {st_btn}
                            <button class="ib" type="button" {act_ov_del} data-path="{p_attr}" title="Supprimer">{ico_tr}</button>
                          </div>
                        </div>"##,
                        ico_f = icon("file", 16, ""),
                        p_e = esc(p),
                        t_e = if drifted {
                            format!(
                                "{} · Attention : le fichier source déployé a changé depuis cette publication (vérifier puis republier, ou retirer)",
                                esc(if t.is_empty() { "Publication active" } else { t })
                            )
                        } else if merged {
                            format!(
                                "{} · Identique au fichier source déployé : la publication peut être retirée sans changement visible",
                                esc(if t.is_empty() { "Publication active" } else { t })
                            )
                        } else {
                            esc(if t.is_empty() { "Publication active (validée)" } else { t })
                        },
                        p_enc = url_encode(p),
                        ico_ed = icon("edit", 13, ""),
                        p_attr = esc_attr(p),
                        ico_tr = icon("trash", 15, ""),
                    )
                })
                .collect()
        })
        .unwrap_or_default();

    let list_html = if count > 0 {
        rows
    } else {
        format!(r##"<div class="empty">{}<div>Aucune publication active.</div></div>"##, icon("folder", 24, ""))
    };

    format!(
        r##"<div class="adm-page-intro">
          <div>
            <span class="adm-eyebrow">Déploiement</span>
            <h2>Publications actives</h2>
            <p>Publiez un remplacement de fichier depuis le Studio : la session élève charge immédiatement la version validée.</p>
          </div>
          <div class="adm-intro-actions">
            <span class="adm-intro-note">{count} active(s)</span>
            {clear_btn}
            <a class="btn primary sm" href="#/studio">{ico_ed} Ouvrir le Studio éditorial</a>
          </div>
        </div>
        <div class="adm-pub-list">{list_html}</div>"##,
        ico_ed = icon("edit", 14, ""),
        clear_btn = if count > 0 {
            format!(
                r##"<button class="btn danger sm" type="button" {act}>{} Tout annuler ({count})</button>"##,
                icon("trash", 14, ""),
                act = data_action(Action::AdminOvClear),
            )
        } else {
            String::new()
        },
    )
}

pub fn render_admin_journal(store: &Store, filter: &str) -> String {
    let f = if filter.is_empty() { "all" } else { filter };
    let events = store.activity.as_array().map(Vec::as_slice).unwrap_or_default();
    let filtered: Vec<&Value> = events
        .iter()
        .filter(|e| f == "all" || e["actor"].as_str().unwrap_or("local") == f)
        .collect();

    let rows: String = filtered
        .iter()
        .take(50)
        .map(|e| {
            let kind = e["type"].as_str().unwrap_or("event");
            let msg = e["message"].as_str().unwrap_or("");
            let actor = e["actor"].as_str().unwrap_or("local");
            format!(
                r##"<div class="valid-row is-ok">
                  {ico}
                  <span class="file-path"><strong>{kind_e}</strong> · {msg_e}</span>
                  <span class="badge {b_cls}" style="margin-inline-start:auto">{act_e}</span>
                </div>"##,
                ico = icon("history", 14, ""),
                kind_e = esc(kind),
                msg_e = esc(msg),
                b_cls = if actor == "eleve" { "badge--ok" } else { "badge--accent" },
                act_e = esc(actor),
            )
        })
        .collect();

    let body = if filtered.is_empty() {
        format!(r##"<div class="empty">{}<div>Aucune activité enregistrée pour ce filtre.</div></div>"##, icon("history", 22, ""))
    } else {
        rows
    };

    format!(
        r##"<div class="adm-page-intro">
          <div>
            <span class="adm-eyebrow">Observabilité</span>
            <h2>Journal d’activité</h2>
            <p>Flux bidirectionnel Élève ↔ Admin synchronisé en temps réel ({cnt} événement(s)).</p>
          </div>
          <div class="adm-intro-actions">
            <span class="engine-badge"><span class="dot"></span>sync temps réel</span>
            <div class="exam-filters" role="group" aria-label="Filtrer par acteur">
              <button class="ef-btn" type="button" {act_jf} data-af="all" aria-pressed="{p1}">Tous</button>
              <button class="ef-btn" type="button" {act_jf} data-af="eleve" aria-pressed="{p2}">Élève</button>
              <button class="ef-btn" type="button" {act_jf} data-af="admin" aria-pressed="{p3}">Admin</button>
            </div>
          </div>
        </div>
        <div class="valid-report">{body}</div>"##,
        act_jf = data_action(Action::AdminJournalFilter),
        p1 = f == "all",
        p2 = f == "eleve",
        p3 = f == "admin",
        cnt = filtered.len(),
    )
}

pub fn audit_classes_local(
    classes: &[Value],
    class_cache: &BTreeMap<String, Value>,
    overrides: &Value,
) -> Vec<Value> {
    let mut reports = Vec::new();
    for c in classes {
        let cid = c["id"].as_str().unwrap_or("");
        let path = c["path"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("data/classes/{cid}.json"));
        if let Some(doc) = class_cache.get(cid) {
            let v = json_engine::schemas::v_class(doc, &path);
            let valid = v["valid"].as_bool().unwrap_or(false);
            let msgs: Vec<String> = v["errors"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|e| e.as_str().map(|s| s.to_string()).unwrap_or_else(|| e.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let ch_n = doc["chapters"].as_array().map(|a| a.len()).unwrap_or(0);
            reports.push(json!({
                "kind": "class",
                "path": path,
                "valid": valid,
                "chapters": ch_n,
                "errors": msgs.len(),
                "messages": msgs
            }));
        } else {
            reports.push(json!({
                "kind": "class",
                "path": path,
                "valid": false,
                "chapters": 0,
                "errors": 1,
                "messages": ["Manifeste de classe non chargé"]
            }));
        }
    }

    if let Some(ov_map) = overrides.as_object() {
        for (ov_path, ov_rec) in ov_map {
            let raw = ov_rec["json"].as_str().unwrap_or("");
            match serde_json::from_str(raw) {
                Ok(doc) => {
                    let aud = json_engine::studio::op_studio_audit(&doc, ov_path);
                    let mut msgs: Vec<String> = Vec::new();
                    if let Some(arr) = aud["schemaErrors"].as_array() {
                        for e in arr {
                            msgs.push(e.as_str().map(|s| s.to_string()).unwrap_or_else(|| e.to_string()));
                        }
                    }
                    if let Some(arr) = aud["latexIssues"].as_array() {
                        for e in arr {
                            let m = e["message"].as_str().or_else(|| e.as_str()).unwrap_or("Anomalie LaTeX");
                            msgs.push(format!("LaTeX : {m}"));
                        }
                    }
                    reports.push(json!({
                        "kind": "override",
                        "path": ov_path.as_str(),
                        "valid": msgs.is_empty(),
                        "chapters": 0,
                        "errors": msgs.len(),
                        "messages": msgs
                    }));
                }
                Err(e) => {
                    reports.push(json!({
                        "kind": "override",
                        "path": ov_path.as_str(),
                        "valid": false,
                        "chapters": 0,
                        "errors": 1,
                        "messages": [format!("JSON invalide : {e}")]
                    }));
                }
            }
        }
    }
    reports
}

pub fn render_media_modal(items: &[Value], loading: bool, root_prefix: &str) -> String {
    let list_html = if loading {
        r##"<div class="skeleton" style="height:88px;border-radius:10px"></div>"##.into()
    } else if items.is_empty() {
        r##"<div class="empty"><div>Aucune image disponible. Importez une figure ci-dessus.</div></div>"##.into()
    } else {
        let rows: String = items
            .iter()
            .take(60)
            .map(|it| {
                let url = it["url"].as_str().unwrap_or("");
                let name = it["name"].as_str().unwrap_or(url);
                let size_kb = (it["size"].as_u64().unwrap_or(0) + 512) / 1024;
                let preview_src = crate::math_html::resolve_media_src(url, "", root_prefix);
                let is_cloud = it["cloud"].as_bool().unwrap_or(false);
                let cloud_id = it["id"].as_str().unwrap_or("");
                let cloud_badge = if is_cloud { r#" <span class="badge badge--accent">Cloud</span>"# } else { "" };
                let del_btn = if is_cloud && !cloud_id.is_empty() {
                    format!(
                        r##"<button type="button" class="btn sm st-ib-danger" {act} data-id="{}" title="Supprimer du cloud">Suppr.</button>"##,
                        esc_attr(cloud_id),
                        act = data_action(Action::StudioMediaDelete),
                    )
                } else {
                    String::new()
                };
                format!(
                    r##"<div class="pub-row" style="align-items:center">
                      <img src="{src_a}" alt="" style="width:44px;height:44px;object-fit:contain;border-radius:6px;border:1px solid var(--line);background:var(--bg);flex:none" loading="lazy" />
                      <div style="flex:1;min-width:0">
                        <div class="pub-row__title" style="font-size:13px">{name_e}{cloud_badge}</div>
                        <div class="pub-row__body t-mono" style="font-size:11.5px">{url_e} · {size_kb} Ko</div>
                      </div>
                      <button type="button" class="btn sm" {act_cm} data-url="{url_a}">Copier JSON</button>
                      {del_btn}
                    </div>"##,
                    act_cm = data_action(Action::StudioCopyMedia),
                    src_a = esc_attr(&preview_src),
                    name_e = esc(name),
                    url_e = esc(url),
                    url_a = esc_attr(url),
                )
            })
            .collect();
        format!(r##"<div style="max-height:340px;overflow:auto;display:flex;flex-direction:column;gap:8px">{rows}</div>"##)
    };

    format!(
        r##"<div style="display:flex;gap:10px;align-items:center;flex-wrap:wrap;margin-bottom:14px;padding-bottom:14px;border-bottom:1px solid var(--line)">
          <input type="file" id="st-media-file" accept="image/*" multiple style="flex:1;min-width:180px;font-size:13px" />
          <button type="button" class="btn primary sm" {act_up}>Importer (compression auto)</button>
        </div>
        {list_html}"##,
        act_up = data_action(Action::StudioMediaUpload),
    )
}
